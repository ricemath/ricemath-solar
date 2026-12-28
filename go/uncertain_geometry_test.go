package solar

import (
	"errors"
	"math"
	"testing"
)

func bitsEq(a, b float64) bool { return math.Float64bits(a) == math.Float64bits(b) }

// The value of every new U form has the bits of the plain call.
func TestUncertainGeometryValueBits(t *testing.T) {
	b, callErr1 := BolandDiffuseFraction(0.5, 7.0, 0.4)
	if callErr1 != nil {
		t.Fatal(callErr1)
	}
	bu, err := BolandDiffuseFractionU(Measured[float64]{0.5, 0.02}, Exact(7.0), Exact(0.4))
	if err != nil || !bitsEq(bu.Value, b) {
		t.Fatalf("boland %v %v", bu, err)
	}
	m, callErr2 := MaskingAngle(30.0, 0.4, 0.5)
	if callErr2 != nil {
		t.Fatal(callErr2)
	}
	mu, err := MaskingAngleU(Measured[float64]{30, 0.5}, Measured[float64]{0.4, 0.02}, Exact(0.5))
	if err != nil || !bitsEq(mu.Value, m) {
		t.Fatalf("masking %v %v", mu, err)
	}
	j, callErr3 := UnixToJulianDay(1.7e9)
	if callErr3 != nil {
		t.Fatal(callErr3)
	}
	ju, err := UnixToJulianDayU(Measured[float64]{1.7e9, 30})
	if err != nil || !bitsEq(ju.Value, j) || math.Abs(ju.StdDev-30.0/86400) > 1e-15 {
		t.Fatalf("unix %v %v", ju, err)
	}
	r, callErr4 := TrackerIdealRotation(40.0, 100.0, 10.0, 180.0)
	if callErr4 != nil {
		t.Fatal(callErr4)
	}
	ru, err := TrackerIdealRotationU(Measured[float64]{40, 0.5}, Measured[float64]{100, 1}, Measured[float64]{10, 0.5}, Measured[float64]{180, 1})
	if err != nil || !bitsEq(ru.Value, r) {
		t.Fatalf("ideal %v %v", ru, err)
	}
}

func TestUncertainGeometryAngleValueBits(t *testing.T) {
	z, a, callErr5 := AnalyticSunPosition(40.0, 10.0, 30.0)
	if callErr5 != nil {
		t.Fatal(callErr5)
	}
	au, err := AnalyticSunPositionU(Measured[float64]{40, 0.1}, Measured[float64]{10, 0.1}, Measured[float64]{30, 0.5})
	if err != nil || au.Zenith.Err != nil || au.Azimuth.Err != nil || !bitsEq(au.Zenith.Value, z) || !bitsEq(au.Azimuth.Value, a) {
		t.Fatalf("analytic %v %v", au, err)
	}
	tl, ta, callErr6 := TrackerSurface(30.0, 5.0, 170.0)
	if callErr6 != nil {
		t.Fatal(callErr6)
	}
	su, err := TrackerSurfaceU(Measured[float64]{30, 1}, Exact(5.0), Exact(170.0))
	if err != nil || !bitsEq(su.SurfaceTilt.Value, tl) || !bitsEq(su.SurfaceAzimuth.Value, ta) {
		t.Fatalf("surface %v %v", su, err)
	}
}

// A correlated case: the variance uses the full gradient and the matrix.
func TestUncertainGeometryCorrelated(t *testing.T) {
	v, u := []float64{30, 0.4, 0.5}, []float64{0.5, 0.02, 0.05}
	c := [][]float64{{1, 0.5, 0}, {0.5, 1, 0}, {0, 0, 1}}
	p, err := MaskingAnglePropagate(v, u, c)
	if err != nil {
		t.Fatal(err)
	}
	g := p.Gradient
	want := 0.0
	for i := range g {
		for j := range g {
			want += g[i] * g[j] * u[i] * u[j] * c[i][j]
		}
	}
	if math.Abs(p.StdDev-math.Sqrt(want)) > 1e-12 {
		t.Fatalf("std_dev %v want %v", p.StdDev, math.Sqrt(want))
	}
	q, callErr7 := MaskingAnglePropagate(v, u, nil)
	if callErr7 != nil {
		t.Fatal(callErr7)
	}
	if bitsEq(q.StdDev, p.StdDev) {
		t.Fatal("the correlation must change the std_dev")
	}
	for i := range g {
		h := 1e-6
		up, dn := append([]float64(nil), v...), append([]float64(nil), v...)
		up[i] += h
		dn[i] -= h
		a, callErr8 := MaskingAngle(up[0], up[1], up[2])
		if callErr8 != nil {
			t.Fatal(callErr8)
		}
		b, callErr9 := MaskingAngle(dn[0], dn[1], dn[2])
		if callErr9 != nil {
			t.Fatal(callErr9)
		}
		if fd := (a - b) / (2 * h); math.Abs(fd-g[i]) > 1e-6*math.Max(1, math.Abs(fd)) {
			t.Fatalf("gradient[%d] %v vs %v", i, g[i], fd)
		}
	}
}

// A seam case: the wrap of the rotation at +-180 degrees is a jump, so the only output is unavailable.
func TestUncertainGeometrySeamJump(t *testing.T) {
	var ue *UnavailableError
	_, err := TrackerIdealRotationU(Measured[float64]{120, 0.5}, Measured[float64]{180, 1}, Exact(0.0), Exact(180.0))
	if !errors.As(err, &ue) {
		t.Fatalf("want a jump error, got %v", err)
	}
	// The azimuth wraps at north: the azimuth is unavailable and the zenith stays.
	a, err := AnalyticSunPositionU(Exact(10.0), Exact(20.0), Measured[float64]{0, 0.5})
	if err != nil {
		t.Fatal(err)
	}
	if !errors.As(a.Azimuth.Err, &ue) || a.Zenith.Err != nil {
		t.Fatalf("azimuth %v zenith %v", a.Azimuth.Err, a.Zenith.Err)
	}
	// The azimuth of the tracker surface wraps from 360 to 0.
	s, err := TrackerSurfaceU(Measured[float64]{0, 1}, Exact(0.0), Exact(0.0))
	if err == nil && s.SurfaceAzimuth.Err == nil && s.SurfaceTilt.Err == nil {
		t.Fatalf("the azimuth wrap must be flagged: %v", s)
	}
}

// A near-limit case: an input within 2 standard deviations of its limit gives a warning.
func TestUncertainGeometryNearLimit(t *testing.T) {
	p, err := MaskingAnglePropagate([]float64{30, 0.99, 0.5}, []float64{0.5, 0.02, 0.05}, nil)
	if err != nil {
		t.Fatal(err)
	}
	if p.Warning == nil || p.Warning.Kind != "near_limit" || p.Warning.Input != "gcr" {
		t.Fatalf("warning %v", p.Warning)
	}
	q, callErr10 := MaskingAnglePropagate([]float64{30, 0.4, 0.5}, []float64{0.5, 0.02, 0.05}, nil)
	if callErr10 != nil {
		t.Fatal(callErr10)
	}
	if q.Warning != nil {
		t.Fatalf("warning %v", q.Warning)
	}
}

func TestUncertainGeometryErrors(t *testing.T) {
	if _, err := MaskingAngleU(Exact(95.0), Exact(0.4), Exact(0.5)); !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("%v", err)
	}
	if _, err := UnixToJulianDayU(Measured[float64]{1, -1}); !errors.Is(err, &InvalidStdDevError{}) {
		t.Fatalf("%v", err)
	}
	if _, err := BolandDiffuseFractionPropagate([]float64{0.5}, []float64{0.1}, nil); err == nil {
		t.Fatal("shape error expected")
	}
}
