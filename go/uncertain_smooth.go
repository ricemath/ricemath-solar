package solar

import "math"

// The uncertain forms of smooth closed-form functions of geometry and transposition. They follow
// the rules of uncertain_cell_temperature.go.

var (
	absoluteAirMassSpec = spec{[]string{"relative_air_mass", "pressure"}, []limit{nonNeg, nonNeg}}
	extraIrradSpec      = spec{[]string{"day_of_year", "solar_constant"}, []limit{{lo: 1, hi: 367, hasLo: true, hasHi: true}, nonNeg}}
	maskedSkySpec       = spec{[]string{"surface_tilt", "masking_angle"}, []limit{{lo: 0, hi: 90, hasLo: true, hasHi: true}, {lo: 0, hi: 90, hasLo: true, hasHi: true}}}
	isotropicSpec       = spec{[]string{"surface_tilt", "dhi"}, []limit{{lo: 0, hi: 180, hasLo: true, hasHi: true}, nonNeg}}
	groundDiffuseSpec   = spec{[]string{"surface_tilt", "ghi", "albedo"}, []limit{{lo: 0, hi: 180, hasLo: true, hasHi: true}, nonNeg, unitRange}}
)

func absoluteAirMassGrad(v []float64) []float64 { return []float64{v[1] / 101325, v[0] / 101325} }

func extraIrradGrad(v []float64) []float64 {
	k := 2 * math.Pi / 365
	g := (v[0] - 1) * k
	f := 1.00011 + 0.034221*math.Cos(g) + 0.00128*math.Sin(g) + 0.000719*math.Cos(2*g) + 0.000077*math.Sin(2*g)
	df := -0.034221*math.Sin(g) + 0.00128*math.Cos(g) - 2*0.000719*math.Sin(2*g) + 2*0.000077*math.Cos(2*g)
	return []float64{v[1] * df * k, f}
}

func maskedSkyGrad(v []float64) []float64 {
	d := -math.Sin((v[0]+v[1])*math.Pi/180) * math.Pi / 360
	return []float64{d, d}
}

func isotropicGrad(v []float64) []float64 {
	a := v[0] * math.Pi / 360
	c := math.Cos(a)
	return []float64{-v[1] * math.Sin(2*a) * math.Pi / 360, c * c}
}

func groundDiffuseGrad(v []float64) []float64 {
	a := v[0] * math.Pi / 360
	s := math.Sin(a)
	return []float64{v[1] * v[2] * math.Sin(2*a) * math.Pi / 360, v[2] * s * s, v[1] * s * s}
}

func absoluteAirMassPlain[T Float](v []T) (T, error) { return AbsoluteAirMass(v[0], v[1]) }
func extraIrradPlain[T Float](v []T) (T, error)      { return ExtraterrestrialIrradiance(v[0], v[1]) }
func maskedSkyPlain[T Float](v []T) (T, error)       { return MaskedSkyViewFactor(v[0], v[1]) }
func isotropicPlain[T Float](v []T) (T, error)       { return IsotropicSkyDiffuse(v[0], v[1]) }
func groundDiffusePlain[T Float](v []T) (T, error)   { return GroundDiffuse(v[0], v[1], v[2]) }

// AbsoluteAirMassU is AbsoluteAirMass for measured inputs.
func AbsoluteAirMassU[T Float](relativeAirMass, pressure Measured[T]) (Uncertain[T], error) {
	return uform(absoluteAirMassSpec, absoluteAirMassPlain[T], absoluteAirMassGrad, relativeAirMass, pressure)
}

// AbsoluteAirMassPropagate is AbsoluteAirMass with slices, an optional correlation matrix and the full gradient.
func AbsoluteAirMassPropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return pform(absoluteAirMassSpec, absoluteAirMassPlain[T], absoluteAirMassGrad, values, stdDevs, correlation)
}

// ExtraterrestrialIrradianceU is ExtraterrestrialIrradiance for measured inputs.
func ExtraterrestrialIrradianceU[T Float](dayOfYear, solarConstant Measured[T]) (Uncertain[T], error) {
	return uform(extraIrradSpec, extraIrradPlain[T], extraIrradGrad, dayOfYear, solarConstant)
}

// ExtraterrestrialIrradiancePropagate is ExtraterrestrialIrradiance with slices, an optional correlation matrix and the full gradient.
func ExtraterrestrialIrradiancePropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return pform(extraIrradSpec, extraIrradPlain[T], extraIrradGrad, values, stdDevs, correlation)
}

// MaskedSkyViewFactorU is MaskedSkyViewFactor for measured inputs.
func MaskedSkyViewFactorU[T Float](surfaceTilt, maskingAngle Measured[T]) (Uncertain[T], error) {
	return uform(maskedSkySpec, maskedSkyPlain[T], maskedSkyGrad, surfaceTilt, maskingAngle)
}

// MaskedSkyViewFactorPropagate is MaskedSkyViewFactor with slices, an optional correlation matrix and the full gradient.
func MaskedSkyViewFactorPropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return pform(maskedSkySpec, maskedSkyPlain[T], maskedSkyGrad, values, stdDevs, correlation)
}

// IsotropicSkyDiffuseU is IsotropicSkyDiffuse for measured inputs.
func IsotropicSkyDiffuseU[T Float](surfaceTilt, dhi Measured[T]) (Uncertain[T], error) {
	return uform(isotropicSpec, isotropicPlain[T], isotropicGrad, surfaceTilt, dhi)
}

// IsotropicSkyDiffusePropagate is IsotropicSkyDiffuse with slices, an optional correlation matrix and the full gradient.
func IsotropicSkyDiffusePropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return pform(isotropicSpec, isotropicPlain[T], isotropicGrad, values, stdDevs, correlation)
}

// GroundDiffuseU is GroundDiffuse for measured inputs.
func GroundDiffuseU[T Float](surfaceTilt, ghi, albedo Measured[T]) (Uncertain[T], error) {
	return uform(groundDiffuseSpec, groundDiffusePlain[T], groundDiffuseGrad, surfaceTilt, ghi, albedo)
}

// GroundDiffusePropagate is GroundDiffuse with slices, an optional correlation matrix and the full gradient.
func GroundDiffusePropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return pform(groundDiffuseSpec, groundDiffusePlain[T], groundDiffuseGrad, values, stdDevs, correlation)
}
