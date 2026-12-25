package solar

import (
	"errors"
	"io/fs"
	"reflect"
	"regexp"
	"slices"
	"strings"
	"testing"

	"ricemath.com/solar/internal/fixture"
)

func ports[T Float]() map[string]any {
	return map[string]any{
		"sandia_module_temperature": SandiaModuleTemperature[T], "sandia_cell_temperature": SandiaCellTemperature[T], "faiman_temperature": FaimanTemperature[T], "pvsyst_temperature": PvsystTemperature[T], "ross_temperature": RossTemperature[T],
		"noct_simple_temperature": NoctSimpleTemperature[T], "generic_linear_temperature": GenericLinearTemperature[T], "haurwitz_ghi": HaurwitzGhi[T], "ineichen_perez": IneichenPerez[T], "clearness_index": ClearnessIndex[T],
		"erbs_diffuse_fraction": ErbsDiffuseFraction[T], "erbs": Erbs[T], "boland_diffuse_fraction": BolandDiffuseFraction[T], "boland": Boland[T], "orgill_hollands_diffuse_fraction": OrgillHollandsDiffuseFraction[T],
		"orgill_hollands": OrgillHollands[T], "closure_dni": ClosureDni[T], "closure_ghi": ClosureGhi[T], "closure_dhi": ClosureDhi[T], "clearsky_index": ClearskyIndex[T],
		"cos_angle_of_incidence": CosAngleOfIncidence[T], "relative_air_mass": RelativeAirMass[T], "absolute_air_mass": AbsoluteAirMass[T], "extraterrestrial_irradiance": ExtraterrestrialIrradiance[T], "tracker_ideal_rotation": TrackerIdealRotation[T],
		"tracker_rotation": TrackerRotation[T], "tracker_surface": TrackerSurface[T], "profile_angle": ProfileAngle[T], "masking_angle": MaskingAngle[T], "row_shaded_fraction": RowShadedFraction[T],
		"masked_sky_view_factor": MaskedSkyViewFactor[T], "ashrae_iam": AshraeIam[T], "martin_ruiz_iam": MartinRuizIam[T], "physical_iam": PhysicalIam[T], "schlick_iam": SchlickIam[T],
		"sapm_iam": SapmIam[T], "table_iam": TableIam[T], "solar_position": Position, "sun_rise_transit_set": SunRiseTransitSet, "hour_angle": HourAngle[T],
		"analytic_sun_position": AnalyticSunPosition[T], "sunset_hour_angle": SunsetHourAngle[T], "daily_extraterrestrial_horizontal": DailyExtraterrestrialHorizontal[T], "spa_geocentric": SpaGeocentric, "spa_topocentric": SpaTopocentric,
		"julian_day": JulianDay, "unix_to_julian_day": UnixToJulianDay, "isotropic_sky_diffuse": IsotropicSkyDiffuse[T], "ground_diffuse": GroundDiffuse[T], "beam_component": BeamComponent[T],
		"hay_davies_sky_diffuse": HayDaviesSkyDiffuse[T], "reindl_sky_diffuse": ReindlSkyDiffuse[T], "klucher_sky_diffuse": KlucherSkyDiffuse[T], "king_sky_diffuse": KingSkyDiffuse[T],
		"perez_components": PerezComponents[T], "perez_sky_diffuse": PerezSkyDiffuse[T],
	}
}

var errNotError = errors.New("unexpected port result")

func portEval[T Float](name string, a []T) (T, error) {
	f := reflect.ValueOf(ports[T]()[strings.Replace(name, "azimuth", "analytic_sun_position", 1)])
	inputs := make([]reflect.Value, f.Type().NumIn())
	for i := range inputs {
		inputs[i] = reflect.ValueOf(a[i])
	}
	out := f.Call(inputs)
	if e := out[len(out)-1].Interface(); e != nil {
		if err, ok := e.(error); ok {
			return 0, err
		}
		return 0, errNotError
	}
	v, ok := out[map[string]int{"azimuth": 1}[name]].Interface().(T)
	if !ok {
		return 0, errNotError
	}
	return v, nil
}

func replayExtra[T Float](t *testing.T, file string, want int, eval func(string, []T) (T, error)) {
	if is32[T]() {
		file += "_f32"
	}
	table, e := fixture.Read(repoPath(t, "tests/data/"+file+".tsv"))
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
		o, x := num(f("o")), num(f("x"))
		name = strings.Replace(name, "azimuth", "tracker_surface_azimuth", 1)
		gap := func(a, b float64) float64 { return geometryGap(name, a, b) }
		bound := num(f("k")) * float64(epsilon[T]()) * num(f("scale"))
		geometryCheck(t, e == nil && gap(float64(y), o) <= bound && gap(float64(y), x) <= bound+gap(x, o), file, row, y, bound)
	}
	t.Logf("%s rows=%d", file, len(table.Rows))
	geometryCheck(t, len(table.Rows) == want, file, len(table.Rows))
}

func replayTransposition[T Float](t *testing.T) {
	path, iso := "testdata/fixtures/values.tsv", 32
	if is32[T]() {
		path, iso = "testdata/fixtures/values_f32.tsv", 30
	}
	for i, name := range strings.Fields("isotropic_sky_diffuse ground_diffuse beam_component hay_davies_sky_diffuse") {
		r, e, w := replay(t, path, name, func(_ string, a []T) (T, error) { return portEval(name, a) })
		t.Logf("%s %s rows=%d errors=%d worst=%g", path, name, r, e, w)
		geometryCheck(t, r == []int{iso, 44, 110, 124}[i] && e == []int{8, 12, 20, 28}[i], r, e)
	}
	replayExtra(t, "transposition_more", 210, portEval[T])
}

func TestIsotropicSkyDiffuseGroundDiffuseBeamComponentHayDaviesSkyDiffuse(t *testing.T) {
	replayTransposition[float64](t)
	replayTransposition[float32](t)
}

// pendingGo lists the Rust functions for uncertain numbers (`_u` and `_propagate`) that Go does not
// have yet. The Go row for uncertain numbers empties this list. The DISC functions of
// SOLAR-DISC-DIRECT-NORMAL-RS are also here until the Go row for them is done.
var pendingGo = []string{
	"airmass_kasten",
	"disc_kn",
	"disc",
	"perez_components",
	"perez_sky_diffuse",
	"perez_sky_diffuse_u",
	"perez_sky_diffuse_propagate",
	"perez_components_u",
	"perez_components_propagate",
	"sandia_module_temperature_u",
	"sandia_module_temperature_propagate",
	"sandia_cell_temperature_u",
	"sandia_cell_temperature_propagate",
	"faiman_temperature_u",
	"faiman_temperature_propagate",
	"pvsyst_temperature_u",
	"pvsyst_temperature_propagate",
	"ross_temperature_u",
	"ross_temperature_propagate",
	"noct_simple_temperature_u",
	"noct_simple_temperature_propagate",
	"generic_linear_temperature_u",
	"generic_linear_temperature_propagate",
	"haurwitz_ghi_u",
	"haurwitz_ghi_propagate",
	"boland_diffuse_fraction_u",
	"boland_diffuse_fraction_propagate",
	"ineichen_perez_u",
	"ineichen_perez_propagate",
	"clearness_index_u",
	"clearness_index_propagate",
	"erbs_diffuse_fraction_u",
	"erbs_diffuse_fraction_propagate",
	"erbs_u",
	"erbs_propagate",
	"boland_u",
	"boland_propagate",
	"orgill_hollands_diffuse_fraction_u",
	"orgill_hollands_diffuse_fraction_propagate",
	"orgill_hollands_u",
	"orgill_hollands_propagate",
	"closure_dni_u",
	"closure_dni_propagate",
	"closure_ghi_u",
	"closure_ghi_propagate",
	"closure_dhi_u",
	"closure_dhi_propagate",
	"clearsky_index_u",
	"clearsky_index_propagate",
	"delta_t_u",
	"delta_t_propagate",
	"cos_angle_of_incidence_u",
	"cos_angle_of_incidence_propagate",
	"relative_air_mass_u",
	"relative_air_mass_propagate",
	"absolute_air_mass_u",
	"absolute_air_mass_propagate",
	"extraterrestrial_irradiance_u",
	"extraterrestrial_irradiance_propagate",
	"tracker_ideal_rotation_u",
	"tracker_ideal_rotation_propagate",
	"tracker_rotation_u",
	"tracker_rotation_propagate",
	"tracker_surface_u",
	"tracker_surface_propagate",
	"profile_angle_u",
	"profile_angle_propagate",
	"masking_angle_u",
	"masking_angle_propagate",
	"row_shaded_fraction_u",
	"row_shaded_fraction_propagate",
	"masked_sky_view_factor_u",
	"masked_sky_view_factor_propagate",
	"ashrae_iam_u",
	"ashrae_iam_propagate",
	"martin_ruiz_iam_u",
	"martin_ruiz_iam_propagate",
	"physical_iam_u",
	"physical_iam_propagate",
	"schlick_iam_u",
	"schlick_iam_propagate",
	"isotropic_sky_diffuse_u",
	"isotropic_sky_diffuse_propagate",
	"ground_diffuse_u",
	"ground_diffuse_propagate",
	"beam_component_u",
	"beam_component_propagate",
	"hay_davies_sky_diffuse_u",
	"hay_davies_sky_diffuse_propagate",
	"reindl_sky_diffuse_u",
	"reindl_sky_diffuse_propagate",
	"klucher_sky_diffuse_u",
	"klucher_sky_diffuse_propagate",
	"king_sky_diffuse_u",
	"king_sky_diffuse_propagate",
	"unix_to_julian_day_u",
	"unix_to_julian_day_propagate",
	"hour_angle_u",
	"hour_angle_propagate",
	"sunset_hour_angle_u",
	"sunset_hour_angle_propagate",
	"daily_extraterrestrial_horizontal_u",
	"daily_extraterrestrial_horizontal_propagate",
	"analytic_sun_position_u",
	"analytic_sun_position_propagate",
	"solar_position_u",
	"solar_position_propagate",
	"spa_geocentric_u",
	"spa_geocentric_propagate",
	"sun_rise_transit_set_u",
	"sun_rise_transit_set_propagate",
	"spa_topocentric_u",
	"spa_topocentric_propagate",
}

func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	names := map[string]bool{}
	// A function written by a macro of the uncertain forms is named on a line of the macro call.
	pattern := regexp.MustCompile(`(?m)^pub fn ([a-z_]+)|^    ([a-z_]+_(?:u|propagate)),$`)
	for _, module := range strings.Fields("cell_temperature clearsky decomposition geometry iam position spa_geocentric spa_topocentric time transposition") {
		data, e := fs.ReadFile(repoDir(t, "src"), module+".rs")
		geometryCheck(t, e == nil, e)
		source := strings.SplitN(string(data), "#[cfg(test)]", 2)[0]
		// The uncertain forms of a module may live in src/<module>/uncertain_forms.rs.
		// The position module has a second file for the two functions that use a site.
		for _, file := range []string{"uncertain_forms.rs", "uncertain_spa.rs"} {
			if extra, e2 := fs.ReadFile(repoDir(t, "src"), module+"/"+file); e2 == nil {
				source += "\n" + strings.SplitN(string(extra), "#[cfg(test)]", 2)[0]
			}
		}
		for _, m := range pattern.FindAllStringSubmatch(source, -1) {
			name := m[1] + m[2]
			names[name] = true
			pending := slices.Contains(pendingGo, name)
			geometryCheck(t, pending == (ports[float64]()[name] == nil), "Go port and pendingGo disagree", name)
		}
	}
	// The delta_t module has no Go port in the map above; only its uncertain forms count here.
	deltaForms, e := fs.ReadFile(repoDir(t, "src"), "delta_t/uncertain_forms.rs")
	geometryCheck(t, e == nil, e)
	for _, m := range pattern.FindAllStringSubmatch(strings.SplitN(string(deltaForms), "#[cfg(test)]", 2)[0], -1) {
		name := m[1] + m[2]
		if strings.HasSuffix(name, "_u") || strings.HasSuffix(name, "_propagate") {
			names[name] = true
			geometryCheck(t, slices.Contains(pendingGo, name) && ports[float64]()[name] == nil, "Go port and pendingGo disagree", name)
		}
	}
	for _, name := range pendingGo {
		geometryCheck(t, names[name], "pendingGo name is not in Rust", name)
	}
	geometryCheck(t, len(names) == 56+len(pendingGo) && len(ports[float64]()) == 56, len(names), len(ports[float64]()))
}
