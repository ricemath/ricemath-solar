package solar

import (
	"errors"
	"math"
	"testing"
)

func TestSeamValueBitsAndFiniteDifference(t *testing.T) {
	plain, callErr1 := SchlickIam(40.0)
	if callErr1 != nil {
		t.Fatal(callErr1)
	}
	u, err := SchlickIamU(Measured[float64]{Value: 40, StdDev: 1})
	if err != nil || math.Float64bits(u.Value) != math.Float64bits(plain) || u.StdDev <= 0 || u.Warning != nil {
		t.Fatalf("schlick %v %v", u, err)
	}
	p, err := ClearnessIndexPropagate([]float64{500, 30, 1361}, []float64{5, 0.5, 0}, nil)
	if err != nil {
		t.Fatal(err)
	}
	h := 1e-5
	a, callErr2 := ClearnessIndex(500+h, 30, 1361.0)
	if callErr2 != nil {
		t.Fatal(callErr2)
	}
	b, callErr3 := ClearnessIndex(500-h, 30, 1361.0)
	if callErr3 != nil {
		t.Fatal(callErr3)
	}
	if fd := (a - b) / (2 * h); math.Abs(fd-p.Gradient[0]) > 1e-6*math.Abs(fd) {
		t.Fatalf("gradient %v vs %v", p.Gradient[0], fd)
	}
}

func TestSeamCornerScalesWinningSide(t *testing.T) {
	// With a small std_dev the step (0.00027) is above 1 % of u: a jump, so the only output is unavailable.
	var ue *UnavailableError
	if _, err := ErbsDiffuseFractionPropagate([]float64{0.22}, []float64{0.05}, nil); !errors.As(err, &ue) {
		t.Fatalf("want a jump error, got %v", err)
	}
	p, err := ErbsDiffuseFractionPropagate([]float64{0.22}, []float64{0.3}, nil)
	if err != nil {
		t.Fatal(err)
	}
	plain, callErr4 := ErbsDiffuseFraction(0.22)
	if callErr4 != nil {
		t.Fatal(callErr4)
	}
	if math.Float64bits(p.Value) != math.Float64bits(plain) || p.Warning == nil || p.Warning.Kind != "near_limit" {
		t.Fatalf("%v", p)
	}
	// The right side slope is about -0.1201, so u is about 0.0360; the corner adds the step.
	if p.StdDev < 0.0360 || p.StdDev > 0.0366 || p.Gradient[0] > -0.12 {
		t.Fatalf("sd %v grad %v", p.StdDev, p.Gradient)
	}
	q, callErr5 := ErbsDiffuseFractionPropagate([]float64{0.5}, []float64{0.01}, nil)
	if callErr5 != nil {
		t.Fatal(callErr5)
	}
	if q.Warning != nil {
		t.Fatal("unexpected warning")
	}
	z, err := ErbsDiffuseFractionU(Exact(0.22))
	if err != nil || z.StdDev != 0 || z.Warning != nil {
		t.Fatalf("%v %v", z, err)
	}
}

func TestSeamPartialJumpAvailability(t *testing.T) {
	c, err := IneichenPerezU(Measured[float64]{Value: 90, StdDev: 0.5}, Exact(1.15), Exact(3.0), Exact(100.0), Exact(1361.0))
	if err != nil {
		t.Fatal(err)
	}
	var ue *UnavailableError
	if !errors.As(c.Dni.Err, &ue) || !math.IsNaN(c.Dni.Value) || !math.IsNaN(c.Dni.StdDev) {
		t.Fatalf("dni must be unavailable at zenith 90: %v", c.Dni)
	}
	d, err := IneichenPerezU(Measured[float64]{Value: 30, StdDev: 0.5}, Exact(1.15), Exact(3.0), Exact(100.0), Exact(1361.0))
	if err != nil || d.Ghi.Err != nil || d.Dni.Err != nil || d.Dhi.Err != nil {
		t.Fatalf("%v %v", d, err)
	}
}

func TestSeamErrorsMatchPlain(t *testing.T) {
	if _, err := SchlickIamU(Measured[float64]{Value: 200, StdDev: 1}); !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("%v", err)
	}
	if _, err := AshraeIamPropagate([]float64{40}, []float64{1}, nil); !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("%v", err)
	}
	if _, err := ClearnessIndexPropagate([]float64{500, 30, 1361}, []float64{5, 0.5, 1}, [][]float64{{1, 2, 0}, {2, 1, 0}, {0, 0, 1}}); err == nil {
		t.Fatal("bad correlation")
	}
	if _, err := HaurwitzGhiU(Measured[float64]{Value: 90, StdDev: 1}); err != nil {
		t.Fatal(err)
	}
}

func TestSeamAllFormsRun(t *testing.T) {
	m := func(v, s float64) Measured[float64] { return Measured[float64]{Value: v, StdDev: s} }
	if _, err := PhysicalIamU(m(40, 1), m(1.526, 0.01), Exact(4.0), Exact(0.002)); err != nil {
		t.Fatal(err)
	}
	if _, err := MartinRuizIamU(m(89, 1), m(0.16, 0.01)); err != nil {
		t.Fatal(err)
	}
	if _, err := OrgillHollandsDiffuseFractionU(m(0.35, 0.02)); err != nil {
		t.Fatal(err)
	}
	for _, c := range []func() (ComponentsU[float64], error){
		func() (ComponentsU[float64], error) { return ErbsU(m(500, 5), m(30, 0.5), Exact(1361.0)) },
		func() (ComponentsU[float64], error) { return OrgillHollandsU(m(500, 5), m(87, 0.5), Exact(1361.0)) },
		func() (ComponentsU[float64], error) {
			return BolandU(m(500, 5), m(30, 0.5), Exact(1361.0), Exact(7.997), Exact(0.586))
		},
	} {
		if r, err := c(); err != nil || r.Ghi.Err != nil {
			t.Fatalf("%v %v", r, err)
		}
	}
}
