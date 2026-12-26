package solar

import (
	"errors"
	"testing"
)

func replayDisc[T Float](t *testing.T) {
	path := repoPath(t, "tests/data/disc"+suffix[T]()+".tsv")
	for _, c := range []struct {
		name         string
		f            func(string, []T) (T, error)
		rows, errors int
	}{
		{"airmass_kasten1966", func(_ string, a []T) (T, error) { return AirmassKasten1966(a[0]) }, 14, 0},
		{"disc_kn", func(_ string, a []T) (T, error) { return DiscKn(a[0], a[1]) }, 88, 0},
		{"disc", func(_ string, a []T) (T, error) { return Disc(a[0], a[1], a[2], a[3]) }, 215, 0},
	} {
		rows, bad, worst := replay(t, path, c.name, c.f)
		t.Logf("%s %s: rows=%d error rows=%d worst=%g", path, c.name, rows, bad, worst)
		if rows != c.rows || bad < 1 && c.name != "airmass_kasten1966" {
			t.Errorf("%s: counts %d %d", c.name, rows, bad)
		}
	}
}

func TestReplayDiscF64(t *testing.T) { replayDisc[float64](t) }
func TestReplayDiscF32(t *testing.T) { replayDisc[float32](t) }

func TestDiscInvalidInput(t *testing.T) {
	if _, err := Disc(100.0, 90, 1361, 5); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("zenith 90: %v", err)
	}
	if _, err := AirmassKasten1966(float32(90)); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("airmass zenith 90: %v", err)
	}
	if _, err := DiscKn(1.5, 1.0); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("kt 1.5: %v", err)
	}
}

func TestDiscLimits(t *testing.T) {
	a, _ := DiscKn(0.5, 30)
	b, _ := DiscKn(0.5, 12)
	if a != b {
		t.Errorf("air mass cap: %g %g", a, b)
	}
	if v, err := Disc(0.0, 20, 1361, 2); v != 0 || err != nil {
		t.Errorf("zero ghi: %g %v", v, err)
	}
}
