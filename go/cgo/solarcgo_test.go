//go:build cgo && ricemath_capi

package solarcgo

import (
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"reflect"
	"regexp"
	"strings"
	"testing"

	solar "ricemath.com/solar"
	"ricemath.com/solar/internal/fixture"
)

var agreements = []struct {
	name                 string
	c64, go64, c32, go32 any
}{
	{"julian_day", JulianDay, solar.JulianDay, nil, nil},
	{"unix_to_julian_day", UnixToJulianDay, solar.UnixToJulianDay, nil, nil},
	{"spa_geocentric", SpaGeocentric, solar.SpaGeocentric, nil, nil},
	{"spa_topocentric", SpaTopocentric, solar.SpaTopocentric, nil, nil},
	{"solar_position", Position, solar.Position, nil, nil},
	{"cos_angle_of_incidence", CosAngleOfIncidence, solar.CosAngleOfIncidence[float64], CosAngleOfIncidenceF32, solar.CosAngleOfIncidence[float32]},
	{"relative_air_mass", RelativeAirMass, solar.RelativeAirMass[float64], RelativeAirMassF32, solar.RelativeAirMass[float32]},
	{"absolute_air_mass", AbsoluteAirMass, solar.AbsoluteAirMass[float64], AbsoluteAirMassF32, solar.AbsoluteAirMass[float32]},
	{"extraterrestrial_irradiance", ExtraterrestrialIrradiance, solar.ExtraterrestrialIrradiance[float64], ExtraterrestrialIrradianceF32, solar.ExtraterrestrialIrradiance[float32]},
	{"haurwitz_ghi", HaurwitzGhi, solar.HaurwitzGhi[float64], HaurwitzGhiF32, solar.HaurwitzGhi[float32]},
	{"ineichen_perez", IneichenPerez, solar.IneichenPerez[float64], IneichenPerezF32, solar.IneichenPerez[float32]},
	{"clearness_index", ClearnessIndex, solar.ClearnessIndex[float64], ClearnessIndexF32, solar.ClearnessIndex[float32]},
	{"erbs_diffuse_fraction", ErbsDiffuseFraction, solar.ErbsDiffuseFraction[float64], ErbsDiffuseFractionF32, solar.ErbsDiffuseFraction[float32]},
	{"erbs", Erbs, solar.Erbs[float64], ErbsF32, solar.Erbs[float32]},
	{"isotropic_sky_diffuse", IsotropicSkyDiffuse, solar.IsotropicSkyDiffuse[float64], IsotropicSkyDiffuseF32, solar.IsotropicSkyDiffuse[float32]},
	{"ground_diffuse", GroundDiffuse, solar.GroundDiffuse[float64], GroundDiffuseF32, solar.GroundDiffuse[float32]},
	{"beam_component", BeamComponent, solar.BeamComponent[float64], BeamComponentF32, solar.BeamComponent[float32]},
	{"hay_davies_sky_diffuse", HayDaviesSkyDiffuse, solar.HayDaviesSkyDiffuse[float64], HayDaviesSkyDiffuseF32, solar.HayDaviesSkyDiffuse[float32]},
	{"ashrae_iam", AshraeIam, solar.AshraeIam[float64], AshraeIamF32, solar.AshraeIam[float32]},
	{"martin_ruiz_iam", MartinRuizIam, solar.MartinRuizIam[float64], MartinRuizIamF32, solar.MartinRuizIam[float32]},
	{"physical_iam", PhysicalIam, solar.PhysicalIam[float64], PhysicalIamF32, solar.PhysicalIam[float32]},
	{"sandia_module_temperature", SandiaModuleTemperature, solar.SandiaModuleTemperature[float64], SandiaModuleTemperatureF32, solar.SandiaModuleTemperature[float32]},
	{"sandia_cell_temperature", SandiaCellTemperature, solar.SandiaCellTemperature[float64], SandiaCellTemperatureF32, solar.SandiaCellTemperature[float32]},
	{"faiman_temperature", FaimanTemperature, solar.FaimanTemperature[float64], FaimanTemperatureF32, solar.FaimanTemperature[float32]},
	{"pvsyst_temperature", PvsystTemperature, solar.PvsystTemperature[float64], PvsystTemperatureF32, solar.PvsystTemperature[float32]},
}

// mustFixture stops the test if a generated fixture cannot be read or parsed.
func mustFixture[T any](value T, err error) T {
	if err != nil {
		panic(err)
	}
	return value
}

func fixtureArgs(table *fixture.Table, row []string) []float64 {
	text := strings.TrimRight(strings.Join(row[table.Col("a1"):table.Col("a10")+1], "\t"), "\t-")
	if row[table.Col("function")] == "julian_day" {
		text = strings.ReplaceAll(row[table.Col("variant")], "/", "\t") + "\t" + text
	}
	return mustFixture(fixture.Floats(text, "\t"))
}

// evaluate adapts the shared scalar and struct fixtures to each public signature.
func evaluate(f any, name, variant string, a []float64) (float64, error) {
	fn := reflect.ValueOf(f)
	in := make([]reflect.Value, fn.Type().NumIn())
	switch name {
	case "solar_position":
		s := solar.Site{Latitude: a[2], Longitude: a[3], Elevation: a[4], Pressure: a[5], Temperature: a[6], AtmosphericRefraction: a[7]}
		in = []reflect.Value{reflect.ValueOf(a[0]), reflect.ValueOf(a[1]), reflect.ValueOf(&s)}
	case "spa_topocentric":
		g := solar.Geocentric{RightAscension: a[0], Declination: a[1], RadiusVector: a[2], ApparentSiderealTime: a[3]}
		s := solar.Site{Latitude: a[4], Longitude: a[5], Elevation: a[6], Pressure: a[7], Temperature: a[8], AtmosphericRefraction: a[9]}
		in = []reflect.Value{reflect.ValueOf(&g), reflect.ValueOf(&s)}
	default:
		for i := range in {
			in[i] = reflect.ValueOf(a[i]).Convert(fn.Type().In(i))
		}
	}
	out := fn.Call(in)
	if !out[1].IsNil() {
		if err, ok := out[1].Interface().(error); ok {
			return 0, err
		}
		return 0, errors.New("non-error result")
	}
	result := out[0]
	if result.Kind() == reflect.Struct {
		result = result.FieldByNameFunc(func(name string) bool { return strings.EqualFold(name, strings.ReplaceAll(variant, "_", "")) })
	}
	return result.Float(), nil
}

func errorMatches(want string, err error) bool {
	var invalid *solar.InvalidInputError
	var noValue *solar.NoValueError
	if strings.HasPrefix(want, "InvalidInput:") {
		return errors.As(err, &invalid) && invalid.Name == strings.TrimPrefix(want, "InvalidInput:") && invalid.Reason != ""
	}
	return errors.As(err, &noValue) && noValue.Reason != ""
}

func check(t testing.TB, ok bool, format string, a ...any) {
	if !ok {
		t.Errorf(format, a...)
	}
}

func TestFixtureAgreement(t *testing.T) { fixtureAgreement(t, 0, 1) }
func fixtureAgreement(t *testing.T, offset, stride int) {
	for _, f := range agreements {
		for i, pair := range [][2]any{{f.c64, f.go64}, {f.c32, f.go32}} {
			if pair[0] == nil {
				continue
			}
			path, eps := []string{"values.tsv", "values_f32.tsv"}[i], []float64{0x1p-52, 0x1p-23}[i]
			table := mustFixture(fixture.Read("../testdata/fixtures/" + path))
			rows, equal, values := 0, 0, 0
			for index, row := range table.Rows {
				if index%stride != offset {
					continue
				}
				field := func(s string) string { return row[table.Col(s)] }
				if field("function") != f.name {
					continue
				}
				rows++
				a := fixtureArgs(table, row)
				c, ce := evaluate(pair[0], f.name, field("variant"), a)
				g, ge := evaluate(pair[1], f.name, field("variant"), a)
				if want := field("error"); want != "-" {
					check(t, errorMatches(want, ce) && errorMatches(want, ge), "%s/%s row %d: want %s, cgo=%v go=%v", f.name, path, rows, want, ce, ge)
					continue
				}
				reference := mustFixture(fixture.Floats(field("o")+"/"+field("k")+"/"+field("scale"), "/"))
				oracle, bound := reference[0], reference[1]*eps*reference[2]
				check(t, ce == nil && ge == nil && math.Abs(c-oracle) <= bound && math.Abs(g-oracle) <= bound && math.Abs(c-g) <= 2*bound, "%s/%s row %d: cgo=%g (%v) go=%g (%v) oracle=%g bound=%g", f.name, path, rows, c, ce, g, ge, oracle, bound)
				values++
				if math.Float64bits(c) == math.Float64bits(g) {
					equal++
				}
			}
			check(t, rows > 0 || stride > 1, "no coverage: %s/%s", f.name, path)
			t.Logf("%s/%s rows=%d values=%d equal bits=%d", f.name, path, rows, values, equal)
		}
	}
}

// pendingExpansion names the C export families that this package does not wrap yet.
// The owner exempts them until the cgo binding is expanded; they are deferred, not
// defects. capi/tests/replay.rs replays each of them through the C ABI in both forms.
var pendingExpansion = []string{
	"tracker_rotation", "tracker_surface", "tracker_ideal_rotation",
	"profile_angle", "masking_angle", "row_shaded_fraction", "masked_sky_view_factor",
	"schlick_iam", "sapm_iam", "table_iam",
	"hour_angle", "sunset_hour_angle", "daily_extraterrestrial_horizontal",
	"analytic_sun_position", "sun_rise_transit_set",
	"reindl_sky_diffuse", "klucher_sky_diffuse", "king_sky_diffuse",
	"boland", "boland_diffuse_fraction", "orgill_hollands", "orgill_hollands_diffuse_fraction",
	"closure_dni", "closure_ghi", "closure_dhi", "clearsky_index",
	"ross_temperature", "noct_simple_temperature", "generic_linear_temperature",
	"delta_t", "perez_sky_diffuse", "perez_components",
	"desoto_parameters", "current_at_voltage", "voltage_at_current",
	"open_circuit_voltage", "short_circuit_current", "max_power_point",
	"airmass_kasten1966", "disc_kn", "disc",
	"version",
	// panel_energy_day: "It gives a record of several results; the single functions that it joins are in this language."
	"panel_energy_day",
}

// statusHelpers decode every status; each error row of TestFixtureAgreement goes through them.
var statusHelpers = []string{"error_kind", "error_kind_name"}

func exportFamilies(t *testing.T, path, pattern string) map[string]bool {
	t.Helper()
	text, err := os.ReadFile(filepath.Clean(path))
	if err != nil {
		t.Fatal(err)
	}
	families := map[string]bool{}
	for _, m := range regexp.MustCompile(pattern).FindAllStringSubmatch(string(text), -1) {
		families[strings.TrimSuffix(m[1], "_f32")] = true
	}
	return families
}

// The forms of this language come with its own task. Only a form whose plain
// C function exists can be deferred; orphan exports must still fail coverage.
func deferredNumberForms(exports map[string]bool) map[string]bool {
	deferred := map[string]bool{}
	for name := range exports {
		for _, suffix := range []string{"_ratio", "_i64"} {
			if base, ok := strings.CutSuffix(name, suffix); ok && exports[base] {
				deferred[name] = true
			}
		}
	}
	return deferred
}

// Given C forms, defer them only when the corresponding plain C function exists.
func TestDeferredNumberFormsRequirePlainExport(t *testing.T) {
	exports := map[string]bool{
		"absolute_air_mass":       true,
		"absolute_air_mass_ratio": true,
		"absolute_air_mass_i64":   true,
		"orphan_ratio":            true,
		"orphan_i64":              true,
		"unrelated":               true,
	}
	want := map[string]bool{"absolute_air_mass_ratio": true, "absolute_air_mass_i64": true}
	if got := deferredNumberForms(exports); !reflect.DeepEqual(got, want) {
		t.Errorf("deferred forms = %v, want %v", got, want)
	}
}

// Each C export is replayed, is a status helper, or is explicitly deferred.
func TestEveryExportReplayedOrPending(t *testing.T) {
	header := exportFamilies(t, repoPath(t, "capi/include/ricemath_solar.h"), `\brm_solar_([a-z0-9_]+)\(`)
	// A binding names a C function as C.rm_solar_x(...) or as C.model(C.rm_solar_x).
	wrapped := exportFamilies(t, "solarcgo.go", `\bC\.rm_solar_([a-z0-9_]+)[()]`)
	forms := deferredNumberForms(header)
	replayed, pending, helper := map[string]bool{}, map[string]bool{}, map[string]bool{}
	for _, f := range agreements {
		replayed[f.name] = true
	}
	for _, name := range pendingExpansion {
		check(t, !pending[name], "%s listed twice", name)
		pending[name] = true
	}
	for _, name := range statusHelpers {
		helper[name] = true
	}
	for name := range header {
		n := 0
		for _, in := range []map[string]bool{replayed, pending, helper, forms} {
			if in[name] {
				n++
			}
		}
		check(t, n == 1, "C export %s: replayed=%v pending=%v helper=%v deferredForm=%v", name, replayed[name], pending[name], helper[name], forms[name])
	}
	for _, set := range []map[string]bool{replayed, pending, helper, forms} {
		for name := range set {
			check(t, header[name], "%s is not a C export", name)
		}
	}
	for name := range wrapped {
		if !header[name] {
			continue // a C type such as rm_solar_site, not an exported function
		}
		check(t, replayed[name] || helper[name], "cgo wraps %s but does not replay it", name)
		check(t, !pending[name], "cgo wraps %s; remove it from pendingExpansion", name)
	}
	for name := range replayed {
		check(t, wrapped[name], "%s is replayed but not wrapped", name)
	}
	check(t, len(header)-len(forms) == 70 && len(replayed) == 25 && len(pending) == 43, "header=%d replayed=%d pending=%d deferredForms=%d", len(header), len(replayed), len(pending), len(forms))
}

// Both float forms of each wrapped family report typed errors with the same field name.
func TestFloatFormsShareErrors(t *testing.T) {
	for _, f := range agreements {
		if f.c32 == nil {
			continue
		}
		check(t, reflect.TypeOf(f.c64).NumIn() == reflect.TypeOf(f.c32).NumIn(), "%s: arity differs between forms", f.name)
		check(t, reflect.TypeOf(f.c64) == reflect.TypeOf(f.go64) && reflect.TypeOf(f.c32) == reflect.TypeOf(f.go32), "%s: cgo signature differs from Go", f.name)
		nan := make([]float64, reflect.TypeOf(f.c64).NumIn())
		for i := range nan {
			nan[i] = math.NaN()
		}
		_, e64 := evaluate(f.c64, f.name, "ghi", nan)
		_, e32 := evaluate(f.c32, f.name, "ghi", nan)
		var i64, i32 *solar.InvalidInputError
		check(t, errors.As(e64, &i64) && errors.As(e32, &i32) && i64.Name == i32.Name, "%s: NaN errors differ: %v / %v", f.name, e64, e32)
	}
}

// Workers replay disjoint rows, each mixing valid inputs and typed errors across models.
func TestConcurrentCallDetails(t *testing.T) {
	for worker := 0; worker < 8; worker++ {
		t.Run(fmt.Sprint(worker), func(t *testing.T) {
			t.Parallel()
			fixtureAgreement(t, worker, 8)
		})
	}
}

func firstGood(b *testing.B, function string) []float64 {
	table := mustFixture(fixture.Read("../testdata/fixtures/values.tsv"))
	for _, row := range table.Rows {
		if row[table.Col("function")] == function && row[table.Col("error")] == "-" {
			return fixtureArgs(table, row)
		}
	}
	b.Fatal("no good row for " + function)
	return nil
}

func benchmark(b *testing.B, name string, f any) {
	a := firstGood(b, name)
	var run func() error
	switch f := f.(type) {
	case func(float64, float64, *solar.Site) (solar.Topocentric, error):
		site := solar.Site{Latitude: a[2], Longitude: a[3], Elevation: a[4], Pressure: a[5], Temperature: a[6], AtmosphericRefraction: a[7]}
		run = func() error { _, err := f(a[0], a[1], &site); return err }
	case func(float64, float64, float64, float64, float64) (float64, error):
		run = func() error { _, err := f(a[0], a[1], a[2], a[3], a[4]); return err }
	}
	b.ResetTimer()
	for i := 0; i < b.N; i++ {
		if err := run(); err != nil {
			b.Fatal(err)
		}
	}
}
func BenchmarkSolarPositionGo(b *testing.B)  { benchmark(b, "solar_position", solar.Position) }
func BenchmarkSolarPositionCgo(b *testing.B) { benchmark(b, "solar_position", Position) }
func BenchmarkSandiaModuleTemperatureGo(b *testing.B) {
	benchmark(b, "sandia_module_temperature", solar.SandiaModuleTemperature[float64])
}

func BenchmarkSandiaModuleTemperatureCgo(b *testing.B) {
	benchmark(b, "sandia_module_temperature", SandiaModuleTemperature)
}

// repoPath returns the path of rel from the repository root, found upward from go.mod. A missing path fails when RICEMATH_REPO_TESTS is 1, else it skips.
func repoPath(t *testing.T, rel string) string {
	t.Helper()
	dir, err := os.Getwd()
	if err != nil {
		t.Fatal(err)
	}
	for {
		if _, e := os.Stat(filepath.Join(dir, "go.mod")); e == nil {
			break
		}
		parent := filepath.Dir(dir)
		if parent == dir {
			t.Fatal("go.mod not found above the test folder")
		}
		dir = parent
	}
	path := filepath.Join(filepath.Dir(dir), filepath.FromSlash(rel))
	if _, e := os.Stat(path); e != nil {
		if os.Getenv("RICEMATH_REPO_TESTS") == "1" {
			t.Fatalf("%s: not found", path)
		}
		t.Skipf("%s: not in a clone of the repository", rel)
	}
	return path
}
