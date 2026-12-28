package solar

import (
	"errors"
	"math"
	"testing"

	"ricemath.com/solar/internal/fixture"
)

// bulkFixtureRows gathers the f64 reference rows of one function: the columns, the plain results and errors.
func bulkFixtureRows(t *testing.T, table *fixture.Table, b *bulkFunction) (cols [][]float64) {
	t.Helper()
	cols = make([][]float64, b.inputs)
	for _, row := range table.Rows {
		field := rowField(table, row)
		if field("function") != b.name || field("variant") != "-" {
			continue
		}
		a := args[float64](table, row)
		if len(a) != b.inputs {
			t.Fatalf("%s: %d inputs in the fixture, %d in the table", b.name, len(a), b.inputs)
		}
		for i := range a {
			cols[i] = append(cols[i], a[i])
		}
	}
	return cols
}

// Given the reference rows (the error rows are the bad rows), when the bulk call runs, then each good
// row equals the plain call and each bad row has NaN and the code of its error.
func TestBulkCallReplaysReferenceRows(t *testing.T) {
	table, err := fixture.Read("testdata/fixtures/values.tsv")
	if err != nil {
		t.Fatal(err)
	}
	bad, replayed := 0, 0
	for i := range bulkTable {
		b := &bulkTable[i]
		cols := bulkFixtureRows(t, table, b)
		rows := len(cols[0])
		if rows == 0 {
			t.Logf("%s: no reference rows in the f64 fixture", b.name)
			continue
		}
		replayed++
		out, status := make([]float64, rows), make([]int32, rows)
		if err := BulkCall(b.name, cols, out, status); err != nil {
			t.Fatalf("%s: %v", b.name, err)
		}
		var x [bulkMaxInputs]float64
		for r := 0; r < rows; r++ {
			for k := range cols {
				x[k] = cols[k][r]
			}
			want, werr := b.call(&x)
			code := BulkOK
			switch {
			case errors.Is(werr, ErrInvalidInput):
				code = BulkInvalidInput
			case errors.Is(werr, ErrNoValue):
				code = BulkNoValue
			}
			if status[r] != code {
				t.Errorf("%s row %d: status %d, want %d", b.name, r, status[r], code)
			}
			if code == BulkOK && math.Float64bits(out[r]) != math.Float64bits(want) {
				t.Errorf("%s row %d: %g, want %g", b.name, r, out[r], want)
			}
			if code != BulkOK {
				bad++
				if !math.IsNaN(out[r]) {
					t.Errorf("%s row %d: bad row is %g, want NaN", b.name, r, out[r])
				}
			}
		}
	}
	if replayed < 15 {
		t.Errorf("only %d functions have reference rows", replayed)
	}
	if bad == 0 {
		t.Error("the reference rows have no bad row")
	}
}

// Given a good row between bad rows, when the call runs, then the bad rows are marked and the good row is kept.
func TestBulkCallBadRow(t *testing.T) {
	ghi := []float64{800, -1, 400}
	out, status := make([]float64, 3), []int32{9, 9, 9}
	if err := BulkCall("ross_temperature", [][]float64{ghi, {20}, {45}}, out, status); err != nil {
		t.Fatal(err)
	}
	want, callErr1 := RossTemperature(400.0, 20.0, 45.0)
	if callErr1 != nil {
		t.Fatal(callErr1)
	}
	if status[0] != 0 || status[1] != BulkInvalidInput || status[2] != 0 || !math.IsNaN(out[1]) || out[2] != want {
		t.Errorf("status %v out %v", status, out)
	}
}

// Given an input column of one value, when the call runs, then the value is used for every row, as in the
// Rust, C and Python bulk calls.
func TestBulkCallConstantInput(t *testing.T) {
	ghi := []float64{800, 600, 400}
	a, b := make([]float64, 3), make([]float64, 3)
	status := make([]int32, 3)
	if err := BulkCall("ross_temperature", [][]float64{ghi, {20}, {45}}, a, status); err != nil {
		t.Fatal(err)
	}
	if err := BulkCall("ross_temperature", [][]float64{ghi, {20, 20, 20}, {45, 45, 45}}, b, status); err != nil {
		t.Fatal(err)
	}
	for r := range a {
		if a[r] != b[r] {
			t.Errorf("row %d: %g and %g", r, a[r], b[r])
		}
	}
}

// Given wrong arguments, when the call runs, then it fails with ErrBulkCall and writes nothing.
func TestBulkCallArgumentErrors(t *testing.T) {
	out, status := []float64{7, 7}, []int32{7, 7}
	col := []float64{1, 2}
	for name, c := range map[string][][]float64{"nope": {col}, "ross_temperature": {col, col}} {
		if err := BulkCall(name, c, out, status); !errors.Is(err, ErrBulkCall) {
			t.Errorf("%s: %v", name, err)
		}
	}
	if err := BulkCall("ross_temperature", [][]float64{col, {1, 2, 3}, {1}}, out, status); !errors.Is(err, ErrBulkCall) {
		t.Errorf("length: %v", err)
	}
	if err := BulkCall("ross_temperature", [][]float64{col, {1}, {1}}, out, status[:1]); !errors.Is(err, ErrBulkCall) {
		t.Errorf("status: %v", err)
	}
	if out[0] != 7 || status[1] != 7 {
		t.Error("a failed call wrote output")
	}
}
