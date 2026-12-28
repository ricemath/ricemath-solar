package solar

import (
	"errors"
	"math"
	"strings"
	"testing"
)

// Smooth function API coverage, parity and gradient shape.
func TestUncertainCellTemperatureParity(t *testing.T) {
	m := func(v, s float64) Measured[float64] { return Measured[float64]{v, s} }
	plain, err := PvsystTemperature(800.0, 25, 2, 29, 0, 0.1, 0.9)
	if err != nil {
		t.Fatal(err)
	}
	r, err := PvsystTemperatureU(m(800, 5), m(25, 0.5), m(2, 0.1), m(29, 0), m(0, 0), m(0.1, 0), m(0.9, 0))
	if err != nil || math.Float64bits(r.Value) != math.Float64bits(plain) || r.StdDev <= 0 || r.Warning != nil {
		t.Fatalf("pvsyst %v %v", r, err)
	}
	p, err := PvsystTemperaturePropagate([]float64{800, 25, 2, 29, 0, 0.1, 0.9}, []float64{5, 0.5, 0.1, 0, 0, 0, 0}, nil)
	if err != nil || len(p.Gradient) != 7 || p.Gradient[1] != 1 || p.StdDev != r.StdDev {
		t.Fatalf("pvsyst propagate %v %v", p, err)
	}
}

// Gradients agree with central differences of the plain functions.
func TestUncertainGradientsMatchFiniteDifferences(t *testing.T) {
	cases := []struct {
		name  string
		spec  spec
		plain func([]float64) (float64, error)
		grad  func([]float64) []float64
		at    []float64
	}{
		{"sandia_module", sandiaModuleSpec, sandiaModulePlain[float64], sandiaModuleGrad, []float64{800, 25, 2, -3.56, -0.075}},
		{"sandia_cell", sandiaCellSpec, sandiaCellPlain[float64], sandiaCellGrad, []float64{800, 25, 2, -3.56, -0.075, 3}},
		{"faiman", faimanSpec, faimanPlain[float64], faimanGrad, []float64{800, 25, 2, 25, 6.8}},
		{"pvsyst", pvsystSpec, pvsystPlain[float64], pvsystGrad, []float64{800, 25, 2, 29, 1.5, 0.1, 0.9}},
		{"ross", rossSpec, rossPlain[float64], rossGrad, []float64{800, 25, 45}},
		{"noct", noctSimpleSpec, noctSimplePlain[float64], noctSimpleGrad, []float64{800, 25, 45, 0.15, 0.9}},
		{"generic", genericLinSpec, genericLinPlain[float64], genericLinGrad, []float64{800, 25, 2, 25, 6, 0.15, 0.9}},
		{"absolute_air_mass", absoluteAirMassSpec, absoluteAirMassPlain[float64], absoluteAirMassGrad, []float64{1.5, 90000}},
		{"extraterrestrial", extraIrradSpec, extraIrradPlain[float64], extraIrradGrad, []float64{100, 1367}},
		{"masked_sky", maskedSkySpec, maskedSkyPlain[float64], maskedSkyGrad, []float64{30, 20}},
		{"isotropic", isotropicSpec, isotropicPlain[float64], isotropicGrad, []float64{30, 100}},
		{"ground", groundDiffuseSpec, groundDiffusePlain[float64], groundDiffuseGrad, []float64{30, 800, 0.25}},
	}
	for _, c := range cases {
		g := c.grad(c.at)
		if len(g) != len(c.spec.names) {
			t.Fatalf("%s: gradient length %d", c.name, len(g))
		}
		for i := range c.at {
			h := 1e-6 * math.Max(1, math.Abs(c.at[i]))
			hi, lo := append([]float64(nil), c.at...), append([]float64(nil), c.at...)
			hi[i] += h
			lo[i] -= h
			a, callErr1 := c.plain(hi)
			if callErr1 != nil {
				t.Fatal(callErr1)
			}
			b, callErr2 := c.plain(lo)
			if callErr2 != nil {
				t.Fatal(callErr2)
			}
			fd := (a - b) / (2 * h)
			if math.Abs(fd-g[i]) > 1e-5*math.Max(1, math.Abs(g[i])) {
				t.Errorf("%s input %s: gradient %v, difference %v", c.name, c.spec.names[i], g[i], fd)
			}
		}
	}
}

// Correlated and exact propagation: full covariance sum, identity default, zero for exact inputs.
func TestUncertainCorrelation(t *testing.T) {
	v := []float64{800, 25, 45}
	g := rossGrad(v)
	s := []float64{10, 1, 2}
	ind, err := RossTemperaturePropagate(v, s, nil)
	if err != nil {
		t.Fatal(err)
	}
	var want float64
	for i := range g {
		want += g[i] * g[i] * s[i] * s[i]
	}
	if math.Abs(ind.StdDev-math.Sqrt(want)) > 1e-12 {
		t.Fatalf("independent %v want %v", ind.StdDev, math.Sqrt(want))
	}
	id := [][]float64{{1, 0, 0}, {0, 1, 0}, {0, 0, 1}}
	same, callErr3 := RossTemperaturePropagate(v, s, id)
	if callErr3 != nil {
		t.Fatal(callErr3)
	}
	if same.StdDev != ind.StdDev {
		t.Fatalf("identity %v vs %v", same.StdDev, ind.StdDev)
	}
	cor := [][]float64{{1, 0.5, 0}, {0.5, 1, 0}, {0, 0, 1}}
	c, err := RossTemperaturePropagate(v, s, cor)
	if err != nil {
		t.Fatal(err)
	}
	want += 2 * g[0] * g[1] * s[0] * s[1] * 0.5
	if math.Abs(c.StdDev-math.Sqrt(want)) > 1e-12 {
		t.Fatalf("correlated %v want %v", c.StdDev, math.Sqrt(want))
	}
	ex, err := RossTemperaturePropagate(v, []float64{0, 0, 0}, nil)
	if err != nil || ex.StdDev != 0 {
		t.Fatalf("exact %v %v", ex, err)
	}
}

// Typed validation errors are readable through errors.As.
func TestUncertainTypedErrors(t *testing.T) {
	v := []float64{800, 25, 45}
	for _, bad := range []float64{-1, math.Inf(1), math.NaN()} {
		_, err := RossTemperaturePropagate(v, []float64{bad, 0, 0}, nil)
		var e *InvalidStdDevError
		if !errors.As(err, &e) || e.Name != "poa_global" || !strings.Contains(err.Error(), "std_dev") {
			t.Fatalf("std_dev %v: %v", bad, err)
		}
	}
	var ec *InvalidCorrelationError
	_, err := RossTemperaturePropagate(v, []float64{1, 1, 1}, [][]float64{{1, 2, 0}, {2, 1, 0}, {0, 0, 1}})
	if !errors.As(err, &ec) {
		t.Fatalf("not psd: %v", err)
	}
	_, err = RossTemperaturePropagate(v, []float64{1, 1, 1}, [][]float64{{1, 0.1, 0}, {0.2, 1, 0}, {0, 0, 1}})
	if !errors.As(err, &ec) {
		t.Fatalf("asymmetric: %v", err)
	}
	var sh *ShapeError
	_, err = RossTemperaturePropagate(v, []float64{1, 1}, nil)
	if !errors.As(err, &sh) || sh.Want != 3 || sh.Got != 2 {
		t.Fatalf("shape: %v", err)
	}
	_, err = RossTemperaturePropagate(v, []float64{1, 1, 1}, [][]float64{{1}})
	if !errors.As(err, &sh) {
		t.Fatalf("corr shape: %v", err)
	}
	_, err = RossTemperaturePropagate([]float64{1}, []float64{1}, nil)
	if !errors.As(err, &sh) {
		t.Fatalf("values shape: %v", err)
	}
}

// Range boundary warnings and errors: warn on a valid nominal, keep the plain error otherwise.
func TestUncertainRangeWarnings(t *testing.T) {
	m := func(v, s float64) Measured[float64] { return Measured[float64]{v, s} }
	r, err := RossTemperatureU(m(1, 1), m(25, 0), m(45, 0))
	if err != nil || r.Warning == nil || r.Warning.Input != "poa_global" || !strings.Contains(r.String(), "near_limit: poa_global") {
		t.Fatalf("%v %v", r, err)
	}
	if r2, callErr4 := RossTemperatureU(m(0, 0), m(25, 0), m(25, 5)); callErr4 != nil || r2.Warning == nil || r2.Warning.Input != "noct" {
		t.Fatalf("noct warning %v", r2)
	}
	if r3, callErr5 := RossTemperatureU(m(100, 1), m(25, 0), m(45, 1)); callErr5 != nil || r3.Warning != nil {
		t.Fatalf("unexpected warning %v", r3)
	}
	_, err = RossTemperatureU(m(-1, 0.5), m(25, 0), m(45, 0))
	var in *InvalidInputError
	if !errors.As(err, &in) || in.Name != "poa_global" {
		t.Fatalf("plain error: %v", err)
	}
	_, err = RossTemperatureU(m(1, math.NaN()), m(25, 0), m(45, 0))
	var sd *InvalidStdDevError
	if !errors.As(err, &sd) {
		t.Fatalf("std_dev error: %v", err)
	}
}

func TestUncertainFloat32(t *testing.T) {
	r, err := AbsoluteAirMassU(Measured[float32]{1.5, 0.1}, Measured[float32]{90000, 100})
	plain, callErr6 := AbsoluteAirMass[float32](1.5, 90000)
	if callErr6 != nil {
		t.Fatal(callErr6)
	}
	if err != nil || r.Value != plain || r.StdDev <= 0 {
		t.Fatalf("%v %v", r, err)
	}
}
