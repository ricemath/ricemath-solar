package solar

import (
	"errors"
	"math"
)

// Row status codes of a bulk call; they are the codes of the Rust, C and Python bulk calls.
const (
	// BulkOK means the row has a value.
	BulkOK int32 = 0
	// BulkInvalidInput means an input of the row is not valid.
	BulkInvalidInput int32 = 1
	// BulkNoValue means the inputs are valid but there is no value.
	BulkNoValue int32 = 2
	// BulkOther means any other kind of error.
	BulkOther int32 = 3
)

const bulkMaxInputs = 8

type bulkFunction struct {
	name   string
	inputs int
	call   func(x *[bulkMaxInputs]float64) (float64, error)
}

// ErrBulkCall identifies a bulk call with an unknown function name or a bad column length.
var ErrBulkCall = errors.New("bulk call")

// BulkFunctions returns the number of functions that BulkCall knows.
func BulkFunctions() int { return len(bulkTable) }

// BulkCall runs the plain function name on every row of the columns with one call. Each row is the
// plain function of the same name, in float64. An input column of length 1 is used for every row;
// any other input column has len(out) values. A bad row has NaN in out and a code that is not 0 in
// status: 1 invalid input, 2 no value, 3 other. A bad row does not stop the call. It returns an
// error that wraps ErrBulkCall, and writes nothing, for an unknown name, a wrong number of
// columns, a column of another length or a status slice that is not as long as out.
func BulkCall(name string, inputs [][]float64, out []float64, status []int32) error {
	var f *bulkFunction
	for i := range bulkTable {
		if bulkTable[i].name == name {
			f = &bulkTable[i]
			break
		}
	}
	rows := len(out)
	switch {
	case f == nil:
		return errors.Join(ErrBulkCall, errors.New("unknown function "+name))
	case len(inputs) != f.inputs:
		return errors.Join(ErrBulkCall, errors.New("wrong number of input columns"))
	case len(status) != rows:
		return errors.Join(ErrBulkCall, errors.New("status length is not the number of rows"))
	}
	for _, c := range inputs {
		if len(c) != rows && len(c) != 1 {
			return errors.Join(ErrBulkCall, errors.New("input column length is not the number of rows"))
		}
	}
	var x [bulkMaxInputs]float64
	for r := 0; r < rows; r++ {
		for i, c := range inputs {
			if len(c) == 1 {
				x[i] = c[0]
			} else {
				x[i] = c[r]
			}
		}
		v, err := f.call(&x)
		switch {
		case err == nil:
			out[r], status[r] = v, BulkOK
		case errors.Is(err, ErrInvalidInput):
			out[r], status[r] = math.NaN(), BulkInvalidInput
		case errors.Is(err, ErrNoValue):
			out[r], status[r] = math.NaN(), BulkNoValue
		default:
			out[r], status[r] = math.NaN(), BulkOther
		}
	}
	return nil
}
