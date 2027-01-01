package solar

import (
	"math"
	"testing"
)

// An overflowing product must give the true standard deviation, never 0 (the NaN sum used to be 0).
func TestCovarianceSumHugeSlopeZeroDeviation(t *testing.T) {
	// Given slopes [1e200, 1], deviations [0, 1] and no correlation, when the sd is taken, then it is 1.
	if got := covarianceSum[float64]([]float64{1e200, 1}, []float64{0, 1}, nil); got != 1 {
		t.Fatalf("got %v, want 1", got)
	}
}

func TestCovarianceSumTwoHugeSlopesNegativeCorrelation(t *testing.T) {
	// Given slopes [1e200, 1e200], deviations [1, 1] and correlation -0.5, when the sd is taken, then it is 1e200.
	r := [][]float64{{1, -0.5}, {-0.5, 1}}
	got := covarianceSum(([]float64{1e200, 1e200}), []float64{1, 1}, r)
	if math.Abs(got/1e200-1) > 1e-12 {
		t.Fatalf("got %v, want 1e200", got)
	}
}

func TestCovarianceSumOrdinary(t *testing.T) {
	// Given slopes [2, 3], deviations [0.5, 0.25] and no correlation, when the sd is taken, then it is 1.25.
	if got := covarianceSum[float64]([]float64{2, 3}, []float64{0.5, 0.25}, nil); got != 1.25 {
		t.Fatalf("got %v, want 1.25", got)
	}
}
