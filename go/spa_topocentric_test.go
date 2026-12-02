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
	if rows != 379 || errs != 36 {
		t.Fatal("coverage")
	}
}

func topoInputs() (Geocentric, Site) {
	return Geocentric{RightAscension: 200, Declination: -9.9, RadiusVector: 0.9965}, Site{Latitude: 39.74, Longitude: -105.18, Elevation: 1830, Pressure: 820, Temperature: 11, AtmosphericRefraction: 0.5667}
}

func TestSpaTopocentricHorizonAndRefractionProperties(t *testing.T) {
	g, s := topoInputs()
	below, above := 0, 0
	for sidereal := 0; sidereal < 360; sidereal += 10 {
		g.ApparentSiderealTime = float64(sidereal)
		p, err := SpaTopocentric(&g, &s)
		if err != nil {
			t.Fatal(err)
		}
		if math.Abs(p.Zenith+p.Elevation-90) > 1e-12 || !(p.Azimuth >= 0 && p.Azimuth < 360) {
			t.Fatal(p)
		}
		correction := p.Elevation - p.ElevationUncorrected
		if p.ElevationUncorrected < -(0.26667 + s.AtmosphericRefraction) {
			if math.Float64bits(correction) != 0 {
				t.Fatal("refraction below cutoff", p)
			}
			below++
		} else {
			if !(correction >= 0) {
				t.Fatal("negative correction", p)
			}
			above++
		}
	}
	if below == 0 || above == 0 {
		t.Fatal("both sides of cutoff required")
	}
}

func TestSpaTopocentricSeaLevelParallaxIsSmall(t *testing.T) {
	g, s := topoInputs()
	s.Elevation = 0
	for sidereal := 0; sidereal < 360; sidereal += 10 {
		g.ApparentSiderealTime = float64(sidereal)
		p, err := SpaTopocentric(&g, &s)
		if err != nil || !(math.Abs(p.Declination-g.Declination) < 0.003) {
			t.Fatal(p, err)
		}
	}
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
		iamInvalid(t, err, names[i])
		*p = valid[i]
	}
	for i, p := range fields {
		for _, v := range []float64{math.NaN(), math.Inf(-1), math.Inf(1)} {
			*p = v
			_, err := SpaTopocentric(&g, &s)
			iamInvalid(t, err, names[i])
		}
		*p = valid[i]
	}
	for _, c := range []struct {
		field int
		value float64
	}{{1, 91}, {2, 0}, {4, 90.5}, {5, 181}, {6, -6500001}, {7, 0}, {7, 5001}, {8, -274}, {8, 6001}, {9, 6}} {
		*fields[c.field] = c.value
		_, err := SpaTopocentric(&g, &s)
		iamInvalid(t, err, names[c.field])
		*fields[c.field] = valid[c.field]
	}
	_, err := SpaTopocentric(nil, &s)
	iamInvalid(t, err, "geocentric")
	_, err = SpaTopocentric(&g, nil)
	iamInvalid(t, err, "site")
}
