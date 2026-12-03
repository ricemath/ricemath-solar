package solar

import (
	"fmt"
	"testing"
)

func TestJulianDayReplay(t *testing.T) {
	for _, c := range []struct {
		name      string
		rows, bad int
		f         func(string, []float64) (float64, error)
	}{
		{"julian_day", 36, 8, func(v string, a []float64) (float64, error) {
			y, m := int32(0), uint32(0)
			_, err := fmt.Sscanf(v, "%d/%d", &y, &m)
			geometryCheck(t, err == nil, err)
			return JulianDay(y, m, a[0])
		}},
		{"unix_to_julian_day", 10, 2, func(_ string, a []float64) (float64, error) { return UnixToJulianDay(a[0]) }},
	} {
		r, e, w := replay(t, "../tests/fixtures/values.tsv", c.name, c.f)
		t.Logf("%s rows=%d errors=%d worst=%g", c.name, r, e, w)
		geometryCheck(t, r == c.rows && e == c.bad, r, e)
	}
}
