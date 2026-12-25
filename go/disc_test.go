package solar

import (
	"errors"
	"testing"
)

func replayDisc[T Float](t *testing.T) {
	path := repoPath(t, "tests/data/disc"+suffix[T]()+".tsv")
	for _, c := range []struct {
		name string
		f    func(string, []T) (T, error)
	}{
		{"airmass_kasten1966", func(_ string, a []T) (T, error) { return AirmassKasten1966(a[0]) }},
		{"disc_kn", func(_ string, a []T) (T, error) { return DiscKn(a[0], a[1]) }},
		{"disc", func(_ string, a []T) (T, error) { return Disc(a[0], a[1], a[2], a[3]) }},
	} {
		rows, bad, worst := replay(t, path, c.name, c.f)
		t.Logf("%s %s: rows=%d error rows=%d worst=%g", path, c.name, rows, bad, worst)
		if rows < 9 || bad < 1 {
			t.Errorf("%s: rows %d error rows %d", c.name, rows, bad)
		}
	}
}
func TestReplayDiscF64(t *testing.T) { replayDisc[float64](t) }
func TestReplayDiscF32(t *testing.T) { replayDisc[float32](t) }

func TestDiscInvalidAndLimits(t *testing.T) {
	var invalid *InvalidInputError
	if _, err := Disc(100.0, 90, 1361, 5); !errors.As(err, &invalid) || invalid.Name != "zenith" {
		t.Errorf("zenith 90: %v", err)
	}
	if _, err := DiscKn(1.5, 2.0); !errors.As(err, &invalid) || invalid.Name != "kt" {
		t.Errorf("kt 1.5: %v", err)
	}
	a, _ := DiscKn(0.5, 30.0)
	b, _ := DiscKn(0.5, 12.0)
	if a != b {
		t.Errorf("air mass cap: %v %v", a, b)
	}
	if v, err := Disc(0.0, 20, 1361, 2); err != nil || v != 0 {
		t.Errorf("ghi 0: %v %v", v, err)
	}
}
