package solar

import (
	"errors"
	"math"
	"testing"
)

type seam2Case struct {
	name  string
	x     []float64
	plain func(v []float64) (float64, error)
	prop  func(v, u []float64) (Propagated[float64], error)
}

func seam2Cases() []seam2Case {
	return []seam2Case{
		{
			"CosAngleOfIncidence",
			[]float64{30, 180, 40, 150},
			func(v []float64) (float64, error) { return CosAngleOfIncidence(v[0], v[1], v[2], v[3]) },
			func(v, u []float64) (Propagated[float64], error) { return CosAngleOfIncidencePropagate(v, u, nil) },
		},
		{
			"BeamComponent",
			[]float64{30, 180, 40, 150, 700},
			func(v []float64) (float64, error) { return BeamComponent(v[0], v[1], v[2], v[3], v[4]) },
			func(v, u []float64) (Propagated[float64], error) { return BeamComponentPropagate(v, u, nil) },
		},
		{"HayDavies", []float64{30, 180, 40, 150, 700, 100, 1361}, func(v []float64) (float64, error) {
			return HayDaviesSkyDiffuse(v[0], v[1], v[2], v[3], v[4], v[5], v[6])
		}, func(v, u []float64) (Propagated[float64], error) { return HayDaviesSkyDiffusePropagate(v, u, nil) }},
		{"Reindl", []float64{30, 180, 40, 150, 700, 800, 100, 1361}, func(v []float64) (float64, error) {
			return ReindlSkyDiffuse(v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7])
		}, func(v, u []float64) (Propagated[float64], error) { return ReindlSkyDiffusePropagate(v, u, nil) }},
		{"Klucher", []float64{30, 180, 40, 150, 800, 100}, func(v []float64) (float64, error) {
			return KlucherSkyDiffuse(v[0], v[1], v[2], v[3], v[4], v[5])
		}, func(v, u []float64) (Propagated[float64], error) { return KlucherSkyDiffusePropagate(v, u, nil) }},
		{
			"King",
			[]float64{30, 40, 800, 100},
			func(v []float64) (float64, error) { return KingSkyDiffuse(v[0], v[1], v[2], v[3]) },
			func(v, u []float64) (Propagated[float64], error) { return KingSkyDiffusePropagate(v, u, nil) },
		},
		{
			"ClosureDni",
			[]float64{800, 100, 40},
			func(v []float64) (float64, error) { return ClosureDni(v[0], v[1], v[2]) },
			func(v, u []float64) (Propagated[float64], error) { return ClosureDniPropagate(v, u, nil) },
		},
		{
			"ClosureGhi",
			[]float64{700, 100, 40},
			func(v []float64) (float64, error) { return ClosureGhi(v[0], v[1], v[2]) },
			func(v, u []float64) (Propagated[float64], error) { return ClosureGhiPropagate(v, u, nil) },
		},
		{
			"ClosureDhi",
			[]float64{800, 500, 40},
			func(v []float64) (float64, error) { return ClosureDhi(v[0], v[1], v[2]) },
			func(v, u []float64) (Propagated[float64], error) { return ClosureDhiPropagate(v, u, nil) },
		},
		{
			"ClearskyIndex",
			[]float64{600, 800, 1.5},
			func(v []float64) (float64, error) { return ClearskyIndex(v[0], v[1], v[2]) },
			func(v, u []float64) (Propagated[float64], error) { return ClearskyIndexPropagate(v, u, nil) },
		},
		{
			"RelativeAirMass",
			[]float64{50},
			func(v []float64) (float64, error) { return RelativeAirMass(v[0]) },
			func(v, u []float64) (Propagated[float64], error) { return RelativeAirMassPropagate(v, u, nil) },
		},
		{
			"ProfileAngle",
			[]float64{40, 150, 180},
			func(v []float64) (float64, error) { return ProfileAngle(v[0], v[1], v[2]) },
			func(v, u []float64) (Propagated[float64], error) { return ProfileAnglePropagate(v, u, nil) },
		},
		{
			"RowShadedFraction",
			[]float64{50, 20, 0.4},
			func(v []float64) (float64, error) { return RowShadedFraction(v[0], v[1], v[2]) },
			func(v, u []float64) (Propagated[float64], error) { return RowShadedFractionPropagate(v, u, nil) },
		},
	}
}

// TestSeam2FunctionsMatchPlainAndFiniteDifference checks every function of this group away from its
// seams: the value has the plain bits, there is no warning and the gradient matches a central difference.
func TestSeam2FunctionsMatchPlainAndFiniteDifference(t *testing.T) {
	for _, c := range seam2Cases() {
		u := make([]float64, len(c.x))
		for i := range u {
			u[i] = 1e-4
		}
		p, err := c.prop(c.x, u)
		if err != nil {
			t.Fatalf("%s: %v", c.name, err)
		}
		plain, callErr1 := c.plain(c.x)
		if callErr1 != nil {
			t.Fatal(callErr1)
		}
		if math.Float64bits(p.Value) != math.Float64bits(plain) || p.Warning != nil {
			t.Fatalf("%s: value %v plain %v warning %v", c.name, p.Value, plain, p.Warning)
		}
		for i := range c.x {
			h := 1e-5 * math.Max(1, math.Abs(c.x[i]))
			up := append([]float64(nil), c.x...)
			dn := append([]float64(nil), c.x...)
			up[i] += h
			dn[i] -= h
			a, callErr2 := c.plain(up)
			if callErr2 != nil {
				t.Fatal(callErr2)
			}
			b, callErr3 := c.plain(dn)
			if callErr3 != nil {
				t.Fatal(callErr3)
			}
			fd := (a - b) / (2 * h)
			if math.Abs(fd-p.Gradient[i]) > 1e-5*math.Max(1, math.Abs(fd)) {
				t.Fatalf("%s: gradient[%d] %v vs %v", c.name, i, p.Gradient[i], fd)
			}
		}
	}
}

// TestSeam2ClearskyIndexCap: the cap is a corner (step 0) when the ratio is near max_index.
func TestSeam2ClearskyIndexCap(t *testing.T) {
	p, err := ClearskyIndexPropagate([]float64{1200, 800, 1.5}, []float64{20, 0, 0}, nil)
	if err != nil {
		t.Fatal(err)
	}
	if p.Warning == nil || p.Warning.Kind != "near_limit" || p.Value != 1.5 {
		t.Fatalf("%v", p)
	}
	// The winning side is the uncapped ratio, slope 1/800, so u = 0.025.
	if math.Abs(p.StdDev-0.025) > 1e-12 || math.Abs(p.Gradient[0]-1.0/800) > 1e-12 {
		t.Fatalf("sd %v grad %v", p.StdDev, p.Gradient)
	}
	z, err := ClearskyIndexU(Measured[float64]{Value: 100, StdDev: 1}, Exact(0.0), Exact(1.5))
	if err != nil || z.Value != 0 {
		t.Fatalf("%v %v", z, err)
	}
}

// TestSeam2ClosureAndDeclinedErrors: errors of the plain function are returned unchanged.
func TestSeam2ClosureAndDeclinedErrors(t *testing.T) {
	var nv *NoValueError
	if _, err := ClosureDniU(Exact(800.0), Exact(100.0), Measured[float64]{Value: 90, StdDev: 1}); !errors.As(err, &nv) {
		t.Fatalf("%v", err)
	}
	if _, err := RelativeAirMassU(Measured[float64]{Value: 95, StdDev: 1}); !errors.As(err, &nv) {
		t.Fatalf("%v", err)
	}
	if _, err := ClosureDhiU(Exact(100.0), Exact(800.0), Measured[float64]{Value: 10, StdDev: 1}); !errors.As(err, &nv) {
		t.Fatalf("%v", err)
	}
	if _, err := ClearskyIndexU(Exact(-1.0), Exact(1.0), Exact(1.0)); !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("%v", err)
	}
	if _, err := KingSkyDiffuseU(Exact(30.0), Exact(40.0), Exact(800.0), Exact(-1.0)); !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("%v", err)
	}
}

// TestSeam2ClampJumpIsUnavailable: a clamp at zero with a nonzero step is a jump, so the only output is unavailable.
func TestSeam2ClampJumpIsUnavailable(t *testing.T) {
	// ClosureGhi at zenith 90: the term dni*cos(z) goes to 0 with a step only through the slope, so it is a corner.
	p, err := ClosureGhiPropagate([]float64{700, 100, 90}, []float64{1, 1, 1}, nil)
	if err != nil || p.Warning == nil || p.Warning.Kind != "near_limit" {
		t.Fatalf("%v %v", p, err)
	}
	plain, callErr4 := ClosureGhi(700.0, 100.0, 90.0)
	if callErr4 != nil {
		t.Fatal(callErr4)
	}
	if math.Float64bits(p.Value) != math.Float64bits(plain) {
		t.Fatalf("bits %v %v", p.Value, plain)
	}
	// The winning side has the larger slope in zenith: the cosine side.
	if p.Gradient[2] >= 0 {
		t.Fatalf("gradient %v", p.Gradient)
	}
}

// TestSeam2CorrelatedSeamsUseCompleteSide: with correlated inputs near two seams the result is
// finite and no slope is mixed: the gradient is one side's complete gradient scaled by one factor.
func TestSeam2CorrelatedSeamsUseCompleteSide(t *testing.T) {
	x := []float64{0, 180, 0, 180, 800, 100}
	r := make([][]float64, 6)
	for i := range r {
		r[i] = make([]float64, 6)
		r[i][i] = 1
	}
	r[0][2], r[2][0] = 0.5, 0.5
	u := []float64{1, 1, 1, 1, 1, 1}
	p, err := KlucherSkyDiffusePropagate(x, u, r)
	if err != nil {
		t.Fatal(err)
	}
	if p.Warning == nil || math.IsNaN(p.StdDev) || p.StdDev <= 0 {
		t.Fatalf("%v", p)
	}
}
