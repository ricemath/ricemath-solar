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

func TestIneichenPerezGhiFallsWithTurbidity(t *testing.T) {
	previous := math.Inf(1)
	for _, tl := range []float64{2, 3, 4, 5} {
		c, err := IneichenPerez(30, airMass(30), tl, 0, 1361)
		if err != nil || c.Ghi >= previous {
			t.Errorf("tl=%v %v %v", tl, c.Ghi, err)
		}
		previous = c.Ghi
	}
}

func TestClearskyHorizonAndNightAreZero(t *testing.T) {
	for _, z := range []float64{90, 100, 180} {
		c, err := IneichenPerez(z, 1, 3, 0, 1361)
		h, herr := HaurwitzGhi(z)
		if err != nil || herr != nil || c != (Components[float64]{}) || h != 0 {
			t.Errorf("z=%v %+v %v", z, c, err)
		}
	}
}

func TestHaurwitzFallsWithZenith(t *testing.T) {
	previous := math.Inf(1)
	for z := 0.0; z <= 89; z++ {
		g, err := HaurwitzGhi(z)
		if err != nil || g >= previous {
			t.Fatalf("z=%v %v %v", z, g, err)
		}
		previous = g
	}
}

func TestClearskyF32AgreesWithF64(t *testing.T) {
	am := float32(airMass(30))
	c32, _ := IneichenPerez[float32](30, am, 3, 0, 1361)
	c64, _ := IneichenPerez(30, float64(am), 3, 0, 1361)
	h32, _ := HaurwitzGhi[float32](30)
	h64, _ := HaurwitzGhi[float64](30)
	for _, p := range [][2]float64{{float64(c32.Ghi), c64.Ghi}, {float64(c32.Dni), c64.Dni}, {float64(c32.Dhi), c64.Dhi}, {float64(h32), h64}} {
		if math.Abs(p[0]-p[1]) > 1e-5*p[1] {
			t.Errorf("%v", p)
		}
	}
}

func TestIneichenPerezInputsCheckedInOrderEvenAtNight(t *testing.T) {
	for _, z := range []float64{30, 100} {
		for _, c := range []struct {
			name string
			a    [4]float64
		}{{"air_mass", [4]float64{0, 0.5, 0, 1361}}, {"linke_turbidity", [4]float64{1, 0.5, 0, 1361}}, {"altitude", [4]float64{1, 3, -1001, 0}}, {"dni_extra", [4]float64{1, 3, 0, 0}}} {
			_, err := IneichenPerez(z, c.a[0], c.a[1], c.a[2], c.a[3])
			var bad *InvalidInputError
			if !errors.As(err, &bad) || bad.Name != c.name {
				t.Errorf("z=%v want %s got %v", z, c.name, err)
			}
		}
	}
	var bad *InvalidInputError
	if _, err := IneichenPerez(math.NaN(), 0, 0.5, 0, 0); !errors.As(err, &bad) || bad.Name != "zenith" {
		t.Error(err)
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
