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
		field := strings.ReplaceAll(variant, "_", "")
		typ := result.Type()
		for i := 0; i < typ.NumField(); i++ {
			if strings.EqualFold(typ.Field(i).Name, field) {
				return result.Field(i).Float(), nil
			}
		}
		panic("unknown fixture result field: " + variant)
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

func TestFixtureAgreement(t *testing.T) {
	for _, f := range agreements {
		for _, precision := range []struct {
			path      string
			eps       float64
			cgo, pure any
		}{
			{"values.tsv", 0x1p-52, f.c64, f.go64}, {"values_f32.tsv", 0x1p-23, f.c32, f.go32},
		} {
			if precision.cgo == nil {
				continue
			}
			t.Run(f.name+"/"+precision.path, func(t *testing.T) {
				table, err := fixture.Read("../../tests/fixtures/" + precision.path)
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
					c, ce := evaluate(precision.cgo, f.name, field("variant"), a)
					g, ge := evaluate(precision.pure, f.name, field("variant"), a)
					if want := field("error"); want != "-" {
						if !errorMatches(want, ce) || !errorMatches(want, ge) {
							t.Errorf("row %d: want %s, cgo=%v go=%v", rows, want, ce, ge)
						}
						continue
					}
					if ce != nil || ge != nil {
						t.Errorf("row %d: cgo=%v go=%v", rows, ce, ge)
						continue
					}
					oracle := number(t, field("o"))
					bound := number(t, field("k")) * precision.eps * number(t, field("scale"))
					if !(math.Abs(c-oracle) <= bound && math.Abs(g-oracle) <= bound && math.Abs(c-g) <= 2*bound) {
						t.Errorf("row %d: cgo=%g go=%g oracle=%g bound=%g", rows, c, g, oracle, bound)
					}
					values++
					if math.Float64bits(c) == math.Float64bits(g) {
						equal++
					}
				}
				if rows == 0 {
					t.Fatal("no fixture coverage")
				}
				t.Logf("rows=%d values=%d equal bits=%d", rows, values, equal)
			})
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
				a := []float64{float64(i*10 + 1), 1000}
				name := "pressure"
				switch i % 4 {
				case 1:
					a[0], name = math.NaN(), "relative_air_mass"
				case 3:
					a[1] = math.NaN()
				}
				c, ce := AbsoluteAirMass(a[0], a[1])
				g, ge := solar.AbsoluteAirMass(a[0], a[1])
				if ge == nil {
					if ce != nil || c != g {
						t.Errorf("goroutine %d: %g %v; want %g", i, c, ce, g)
					}
				} else if !errorMatches("InvalidInput:"+name, ce) {
					t.Errorf("goroutine %d: %v", i, ce)
				}
				_, ce = SandiaModuleTemperature(math.NaN(), 0, 0, 0, 0)
				if !errorMatches("InvalidInput:poa_global", ce) {
					t.Errorf("goroutine %d: %v", i, ce)
				}
			}
		}(i)
	}
	wg.Wait()
}

func TestNullPointerStatus(t *testing.T) {
	_, err := Position(2451545, 67, nil)
	if err == nil || !strings.Contains(err.Error(), "null_pointer") {
		t.Fatalf("null site: %v", err)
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
