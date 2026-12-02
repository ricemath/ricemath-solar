package solar

import (
	"errors"
	"math"
	"testing"
)

func pickComponent[T Float](f func(a, b, c, d, e T) (Components[T], error)) func(string, []T) (T, error) {
	return func(v string, a []T) (T, error) {
		c, err := f(a[0], a[1], a[2], a[3], a[4])
		return map[string]T{"ghi": c.Ghi, "dni": c.Dni, "dhi": c.Dhi}[v], err
	}
}

func replayClearsky[T Float](t *testing.T) {
	path := "../tests/fixtures/values.tsv"
	if is32[T]() {
		path = "../tests/fixtures/values_f32.tsv"
	}
	haurwitz := func(_ string, a []T) (T, error) { return HaurwitzGhi(a[0]) }
	for _, c := range []struct {
		name         string
		f            func(string, []T) (T, error)
		rows, errors int
	}{{"haurwitz_ghi", haurwitz, 19, 4}, {"ineichen_perez", pickComponent(IneichenPerez[T]), 272, 20}} {
		rows, bad, worst := replay(t, path, c.name, c.f)
		t.Logf("%s %s: rows=%d error rows=%d worst=%g", path, c.name, rows, bad, worst)
		if rows != c.rows || bad != c.errors {
			t.Errorf("%s: counts %d %d", c.name, rows, bad)
		}
	}
}
func TestReplayClearskyF64(t *testing.T) { replayClearsky[float64](t) }
func TestReplayClearskyF32(t *testing.T) { replayClearsky[float32](t) }

// airMass is a plain 1/cos approximation: relative air mass is not ported in this part.
func airMass(z float64) float64 { return 1 / math.Cos(z*math.Pi/180) }

func TestIneichenPerezConservesIrradiance(t *testing.T) {
	for z := 0.0; z <= 85; z += 5 {
		c, err := IneichenPerez(z, airMass(z), 3, 0, 1361)
		sum := c.Dni*math.Cos(z*math.Pi/180) + c.Dhi
		if err != nil || math.Abs(sum-c.Ghi) > 1e-12*c.Ghi || c.Ghi < 0 || c.Dni < 0 || c.Dhi < 0 {
			t.Errorf("z=%v %+v %v", z, c, err)
		}
	}
}

func TestHaurwitzInvalidZenithIsInvalidInput(t *testing.T) {
	for _, z := range []float64{-1, 181, math.NaN(), math.Inf(1)} {
		var bad *InvalidInputError
		if _, err := HaurwitzGhi(z); !errors.As(err, &bad) || bad.Name != "zenith" || !errors.Is(err, ErrInvalidInput) {
			t.Errorf("z=%v %v", z, err)
		}
	}
}
