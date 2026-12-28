package solar

import (
	"math"
	"testing"
)

// The model of the uncertain forms gives the values of the plain functions (to rounding).
func TestSpaModelsMatchPlain(t *testing.T) {
	o, _ := geoDual(cn(2, 2458849.5), cn(2, 69), 0)
	g, callErr1 := SpaGeocentric(2458849.5, 69)
	if callErr1 != nil {
		t.Fatal(callErr1)
	}
	plain := []float64{g.HeliocentricLongitude, g.HeliocentricLatitude, g.RadiusVector, g.NutationLongitude, g.NutationObliquity, g.TrueObliquity, g.ApparentLongitude, g.ApparentSiderealTime, g.RightAscension, g.Declination, g.EquationOfTime}
	for i, x := range plain {
		if math.Abs(o[i].v-x) > 1e-9*math.Max(1, math.Abs(x)) {
			t.Errorf("output %d: model %v, plain %v", i, o[i].v, x)
		}
	}
	v := []float64{2458849.5, 69, 39.74, -105.18, 1830, 820, 11, 0.5667}
	m := sunTimesModel(v, 0)
	s, callErr2 := SunRiseTransitSet(v[0], v[1], &Site{v[2], v[3], v[4], v[5], v[6], v[7]})
	if callErr2 != nil {
		t.Fatal(callErr2)
	}
	for i, x := range []float64{s.Transit, s.Sunrise, s.Sunset} {
		if math.Abs(m.out[i].v-x) > 1e-9 {
			t.Errorf("time %d: model %v, plain %v", i, m.out[i].v, x)
		}
	}
}
