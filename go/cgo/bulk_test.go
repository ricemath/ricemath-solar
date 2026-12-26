//go:build cgo && ricemath_capi

package solarcgo

import (
	"math"
	"testing"

	solar "ricemath.com/solar"
)

// Given one bad row, when the bulk call runs, then the good rows equal the plain call and the bad row has NaN and code 1.
func TestBulkCallBadRow(t *testing.T) {
	ghi := []float64{800, -1, 400}
	out, status := make([]float64, 3), []int32{9, 9, 9}
	if err := BulkCall("ross_temperature", [][]float64{ghi, {20}, {45}}, out, status); err != nil {
		t.Fatal(err)
	}
	for r, g := range ghi {
		want, err := solar.RossTemperature(g, 20.0, 45.0)
		if err != nil {
			if status[r] != 1 || !math.IsNaN(out[r]) {
				t.Errorf("row %d: status %d out %g", r, status[r], out[r])
			}
			continue
		}
		if status[r] != 0 || out[r] != want {
			t.Errorf("row %d: status %d out %g want %g", r, status[r], out[r], want)
		}
	}
}

// Given a column of 1000 rows, when it is calculated, then the C library is called one time.
func TestBulkCallIsOneCForOneThousandRows(t *testing.T) {
	const rows = 1000
	ghi, out, status := make([]float64, rows), make([]float64, rows), make([]int32, rows)
	for r := range ghi {
		ghi[r] = 100 + float64(r%900)
	}
	before := BulkCalls()
	if err := BulkCall("ross_temperature", [][]float64{ghi, {20}, {45}}, out, status); err != nil {
		t.Fatal(err)
	}
	if n := BulkCalls() - before; n != 1 {
		t.Fatalf("%d C calls for %d rows", n, rows)
	}
	want, _ := solar.RossTemperature(ghi[999], 20.0, 45.0)
	if out[999] != want {
		t.Errorf("%g, want %g", out[999], want)
	}
}

// Given functions that the native Go port does not have, when the bulk call runs, then the C library runs them.
func TestBulkCallRunsFunctionsOfTheCTable(t *testing.T) {
	out, status := make([]float64, 1), make([]int32, 1)
	for name, n := range map[string]int{"delta_t": 1, "disc": 4, "current_at_voltage": 6} {
		cols := make([][]float64, n)
		for i := range cols {
			cols[i] = []float64{1}
		}
		if err := BulkCall(name, cols, out, status); err != nil {
			t.Errorf("%s: %v", name, err)
		}
	}
	if err := BulkCall("nope", nil, out, status); err == nil {
		t.Error("an unknown name gave no error")
	}
}
