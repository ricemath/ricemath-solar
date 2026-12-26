package solar

import (
	"errors"
	"math"
	"testing"
)

func discFunctions[T Float]() map[string]func(string, []T) (T, error) {
	return map[string]func(string, []T) (T, error){
		"airmass_kasten1966": func(_ string, a []T) (T, error) { return AirmassKasten1966(a[0]) },
		"disc_kn":            func(_ string, a []T) (T, error) { return DiscKn(a[0], a[1]) },
		"disc":               func(_ string, a []T) (T, error) { return Disc(a[0], a[1], a[2], a[3]) },
	}
}

func discReplay[T Float](t *testing.T, file string) {
	for name, f := range discFunctions[T]() {
		rows, bad, worst := replay[T](t, repoPath(t, file), name, f)
		t.Logf("%s %s: rows=%d error rows=%d worst=%g", file, name, rows, bad, worst)
		if rows <= 8 || bad == 0 {
			t.Errorf("%s: counts %d %d", name, rows, bad)
		}
	}
}

func TestDiscReplayF64(t *testing.T) { discReplay[float64](t, "tests/data/disc.tsv") }
func TestDiscReplayF32(t *testing.T) { discReplay[float32](t, "tests/data/disc_f32.tsv") }

func TestDiscInvalidInput(t *testing.T) {
	var invalid *InvalidInputError
	if _, err := Disc(100.0, 90, 1361, 5); !errors.As(err, &invalid) || invalid.Name != "zenith" || !errors.Is(err, ErrInvalidInput) {
		t.Errorf("got %v", err)
	}
	if _, err := DiscKn(1.5, 2.0); !errors.As(err, &invalid) || invalid.Name != "kt" {
		t.Errorf("got %v", err)
	}
	if _, err := AirmassKasten1966(float32(90)); !errors.As(err, &invalid) || invalid.Name != "zenith" {
		t.Errorf("got %v", err)
	}
}

func TestDiscLimits(t *testing.T) {
	a, _ := DiscKn(0.5, 30.0)
	b, _ := DiscKn(0.5, 12.0)
	if a != b {
		t.Errorf("air mass cap: %g %g", a, b)
	}
	x, _ := Disc(5000.0, 20, 1361, 2)
	y, _ := Disc(1361*math.Cos(20*math.Pi/180), 20, 1361, 2)
	if x != y {
		t.Errorf("kt cap: %g %g", x, y)
	}
	if z, err := Disc(0.0, 20, 1361, 2); z != 0 || err != nil {
		t.Errorf("zero ghi: %g %v", z, err)
	}
	for _, am := range []float64{1, 2, 5, 12} {
		lo, _ := DiscKn(0.60, am)
		hi, _ := DiscKn(0.6000001, am)
		if math.Abs(lo-hi) >= 0.02 {
			t.Errorf("step at am %g: %g %g", am, lo, hi)
		}
	}
}

func TestDiscExample(t *testing.T) {
	dni, err := Disc(600.0, 40, 1361, 1.3)
	if err != nil || math.Abs(dni-333.365) > 0.001 {
		t.Fatalf("%g %v", dni, err)
	}
}
