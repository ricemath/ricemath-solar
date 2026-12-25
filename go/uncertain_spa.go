package solar

import "math"

// The uncertain forms of SpaGeocentric: the same algorithm on numbers with derivatives (the model
// that SolarPosition and SunRiseTransitSet reuse). The angle wraps and the clamp of the equation
// of time are the seams.

// GeocentricU is the U result of SpaGeocentric: each quantity is available or has a reason.
type GeocentricU[T Float] struct {
	HeliocentricLongitude, HeliocentricLatitude, RadiusVector, NutationLongitude, NutationObliquity, TrueObliquity, ApparentLongitude, ApparentSiderealTime, RightAscension, Declination, EquationOfTime Output[T]
}

// GeocentricP is the Propagate result of SpaGeocentric, with the gradients.
type GeocentricP[T Float] struct {
	HeliocentricLongitude, HeliocentricLatitude, RadiusVector, NutationLongitude, NutationObliquity, TrueObliquity, ApparentLongitude, ApparentSiderealTime, RightAscension, Declination, EquationOfTime OutputP[T]
}

// Geocentric drops the gradients.
func (g GeocentricP[T]) Geocentric() GeocentricU[T] {
	return GeocentricU[T]{g.HeliocentricLongitude.Output(), g.HeliocentricLatitude.Output(), g.RadiusVector.Output(), g.NutationLongitude.Output(), g.NutationObliquity.Output(), g.TrueObliquity.Output(), g.ApparentLongitude.Output(), g.ApparentSiderealTime.Output(), g.RightAscension.Output(), g.Declination.Output(), g.EquationOfTime.Output()}
}

const geoSeamCount = 7

func geoSeams() []seam {
	reasons := []string{
		"the heliocentric longitude wraps by 360 degrees",
		"the apparent longitude wraps by 360 degrees",
		"the mean sidereal time wraps by 360 degrees",
		"the right ascension wraps by 360 degrees",
		"the mean longitude of the equation of time wraps by 360 degrees",
		"the equation of time changes by 1440 minutes above 20 minutes",
		"the equation of time changes by 1440 minutes below -20 minutes",
	}
	s := make([]seam, len(reasons))
	for i, r := range reasons {
		s[i] = seam{"jd", r}
	}
	return s
}

func (a dual) deg() dual { return a.lift(a.v*(180/math.Pi), 180/math.Pi) }

// dualWrap wraps into [0, 360): the value, and the signed distance to the nearest wrap point.
func dualWrap(x dual, sel uint32, k int) (wrapped, dec dual) {
	kn := math.Floor(x.v/360 + 0.5)
	dec = x.sub(cn(len(x.g), 360*kn))
	turns := kn
	if !pick(dec.v >= 0, sel, k) {
		turns = kn - 1
	}
	return x.sub(cn(len(x.g), 360*turns)), dec
}

func dualPoly(x dual, c []float64) dual {
	t := cn(len(x.g), 0)
	for i := len(c) - 1; i >= 0; i-- {
		t = t.mul(x).add(cn(len(x.g), c[i]))
	}
	return t
}

func dualSeries(jme dual, tables [][]float64) dual {
	n := len(jme.g)
	t := cn(n, 0)
	for i := len(tables) - 1; i >= 0; i-- {
		sum := cn(n, 0)
		for j := 0; j < len(tables[i]); j += 3 {
			r := tables[i][j : j+3]
			sum = sum.add(jme.scale(r[2]).add(cn(n, r[1])).cos().scale(r[0]))
		}
		t = t.mul(jme).add(sum)
	}
	return t.scale(1e-8)
}

func dualNutation(jce dual) (dpsi, deps dual) {
	n := len(jce.g)
	coefficients := [5][]float64{{297.85036, 445267.111480, -0.0019142, 1.0 / 189474.0}, {357.52772, 35999.050340, -0.0001603, -(1.0 / 300000.0)}, {134.96298, 477198.867398, 0.0086972, 1.0 / 56250.0}, {93.27191, 483202.017538, -0.0036825, 1.0 / 327270.0}, {125.04452, -1934.136261, 0.0020708, 1.0 / 450000.0}}
	var arguments [5]dual
	for i, c := range coefficients {
		arguments[i] = dualPoly(jce, c)
	}
	dpsi, deps = cn(n, 0), cn(n, 0)
	for j := 0; j < len(spaNutationTerms); j += 9 {
		row := spaNutationTerms[j : j+9]
		arg := cn(n, 0)
		for i, x := range arguments {
			arg = arg.add(x.scale(row[i]))
		}
		r := arg.rad()
		dpsi = dpsi.add(cn(n, row[5]).add(jce.scale(row[6])).mul(r.sin()))
		deps = deps.add(cn(n, row[7]).add(jce.scale(row[8])).mul(r.cos()))
	}
	return dpsi.scale(1.0 / 36000000), deps.scale(1.0 / 36000000)
}

// geoDual is the algorithm of SpaGeocentric; sel flips the seams (bits k0 to k0+6).
func geoDual(jd, deltaT dual, sel uint32, k0 int) (out [11]dual, dec [geoSeamCount]dual) {
	n := len(jd.g)
	c := func(v float64) dual { return cn(n, v) }
	t0 := c(2451545)
	jde := jd.add(deltaT.scale(1.0 / 86400))
	jc := jd.sub(t0).scale(1.0 / 36525)
	jce := jde.sub(t0).scale(1.0 / 36525)
	jme := jce.scale(0.1)
	longitude, d0 := dualWrap(dualSeries(jme, spaLTerms).deg(), sel, k0)
	latitude := dualSeries(jme, spaBTerms).deg()
	radius := dualSeries(jme, spaRTerms)
	theta, d1 := dualWrap(longitude.add(c(180)), sel, k0+1)
	beta := latitude.neg()
	dpsi, deps := dualNutation(jce)
	eps := dualPoly(jme.scale(0.1), []float64{84381.448, -4680.93, -1.55, 1999.25, -51.38, -249.67, -39.05, 7.12, 27.87, 5.79, 2.45}).scale(1.0 / 3600).add(deps)
	dtau := c(-20.4898).div(c(3600).mul(radius))
	lambda := theta.add(dpsi).add(dtau)
	nu0, d2 := dualWrap(c(280.46061837).add(jd.sub(t0).scale(360.98564736629)).add(jc.mul(jc).mul(c(0.000387933).sub(jc.scale(1.0/38710000)))), sel, k0+2)
	e := eps.rad()
	nu := nu0.add(dpsi.mul(e.cos()))
	l, b := lambda.rad(), beta.rad()
	alpha, d3 := dualWrap(l.sin().mul(e.cos()).sub(b.tan().mul(e.sin())).atan2(l.cos()).deg(), sel, k0+3)
	delta := b.sin().mul(e.cos()).add(b.cos().mul(e.sin()).mul(l.sin())).asin().deg()
	meanLongitude, d4 := dualWrap(dualPoly(jme, []float64{280.4664567, 360007.6982779, 0.03032028, 1.0 / 49931.0, -(1.0 / 15300.0), -(1.0 / 2000000.0)}), sel, k0+4)
	minutes := meanLongitude.sub(c(0.0057183)).sub(alpha).add(dpsi.mul(e.cos())).scale(4)
	hi, lo := c(20).sub(minutes), minutes.add(c(20))
	eot := minutes
	if !pick(hi.v >= 0, sel, k0+5) {
		eot = minutes.sub(c(1440))
	} else if !pick(lo.v >= 0, sel, k0+6) {
		eot = minutes.add(c(1440))
	}
	return [11]dual{longitude, latitude, radius, dpsi, deps, eps, lambda, nu, alpha, delta, eot}, [geoSeamCount]dual{d0, d1, d2, d3, d4, hi, lo}
}

var geoSpec = spec{[]string{"jd", "delta_t"}, []limit{{lo: 990557.5, hi: 3912880.5, hasLo: true, hasHi: true}, {lo: -8000, hi: 8000, hasLo: true, hasHi: true}}}

func geoModel(x []float64, sel uint32) seamModel {
	o, d := geoDual(dvar(2, x[0], 0), dvar(2, x[1], 1), sel, 0)
	return seamModel{out: o[:], dec: d[:]}
}

func geocentricWith[T Float](values, stdDevs []T, corr [][]T, strict bool) (GeocentricP[T], error) {
	if len(values) != 2 {
		return GeocentricP[T]{}, &ShapeError{"values", 2, len(values)}
	}
	o, err := seamMulti(geoSpec, func() ([]T, error) {
		g, err := SpaGeocentric(float64(values[0]), float64(values[1]))
		return []T{T(g.HeliocentricLongitude), T(g.HeliocentricLatitude), T(g.RadiusVector), T(g.NutationLongitude), T(g.NutationObliquity), T(g.TrueObliquity), T(g.ApparentLongitude), T(g.ApparentSiderealTime), T(g.RightAscension), T(g.Declination), T(g.EquationOfTime)}, err
	}, values, stdDevs, corr, geoSeams(), geoModel, 11, strict)
	if err != nil {
		return GeocentricP[T]{}, err
	}
	return GeocentricP[T]{o[0], o[1], o[2], o[3], o[4], o[5], o[6], o[7], o[8], o[9], o[10]}, nil
}

// SpaGeocentricPropagate is SpaGeocentric with slices, an optional correlation matrix and the full gradients.
func SpaGeocentricPropagate[T Float](values, stdDevs []T, correlation [][]T) (GeocentricP[T], error) {
	return geocentricWith(values, stdDevs, correlation, true)
}

// SpaGeocentricU is SpaGeocentric for measured inputs.
func SpaGeocentricU[T Float](jd, deltaT Measured[T]) (GeocentricU[T], error) {
	v, s := split(jd, deltaT)
	g, err := geocentricWith(v, s, nil, false)
	if err != nil {
		return GeocentricU[T]{}, err
	}
	return g.Geocentric(), nil
}
