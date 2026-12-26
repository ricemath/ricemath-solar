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

func statsColumns() ([][]float64, int) {
	const rows = 200
	ghi := make([]float64, rows)
	for r := range ghi {
		ghi[r] = 100 + float64(r%900)
	}
	ghi[7] = -1 // a failed row
	return [][]float64{ghi, {20}, {45}}, rows
}

// Given an options value with all parts, when the statistics function runs, then the named fields agree with the result column.
func TestBulkCallStatsNamedFields(t *testing.T) {
	cols, rows := statsColumns()
	out, status := make([]float64, rows), make([]int32, rows)
	opt := &BulkStatsOptions{Summary: true, Limits: []float64{40}, Histogram: &HistogramOptions{Low: 20, High: 60, Bins: 4}}
	st, err := BulkCallStats("ross_temperature", cols, out, status, opt)
	if err != nil {
		t.Fatal(err)
	}
	var sum, lo, hi float64
	var good, below uint64
	lo, hi = math.Inf(1), math.Inf(-1)
	for r, v := range out {
		if status[r] != 0 {
			continue
		}
		good++
		sum += v
		lo, hi = math.Min(lo, v), math.Max(hi, v)
		if v < 40 {
			below++
		}
	}
	if st.Summary.Count != good || st.Summary.Failed != 1 || !st.Summary.HasMin || st.Summary.Min != lo || st.Summary.Max != hi {
		t.Errorf("summary %+v", st.Summary)
	}
	if math.Abs(st.Summary.Mean-sum/float64(good)) > 1e-9 {
		t.Errorf("mean %g, want %g", st.Summary.Mean, sum/float64(good))
	}
	if len(st.Limits) != 1 || st.Limits[0].Below != below || st.Limits[0].Below+st.Limits[0].AtOrAbove != good {
		t.Errorf("limits %+v", st.Limits)
	}
	var n uint64 = st.Histogram.Below + st.Histogram.Above
	for _, c := range st.Histogram.Counts {
		n += c
	}
	if len(st.Histogram.Counts) != 4 || n != good {
		t.Errorf("histogram %+v", st.Histogram)
	}
}

// Given an options value that asks for nothing, when the statistics function runs, then the result matches the plain bulk call.
func TestBulkCallStatsNoStatistics(t *testing.T) {
	cols, rows := statsColumns()
	a, sa := make([]float64, rows), make([]int32, rows)
	b, sb := make([]float64, rows), make([]int32, rows)
	if err := BulkCall("ross_temperature", cols, a, sa); err != nil {
		t.Fatal(err)
	}
	if _, err := BulkCallStats("ross_temperature", cols, b, sb, &BulkStatsOptions{}); err != nil {
		t.Fatal(err)
	}
	for r := range a {
		if sa[r] != sb[r] || (a[r] != b[r] && !(math.IsNaN(a[r]) && math.IsNaN(b[r]))) {
			t.Fatalf("row %d differs", r)
		}
	}
}

// Given two halves of a column, when the statistics are merged, then they equal the statistics of the whole column.
func TestBulkStatsMerge(t *testing.T) {
	cols, rows := statsColumns()
	opt := func(first uint64) *BulkStatsOptions {
		return &BulkStatsOptions{Summary: true, Limits: []float64{40}, Histogram: &HistogramOptions{Low: 20, High: 60, Bins: 4}, FirstRow: first}
	}
	whole, err := BulkCallStats("ross_temperature", cols, make([]float64, rows), make([]int32, rows), opt(0))
	if err != nil {
		t.Fatal(err)
	}
	h := rows / 2
	part := func(from, to int) *BulkStats {
		c := [][]float64{cols[0][from:to], {20}, {45}}
		s, err := BulkCallStats("ross_temperature", c, make([]float64, to-from), make([]int32, to-from), opt(uint64(from)))
		if err != nil {
			t.Fatal(err)
		}
		return s
	}
	first := part(0, h)
	if err := MergeBulkStats(first, part(h, rows)); err != nil {
		t.Fatal(err)
	}
	w, m := whole.Summary, first.Summary
	if w.Count != m.Count || w.Failed != m.Failed || w.Min != m.Min || w.Max != m.Max || w.MinRow != m.MinRow ||
		math.Abs(w.Mean-m.Mean) > 1e-9 || math.Abs(w.StdDev-m.StdDev) > 1e-9 {
		t.Errorf("merged %+v, whole %+v", m, w)
	}
	if whole.Limits[0] != first.Limits[0] || whole.Histogram.Below != first.Histogram.Below {
		t.Errorf("limits or histogram differ")
	}
	for i := range whole.Histogram.Counts {
		if whole.Histogram.Counts[i] != first.Histogram.Counts[i] {
			t.Errorf("bin %d differs", i)
		}
	}
}
