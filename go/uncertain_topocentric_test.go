package solar

import (
	"math"
	"testing"
)

func TestSpaTopocentricUncertainBitsAndGradient(t *testing.T) {
	site := &Site{39.74, -105.18, 1830, 820, 11, 0.5667}
	g := &Geocentric{RightAscension: 202, Declination: -9.3, RadiusVector: 0.996, ApparentSiderealTime: 318}
	plain, err := SpaTopocentric(g, site)
	if err != nil {
		t.Fatal(err)
	}
	v := []float64{202, -9.3, 0.996, 318, site.Latitude, site.Longitude, site.Elevation, site.Pressure, site.Temperature, site.AtmosphericRefraction}
	u := []float64{0.01, 0, 0, 0, 0.01, 0.01, 0, 0, 0, 0}
	r, err := SpaTopocentricPropagate(v, u, nil)
	if err != nil {
		t.Fatal(err)
	}
	if math.Float64bits(r.Zenith.Value) != math.Float64bits(plain.Zenith) || r.Zenith.StdDev <= 0 || len(r.Zenith.Gradient) != 10 {
		t.Fatalf("zenith %+v vs %v", r.Zenith, plain.Zenith)
	}
	h := 1e-6
	for _, k := range []int{0, 4} {
		vp := append([]float64(nil), v...)
		vm := append([]float64(nil), v...)
		vp[k] += h
		vm[k] -= h
		call := func(x []float64) Topocentric {
			o, callErr1 := SpaTopocentric(&Geocentric{RightAscension: x[0], Declination: x[1], RadiusVector: x[2], ApparentSiderealTime: x[3]}, &Site{x[4], x[5], x[6], x[7], x[8], x[9]})
			if callErr1 != nil {
				t.Fatal(callErr1)
			}
			return o
		}
		fd := (call(vp).Zenith - call(vm).Zenith) / (2 * h)
		if math.Abs(fd-r.Zenith.Gradient[k]) > 1e-5*math.Max(1, math.Abs(fd)) {
			t.Fatalf("input %d: gradient %v, finite difference %v", k, r.Zenith.Gradient[k], fd)
		}
	}
	m, err := SpaTopocentricU(Measured[float64]{202, 0.01}, Exact(-9.3), Exact(0.996), Exact(318.0), ExactSite(site))
	if err != nil || m.Zenith.Err != nil {
		t.Fatalf("U: %v %v", err, m.Zenith.Err)
	}
	if _, err := SpaTopocentricPropagate(v[:9], u[:9], nil); err == nil {
		t.Fatal("a short input must fail")
	}
}
