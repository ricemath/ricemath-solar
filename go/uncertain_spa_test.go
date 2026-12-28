package solar

import (
	"math"
	"testing"
)

func TestSpaGeocentricUncertainBitsAndGradient(t *testing.T) {
	jd, dt := 2451545.0, 64.0
	plain, err := SpaGeocentric(jd, dt)
	if err != nil {
		t.Fatal(err)
	}
	r, err := SpaGeocentricPropagate([]float64{jd, dt}, []float64{0.01, 1}, nil)
	if err != nil {
		t.Fatal(err)
	}
	if math.Float64bits(r.Declination.Value) != math.Float64bits(plain.Declination) || r.Declination.StdDev <= 0 {
		t.Fatalf("declination %v vs %v sd %v", r.Declination.Value, plain.Declination, r.Declination.StdDev)
	}
	// The gradient agrees with a central difference.
	h := 1e-4
	hi, callErr1 := SpaGeocentric(jd+h, dt)
	if callErr1 != nil {
		t.Fatal(callErr1)
	}
	lo, callErr2 := SpaGeocentric(jd-h, dt)
	if callErr2 != nil {
		t.Fatal(callErr2)
	}
	fd := (hi.Declination - lo.Declination) / (2 * h)
	if math.Abs(fd-r.Declination.Gradient[0]) > 1e-6*math.Max(1, math.Abs(fd)) {
		t.Fatalf("gradient %v, finite difference %v", r.Declination.Gradient[0], fd)
	}
	// A correlated case changes the variance of the equation of time.
	c := [][]float64{{1, 0.9}, {0.9, 1}}
	rc, err := SpaGeocentricPropagate([]float64{jd, dt}, []float64{0.01, 1}, c)
	if err != nil {
		t.Fatal(err)
	}
	if rc.EquationOfTime.StdDev == r.EquationOfTime.StdDev {
		t.Fatal("correlation had no effect")
	}
	u, err := SpaGeocentricU(Measured[float64]{jd, 0.01}, Measured[float64]{dt, 1})
	if err != nil || u.Declination.Err != nil {
		t.Fatalf("U: %v %v", err, u.Declination.Err)
	}
	// Near the wrap of the heliocentric longitude the output is unavailable (seam case).
	for d := 0.0; d < 400; d += 0.05 {
		g, err := SpaGeocentric(jd+d, dt)
		if err == nil && (g.HeliocentricLongitude < 0.01 || g.HeliocentricLongitude > 359.99) {
			s, err := SpaGeocentricPropagate([]float64{jd + d, dt}, []float64{0.5, 1}, nil)
			if err == nil && s.HeliocentricLongitude.Err == nil {
				t.Fatal("seam output should be unavailable")
			}
			return
		}
	}
}

func TestSunRiseTransitSetUncertain(t *testing.T) {
	site := &Site{39.74, -105.18, 1830, 820, 11, 0.5667}
	jd, dt := 2458849.5, 69.0
	plain, err := SunRiseTransitSet(jd, dt, site)
	if err != nil {
		t.Fatal(err)
	}
	v := []float64{jd, dt, site.Latitude, site.Longitude, site.Elevation, site.Pressure, site.Temperature, site.AtmosphericRefraction}
	u := []float64{0, 1, 0.01, 0.01, 10, 5, 1, 0.1}
	r, err := SunRiseTransitSetPropagate(v, u, nil)
	if err != nil {
		t.Fatal(err)
	}
	if math.Float64bits(r.Sunrise.Value) != math.Float64bits(plain.Sunrise) || r.Sunrise.StdDev <= 0 || len(r.Sunrise.Gradient) != 8 {
		t.Fatalf("sunrise %+v vs %v", r.Sunrise, plain.Sunrise)
	}
	h := 1e-6
	vp := append([]float64(nil), v...)
	vm := append([]float64(nil), v...)
	vp[2] += h
	vm[2] -= h
	a, callErr3 := SunRiseTransitSet(vp[0], vp[1], &Site{vp[2], vp[3], vp[4], vp[5], vp[6], vp[7]})
	if callErr3 != nil {
		t.Fatal(callErr3)
	}
	b, callErr4 := SunRiseTransitSet(vm[0], vm[1], &Site{vm[2], vm[3], vm[4], vm[5], vm[6], vm[7]})
	if callErr4 != nil {
		t.Fatal(callErr4)
	}
	fd := (a.Sunrise - b.Sunrise) / (2 * h)
	if math.Abs(fd-r.Sunrise.Gradient[2]) > 1e-4*math.Max(1, math.Abs(fd)) {
		t.Fatalf("gradient %v, finite difference %v", r.Sunrise.Gradient[2], fd)
	}
	c := make([][]float64, 8)
	for i := range c {
		c[i] = make([]float64, 8)
		c[i][i] = 1
	}
	c[2][3], c[3][2] = 0.8, 0.8
	rc, err := SunRiseTransitSetPropagate(v, u, c)
	if err != nil || rc.Sunrise.StdDev == r.Sunrise.StdDev {
		t.Fatalf("correlated: %v", err)
	}
	us, err := SunRiseTransitSetU(Exact(jd), Measured[float64]{dt, 1}, ExactSite(site))
	if err != nil || us.Transit.Err != nil {
		t.Fatalf("U: %v", err)
	}
}

func TestSunRiseTransitSetUncertainNearLimit(t *testing.T) {
	v := []float64{2458849.5, 69, 39.74, -105.18, 1830, 820, 11, 0.5667}
	u := []float64{0, 1, 0.01, 0.01, 10, 5, 1, 0.1}
	// Near-limit case: polar latitude gives an error or unavailable output, never a silent number.
	v[2] = 89.9
	if p, err := SunRiseTransitSetPropagate(v, u, nil); err == nil && p.Sunrise.Err == nil {
		if _, perr := SunRiseTransitSet(v[0], v[1], &Site{v[2], v[3], v[4], v[5], v[6], v[7]}); perr != nil {
			t.Fatal("uncertain form gave a value where the plain call fails")
		}
	}
}
