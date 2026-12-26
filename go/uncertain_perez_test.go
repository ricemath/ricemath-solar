package solar

import (
	"math"
	"testing"
)

// Given eight measured inputs, when PerezComponentsU runs, then each part has the bits of the plain call and a positive standard deviation.
func TestPerezComponentsUHasThePlainBits(t *testing.T) {
	in := [8]float64{30, 180, 40, 150, 800, 100, 1361, 1.3}
	sd := [8]float64{0.5, 1, 0.5, 1, 20, 5, 2, 0.05}
	var m [8]Measured[float64]
	for i := range m {
		m[i] = Measured[float64]{Value: in[i], StdDev: sd[i]}
	}
	got, err := PerezComponentsU(m[0], m[1], m[2], m[3], m[4], m[5], m[6], m[7])
	if err != nil {
		t.Fatal(err)
	}
	want, err := PerezComponents(in[0], in[1], in[2], in[3], in[4], in[5], in[6], in[7])
	if err != nil {
		t.Fatal(err)
	}
	for i, p := range [][2]float64{{got.Isotropic.Value, want.Isotropic}, {got.Circumsolar.Value, want.Circumsolar}, {got.Horizon.Value, want.Horizon}} {
		if math.Float64bits(p[0]) != math.Float64bits(p[1]) {
			t.Errorf("part %d: value %v, plain %v", i, p[0], p[1])
		}
	}
	for i, o := range []Output[float64]{got.Isotropic, got.Circumsolar, got.Horizon} {
		if !(o.StdDev > 0) {
			t.Errorf("part %d: std_dev %v", i, o.StdDev)
		}
	}
	// Exact inputs give zero standard deviation.
	var e [8]Measured[float64]
	for i := range e {
		e[i] = Exact(in[i])
	}
	z, err := PerezComponentsU(e[0], e[1], e[2], e[3], e[4], e[5], e[6], e[7])
	if err != nil || z.Isotropic.StdDev != 0 || z.Circumsolar.StdDev != 0 || z.Horizon.StdDev != 0 {
		t.Errorf("exact inputs: %v %v", z, err)
	}
}
