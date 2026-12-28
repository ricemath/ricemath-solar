package solar

import "math"

// The uncertain forms of the position and tracker functions with one output and seams.

var (
	hourAngleSpec = spec{[]string{"hours_ut", "longitude", "equation_of_time"}, []limit{{lo: 0, hi: 24, hasLo: true, hasHi: true}, {lo: -180, hi: 180, hasLo: true, hasHi: true}, {lo: -30, hi: 30, hasLo: true, hasHi: true}}}
	sunsetSpec    = spec{[]string{"latitude", "declination"}, []limit{{lo: -90, hi: 90, hasLo: true, hasHi: true}, {lo: -24, hi: 24, hasLo: true, hasHi: true}}}
	dailySpec     = spec{[]string{"latitude", "declination", "dni_extra"}, []limit{{lo: -90, hi: 90, hasLo: true, hasHi: true}, {lo: -24, hi: 24, hasLo: true, hasHi: true}, nonNeg}}
	trackerSpec   = spec{[]string{"solar_zenith", "solar_azimuth", "axis_tilt", "axis_azimuth", "max_angle", "gcr"}, []limit{angleRange, azRange, tiltRange, azRange, tiltRange, fractionLm}}

	hourAngleSeams = []seam{{"hours_ut", "the hour angle wraps by 360 degrees"}}
	sunsetSeams    = []seam{{"declination", "polar day: the sunset hour angle is 180 degrees"}, {"declination", "polar night: the sunset hour angle is 0 degrees"}}
	dailySeams     = []seam{sunsetSeams[0], sunsetSeams[1], {"declination", "integral clamped at 0"}}
	trackerSeams   = []seam{{"solar_zenith", "backtracking starts where the ratio reaches 1"}, {"solar_zenith", "the backtracking turn changes side at rotation 0"}, {"solar_zenith", "rotation clamped at the lower limit"}, {"solar_zenith", "rotation clamped at the upper limit"}}
)

func hourAngleModel(x []float64, sel uint32) seamModel {
	d := duals(x)
	a := d[0].sub(cn(3, 12)).scale(15).add(d[1]).add(d[2].scale(0.25))
	s := a.add(cn(3, 180))
	k := math.Floor(s.v / 360)
	e := k
	if s.v/360-k >= 0.5 {
		e = k + 1
	}
	dec := s.sub(cn(3, 360*e))
	idx := e - 1
	if pick(dec.v >= 0, sel, 0) {
		idx = e
	}
	return seamModel{out: []dual{a.sub(cn(3, 360*idx))}, dec: []dual{dec}}
}

// sunsetDual is the sunset hour angle in degrees; its decisions start at k0.
func sunsetDual(p, d dual, sel uint32, k0 int) (value dual, decisions [2]dual) {
	n := len(p.g)
	a, b := p.sin().mul(d.sin()), p.cos().mul(d.cos())
	dec := [2]dual{b.sub(a), b.add(a)}
	switch {
	case !pick(a.v < b.v, sel, k0):
		return cn(n, 180), dec
	case !pick(-a.v < b.v, sel, k0+1):
		return cn(n, 0), dec
	}
	return a.neg().div(b).acos().scale(180 / math.Pi), dec
}

func sunsetModel(x []float64, sel uint32) seamModel {
	d := duals(x)
	ws, dec := sunsetDual(d[0].rad(), d[1].rad(), sel, 0)
	return seamModel{out: []dual{ws}, dec: dec[:]}
}

func dailyModel(x []float64, sel uint32) seamModel {
	d := duals(x)
	p, dl := d[0].rad(), d[1].rad()
	deg, dec := sunsetDual(p, dl, sel, 0)
	ws := deg.rad()
	integral := p.cos().mul(dl.cos()).mul(ws.sin()).add(ws.mul(p.sin()).mul(dl.sin()))
	out := d[2].mul(dmax0(integral, sel, 2)).scale(24 / math.Pi)
	return seamModel{out: []dual{out}, dec: []dual{dec[0], dec[1], integral}}
}

func trackerModel(backtrack bool) seamEval {
	return func(x []float64, sel uint32) seamModel {
		d := duals(x)
		zen, saz, tilt, axaz, mx, gcr := d[0], d[1], d[2], d[3], d[4], d[5]
		dd := saz.sub(axaz)
		across := zen.sinDeg().mul(dd.sinDeg())
		normal := tilt.cosDeg().mul(zen.cosDeg()).sub(tilt.sinDeg().mul(zen.sinDeg()).mul(dd.cosDeg()))
		theta := across.atan2(normal)
		ratio := theta.cosDeg().abs().div(gcr)
		decs := []dual{cn(6, 1).sub(ratio), theta.neg(), {}, {}}
		if backtrack && pick(ratio.v < 1, sel, 0) {
			turn := ratio.acos().scale(180 / math.Pi)
			if pick(theta.v < 0, sel, 1) {
				theta = theta.add(turn)
			} else {
				theta = theta.sub(turn)
			}
		}
		decs[2] = theta.add(mx)
		decs[3] = mx.sub(theta)
		if !pick(theta.v >= -mx.v, sel, 2) {
			theta = mx.neg()
		}
		if !pick(theta.v <= mx.v, sel, 3) {
			theta = mx
		}
		return seamModel{out: []dual{theta}, dec: decs}
	}
}

// HourAngleU is HourAngle for measured inputs.
func HourAngleU[T Float](hoursUt, longitude, equationOfTime Measured[T]) (Uncertain[T], error) {
	return seamU(hourAngleSpec, func(v []T) (T, error) { return HourAngle(v[0], v[1], v[2]) }, hourAngleSeams, hourAngleModel, hoursUt, longitude, equationOfTime)
}

// HourAnglePropagate is HourAngle with slices, an optional correlation matrix and the full gradient.
func HourAnglePropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return seamP(hourAngleSpec, func(v []T) (T, error) { return HourAngle(v[0], v[1], v[2]) }, hourAngleSeams, hourAngleModel, values, stdDevs, correlation)
}

// SunsetHourAngleU is SunsetHourAngle for measured inputs.
func SunsetHourAngleU[T Float](latitude, declination Measured[T]) (Uncertain[T], error) {
	return seamU(sunsetSpec, func(v []T) (T, error) { return SunsetHourAngle(v[0], v[1]) }, sunsetSeams, sunsetModel, latitude, declination)
}

// SunsetHourAnglePropagate is SunsetHourAngle with slices, an optional correlation matrix and the full gradient.
func SunsetHourAnglePropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return seamP(sunsetSpec, func(v []T) (T, error) { return SunsetHourAngle(v[0], v[1]) }, sunsetSeams, sunsetModel, values, stdDevs, correlation)
}

// DailyExtraterrestrialHorizontalU is DailyExtraterrestrialHorizontal for measured inputs.
func DailyExtraterrestrialHorizontalU[T Float](latitude, declination, dniExtra Measured[T]) (Uncertain[T], error) {
	return seamU(dailySpec, func(v []T) (T, error) { return DailyExtraterrestrialHorizontal(v[0], v[1], v[2]) }, dailySeams, dailyModel, latitude, declination, dniExtra)
}

// DailyExtraterrestrialHorizontalPropagate is DailyExtraterrestrialHorizontal with slices, an optional correlation matrix and the full gradient.
func DailyExtraterrestrialHorizontalPropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return seamP(dailySpec, func(v []T) (T, error) { return DailyExtraterrestrialHorizontal(v[0], v[1], v[2]) }, dailySeams, dailyModel, values, stdDevs, correlation)
}

// TrackerRotationU is TrackerRotation for measured inputs; backtrack is exact.
func TrackerRotationU[T Float](solarZenith, solarAzimuth, axisTilt, axisAzimuth, maxAngle, gcr Measured[T], backtrack bool) (Uncertain[T], error) {
	return seamU(trackerSpec, func(v []T) (T, error) { return TrackerRotation(v[0], v[1], v[2], v[3], v[4], v[5], backtrack) }, trackerSeams, trackerModel(backtrack), solarZenith, solarAzimuth, axisTilt, axisAzimuth, maxAngle, gcr)
}

// TrackerRotationPropagate is TrackerRotation with slices, an optional correlation matrix and the full gradient.
func TrackerRotationPropagate[T Float](values, stdDevs []T, correlation [][]T, backtrack bool) (Propagated[T], error) {
	return seamP(trackerSpec, func(v []T) (T, error) { return TrackerRotation(v[0], v[1], v[2], v[3], v[4], v[5], backtrack) }, trackerSeams, trackerModel(backtrack), values, stdDevs, correlation)
}
