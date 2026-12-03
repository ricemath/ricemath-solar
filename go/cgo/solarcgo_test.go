//go:build cgo

package solarcgo

import (
	"errors"
	"fmt"
	"math"
	"reflect"
	"strings"
	"testing"

	solar "github.com/ricemath/ricemath-solar-rust/go"
	"github.com/ricemath/ricemath-solar-rust/go/internal/fixture"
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

func fixtureArgs(t testing.TB, table *fixture.Table, row []string) []float64 {
	t.Helper()
	text := strings.TrimRight(strings.Join(row[table.Col("a1"):table.Col("a10")+1], "\t"), "\t-")
	if row[table.Col("function")] == "julian_day" {
		text = strings.ReplaceAll(row[table.Col("variant")], "/", "\t") + "\t" + text
	}
	a, err := fixture.Floats(text, "\t")
	if err != nil {
		t.Fatal(err)
	}
	return a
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
		return 0, out[1].Interface().(error)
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
	t.Helper()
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
			table, err := fixture.Read("../../tests/fixtures/" + path)
			if err != nil {
				t.Fatal(err)
			}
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
				a := fixtureArgs(t, table, row)
				c, ce := evaluate(pair[0], f.name, field("variant"), a)
				g, ge := evaluate(pair[1], f.name, field("variant"), a)
				if want := field("error"); want != "-" {
					check(t, errorMatches(want, ce) && errorMatches(want, ge), "%s/%s row %d: want %s, cgo=%v go=%v", f.name, path, rows, want, ce, ge)
					continue
				}
				reference, parseErr := fixture.Floats(field("o")+"/"+field("k")+"/"+field("scale"), "/")
				if parseErr != nil {
					t.Fatal(parseErr)
				}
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
	b.Helper()
	table, err := fixture.Read("../../tests/fixtures/values.tsv")
	if err != nil {
		b.Fatal(err)
	}
	for _, row := range table.Rows {
		if row[table.Col("function")] == function && row[table.Col("error")] == "-" {
			return fixtureArgs(b, table, row)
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
