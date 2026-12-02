package solar

import (
	"testing"
)

func TestSpaTopocentricReplay(t *testing.T) {
	rows, errs, worst := replay(t, "../tests/fixtures/values.tsv", "spa_topocentric", func(v string, a []float64) (float64, error) {
		g := Geocentric{RightAscension: a[0], Declination: a[1], RadiusVector: a[2], ApparentSiderealTime: a[3]}
		s := Site{Latitude: a[4], Longitude: a[5], Elevation: a[6], Pressure: a[7], Temperature: a[8], AtmosphericRefraction: a[9]}
		p, e := SpaTopocentric(&g, &s)
		return map[string]float64{"hour_angle": p.HourAngle, "right_ascension": p.RightAscension, "declination": p.Declination, "elevation_uncorrected": p.ElevationUncorrected, "elevation": p.Elevation, "zenith": p.Zenith, "azimuth": p.Azimuth}[v], e
	})
	t.Logf("SpaTopocentric rows=%d errors=%d worst=%g", rows, errs, worst)
	if rows != 379 || errs != 36 {
		t.Fatal("coverage")
	}
}

