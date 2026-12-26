//go:build cgo && ricemath_capi

package solarcgo

/*
#include <stdlib.h>
#include <string.h>
#include "ricemath_solar_bulk.h"
*/
import "C"

import (
	"errors"
	"unsafe"
)

// Parts of the statistics; they are the bits of the C structure.
const (
	partSummary   = 1
	partLimits    = 2
	partHistogram = 4
	partGroups    = 8
)

// HistogramOptions asks for a histogram of Bins equal bins between Low and High.
type HistogramOptions struct {
	Low, High float64
	Bins      uint64
}

// BulkStatsOptions says which statistics BulkCallStats calculates. The zero value asks for none.
type BulkStatsOptions struct {
	// Summary asks for count, failed rows, mean, standard deviation, smallest and largest value.
	Summary bool
	// Limits asks for the rows below and at or above each limit.
	Limits []float64
	// Histogram, when not nil, asks for a histogram.
	Histogram *HistogramOptions
	// Groups is the number of groups; GroupIDs has one group number for each row of the call.
	Groups   uint64
	GroupIDs []uint32
	// FirstRow is the number of the first row of the call in the whole table.
	FirstRow uint64
}

// Summary holds the statistics of one set of results. A failed row is counted and left out.
type Summary struct {
	Count, Failed  uint64
	Mean, StdDev   float64
	HasMin, HasMax bool
	MinRow, MaxRow uint64
	Min, Max       float64
	state          [13]uint64 // state_valid and the 12 words of the C library; used by merge only
}

// LimitCount is the number of results below a limit and at or above it.
type LimitCount struct {
	Limit            float64
	Below, AtOrAbove uint64
}

// HistogramCounts is the histogram of a call.
type HistogramCounts struct {
	Low, High    float64
	Counts       []uint64
	Below, Above uint64
}

// BulkStats is the result of BulkCallStats. The statistics describe the results of the formula, not
// the uncertainty of the inputs. A percentile from the histogram is a range between two bin edges.
type BulkStats struct {
	Summary   Summary
	Limits    []LimitCount
	Histogram HistogramCounts
	Groups    []Summary
	parts     uint32
	firstRow  uint64
}

func summaryFromC(c *C.rm_solar_summary) Summary {
	s := Summary{
		Count: uint64(c.count), Failed: uint64(c.failed), Mean: float64(c.mean), StdDev: float64(c.std_dev),
		HasMin: c.has_min != 0, HasMax: c.has_max != 0, MinRow: uint64(c.min_row), Min: float64(c.min),
		MaxRow: uint64(c.max_row), Max: float64(c.max),
	}
	s.state[0] = uint64(c.state_valid)
	for i := 0; i < 12; i++ {
		s.state[1+i] = uint64(c.state[i])
	}
	return s
}

func summaryToC(s *Summary, c *C.rm_solar_summary) {
	c.count, c.failed, c.mean, c.std_dev = C.uint64_t(s.Count), C.uint64_t(s.Failed), C.double(s.Mean), C.double(s.StdDev)
	c.has_min, c.has_max = 0, 0
	if s.HasMin {
		c.has_min = 1
	}
	if s.HasMax {
		c.has_max = 1
	}
	c.min_row, c.min, c.max_row, c.max = C.uint64_t(s.MinRow), C.double(s.Min), C.uint64_t(s.MaxRow), C.double(s.Max)
	c.state_valid = C.uint64_t(s.state[0])
	for i := 0; i < 12; i++ {
		c.state[i] = C.uint64_t(s.state[1+i])
	}
}

// cStats is a rm_solar_bulk_stats in C memory with its arrays; free releases all of it.
type cStats struct {
	s      *C.rm_solar_bulk_stats
	counts []unsafe.Pointer
}

func (c *cStats) alloc(n uintptr) unsafe.Pointer {
	if n == 0 {
		return nil
	}
	p := C.calloc(1, C.size_t(n))
	c.counts = append(c.counts, p)
	return p
}

func (c *cStats) free() {
	for _, p := range c.counts {
		C.free(p)
	}
	C.free(unsafe.Pointer(c.s))
}

// newCStats builds the C structure for the parts, shapes and first row.
func newCStats(parts uint32, firstRow uint64, limits []float64, h *HistogramOptions, groups uint64, ids []uint32) *cStats {
	c := &cStats{s: (*C.rm_solar_bulk_stats)(C.calloc(1, C.size_t(unsafe.Sizeof(C.rm_solar_bulk_stats{}))))}
	c.s.size, c.s.first_row, c.s.parts = C.uint64_t(unsafe.Sizeof(C.rm_solar_bulk_stats{})), C.uint64_t(firstRow), C.uint32_t(parts)
	if parts&partLimits != 0 {
		c.s.limit_count = C.uint64_t(len(limits))
		if p := c.alloc(uintptr(len(limits)) * unsafe.Sizeof(C.rm_solar_limit{})); p != nil {
			c.s.limits = (*C.rm_solar_limit)(p)
			for i, l := range limits {
				(*C.rm_solar_limit)(unsafe.Add(p, uintptr(i)*unsafe.Sizeof(C.rm_solar_limit{}))).limit = C.double(l)
			}
		}
	}
	if parts&partHistogram != 0 && h != nil {
		c.s.histogram.low, c.s.histogram.high, c.s.histogram.bins = C.double(h.Low), C.double(h.High), C.uint64_t(h.Bins)
		c.s.histogram.counts = (*C.uint64_t)(c.alloc(uintptr(h.Bins) * 8))
	}
	if parts&partGroups != 0 {
		c.s.group_count = C.uint64_t(groups)
		c.s.groups = (*C.rm_solar_summary)(c.alloc(uintptr(groups) * unsafe.Sizeof(C.rm_solar_summary{})))
		c.s.id_count = C.uint64_t(len(ids))
		if p := c.alloc(uintptr(len(ids)) * 4); p != nil {
			copy(unsafe.Slice((*uint32)(p), len(ids)), ids)
			c.s.group_ids = (*C.uint32_t)(p)
		}
	}
	return c
}

// read copies the C structure to Go values.
func (c *cStats) read() *BulkStats {
	r := &BulkStats{parts: uint32(c.s.parts), firstRow: uint64(c.s.first_row)}
	r.Summary = summaryFromC(&c.s.summary)
	for i := uint64(0); i < uint64(c.s.limit_count); i++ {
		l := (*C.rm_solar_limit)(unsafe.Add(unsafe.Pointer(c.s.limits), uintptr(i)*unsafe.Sizeof(C.rm_solar_limit{})))
		r.Limits = append(r.Limits, LimitCount{float64(l.limit), uint64(l.below), uint64(l.at_or_above)})
	}
	h := &c.s.histogram
	r.Histogram = HistogramCounts{Low: float64(h.low), High: float64(h.high), Below: uint64(h.below), Above: uint64(h.above)}
	if h.bins > 0 {
		r.Histogram.Counts = append([]uint64(nil), unsafe.Slice((*uint64)(unsafe.Pointer(h.counts)), int(h.bins))...)
	}
	for i := uint64(0); i < uint64(c.s.group_count); i++ {
		r.Groups = append(r.Groups, summaryFromC((*C.rm_solar_summary)(unsafe.Add(unsafe.Pointer(c.s.groups), uintptr(i)*unsafe.Sizeof(C.rm_solar_summary{})))))
	}
	return r
}

// BulkCallStats is BulkCall (which does not change) with statistics of the results, calculated by the
// C library in the same pass. With a nil options value, or one that asks for nothing, the result
// is the result of BulkCall and the returned statistics are empty.
func BulkCallStats(name string, inputs [][]float64, out []float64, status []int32, opt *BulkStatsOptions) (*BulkStats, error) {
	if opt == nil {
		opt = &BulkStatsOptions{}
	}
	parts := opt.parts()
	if parts == 0 {
		if err := BulkCall(name, inputs, out, status); err != nil {
			return nil, err
		}
		return &BulkStats{firstRow: opt.FirstRow}, nil
	}
	if len(inputs) > bulkMaxInputs || len(status) != len(out) || len(out) == 0 {
		return nil, errors.New("bulk call: too many inputs, an empty call or a status slice of another length")
	}
	cname := C.CString(name)
	defer C.free(unsafe.Pointer(cname))
	var id C.uint32_t
	if C.rm_solar_bulk_function_id(cname, &id, nil) != C.RM_SOLAR_OK {
		return nil, errors.New("bulk call: unknown function " + name)
	}
	st := newCStats(parts, opt.FirstRow, opt.Limits, opt.Histogram, opt.Groups, opt.GroupIDs)
	defer st.free()
	rows := len(out)
	table, lengths, release := bulkTables(inputs, out)
	defer release()
	bulkCalls.Add(1)
	code := C.rm_solar_bulk_call_stats(id, C.uint64_t(rows), (**C.double)(unsafe.Pointer(&table[0])),
		(*C.uint64_t)(unsafe.Pointer(lengths)), (**C.double)(unsafe.Pointer(&table[bulkMaxInputs])),
		(*C.int32_t)(unsafe.Pointer(&status[0])), st.s, nil)
	if code != C.RM_SOLAR_OK {
		return nil, errors.New("bulk call: the C library refused the call")
	}
	return st.read(), nil
}

func (o *BulkStatsOptions) parts() uint32 {
	var parts uint32
	if o.Summary {
		parts |= partSummary
	}
	if len(o.Limits) > 0 {
		parts |= partLimits
	}
	if o.Histogram != nil {
		parts |= partHistogram
	}
	if o.Groups > 0 {
		parts |= partGroups
	}
	return parts
}

// bulkTables builds the C pointer tables of a call; release frees them.
func bulkTables(inputs [][]float64, out []float64) (*[2*bulkMaxInputs + 1]*C.double, *[bulkMaxInputs]C.uint64_t, func()) {
	size := C.size_t(unsafe.Sizeof(uintptr(0)))
	table := (*[2*bulkMaxInputs + 1]*C.double)(C.malloc(size * (2*bulkMaxInputs + 1)))
	lengths := (*[bulkMaxInputs]C.uint64_t)(C.malloc(8 * bulkMaxInputs))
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
	return table, lengths, func() {
		C.free(unsafe.Pointer(table))
		C.free(unsafe.Pointer(lengths))
	}
}

// MergeBulkStats adds src to dst with the C library; the result is the statistics of the joined
// rows. Both need the same parts, limits, bins, edges and group count; else it returns an error and
// dst does not change.
func MergeBulkStats(dst, src *BulkStats) error {
	a, b := dst.toC(), src.toC()
	defer a.free()
	defer b.free()
	if C.rm_solar_bulk_stats_merge(a.s, b.s, nil) != C.RM_SOLAR_OK {
		return errors.New("bulk merge: the statistics have another shape")
	}
	*dst = *a.read()
	return nil
}

func (r *BulkStats) toC() *cStats {
	limits := make([]float64, len(r.Limits))
	for i, l := range r.Limits {
		limits[i] = l.Limit
	}
	var h *HistogramOptions
	if r.parts&partHistogram != 0 {
		h = &HistogramOptions{r.Histogram.Low, r.Histogram.High, uint64(len(r.Histogram.Counts))}
	}
	c := newCStats(r.parts, r.firstRow, limits, h, uint64(len(r.Groups)), nil)
	summaryToC(&r.Summary, &c.s.summary)
	for i := range r.Limits {
		l := (*C.rm_solar_limit)(unsafe.Add(unsafe.Pointer(c.s.limits), uintptr(i)*unsafe.Sizeof(C.rm_solar_limit{})))
		l.below, l.at_or_above = C.uint64_t(r.Limits[i].Below), C.uint64_t(r.Limits[i].AtOrAbove)
	}
	if h != nil {
		c.s.histogram.below, c.s.histogram.above = C.uint64_t(r.Histogram.Below), C.uint64_t(r.Histogram.Above)
		copy(unsafe.Slice((*uint64)(unsafe.Pointer(c.s.histogram.counts)), len(r.Histogram.Counts)), r.Histogram.Counts)
	}
	for i := range r.Groups {
		summaryToC(&r.Groups[i], (*C.rm_solar_summary)(unsafe.Add(unsafe.Pointer(c.s.groups), uintptr(i)*unsafe.Sizeof(C.rm_solar_summary{}))))
	}
	return c
}
