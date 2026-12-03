package solar

import (
	"io/fs"
	"math"
	"os"
	"regexp"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-solar-rust/go/internal/fixture"
)

func transpositionEval[T Float](name string, a []T) (T, error) {
	return map[string]func() (T, error){
		"isotropic_sky_diffuse":  func() (T, error) { return IsotropicSkyDiffuse(a[0], a[1]) },
		"ground_diffuse":         func() (T, error) { return GroundDiffuse(a[0], a[1], a[2]) },
		"beam_component":         func() (T, error) { return BeamComponent(a[0], a[1], a[2], a[3], a[4]) },
		"hay_davies_sky_diffuse": func() (T, error) { return HayDaviesSkyDiffuse(a[0], a[1], a[2], a[3], a[4], a[5], a[6]) },
		"reindl_sky_diffuse":     func() (T, error) { return ReindlSkyDiffuse(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7]) },
		"klucher_sky_diffuse":    func() (T, error) { return KlucherSkyDiffuse(a[0], a[1], a[2], a[3], a[4], a[5]) },
		"king_sky_diffuse":       func() (T, error) { return KingSkyDiffuse(a[0], a[1], a[2], a[3]) },
	}[name]()
}

func replayExtra[T Float](t *testing.T, file string, want int, eval func(string, []T) (T, error)) {
	if is32[T]() {
		file += "_f32"
	}
	table, e := fixture.Read("../tests/data/" + file + ".tsv")
	if e != nil {
		t.Fatal(e)
	}
	for _, row := range table.Rows {
		f := rowField(table, row)
		name := f("function")
		y, e := eval(name, args[T](table, row))
		if f("error") != "-" {
			want := f("error")
			if !strings.Contains(want, ":") && want != "NoValue" {
				want = "InvalidInput:" + want
			}
			geometryCheck(t, replayError(want, e), file, row, e)
			continue
		}
		if e != nil {
			t.Fatal(file, row, e)
		}
		o, x := num(f("o")), num(f("x"))
		gap := func(a, b float64) float64 {
			d := math.Abs(a - b)
			if name == "azimuth" {
				return math.Min(d, math.Abs(360-d))
			}
			return d
		}
		bound := num(f("k")) * float64(epsilon[T]()) * num(f("scale"))
		geometryCheck(t, gap(float64(y), o) <= bound && gap(float64(y), x) <= bound+gap(x, o), file, row, y, bound)
	}
	t.Logf("%s rows=%d", file, len(table.Rows))
	geometryCheck(t, len(table.Rows) == want, file, len(table.Rows))
}

func replayTransposition[T Float](t *testing.T) {
	path, iso := "../tests/fixtures/values.tsv", 32
	if is32[T]() {
		path, iso = "../tests/fixtures/values_f32.tsv", 30
	}
	for _, c := range []struct {
		name      string
		rows, bad int
	}{{"isotropic_sky_diffuse", iso, 8}, {"ground_diffuse", 44, 12}, {"beam_component", 110, 20}, {"hay_davies_sky_diffuse", 124, 28}} {
		r, e, w := replay(t, path, c.name, func(_ string, a []T) (T, error) { return transpositionEval(c.name, a) })
		t.Logf("%s %s rows=%d errors=%d worst=%g", path, c.name, r, e, w)
		geometryCheck(t, r == c.rows && e == c.bad, r, e)
	}
	replayExtra(t, "transposition_more", 210, transpositionEval[T])
}

func TestIsotropicSkyDiffuseGroundDiffuseBeamComponentHayDaviesSkyDiffuse(t *testing.T) {
	replayTransposition[float64](t)
	replayTransposition[float32](t)
}

func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	ports := map[string]any{
		"sandia_module_temperature":         SandiaModuleTemperature[float64],
		"sandia_cell_temperature":           SandiaCellTemperature[float64],
		"faiman_temperature":                FaimanTemperature[float64],
		"pvsyst_temperature":                PvsystTemperature[float64],
		"ross_temperature":                  RossTemperature[float64],
		"noct_simple_temperature":           NoctSimpleTemperature[float64],
		"generic_linear_temperature":        GenericLinearTemperature[float64],
		"haurwitz_ghi":                      HaurwitzGhi[float64],
		"ineichen_perez":                    IneichenPerez[float64],
		"clearness_index":                   ClearnessIndex[float64],
		"erbs_diffuse_fraction":             ErbsDiffuseFraction[float64],
		"erbs":                              Erbs[float64],
		"boland_diffuse_fraction":           BolandDiffuseFraction[float64],
		"boland":                            Boland[float64],
		"orgill_hollands_diffuse_fraction":  OrgillHollandsDiffuseFraction[float64],
		"orgill_hollands":                   OrgillHollands[float64],
		"closure_dni":                       ClosureDni[float64],
		"closure_ghi":                       ClosureGhi[float64],
		"closure_dhi":                       ClosureDhi[float64],
		"clearsky_index":                    ClearskyIndex[float64],
		"cos_angle_of_incidence":            CosAngleOfIncidence[float64],
		"relative_air_mass":                 RelativeAirMass[float64],
		"absolute_air_mass":                 AbsoluteAirMass[float64],
		"extraterrestrial_irradiance":       ExtraterrestrialIrradiance[float64],
		"tracker_ideal_rotation":            TrackerIdealRotation[float64],
		"tracker_rotation":                  TrackerRotation[float64],
		"tracker_surface":                   TrackerSurface[float64],
		"profile_angle":                     ProfileAngle[float64],
		"masking_angle":                     MaskingAngle[float64],
		"row_shaded_fraction":               RowShadedFraction[float64],
		"masked_sky_view_factor":            MaskedSkyViewFactor[float64],
		"ashrae_iam":                        AshraeIam[float64],
		"martin_ruiz_iam":                   MartinRuizIam[float64],
		"physical_iam":                      PhysicalIam[float64],
		"schlick_iam":                       SchlickIam[float64],
		"sapm_iam":                          SapmIam[float64],
		"table_iam":                         TableIam[float64],
		"solar_position":                    Position,
		"sun_rise_transit_set":              SunRiseTransitSet,
		"hour_angle":                        HourAngle[float64],
		"analytic_sun_position":             AnalyticSunPosition[float64],
		"sunset_hour_angle":                 SunsetHourAngle[float64],
		"daily_extraterrestrial_horizontal": DailyExtraterrestrialHorizontal[float64],
		"spa_geocentric":                    SpaGeocentric,
		"spa_topocentric":                   SpaTopocentric,
		"julian_day":                        JulianDay,
		"unix_to_julian_day":                UnixToJulianDay,
		"isotropic_sky_diffuse":             IsotropicSkyDiffuse[float64],
		"ground_diffuse":                    GroundDiffuse[float64],
		"beam_component":                    BeamComponent[float64],
		"hay_davies_sky_diffuse":            HayDaviesSkyDiffuse[float64],
		"reindl_sky_diffuse":                ReindlSkyDiffuse[float64],
		"klucher_sky_diffuse":               KlucherSkyDiffuse[float64],
		"king_sky_diffuse":                  KingSkyDiffuse[float64],
	}
	names := map[string]bool{}
	pattern := regexp.MustCompile(`(?m)^pub fn ([a-z_]+)`)
	for _, module := range strings.Fields("cell_temperature clearsky decomposition geometry iam position spa_geocentric spa_topocentric time transposition") {
		data, e := fs.ReadFile(os.DirFS("../src"), module+".rs")
		if e != nil {
			t.Fatal(e)
		}
		source := strings.SplitN(string(data), "#[cfg(test)]", 2)[0]
		for _, m := range pattern.FindAllStringSubmatch(source, -1) {
			names[m[1]] = true
			geometryCheck(t, ports[m[1]] != nil, "missing Go port", m[1])
		}
	}
	geometryCheck(t, len(names) == 54 && len(ports) == len(names), len(names), len(ports))
	for name := range ports {
		geometryCheck(t, names[name], "extra Go mapping", name)
	}
}

func transpositionProperties[T Float](t *testing.T) {
	sky, e := IsotropicSkyDiffuse(T(0), T(120))
	geometryCheck(t, e == nil && sky == 120, sky, e)
	ground, e := GroundDiffuse(T(0), T(800), T(0.25))
	geometryCheck(t, e == nil && ground == 0, ground, e)
	sky, e = IsotropicSkyDiffuse(T(90), T(120))
	geometryCheck(t, e == nil && abs(sky-60) <= 4*epsilon[T]()*60, sky, e)
	ground, e = GroundDiffuse(T(90), T(800), T(0.25))
	geometryCheck(t, e == nil && abs(ground-100) <= 4*epsilon[T]()*100, ground, e)
	for _, tilt := range []float64{0, 0.000001, 30, 90, 179.9999, 180} {
		b := T(tilt)
		sky, e := HayDaviesSkyDiffuse(b, 180, 60, 0, 0, 120, 1361)
		iso, f := IsotropicSkyDiffuse(b, 120)
		geometryCheck(t, e == nil && f == nil && sky == iso, sky, iso, e, f)
	}
	beam, e := BeamComponent(T(90), T(180), T(60), T(0), T(900))
	geometryCheck(t, e == nil && beam == 0, beam, e)
	for _, c := range []struct {
		want string
		f    func() (T, error)
	}{
		{"albedo", func() (T, error) { return GroundDiffuse(T(0), T(800), T(1.5)) }},
		{"dni_extra", func() (T, error) { return HayDaviesSkyDiffuse(T(0), T(0), T(0), T(0), T(0), T(120), T(0)) }},
		{"surface_tilt", func() (T, error) { return IsotropicSkyDiffuse(T(181), T(120)) }},
		{"surface_tilt", func() (T, error) { return GroundDiffuse(T(181), T(-1), T(1.5)) }},
		{"dni", func() (T, error) { return HayDaviesSkyDiffuse(T(0), T(0), T(0), T(0), T(-1), T(-1), T(0)) }},
	} {
		_, e := c.f()
		geometryCheck(t, replayError("InvalidInput:"+c.want, e), e)
	}
	largest, smallest := math.MaxFloat64, math.Float64frombits(0x0010000000000000)
	if is32[T]() {
		largest, smallest = math.MaxFloat32, float64(math.Float32frombits(0x00800000))
	}
	_, e = HayDaviesSkyDiffuse(T(0), T(0), T(0), T(0), T(largest), T(largest), T(smallest))
	geometryCheck(t, replayError("NoValue", e), e)
	for _, tilt := range []T{0, 30, 90, 180} {
		iso, e := IsotropicSkyDiffuse(tilt, 120)
		geometryCheck(t, e == nil, e)
		for _, name := range []string{"reindl_sky_diffuse", "klucher_sky_diffuse"} {
			a := []T{tilt, 180, 40, 180, 0, 120, 120, 1361}
			if name == "klucher_sky_diffuse" {
				a = []T{tilt, 180, 40, 180, 120, 120}
			}
			y, e := transpositionEval(name, a)
			geometryCheck(t, e == nil && abs(y-iso) <= 1920*epsilon[T](), name, y, iso, e)
		}
		for _, name := range []string{"reindl_sky_diffuse", "klucher_sky_diffuse", "king_sky_diffuse"} {
			a := []T{0, 180, 40, 180, 800, 120, 120, 1361}
			if name == "klucher_sky_diffuse" {
				a = []T{0, 180, 40, 180, 120, 120}
			}
			if name == "king_sky_diffuse" {
				a = []T{0, 40, 120, 120}
			}
			y, e := transpositionEval(name, a)
			geometryCheck(t, e == nil && abs(y-120) <= 1920*epsilon[T](), name, y, e)
		}
	}
}

func TestTranspositionProperties(t *testing.T) {
	transpositionProperties[float64](t)
	transpositionProperties[float32](t)
}

func TestTranspositionF32AgreesWithF64(t *testing.T) {
	for _, tilt := range []float32{0, 0.000001, 30, 90, 179.9999, 180} {
		for _, c := range []struct {
			name string
			a    []float32
		}{{"isotropic_sky_diffuse", []float32{tilt, 120}}, {"ground_diffuse", []float32{tilt, 800, 0.25}}, {"beam_component", []float32{tilt, 180, 60, 150, 800}}, {"hay_davies_sky_diffuse", []float32{tilt, 180, 60, 150, 800, 120, 1361}}} {
			a := make([]float64, len(c.a))
			for i, v := range c.a {
				a[i] = float64(v)
			}
			single, e := transpositionEval(c.name, c.a)
			double, f := transpositionEval(c.name, a)
			geometryCheck(t, e == nil && f == nil && math.Abs(float64(single)-double) <= 32*float64(epsilon[float32]())*(1+math.Abs(double)), c.name, single, double, e, f)
		}
	}
}
