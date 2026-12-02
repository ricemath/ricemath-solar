package solar

import (
	"errors"
	"fmt"
	"math"
	"strings"
	"testing"
)

func temperatureFunctions[T Float]() map[string]func(string, []T) (T, error) {
	return map[string]func(string, []T) (T, error){
		"sandia_module_temperature":  shape5(SandiaModuleTemperature[T]),
		"sandia_cell_temperature":    shape6(SandiaCellTemperature[T]),
		"faiman_temperature":         shape5(FaimanTemperature[T]),
		"pvsyst_temperature":         shape7(PvsystTemperature[T]),
		"ross_temperature":           shape3(RossTemperature[T]),
		"noct_simple_temperature":    shape5(NoctSimpleTemperature[T]),
		"generic_linear_temperature": shape7(GenericLinearTemperature[T]),
	}
}
func replayTemperatures[T Float](t *testing.T) {
	suffix := ""
	if is32[T]() {
		suffix = "_f32"
	}
	total := 0
	for name, f := range temperatureFunctions[T]() {
		path := "../tests/fixtures/values" + suffix + ".tsv"
		want, errors := map[string]int{"sandia_module_temperature": 142, "sandia_cell_temperature": 80, "faiman_temperature": 82, "pvsyst_temperature": 154}[name], map[string]int{"sandia_module_temperature": 14, "sandia_cell_temperature": 16, "faiman_temperature": 18, "pvsyst_temperature": 26}[name]
		if want == 0 {
			path = "../tests/data/cell_temperature_more" + suffix + ".tsv"
		}
		rows, bad, worst := replay[T](t, path, name, f)
		t.Logf("%s %s: rows=%d error rows=%d worst=%g", path, name, rows, bad, worst)
		if want != 0 && (rows != want || bad != errors) {
			t.Errorf("%s: counts %d %d", name, rows, bad)
		}
		total += rows
	}
	if total != 458+378 {
		t.Errorf("rows=%d", total)
	}
}
func TestReplayTemperatureF64(t *testing.T) { replayTemperatures[float64](t) }
func TestReplayTemperatureF32(t *testing.T) { replayTemperatures[float32](t) }

func temperatures[T Float](t *testing.T, poa, air, wind T) []T {
	t.Helper()
	out := []T{}
	for name, f := range temperatureFunctions[T]() {
		a := map[string][]T{
			"sandia_module_temperature": {poa, air, wind, -3.56, -0.075}, "sandia_cell_temperature": {poa, air, wind, -3.56, -0.075, 3},
			"faiman_temperature": {poa, air, wind, 25, 6.84}, "pvsyst_temperature": {poa, air, wind, 29, 0, 0.1, 0.9},
			"ross_temperature": {poa, air, 45}, "noct_simple_temperature": {poa, air, 45, 0.1, 0.9}, "generic_linear_temperature": {poa, air, wind, 20, 5, 0.1, 0.6},
		}[name]
		y, err := f("-", a)
		if err != nil {
			t.Fatal(err)
		}
		out = append(out, y)
	}
	return out
}
func temperatureProperties[T Float](t *testing.T) {
	for _, air := range []T{-40, 0, 25, 50, 65} {
		for _, wind := range []T{0, 2, 5, 10} {
			for _, y := range temperatures(t, T(0), air, wind) {
				if y != air {
					t.Fatal("zero irradiance", y, air)
				}
			}
		}
	}
	for name, f := range temperatureFunctions[T]() {
		base := map[string][]T{"sandia_module_temperature": {0, 25, 0, -3.56, -0.075}, "sandia_cell_temperature": {0, 25, 0, -3.56, -0.075, 3}, "faiman_temperature": {0, 25, 0, 25, 6.84}, "pvsyst_temperature": {0, 25, 0, 29, 0, 0.1, 0.9}, "ross_temperature": {0, 25, 45}, "noct_simple_temperature": {0, 25, 45, 0.1, 0.9}, "generic_linear_temperature": {0, 25, 0, 20, 5, 0.1, 0.6}}[name]
		old := T(25)
		for _, poa := range []T{200, 400, 600, 800, 1000, 1400} {
			base[0] = poa
			y, err := f("-", base)
			if err != nil || y <= old {
				t.Fatal(name, "irradiance", y, err)
			}
			old = y
		}
		if name == "ross_temperature" || name == "noct_simple_temperature" {
			continue
		}
		for _, poa := range []T{0, 200, 600, 1000} {
			base[0] = poa
			base[2] = 0
			old, _ = f("-", base)
			for _, wind := range []T{2, 5, 10} {
				base[2] = wind
				y, err := f("-", base)
				if err != nil || y > old {
					t.Fatal(name, "wind", y, err)
				}
				old = y
			}
		}
	}
	for _, poa := range []T{200, 600, 1000} {
		for _, delta := range []T{-3, 0, 3} {
			m, _ := SandiaModuleTemperature(poa, T(25), T(2), T(-3.56), T(-0.075))
			c, e := SandiaCellTemperature(poa, T(25), T(2), T(-3.56), T(-0.075), delta)
			want := poa / 1000 * delta
			if e != nil || abs(c-m-want) > T(16)*epsilon[T]()*abs(want) {
				t.Fatal("cell correction", c, m, want, e)
			}
		}
	}
	r, _ := RossTemperature(T(800), T(25), T(45))
	n, _ := NoctSimpleTemperature(T(800), T(25), T(45), T(0), T(1))
	if r != 50 || n != 50 {
		t.Fatal("NOCT limit", r, n)
	}
}
func TestSandiaCellTemperatureProperties(t *testing.T) {
	temperatureProperties[float64](t)
	temperatureProperties[float32](t)
}
func TestTemperatureInputChecks(t *testing.T) {
	cases := []struct {
		name string
		call func() (float64, error)
	}{
		{"delta_t", func() (float64, error) { return SandiaCellTemperature(math.MaxFloat64, 25, 0, 1000, 0, math.NaN()) }},
		{"poa_global", func() (float64, error) { return PvsystTemperature(-1, math.NaN(), -1, 0, -1, 1, 2) }},
		{"a", func() (float64, error) { return SandiaCellTemperature(600, 25, 2, math.NaN(), 0, math.NaN()) }},
		{"module_efficiency", func() (float64, error) { return PvsystTemperature(600.0, 25, 2, 29, 0, 1, 0.9) }},
		{"u0", func() (float64, error) { return FaimanTemperature(600.0, 25, 2, 0, 6.84) }},
		{"poa_global", func() (float64, error) { return RossTemperature(-1.0, 25, 45) }},
		{"noct", func() (float64, error) { return RossTemperature(1.0, 25, 20) }},
		{"transmittance_absorptance", func() (float64, error) { return NoctSimpleTemperature(1.0, 25, 45, 0.1, 0) }},
		{"u_const", func() (float64, error) { return GenericLinearTemperature(1.0, 25, 0, 0, 0, 0.1, 0.6) }},
		{"du_wind", func() (float64, error) { return GenericLinearTemperature(1.0, 25, 0, 1, -1, 0.1, 0.6) }},
	}
	for _, tc := range cases {
		_, err := tc.call()
		var invalid *InvalidInputError
		if !errors.As(err, &invalid) || invalid.Name != tc.name {
			t.Errorf("want %s got %v", tc.name, err)
		}
	}
	for name, f := range temperatureFunctions[float64]() {
		if name == "ross_temperature" || name == "noct_simple_temperature" {
			continue
		}
		a := []float64{600, 25, -1, 29, 0, 0.1, 0.9}
		_, err := f("-", a)
		var invalid *InvalidInputError
		if !errors.As(err, &invalid) || invalid.Name != "wind_speed" {
			t.Error(name, err)
		}
	}
}
func TestTemperatureOverflowingResults(t *testing.T) {
	m := math.MaxFloat64
	for _, f := range []func() (float64, error){func() (float64, error) { return SandiaModuleTemperature(m, 25, 0, 1, 0) }, func() (float64, error) { return SandiaCellTemperature(m, 0, 0, 0, 0, 1000) }, func() (float64, error) { return FaimanTemperature(m, m, 0, 1, 0) }, func() (float64, error) { return PvsystTemperature(m, m, 0, 1, 0, 0, 1) }} {
		if _, err := f(); !errors.Is(err, ErrNoValue) {
			t.Error(err)
		}
	}
}

type replayCapture struct{ messages []string }

func (c *replayCapture) Errorf(format string, a ...any) {
	c.messages = append(c.messages, fmt.Sprintf(format, a...))
}
func TestReplayRejectsWrongValues(t *testing.T) {
	for _, factor := range []float64{1 + 1e-6, 1 + 0x1p-40} {
		c := &replayCapture{}
		replay[float64](c, "../tests/fixtures/values.tsv", "sandia_module_temperature", shape5(func(a, b, c, d, e float64) (float64, error) {
			y, err := SandiaModuleTemperature(a, b, c, d, e)
			return y * factor, err
		}))
		if len(c.messages) != 1 || !strings.HasPrefix(c.messages[0], "failed rows") {
			t.Fatal(c.messages)
		}
	}
	c := &replayCapture{}
	replay[float64](c, "../tests/fixtures/values.tsv", "missing", shape3(RossTemperature[float64]))
	if len(c.messages) != 1 {
		t.Fatal("missing rows accepted")
	}
}
