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
	if rows != 162 || errs != 8 {
		t.Fatal("coverage")
	}
}

func TestSpaGeocentricYearlyPhysicalBounds(t *testing.T) {
	// Given a year, when sampled every five days, then physical bounds hold.
	for day := 0; day <= 365; day += 5 {
		g, err := SpaGeocentric(2451544.5+float64(day), 64)
		if err != nil {
			t.Fatal(err)
		}
		for _, angle := range []float64{g.HeliocentricLongitude, g.ApparentLongitude, g.ApparentSiderealTime, g.RightAscension} {
			if !(angle >= 0 && angle < 360) {
				t.Fatalf("day=%d angle=%g", day, angle)
			}
		}
		if !(math.Abs(g.Declination) <= g.TrueObliquity && g.RadiusVector > 0.98 && g.RadiusVector < 1.02 && math.Abs(g.EquationOfTime) <= 17) {
			t.Fatalf("day=%d: %+v", day, g)
		}
	}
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
		iamInvalid(t, err, c.field)
	}
}

func TestSpaGeocentricJ2000AndClosedInputEndpoints(t *testing.T) {
	g, err := SpaGeocentric(2451545, 64)
	if err != nil || !(g.Declination >= -23.1 && g.Declination < -22.9 && g.EquationOfTime >= -3.5 && g.EquationOfTime < -2.9) {
		t.Fatal(g, err)
	}
	for _, jd := range []float64{990557.5, 3912880.5} {
		for _, dt := range []float64{-8000, 8000} {
			g, err := SpaGeocentric(jd, dt)
			if err != nil || !isFinite(g.Declination) || !isFinite(g.EquationOfTime) {
				t.Fatal(g, err)
			}
		}
	}
}
