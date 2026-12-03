//go:build cgo

package solarcgo

import (
	"errors"
	"fmt"
	"math"
	"reflect"
	"strings"
	"sync"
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

func number(t testing.TB, s string) float64 {
	t.Helper()
	v, ok, err := fixture.Float(s)
	if err != nil || !ok {
		t.Fatalf("invalid fixture number %q: %v", s, err)
	}
	return v
}

func fixtureArgs(t testing.TB, table *fixture.Table, row []string) []float64 {
	t.Helper()
	a := make([]float64, 0, 10)
	if row[table.Col("function")] == "julian_day" {
		for _, s := range strings.Split(row[table.Col("variant")], "/") {
			a = append(a, number(t, s))
		}
	}
	for i := 1; i <= 10; i++ {
		if s := row[table.Col(fmt.Sprintf("a%d", i))]; s != "-" {
			a = append(a, number(t, s))
		}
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

func TestFixtureAgreement(t *testing.T) {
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
			for _, row := range table.Rows {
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
				oracle, bound := number(t, field("o")), number(t, field("k"))*eps*number(t, field("scale"))
				check(t, ce == nil && ge == nil && math.Abs(c-oracle) <= bound && math.Abs(g-oracle) <= bound && math.Abs(c-g) <= 2*bound, "%s/%s row %d: cgo=%g (%v) go=%g (%v) oracle=%g bound=%g", f.name, path, rows, c, ce, g, ge, oracle, bound)
				values++
				if math.Float64bits(c) == math.Float64bits(g) {
					equal++
				}
			}
			check(t, rows > 0, "no coverage: %s/%s", f.name, path)
			t.Logf("%s/%s rows=%d values=%d equal bits=%d", f.name, path, rows, values, equal)
		}
	}
}

func TestConcurrentCallDetails(t *testing.T) {
	var wg sync.WaitGroup
	for i := 0; i < 8; i++ {
		wg.Add(1)
		go func(i int) {
			defer wg.Done()
			for j := 0; j < 20; j++ {
				a, b := float64(i*10+1), 1000.0
				if i%4 == 1 {
					a = math.NaN()
				}
				if i%4 == 3 {
					b = math.NaN()
				}
				c, ce := AbsoluteAirMass(a, b)
				g, ge := solar.AbsoluteAirMass(a, b)
				var invalid *solar.InvalidInputError
				same := ge == nil && ce == nil && c == g
				if errors.As(ge, &invalid) {
					same = errorMatches("InvalidInput:"+invalid.Name, ce)
				}
				check(t, same, "goroutine %d: cgo=%g %v go=%g %v", i, c, ce, g, ge)
				_, ce = SandiaModuleTemperature(math.NaN(), 0, 0, 0, 0)
				check(t, errorMatches("InvalidInput:poa_global", ce), "goroutine %d: %v", i, ce)
			}
		}(i)
	}
	wg.Wait()
}

func TestNullPointerStatus(t *testing.T) {
	_, err := Position(2451545, 67, nil)
	check(t, err != nil && strings.Contains(err.Error(), "null_pointer"), "null site: %v", err)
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
	b.ResetTimer()
	for i := 0; i < b.N; i++ {
		if _, err := evaluate(f, name, "zenith", a); err != nil {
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
