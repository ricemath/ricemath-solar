package solar

import "math"

// The uncertain forms of BolandDiffuseFraction, MaskingAngle, UnixToJulianDay and
// TrackerIdealRotation. The first three have one closed form on the whole domain and an exact
// gradient; the ideal rotation has the +-180 degree branch cut of the angle as a jump seam.

var (
	bolandFracSpec = spec{[]string{"clearness_index", "a", "b"}, []limit{fractionLm, noLimit, noLimit}}
	maskingSpec    = spec{[]string{"surface_tilt", "gcr", "slant_height"}, []limit{tiltRange, fractionLm, fractionLm}}
	unixSpec       = spec{[]string{"seconds"}, []limit{noLimit}}
	idealSpec      = spec{[]string{"solar_zenith", "solar_azimuth", "axis_tilt", "axis_azimuth"}, []limit{angleRange, azRange, tiltRange, azRange}}
	idealSeams     = []seam{{"solar_azimuth", "the rotation angle wraps from +180 to -180 degrees"}}
)

func bolandFracGrad(v []float64) []float64 {
	e := math.Exp(v[1] * (v[0] - v[2]))
	f := 1 / (1 + e)
	k := f * f * e
	return []float64{-k * v[1], -k * (v[0] - v[2]), k * v[1]}
}

func maskingGrad(v []float64) []float64 {
	b := v[0] * math.Pi / 180
	span := v[1] * (1 - v[2])
	y, x := span*math.Sin(b), 1-span*math.Cos(b)
	den := (x*x + y*y) / (180 / math.Pi)
	dBeta := (x*span*math.Cos(b) - y*span*math.Sin(b)) / den
	dSpan := (x*math.Sin(b) + y*math.Cos(b)) / den
	return []float64{dBeta * math.Pi / 180, dSpan * (1 - v[2]), -dSpan * v[1]}
}

func unixGrad([]float64) []float64 { return []float64{1.0 / 86400} }

func bolandFracPlain[T Float](v []T) (T, error) { return BolandDiffuseFraction(v[0], v[1], v[2]) }
func maskingPlain[T Float](v []T) (T, error)    { return MaskingAngle(v[0], v[1], v[2]) }
func unixPlain(v []float64) (float64, error)    { return UnixToJulianDay(v[0]) }

// BolandDiffuseFractionU is BolandDiffuseFraction for measured inputs.
func BolandDiffuseFractionU[T Float](clearnessIndex, a, b Measured[T]) (Uncertain[T], error) {
	return uform(bolandFracSpec, bolandFracPlain[T], bolandFracGrad, clearnessIndex, a, b)
}

// BolandDiffuseFractionPropagate is BolandDiffuseFraction with slices, an optional correlation matrix and the full gradient.
func BolandDiffuseFractionPropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return pform(bolandFracSpec, bolandFracPlain[T], bolandFracGrad, values, stdDevs, correlation)
}

// MaskingAngleU is MaskingAngle for measured inputs.
func MaskingAngleU[T Float](surfaceTilt, gcr, slantHeight Measured[T]) (Uncertain[T], error) {
	return uform(maskingSpec, maskingPlain[T], maskingGrad, surfaceTilt, gcr, slantHeight)
}

// MaskingAnglePropagate is MaskingAngle with slices, an optional correlation matrix and the full gradient.
func MaskingAnglePropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return pform(maskingSpec, maskingPlain[T], maskingGrad, values, stdDevs, correlation)
}

// UnixToJulianDayU is UnixToJulianDay for a measured input.
func UnixToJulianDayU(seconds Measured[float64]) (Uncertain[float64], error) {
	return uform(unixSpec, unixPlain, unixGrad, seconds)
}

// UnixToJulianDayPropagate is UnixToJulianDay with slices, an optional correlation matrix and the full gradient.
func UnixToJulianDayPropagate(values, stdDevs []float64, correlation [][]float64) (Propagated[float64], error) {
	return pform(unixSpec, unixPlain, unixGrad, values, stdDevs, correlation)
}

// idealModel is the ideal tracker rotation; the cut at +-180 degrees is seam bit 0.
func idealModel(x []float64, sel uint32) seamModel {
	d := duals(x)
	dd := d[1].sub(d[3])
	across := d[0].sinDeg().mul(dd.sinDeg())
	normal := d[2].cosDeg().mul(d[0].cosDeg()).sub(d[2].sinDeg().mul(d[0].sinDeg()).mul(dd.cosDeg()))
	ang := across.atan2(normal)
	if normal.v >= 0 {
		return seamModel{out: []dual{ang}, dec: []dual{cn(4, 1)}}
	}
	if pick(false, sel, 0) {
		if across.v >= 0 {
			ang = ang.sub(cn(4, 360))
		} else {
			ang = ang.add(cn(4, 360))
		}
	}
	return seamModel{out: []dual{ang}, dec: []dual{across}}
}

func idealPlain[T Float](v []T) (T, error) { return TrackerIdealRotation(v[0], v[1], v[2], v[3]) }

// TrackerIdealRotationU is TrackerIdealRotation for measured inputs.
func TrackerIdealRotationU[T Float](solarZenith, solarAzimuth, axisTilt, axisAzimuth Measured[T]) (Uncertain[T], error) {
	return seamU(idealSpec, idealPlain[T], idealSeams, idealModel, solarZenith, solarAzimuth, axisTilt, axisAzimuth)
}

// TrackerIdealRotationPropagate is TrackerIdealRotation with slices, an optional correlation matrix and the full gradient.
func TrackerIdealRotationPropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return seamP(idealSpec, idealPlain[T], idealSeams, idealModel, values, stdDevs, correlation)
}
