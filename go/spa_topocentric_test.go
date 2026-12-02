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

func topoInputs() (Geocentric, Site) {
	return Geocentric{RightAscension: 200, Declination: -9.9, RadiusVector: 0.9965}, Site{Latitude: 39.74, Longitude: -105.18, Elevation: 1830, Pressure: 820, Temperature: 11, AtmosphericRefraction: 0.5667}
}

func TestSpaTopocentricInputErrorNamesAndOrder(t *testing.T) {
	g, s := topoInputs()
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
	for i, p := range fields {
		for _, v := range []float64{math.NaN(), math.Inf(-1), math.Inf(1)} {
			*p = v
			_, err := SpaTopocentric(&g, &s)
			geometryCheck(t, replayError("InvalidInput:"+names[i], err), err)
		}
		*p = valid[i]
	}
	for _, c := range []struct {
		field int
		value float64
	}{{1, 91}, {2, 0}, {4, 90.5}, {5, 181}, {6, -6500001}, {7, 0}, {7, 5001}, {8, -274}, {8, 6001}, {9, 6}} {
		*fields[c.field] = c.value
		_, err := SpaTopocentric(&g, &s)
		geometryCheck(t, replayError("InvalidInput:"+names[c.field], err), err)
		*fields[c.field] = valid[c.field]
	}
	_, err := SpaTopocentric(nil, &s)
	geometryCheck(t, replayError("InvalidInput:"+"geocentric", err), err)
	_, err = SpaTopocentric(&g, nil)
	geometryCheck(t, replayError("InvalidInput:"+"site", err), err)
}
