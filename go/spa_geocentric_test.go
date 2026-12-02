package solar

import (
	"math"
	"testing"
)

func TestSpaGeocentricReplay(t *testing.T) {
	rows, errs, worst := replay(t, "../tests/fixtures/values.tsv", "spa_geocentric", func(v string, a []float64) (float64, error) {
		g, e := SpaGeocentric(a[0], a[1])
		return map[string]float64{"heliocentric_longitude": g.HeliocentricLongitude, "heliocentric_latitude": g.HeliocentricLatitude, "radius_vector": g.RadiusVector, "nutation_longitude": g.NutationLongitude, "nutation_obliquity": g.NutationObliquity, "true_obliquity": g.TrueObliquity, "apparent_longitude": g.ApparentLongitude, "apparent_sidereal_time": g.ApparentSiderealTime, "right_ascension": g.RightAscension, "declination": g.Declination, "equation_of_time": g.EquationOfTime}[v], e
	})
	t.Logf("SpaGeocentric rows=%d errors=%d worst=%g", rows, errs, worst)
	geometryCheck(t, rows == 162 && errs == 8, "coverage", rows, errs)
}

func TestSpaGeocentricInvalidInputsAndCheckOrder(t *testing.T) {
	_, err := SpaGeocentric(math.NaN(), math.NaN())
	geometryCheck(t, replayError("InvalidInput:jd", err), err)
}
