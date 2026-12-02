package solar

import (
	"math"
	"testing"
)

func geoField(v string, g Geocentric) float64 {
	return map[string]float64{"heliocentric_longitude": g.HeliocentricLongitude, "heliocentric_latitude": g.HeliocentricLatitude, "radius_vector": g.RadiusVector, "nutation_longitude": g.NutationLongitude, "nutation_obliquity": g.NutationObliquity, "true_obliquity": g.TrueObliquity, "apparent_longitude": g.ApparentLongitude, "apparent_sidereal_time": g.ApparentSiderealTime, "right_ascension": g.RightAscension, "declination": g.Declination, "equation_of_time": g.EquationOfTime}[v]
}

func TestSpaGeocentricReplay(t *testing.T) {
	rows, errs, worst := replay(t, "../tests/fixtures/values.tsv", "spa_geocentric", func(v string, a []float64) (float64, error) {
		g, e := SpaGeocentric(a[0], a[1])
		return geoField(v, g), e
	})
	t.Logf("SpaGeocentric rows=%d errors=%d worst=%g", rows, errs, worst)
	geometryCheck(t, rows == 162 && errs == 8, "coverage", rows, errs)
}

func TestSpaGeocentricInvalidInputsAndCheckOrder(t *testing.T) {
	for _, c := range []struct {
		jd, dt float64
		field  string
	}{
		{990557, 0, "jd"},
		{3912881, 0, "jd"},
		{2451545, 8001, "delta_t"},
		{2451545, -8001, "delta_t"},
		{math.NaN(), 0, "jd"},
		{math.Inf(1), 0, "jd"},
		{2451545, math.NaN(), "delta_t"},
		{2451545, math.Inf(-1), "delta_t"},
		{math.NaN(), math.NaN(), "jd"},
	} {
		_, err := SpaGeocentric(c.jd, c.dt)
		geometryCheck(t, replayError("InvalidInput:"+c.field, err), c.field, err)
	}
}
