package solar

import (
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
		data, e := os.ReadFile("../src/" + module + ".rs")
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
