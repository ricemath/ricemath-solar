package solar

import "math"

// The uncertain forms of SunRiseTransitSet. The model runs the plain algorithm on numbers with
// derivatives. The day moves of the events and the polar day and night limits are the seams.

// SiteU is an observer site with an uncertainty for each field, in the order of Site.
type SiteU struct {
	Latitude, Longitude, Elevation, Pressure, Temperature, AtmosphericRefraction Measured[float64]
}

// ExactSite returns a SiteU with no uncertainty.
func ExactSite(s *Site) SiteU {
	return SiteU{Exact(s.Latitude), Exact(s.Longitude), Exact(s.Elevation), Exact(s.Pressure), Exact(s.Temperature), Exact(s.AtmosphericRefraction)}
}

// SunTimesU is the U result of SunRiseTransitSet: each time is available or has a reason.
type SunTimesU struct{ Transit, Sunrise, Sunset Output[float64] }

// SunTimesP is the Propagate result of SunRiseTransitSet, with the gradients.
type SunTimesP struct{ Transit, Sunrise, Sunset OutputP[float64] }

// SunTimes drops the gradients.
func (s SunTimesP) SunTimes() SunTimesU {
	return SunTimesU{s.Transit.Output(), s.Sunrise.Output(), s.Sunset.Output()}
}

func sunTimesSpec() spec {
	return spec{
		[]string{"jd_0h_ut", "delta_t", "latitude", "longitude", "elevation", "pressure", "temperature", "atmospheric_refraction"},
		[]limit{
			{lo: 990557.5, hi: 3912880.5, hasLo: true, hasHi: true},
			{lo: -8000, hi: 8000, hasLo: true, hasHi: true},
			{lo: -90, hi: 90, hasLo: true, hasHi: true},
			{lo: -180, hi: 180, hasLo: true, hasHi: true},
			{lo: -6500000, hasLo: true},
			{lo: 0, hi: 5000, hasLo: true, hasHi: true},
			{lo: -273, hi: 6000, hasLo: true, hasHi: true},
			{lo: -5, hi: 5, hasLo: true, hasHi: true},
		},
	}
}

func sunTimesSeams() []seam {
	reasons := []string{
		"the transit moves to the next or the previous day",
		"the sunrise moves to the next or the previous day",
		"the sunset moves to the next or the previous day",
		"the Sun does not set: polar day",
		"the Sun does not rise: polar night",
	}
	s := make([]seam, len(reasons))
	for i, r := range reasons {
		s[i] = seam{"jd_0h_ut", r}
	}
	return s
}

func dualSigned(a dual) dual {
	return a.sub(cn(len(a.g), 360*math.Floor((a.v+180)/360)))
}

func sunTimesModel(x []float64, sel uint32) seamModel {
	const n = 8
	c := func(v float64) dual { return cn(n, v) }
	jd, dt, lat, lon := dvar(n, x[0], 0), dvar(n, x[1], 1), dvar(n, x[2], 2), dvar(n, x[3], 3)
	// The wraps of the geocentric angles cancel in this function: sel is 0 for them.
	midnight, _ := geoDual(jd, dt, 0)
	previous, _ := geoDual(jd.sub(c(1)), c(0), 0)
	current, _ := geoDual(jd, c(0), 0)
	next, _ := geoDual(jd.add(c(1)), c(0), 0)
	phi := lat.rad()
	delta := current[9].rad()
	horizon := -0.8333
	arg := c(math.Sin(horizon * (math.Pi / 180))).sub(phi.sin().mul(delta.sin())).div(phi.cos().mul(delta.cos()))
	hi, lo := c(1).sub(arg), arg.add(c(1))
	var h0 dual
	switch {
	case !pick(hi.v >= 0, sel, 3):
		h0 = c(0)
	case !pick(lo.v >= 0, sel, 4):
		h0 = c(180)
	default:
		h0 = arg.acos().deg()
	}
	m0 := current[8].sub(lon).sub(midnight[7]).scale(1.0 / 360)
	raw := [3]dual{m0, m0.sub(h0.scale(1.0 / 360)), m0.add(h0.scale(1.0 / 360))}
	out := make([]dual, 3)
	dec := make([]dual, 5)
	for index, r := range raw {
		kn := math.Floor(r.v + 0.5)
		dk := r.sub(c(kn))
		turns := kn
		if !pick(dk.v >= 0, sel, index) {
			turns = kn - 1
		}
		m := r.sub(c(turns))
		dec[index] = dk
		out[index] = sunTimeAt(index, m, dt, lat, lon, midnight[7], &previous, &current, &next)
	}
	dec[3], dec[4] = hi, lo
	return seamModel{out: out, dec: dec}
}

// sunTimeAt is the interpolated transit, rise or set time (index 0, 1, 2) for the day fraction m.
func sunTimeAt(index int, m, dt, lat, lon, nu0 dual, previous, current, next *[11]dual) dual {
	n := len(m.g)
	c := func(v float64) dual { return cn(n, v) }
	phi := lat.rad()
	horizon := -0.8333
	nu := nu0.add(m.scale(360.985647))
	nn := m.add(dt.scale(1.0 / 86400))
	interpolate := func(f int) dual {
		a := dualSigned(current[f].sub(previous[f]))
		b := dualSigned(next[f].sub(current[f]))
		return current[f].add(nn.mul(a.add(b).add(nn.mul(b.sub(a)))).scale(0.5))
	}
	alpha := interpolate(8)
	dd := interpolate(9).rad()
	h := dualSigned(nu.add(lon).sub(alpha))
	if index == 0 {
		return m.add(h.scale(-1.0 / 360))
	}
	altitude := phi.sin().mul(dd.sin()).add(phi.cos().mul(dd.cos()).mul(h.rad().cos())).asin().deg()
	return m.add(altitude.sub(c(horizon)).div(c(360).mul(dd.cos()).mul(phi.cos()).mul(h.rad().sin())))
}

func sunTimesWith(values, stdDevs []float64, corr [][]float64, strict bool) (SunTimesP, error) {
	sp := sunTimesSpec()
	if len(values) != len(sp.names) {
		return SunTimesP{}, &ShapeError{"values", len(sp.names), len(values)}
	}
	o, err := seamMulti(sp, func() ([]float64, error) {
		site := &Site{values[2], values[3], values[4], values[5], values[6], values[7]}
		t, err := SunRiseTransitSet(values[0], values[1], site)
		return []float64{t.Transit, t.Sunrise, t.Sunset}, err
	}, values, stdDevs, corr, sunTimesSeams(), sunTimesModel, 3, strict)
	if err != nil {
		return SunTimesP{}, err
	}
	return SunTimesP{o[0], o[1], o[2]}, nil
}

// SunRiseTransitSetPropagate is SunRiseTransitSet with slices, an optional correlation matrix and the full gradients.
// The values are jd_0h_ut, delta_t, latitude, longitude, elevation, pressure, temperature and atmospheric_refraction.
func SunRiseTransitSetPropagate(values, stdDevs []float64, correlation [][]float64) (SunTimesP, error) {
	return sunTimesWith(values, stdDevs, correlation, true)
}

// SunRiseTransitSetU is SunRiseTransitSet for measured inputs.
func SunRiseTransitSetU(jd0hUt, deltaT Measured[float64], site SiteU) (SunTimesU, error) {
	v, s := split(jd0hUt, deltaT, site.Latitude, site.Longitude, site.Elevation, site.Pressure, site.Temperature, site.AtmosphericRefraction)
	r, err := sunTimesWith(v, s, nil, false)
	if err != nil {
		return SunTimesU{}, err
	}
	return r.SunTimes(), nil
}
