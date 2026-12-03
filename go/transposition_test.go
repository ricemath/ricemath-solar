package solar

import (
	"github.com/ricemath/ricemath-solar-rust/go/internal/fixture"
	"math"
	"os"
	"reflect"
	"regexp"
	"strings"
	"testing"
)

func ports[T Float]() map[string]any {
	return map[string]any{
		"sandia_module_temperature": SandiaModuleTemperature[T], "sandia_cell_temperature": SandiaCellTemperature[T], "faiman_temperature": FaimanTemperature[T],
		"pvsyst_temperature": PvsystTemperature[T], "ross_temperature": RossTemperature[T], "noct_simple_temperature": NoctSimpleTemperature[T],
		"generic_linear_temperature": GenericLinearTemperature[T], "haurwitz_ghi": HaurwitzGhi[T], "ineichen_perez": IneichenPerez[T],
		"clearness_index": ClearnessIndex[T], "erbs_diffuse_fraction": ErbsDiffuseFraction[T], "erbs": Erbs[T],
		"boland_diffuse_fraction": BolandDiffuseFraction[T], "boland": Boland[T], "orgill_hollands_diffuse_fraction": OrgillHollandsDiffuseFraction[T],
		"orgill_hollands": OrgillHollands[T], "closure_dni": ClosureDni[T], "closure_ghi": ClosureGhi[T],
		"closure_dhi": ClosureDhi[T], "clearsky_index": ClearskyIndex[T], "cos_angle_of_incidence": CosAngleOfIncidence[T],
		"relative_air_mass": RelativeAirMass[T], "absolute_air_mass": AbsoluteAirMass[T], "extraterrestrial_irradiance": ExtraterrestrialIrradiance[T],
		"tracker_ideal_rotation": TrackerIdealRotation[T], "tracker_rotation": TrackerRotation[T], "tracker_surface": TrackerSurface[T],
		"profile_angle": ProfileAngle[T], "masking_angle": MaskingAngle[T], "row_shaded_fraction": RowShadedFraction[T],
		"masked_sky_view_factor": MaskedSkyViewFactor[T], "ashrae_iam": AshraeIam[T], "martin_ruiz_iam": MartinRuizIam[T],
		"physical_iam": PhysicalIam[T], "schlick_iam": SchlickIam[T], "sapm_iam": SapmIam[T],
		"table_iam": TableIam[T], "solar_position": Position, "sun_rise_transit_set": SunRiseTransitSet,
		"hour_angle": HourAngle[T], "analytic_sun_position": AnalyticSunPosition[T], "sunset_hour_angle": SunsetHourAngle[T],
		"daily_extraterrestrial_horizontal": DailyExtraterrestrialHorizontal[T], "spa_geocentric": SpaGeocentric, "spa_topocentric": SpaTopocentric,
		"julian_day": JulianDay, "unix_to_julian_day": UnixToJulianDay, "isotropic_sky_diffuse": IsotropicSkyDiffuse[T],
		"ground_diffuse": GroundDiffuse[T], "beam_component": BeamComponent[T], "hay_davies_sky_diffuse": HayDaviesSkyDiffuse[T],
		"reindl_sky_diffuse": ReindlSkyDiffuse[T], "klucher_sky_diffuse": KlucherSkyDiffuse[T], "king_sky_diffuse": KingSkyDiffuse[T],
	}
}
func portEval[T Float](name string, a []T) (T, error) {
	index := 0
	if name == "azimuth" {
		name, index = "analytic_sun_position", 1
	}
	f := reflect.ValueOf(ports[T]()[name])
	inputs := make([]reflect.Value, f.Type().NumIn())
	for i := range inputs {
		inputs[i] = reflect.ValueOf(a[i])
	}
	out := f.Call(inputs)
	if e := out[len(out)-1].Interface(); e != nil {
		return 0, e.(error)
	}
	return out[index].Interface().(T), nil
}
func replayExtra[T Float](t *testing.T, file string, want int, eval func(string, []T) (T, error)) {
	if is32[T]() {
		file += "_f32"
	}
	table, e := fixture.Read("../tests/data/" + file + ".tsv")
	geometryCheck(t, e == nil, e)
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
		geometryCheck(t, e == nil, file, row, e)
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
		r, e, w := replay(t, path, c.name, func(_ string, a []T) (T, error) { return portEval(c.name, a) })
		t.Logf("%s %s rows=%d errors=%d worst=%g", path, c.name, r, e, w)
		geometryCheck(t, r == c.rows && e == c.bad, r, e)
	}
	replayExtra(t, "transposition_more", 210, portEval[T])
}

func TestIsotropicSkyDiffuseGroundDiffuseBeamComponentHayDaviesSkyDiffuse(t *testing.T) {
	replayTransposition[float64](t)
	replayTransposition[float32](t)
}

func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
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
			geometryCheck(t, ports[float64]()[m[1]] != nil, "missing Go port", m[1])
		}
	}
	geometryCheck(t, len(names) == 54 && len(ports[float64]()) == len(names), len(names), len(ports[float64]()))
	for name := range ports[float64]() {
		geometryCheck(t, names[name], "extra Go mapping", name)
	}
}
