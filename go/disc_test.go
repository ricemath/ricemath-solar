package solar

import (
	"errors"
	"testing"
)

func replayDisc[T Float](t *testing.T) {
	replayExtra(t, "disc", 317, portEval[T])
}

func TestDiscReplayF64(t *testing.T) { replayDisc[float64](t) }
func TestDiscReplayF32(t *testing.T) { replayDisc[float32](t) }

func TestDiscInvalidInput(t *testing.T) {
	var bad *InvalidInputError
	if _, err := Disc(100.0, 90.0, 1361.0, 5.0); !errors.As(err, &bad) || bad.Name != "zenith" {
		t.Errorf("zenith 90: %v", err)
	}
	if _, err := AirmassKasten1966(float32(90)); err == nil {
		t.Error("airmass at zenith 90 gave no error")
	}
	if _, err := DiscKn(1.1, 2.0); !errors.As(err, &bad) || bad.Name != "kt" {
		t.Errorf("kt 1.1: %v", err)
	}
}

func TestDiscLimits(t *testing.T) {
	a, _ := DiscKn(0.5, 30.0)
	b, _ := DiscKn(0.5, 12.0)
	if a != b {
		t.Errorf("air mass cap: %g %g", a, b)
	}
	if v, err := Disc(0.0, 20.0, 1361.0, 2.0); err != nil || v != 0 {
		t.Errorf("zero ghi: %g %v", v, err)
	}
}
