package solar

import (
	"math"
	"testing"
)

func topoInputs() (Geocentric, Site) {
	return Geocentric{RightAscension: 200, Declination: -9.9, RadiusVector: 0.9965}, Site{Latitude: 39.74, Longitude: -105.18, Elevation: 1830, Pressure: 820, Temperature: 11, AtmosphericRefraction: 0.5667}
}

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

func TestSpaTopocentricHorizonRefractionAndSeaLevelParallax(t *testing.T) {
	g, s := topoInputs()
	below, above := 0, 0
	for sidereal := 0; sidereal < 360; sidereal += 10 {
		g.ApparentSiderealTime = float64(sidereal)
		p, err := SpaTopocentric(&g, &s)
		if err != nil {
			t.Fatal(err)
		}
		if math.Abs(p.Zenith+p.Elevation-90) > 1e-12 || p.Azimuth < 0 || p.Azimuth >= 360 {
			t.Fatal(p)
		}
		correction := p.Elevation - p.ElevationUncorrected
		if p.ElevationUncorrected < -(0.26667 + s.AtmosphericRefraction) {
			if math.Float64bits(correction) != 0 {
				t.Fatal("cutoff")
			}
			below++
		} else {
			if correction < 0 {
				t.Fatal("refraction")
			}
			above++
		}
		sea := s
		sea.Elevation = 0
		p, err = SpaTopocentric(&g, &sea)
		if err != nil || math.Abs(p.Declination-g.Declination) >= 0.003 {
			t.Fatal("parallax", p, err)
		}
	}
	if below == 0 || above == 0 {
		t.Fatal("horizon coverage")
	}
}

func TestSpaTopocentricInputErrorNamesAndOrder(t *testing.T) {
	g, s := topoInputs()
	s.Pressure = 0
	s.Latitude = 90.5
	g.RadiusVector = 0
	g.Declination = 91
	g.RightAscension = math.NaN()
	for _, tc := range []struct {
		name string
		fix  func()
	}{
		{"right_ascension", func() { g.RightAscension = 200 }},
		{"declination", func() { g.Declination = -9.9 }},
		{"radius_vector", func() { g.RadiusVector = 0.9965; g.ApparentSiderealTime = math.Inf(1) }},
		{"apparent_sidereal_time", func() { g.ApparentSiderealTime = 0 }},
		{"latitude", func() { s.Latitude = 39.74 }},
		{"pressure", func() { s.Pressure = 820 }},
	} {
		_, err := SpaTopocentric(&g, &s)
		iamInvalid(t, err, tc.name)
		tc.fix()
	}
}
