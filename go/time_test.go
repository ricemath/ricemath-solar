package solar

import (
	"strings"
	"testing"
)

func TestJulianDayReplay(t *testing.T) {
	for name, eval := range map[string]func(string, []float64) (float64, error){
		"julian_day": func(v string, a []float64) (float64, error) {
			date := strings.Split(v, "/")
			return JulianDay(int32(num(date[0])), uint32(num(date[1])), a[0])
		},
		"unix_to_julian_day": func(_ string, a []float64) (float64, error) { return UnixToJulianDay(a[0]) },
	} {
		r, e, w := replay(t, "../tests/fixtures/values.tsv", name, eval)
		t.Logf("%s rows=%d errors=%d worst=%g", name, r, e, w)
		geometryCheck(t, [2]int{r, e} == map[string][2]int{"julian_day": {36, 8}, "unix_to_julian_day": {10, 2}}[name], r, e)
	}
}
