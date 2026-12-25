package solar

import "math"

// The uncertain forms of SpaTopocentric: the plain algorithm on numbers with derivatives. The
// hour-angle wrap, the refraction switch and the azimuth wrap are the seams.

// TopocentricU is the U result of SpaTopocentric: each quantity is available or has a reason.
type TopocentricU struct {
	HourAngle, RightAscension, Declination, ElevationUncorrected, Elevation, Zenith, Azimuth Output[float64]
}

// TopocentricP is the Propagate result of SpaTopocentric, with the gradients.
type TopocentricP struct {
	HourAngle, RightAscension, Declination, ElevationUncorrected, Elevation, Zenith, Azimuth OutputP[float64]
}

// Topocentric drops the gradients.
func (t TopocentricP) Topocentric() TopocentricU {
	return TopocentricU{t.HourAngle.Output(), t.RightAscension.Output(), t.Declination.Output(), t.ElevationUncorrected.Output(), t.Elevation.Output(), t.Zenith.Output(), t.Azimuth.Output()}
}

func (a dual) atanRad() dual { return a.lift(math.Atan(a.v), 1/(1+a.v*a.v)) }

func topoSpec() spec {
	return spec{
		[]string{"right_ascension", "declination", "radius_vector", "apparent_sidereal_time", "latitude", "longitude", "elevation", "pressure", "temperature", "atmospheric_refraction"},
		[]limit{
			noLimit,
			{lo: -90, hi: 90, hasLo: true, hasHi: true},
			nonNeg,
			noLimit,
			{lo: -90, hi: 90, hasLo: true, hasHi: true},
			{lo: -180, hi: 180, hasLo: true, hasHi: true},
			{lo: -6500000, hasLo: true},
			{lo: 0, hi: 5000, hasLo: true, hasHi: true},
			{lo: -273, hi: 6000, hasLo: true, hasHi: true},
			{lo: -5, hi: 5, hasLo: true, hasHi: true},
		},
	}
}

func topoSeams() []seam {
	reasons := []string{
		"the topocentric hour angle wraps by 360 degrees",
		"the refraction switches on at the horizon",
		"the azimuth wraps by 360 degrees",
	}
	s := make([]seam, len(reasons))
	for i, r := range reasons {
		s[i] = seam{"hour_angle", r}
	}
	return s
}

// topoDual is the algorithm of SpaTopocentric; sel flips the seams (bits first to first+2).
func topoDual(alpha, delta, radius, nu, lat, lon, elev, pres, temp, refr dual, sel uint32, first int) (out [7]dual, dec [3]dual) {
	n := len(alpha.g)
	c := func(v float64) dual { return cn(n, v) }
	hourAngle, d0 := dualWrap(nu.add(lon).sub(alpha), sel, first)
	xi := c(8.794).div(c(3600).mul(radius)).rad()
	phi := lat.rad()
	u := phi.tan().scale(0.99664719).atanRad()
	he := elev.scale(1.0 / 6378140)
	xx := u.cos().add(he.mul(phi.cos()))
	yy := u.sin().scale(0.99664719).add(he.mul(phi.sin()))
	h, dd := hourAngle.rad(), delta.rad()
	sx := xx.mul(xi.sin())
	den := dd.cos().sub(sx.mul(h.cos()))
	dalpha := sx.neg().mul(h.sin()).atan2(den)
	dt := dd.sin().sub(yy.mul(xi.sin())).mul(dalpha.rad().cos()).atan2(den).rad()
	topoH := hourAngle.sub(dalpha)
	hr := topoH.rad()
	e0 := phi.sin().mul(dt.sin()).add(phi.cos().mul(dt.cos()).mul(hr.cos())).asin().deg()
	d1 := e0.add(c(0.26667)).add(refr)
	de := c(0)
	if !pick(d1.v < 0, sel, first+1) {
		de = pres.scale(1.0 / 1010).mul(c(283).div(c(273).add(temp))).mul(c(1.02).div(c(60).mul(e0.add(c(10.3).div(e0.add(c(5.11)))).rad().tan())))
	}
	elevation := e0.add(de)
	az, d2 := dualWrap(hr.sin().atan2(hr.cos().mul(phi.sin()).sub(dt.tan().mul(phi.cos()))).add(c(180)), sel, first+2)
	return [7]dual{topoH, alpha.add(dalpha), dt.deg(), e0, elevation, c(90).sub(elevation), az}, [3]dual{d0, d1, d2}
}

func topoModel(x []float64, sel uint32) seamModel {
	d := func(i int) dual { return dvar(10, x[i], i) }
	o, dec := topoDual(d(0), d(1), d(2), d(3), d(4), d(5), d(6), d(7), d(8), d(9), sel, 0)
	return seamModel{out: o[:], dec: dec[:]}
}

func topocentricWith(values, stdDevs []float64, corr [][]float64, strict bool) (TopocentricP, error) {
	sp := topoSpec()
	if len(values) != len(sp.names) {
		return TopocentricP{}, &ShapeError{"values", len(sp.names), len(values)}
	}
	o, err := seamMulti(sp, func() ([]float64, error) {
		g := &Geocentric{RightAscension: values[0], Declination: values[1], RadiusVector: values[2], ApparentSiderealTime: values[3]}
		t, err := SpaTopocentric(g, &Site{values[4], values[5], values[6], values[7], values[8], values[9]})
		return []float64{t.HourAngle, t.RightAscension, t.Declination, t.ElevationUncorrected, t.Elevation, t.Zenith, t.Azimuth}, err
	}, values, stdDevs, corr, topoSeams(), topoModel, 7, strict)
	if err != nil {
		return TopocentricP{}, err
	}
	return TopocentricP{o[0], o[1], o[2], o[3], o[4], o[5], o[6]}, nil
}

// SpaTopocentricPropagate is SpaTopocentric with slices, an optional correlation matrix and the full gradients.
// The values are right_ascension, declination, radius_vector, apparent_sidereal_time, latitude, longitude,
// elevation, pressure, temperature and atmospheric_refraction.
func SpaTopocentricPropagate(values, stdDevs []float64, correlation [][]float64) (TopocentricP, error) {
	return topocentricWith(values, stdDevs, correlation, true)
}

// SpaTopocentricU is SpaTopocentric for measured inputs: the four geocentric fields it reads, then the site.
func SpaTopocentricU(rightAscension, declination, radiusVector, apparentSiderealTime Measured[float64], site SiteU) (TopocentricU, error) {
	v, s := split(rightAscension, declination, radiusVector, apparentSiderealTime, site.Latitude, site.Longitude, site.Elevation, site.Pressure, site.Temperature, site.AtmosphericRefraction)
	r, err := topocentricWith(v, s, nil, false)
	if err != nil {
		return TopocentricU{}, err
	}
	return r.Topocentric(), nil
}
