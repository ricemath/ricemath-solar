package solar

import (
	"math"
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
	geometryCheck(t, rows == 379 && errs == 36, "coverage", rows, errs)
}

func TestSpaTopocentricInputErrorNamesAndOrder(t *testing.T) {
	g := Geocentric{RightAscension: 200, Declination: -9.9, RadiusVector: 0.9965}
	s := Site{Latitude: 39.74, Longitude: -105.18, Elevation: 1830, Pressure: 820, Temperature: 11, AtmosphericRefraction: 0.5667}
	fields := []*float64{&g.RightAscension, &g.Declination, &g.RadiusVector, &g.ApparentSiderealTime, &s.Latitude, &s.Longitude, &s.Elevation, &s.Pressure, &s.Temperature, &s.AtmosphericRefraction}
	names := []string{"right_ascension", "declination", "radius_vector", "apparent_sidereal_time", "latitude", "longitude", "elevation", "pressure", "temperature", "atmospheric_refraction"}
	valid := make([]float64, len(fields))
	for i, p := range fields {
		valid[i] = *p
		*p = math.NaN()
	}
	for i, p := range fields {
		_, err := SpaTopocentric(&g, &s)
		geometryCheck(t, replayError("InvalidInput:"+names[i], err), err)
		*p = valid[i]
	}
	_, err := SpaTopocentric(nil, &s)
	geometryCheck(t, replayError("InvalidInput:geocentric", err), err)
	_, err = SpaTopocentric(&g, nil)
	geometryCheck(t, replayError("InvalidInput:site", err), err)
}
