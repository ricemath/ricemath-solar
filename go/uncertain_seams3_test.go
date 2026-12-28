package solar

import (
	"errors"
	"math"
	"testing"
)

func TestSeam3PositionAndTrackerForms(t *testing.T) {
	cases := []seam2Case{
		{
			"HourAngle",
			[]float64{10, 20, 5},
			func(v []float64) (float64, error) { return HourAngle(v[0], v[1], v[2]) },
			func(v, u []float64) (Propagated[float64], error) { return HourAnglePropagate(v, u, nil) },
		},
		{
			"SunsetHourAngle",
			[]float64{40, 10},
			func(v []float64) (float64, error) { return SunsetHourAngle(v[0], v[1]) },
			func(v, u []float64) (Propagated[float64], error) { return SunsetHourAnglePropagate(v, u, nil) },
		},
		{
			"Daily",
			[]float64{40, 10, 1361},
			func(v []float64) (float64, error) { return DailyExtraterrestrialHorizontal(v[0], v[1], v[2]) },
			func(v, u []float64) (Propagated[float64], error) {
				return DailyExtraterrestrialHorizontalPropagate(v, u, nil)
			},
		},
		{"TrackerBack", []float64{60, 100, 5, 180, 60, 0.4}, func(v []float64) (float64, error) {
			return TrackerRotation(v[0], v[1], v[2], v[3], v[4], v[5], true)
		}, func(v, u []float64) (Propagated[float64], error) { return TrackerRotationPropagate(v, u, nil, true) }},
		{"TrackerIdeal", []float64{40, 100, 5, 180, 80, 0.4}, func(v []float64) (float64, error) {
			return TrackerRotation(v[0], v[1], v[2], v[3], v[4], v[5], false)
		}, func(v, u []float64) (Propagated[float64], error) { return TrackerRotationPropagate(v, u, nil, false) }},
	}
	for _, c := range cases {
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
			if fd := (a - b) / (2 * h); math.Abs(fd-p.Gradient[i]) > 1e-5*math.Max(1, math.Abs(fd)) {
				t.Fatalf("%s: gradient[%d] %v vs %v", c.name, i, p.Gradient[i], fd)
			}
		}
	}
}

// A wrap of the hour angle is a jump of 360: near it the only output is unavailable.
func TestSeam3HourAngleWrapIsJump(t *testing.T) {
	var ue *UnavailableError
	if _, err := HourAngleU(Measured[float64]{Value: 12, StdDev: 0.01}, Exact(180.0), Exact(0.0)); !errors.As(err, &ue) {
		t.Fatalf("want a jump error, got %v", err)
	}
}

// Polar day edge: the sunset hour angle changes by a corner (step 0), so the result stays available.
func TestSeam3SunsetPolarEdgeIsCorner(t *testing.T) {
	p, err := SunsetHourAnglePropagate([]float64{66, 24}, []float64{0.5, 0.5}, nil)
	if err != nil {
		t.Fatal(err)
	}
	plain, callErr4 := SunsetHourAngle(66.0, 24.0)
	if callErr4 != nil {
		t.Fatal(callErr4)
	}
	if math.Float64bits(p.Value) != math.Float64bits(plain) {
		t.Fatalf("%v", p)
	}
}
