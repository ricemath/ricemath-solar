//go:build cgo && ricemath_capi

package solarcgo

/*
#include <stdlib.h>
#include "ricemath_solar_bulk.h"
*/
import "C"

import (
	"errors"
	"sync/atomic"
	"unsafe"
)

const bulkMaxInputs = 8

var bulkCalls atomic.Int64

// BulkCalls returns the number of calls of rm_solar_bulk_call since the program started (for tests).
func BulkCalls() int64 { return bulkCalls.Load() }

// BulkCall runs the plain function name on every row of the columns with one call of the C
// function rm_solar_bulk_call; the loop over the rows is in the C library. An input column of
// length 1 is used for every row; any other input column has len(out) values. A bad row has NaN
// in out and a code that is not 0 in status: 1 invalid input, 2 no value, 3 other. It returns an
// error, and writes nothing, for an unknown name or a bad length. The slices are passed to C with
// no copy of the values.
func BulkCall(name string, inputs [][]float64, out []float64, status []int32) error {
	if len(inputs) > bulkMaxInputs || len(status) != len(out) {
		return errors.New("bulk call: too many inputs or a status slice of another length")
	}
	cname := C.CString(name)
	defer C.free(unsafe.Pointer(cname))
	var id C.uint32_t
	if code := C.rm_solar_bulk_function_id(cname, &id, nil); code != C.RM_SOLAR_OK {
		return errors.New("bulk call: unknown function " + name)
	}
	rows := len(out)
	if rows == 0 {
		return nil
	}
	// The pointer tables are in C memory: cgo does not allow a Go pointer in Go memory that is passed to C.
	// They live only during the call, and the values of the columns are not copied.
	size := C.size_t(unsafe.Sizeof(uintptr(0)))
	table := (*[2 * bulkMaxInputs + 1]*C.double)(C.malloc(size * (2*bulkMaxInputs + 1)))
	defer C.free(unsafe.Pointer(table))
	lengths := (*[bulkMaxInputs]C.uint64_t)(C.malloc(8 * bulkMaxInputs))
	defer C.free(unsafe.Pointer(lengths))
	for i := 0; i < bulkMaxInputs; i++ {
		table[i], lengths[i] = nil, 1
	}
	for i, c := range inputs {
		lengths[i] = C.uint64_t(len(c))
		if len(c) > 0 {
			table[i] = (*C.double)(unsafe.Pointer(&c[0]))
		}
	}
	table[bulkMaxInputs] = (*C.double)(unsafe.Pointer(&out[0]))
	bulkCalls.Add(1)
	code := C.rm_solar_bulk_call(id, C.uint64_t(rows), (**C.double)(unsafe.Pointer(&table[0])),
		(*C.uint64_t)(unsafe.Pointer(lengths)), (**C.double)(unsafe.Pointer(&table[bulkMaxInputs])),
		(*C.int32_t)(unsafe.Pointer(&status[0])), nil)
	if code != C.RM_SOLAR_OK {
		return errors.New("bulk call: the C library refused the call")
	}
	return nil
}
