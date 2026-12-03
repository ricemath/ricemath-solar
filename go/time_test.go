package solar

import (
	"fmt"
	"math"
	"testing"
)

func TestJulianDayReplay(t *testing.T) {
	for _, c := range []struct {
		name      string
		rows, bad int
		f         func(string, []float64) (float64, error)
	}{
		{"julian_day", 36, 8, func(v string, a []float64) (float64, error) {
			var y int32
			var m uint32
			if _, e := fmt.Sscanf(v, "%d/%d", &y, &m); e != nil {
				t.Fatal(e)
			}
			return JulianDay(y, m, a[0])
		}},
		{"unix_to_julian_day", 10, 2, func(_ string, a []float64) (float64, error) { return UnixToJulianDay(a[0]) }},
	} {
		r, e, w := replay(t, "../tests/fixtures/values.tsv", c.name, c.f)
		t.Logf("%s rows=%d errors=%d worst=%g", c.name, r, e, w)
		geometryCheck(t, r == c.rows && e == c.bad, r, e)
	}
}

func TestJulianDayCalendarProperties(t *testing.T) {
	for _, c := range []struct {
		y1, y2 int32
		m1, m2 uint32
		d1, d2 float64
	}{{2024, 2024, 2, 3, 29, 1}, {2023, 2023, 2, 3, 28, 1}, {1999, 2000, 12, 1, 31, 1}, {1582, 1582, 10, 10, 4, 15}, {1500, 1500, 2, 3, 29, 1}, {-1, 0, 12, 1, 31, 1}} {
		a, e := JulianDay(c.y1, c.m1, c.d1)
		b, f := JulianDay(c.y2, c.m2, c.d2)
		geometryCheck(t, e == nil && f == nil && b-a == 1, c, a, b, e, f)
	}
	a, e := JulianDay(1700, 2, 29)
	b, f := JulianDay(1700, 3, 1)
	geometryCheck(t, e == nil && f == nil && a == b, a, b)
	for _, c := range []struct {
		s float64
		y int32
		d float64
	}{{0, 1970, 1}, {946728000, 2000, 1.5}} {
		a, e := UnixToJulianDay(c.s)
		b, f := JulianDay(c.y, 1, c.d)
		geometryCheck(t, e == nil && f == nil && a == b, a, b, e, f)
	}
	for _, c := range []struct {
		y    int32
		m    uint32
		d    float64
		name string
	}{{-2001, 0, math.NaN(), "year"}, {6001, 1, 1, "year"}, {2000, 0, 1, "month"}, {2000, ^uint32(0), 1, "month"}, {2000, 1, 32, "day"}, {2000, 1, math.NaN(), "day"}} {
		_, e := JulianDay(c.y, c.m, c.d)
		geometryCheck(t, replayError("InvalidInput:"+c.name, e), e)
	}
	_, e = UnixToJulianDay(math.NaN())
	geometryCheck(t, replayError("InvalidInput:seconds", e), e)
}
