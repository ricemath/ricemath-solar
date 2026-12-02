package solar

import (
	"errors"
	"math"
	"reflect"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-solar-rust/go/internal/fixture"
)

func TestSiteFloatHelpers(t *testing.T) {
	type named32 float32
	if !is32[named32]() || is32[float64]() || epsilon[float32]() != 0x1p-23 || epsilon[float64]() != 0x1p-52 {
		t.Fatal("precision detection")
	}
	v := 0.1
	if fromF64[float32](v) != float32(v) || fromF64[float64](v) != v || toF64(float32(0.5)) != 0.5 {
		t.Fatal("variable conversion")
	}
	for _, tc := range []struct{ got, want float64 }{
		{float64(abs(float32(-2.5))), 2.5},
		{abs(math.Copysign(0, -1)), 0},
		{floor(-2.5), -3},
		{float64(sqrt(float32(9))), 3},
		{sqrt(4.0), 2},
		{float64(powf(float32(2), 10)), 1024},
		{float64(exp(float32(0))), 1},
		{exp_m1(0.0), 0},
		{ln(1.0), 0},
		{ln_1p(0.0), 0},
		{sin(0.0), 0},
		{float64(cos(float32(0))), 1},
		{tan(0.0), 0},
		{asin(1.0), math.Pi / 2},
		{float64(acos(float32(1))), 0},
		{atan(0.0), 0},
		{atan2(1.0, 0.0), math.Pi / 2},
		{radians(180.0), math.Pi},
		{degrees(math.Pi), 180},
		{float64(radians(float32(180))), float64(float32(180) * (float32(math.Pi) / 180))},
		{float64(degrees(float32(math.Pi))), float64(float32(math.Pi) * (180 / float32(math.Pi)))},
	} {
		if math.Float64bits(tc.got) != math.Float64bits(tc.want) {
			t.Fatalf("got %g, want %g", tc.got, tc.want)
		}
	}
	if !isNaN(math.NaN()) || isFinite(math.Inf(1)) || !isFinite(math.MaxFloat64) {
		t.Fatal("classification")
	}
}

func TestSiteMinMax(t *testing.T) {
	for _, fn := range []func(float64, float64) float64{fmin[float64], fmax[float64]} {
		if fn(math.NaN(), 2) != 2 || !math.IsNaN(fn(2, math.NaN())) {
			t.Fatal("NaN must select the second operand")
		}
		for _, zero := range []float64{0, math.Copysign(0, -1)} {
			if math.Float64bits(fn(-zero, zero)) != math.Float64bits(zero) {
				t.Fatal("equal operands must select the second operand")
			}
		}
	}
	if fmin(float32(1), 2) != 1 || fmax(float32(1), 2) != 2 {
		t.Fatal("ordered operands")
	}
}

func TestSiteChecks(t *testing.T) {
	for _, tc := range []struct {
		check     func(float64) error
		good, bad float64
		reason    string
	}{
		{func(v float64) error { return checkFinite("x", v) }, -1e300, math.Inf(1), "must be finite"},
		{func(v float64) error { return checkRange("x", v, 0, 180) }, 180, -1e-300, "must be finite and in its stated interval"},
		{func(v float64) error { return checkHalfOpen("x", v, 1, 367) }, 1, 367, "must be finite and in its stated half-open interval"},
		{func(v float64) error { return checkPositive("x", v) }, 1e-30, 0, "must be finite and greater than 0"},
	} {
		if err := tc.check(tc.good); err != nil {
			t.Fatal(err)
		}
		for _, bad := range []float64{tc.bad, math.NaN(), math.Inf(-1)} {
			var invalid *InvalidInputError
			err := tc.check(bad)
			if !errors.Is(err, ErrInvalidInput) || !errors.As(err, &invalid) || invalid.Name != "x" || invalid.Reason != tc.reason {
				t.Fatalf("wrong check error: %v", err)
			}
		}
	}
	if got, err := value(float32(0.5)); err != nil || got != 0.5 {
		t.Fatalf("value: %g, %v", got, err)
	}
	for _, bad := range []float64{math.NaN(), math.Inf(1)} {
		var missing *NoValueError
		if _, err := value(bad); !errors.Is(err, ErrNoValue) || !errors.As(err, &missing) || missing.Reason != "the result is not a finite value of the type" {
			t.Fatalf("wrong result error: %v", err)
		}
	}
}

// The types have no calculation: replay verifies fixture field names and storage,
// not the solar algorithms that will consume and produce these structs.
func TestGeocentricTopocentricComponentsFixtureReplay(t *testing.T) {
	for _, file := range []string{"values.tsv", "values_f32.tsv"} {
		table, err := fixture.Read("../tests/fixtures/" + file)
		if err != nil {
			t.Fatal(err)
		}
		counts := make(map[string]int)
		for _, row := range table.Rows {
			var result any
			switch row[table.Col("function")] {
			case "spa_geocentric":
				result = &Geocentric{}
			case "spa_topocentric", "solar_position":
				result = &Topocentric{}
			case "ineichen_perez", "erbs":
				if strings.Contains(file, "f32") {
					result = &Components[float32]{}
				} else {
					result = &Components[float64]{}
				}
			default:
				continue
			}
			if row[table.Col("error")] != "-" {
				continue
			}
			oracle, ok, err := fixture.Float(row[table.Col("o")])
			if err != nil || !ok {
				t.Fatalf("oracle: %v", err)
			}
			name := strings.ReplaceAll(strings.ToLower(row[table.Col("variant")]), "_", "")
			fields := reflect.ValueOf(result).Elem()
			field := fields.FieldByNameFunc(func(s string) bool { return strings.ToLower(s) == name })
			if !field.IsValid() {
				t.Fatalf("missing %T field %s", result, name)
			}
			field.SetFloat(oracle)
			want := oracle
			if field.Kind() == reflect.Float32 {
				want = float64(float32(oracle))
			}
			if field.Float() != want {
				t.Fatalf("%s: field storage changed", name)
			}
			counts[row[0]]++
		}
		if counts["erbs"] == 0 || counts["ineichen_perez"] == 0 {
			t.Fatal("empty component replay")
		}
		if file == "values.tsv" && (counts["spa_geocentric"] == 0 || counts["spa_topocentric"] == 0 || counts["solar_position"] == 0) {
			t.Fatal("empty position replay")
		}
		t.Logf("%s: field-storage replay %v", file, counts)
	}
}

func TestSiteFieldsAndZeroValues(t *testing.T) {
	s := Site{Latitude: 90, Longitude: -180, Elevation: -6500000, Pressure: 5000, Temperature: -273, AtmosphericRefraction: -5}
	if s.Latitude != 90 || s.Longitude != -180 || s.Elevation != -6500000 || s.Pressure != 5000 || s.Temperature != -273 || s.AtmosphericRefraction != -5 {
		t.Fatal("site fields")
	}
	for _, zero := range []any{Site{}, Geocentric{}, Topocentric{}, Components[float32]{}, Components[float64]{}} {
		if !reflect.ValueOf(zero).IsZero() {
			t.Fatal("nonzero default fields")
		}
	}
}
