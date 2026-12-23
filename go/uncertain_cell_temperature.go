package solar

import "math"

// The uncertain forms of the cell temperature functions. Each U function takes one Measured for
// each input of the plain function, in the same order; each Propagate function takes the values,
// the standard deviations in the same order, and an optional correlation matrix (nil is the
// identity). The value has the bits of the plain call. The derivatives are exact; the functions
// have no seam, as one closed form holds on the whole domain.

var (
	sandiaModuleSpec = spec{[]string{"poa_global", "temp_air", "wind_speed", "a", "b"}, []limit{nonNeg, noLimit, nonNeg, noLimit, noLimit}}
	sandiaCellSpec   = spec{[]string{"poa_global", "temp_air", "wind_speed", "a", "b", "delta_t"}, []limit{nonNeg, noLimit, nonNeg, noLimit, noLimit, noLimit}}
	faimanSpec       = spec{[]string{"poa_global", "temp_air", "wind_speed", "u0", "u1"}, []limit{nonNeg, noLimit, nonNeg, nonNeg, nonNeg}}
	pvsystSpec       = spec{[]string{"poa_global", "temp_air", "wind_speed", "u_c", "u_v", "module_efficiency", "alpha_absorption"}, []limit{nonNeg, noLimit, nonNeg, nonNeg, nonNeg, unitRange, unitRange}}
	rossSpec         = spec{[]string{"poa_global", "temp_air", "noct"}, []limit{nonNeg, noLimit, {lo: 20, hasLo: true}}}
	noctSimpleSpec   = spec{[]string{"poa_global", "temp_air", "noct", "module_efficiency", "transmittance_absorptance"}, []limit{nonNeg, noLimit, {lo: 20, hasLo: true}, unitRange, unitRange}}
	genericLinSpec   = spec{[]string{"poa_global", "temp_air", "wind_speed", "u_const", "du_wind", "module_efficiency", "absorptance"}, []limit{nonNeg, noLimit, nonNeg, nonNeg, nonNeg, unitRange, unitRange}}
)

func sandiaModuleGrad(v []float64) []float64 {
	e := math.Exp(v[3] + v[4]*v[2])
	return []float64{e, 1, v[0] * e * v[4], v[0] * e, v[0] * e * v[2]}
}

func sandiaCellGrad(v []float64) []float64 {
	e := math.Exp(v[3] + v[4]*v[2])
	return []float64{e + v[5]/1000, 1, v[0] * e * v[4], v[0] * e, v[0] * e * v[2], v[0] / 1000}
}

func faimanGrad(v []float64) []float64 {
	d := v[3] + v[4]*v[2]
	d2 := d * d
	return []float64{1 / d, 1, -v[0] * v[4] / d2, -v[0] / d2, -v[0] * v[2] / d2}
}

func pvsystGrad(v []float64) []float64 {
	d := v[3] + v[4]*v[2]
	d2 := d * d
	n := v[0] * v[6] * (1 - v[5])
	return []float64{v[6] * (1 - v[5]) / d, 1, -n * v[4] / d2, -n / d2, -n * v[2] / d2, -v[0] * v[6] / d, v[0] * (1 - v[5]) / d}
}

func rossGrad(v []float64) []float64 { return []float64{(v[2] - 20) / 800, 1, v[0] / 800} }

func noctSimpleGrad(v []float64) []float64 {
	f := 1 - v[3]/v[4]
	return []float64{(v[2] - 20) / 800 * f, 1, v[0] / 800 * f, -v[0] / 800 * (v[2] - 20) / v[4], v[0] / 800 * (v[2] - 20) * v[3] / (v[4] * v[4])}
}

func genericLinGrad(v []float64) []float64 {
	d := v[3] + v[4]*v[2]
	d2 := d * d
	q := v[0] * (v[6] - v[5])
	return []float64{(v[6] - v[5]) / d, 1, -q * v[4] / d2, -q / d2, -q * v[2] / d2, -v[0] / d, v[0] / d}
}

func sandiaModulePlain[T Float](v []T) (T, error) {
	return SandiaModuleTemperature(v[0], v[1], v[2], v[3], v[4])
}

func sandiaCellPlain[T Float](v []T) (T, error) {
	return SandiaCellTemperature(v[0], v[1], v[2], v[3], v[4], v[5])
}

func faimanPlain[T Float](v []T) (T, error) {
	return FaimanTemperature(v[0], v[1], v[2], v[3], v[4])
}

func pvsystPlain[T Float](v []T) (T, error) {
	return PvsystTemperature(v[0], v[1], v[2], v[3], v[4], v[5], v[6])
}
func rossPlain[T Float](v []T) (T, error) { return RossTemperature(v[0], v[1], v[2]) }
func noctSimplePlain[T Float](v []T) (T, error) {
	return NoctSimpleTemperature(v[0], v[1], v[2], v[3], v[4])
}

func genericLinPlain[T Float](v []T) (T, error) {
	return GenericLinearTemperature(v[0], v[1], v[2], v[3], v[4], v[5], v[6])
}

// SandiaModuleTemperatureU is SandiaModuleTemperature for measured inputs.
func SandiaModuleTemperatureU[T Float](poaGlobal, tempAir, windSpeed, a, b Measured[T]) (Uncertain[T], error) {
	return uform(sandiaModuleSpec, sandiaModulePlain[T], sandiaModuleGrad, poaGlobal, tempAir, windSpeed, a, b)
}

// SandiaModuleTemperaturePropagate is SandiaModuleTemperature with slices, an optional correlation matrix and the full gradient.
func SandiaModuleTemperaturePropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return pform(sandiaModuleSpec, sandiaModulePlain[T], sandiaModuleGrad, values, stdDevs, correlation)
}

// SandiaCellTemperatureU is SandiaCellTemperature for measured inputs.
func SandiaCellTemperatureU[T Float](poaGlobal, tempAir, windSpeed, a, b, deltaT Measured[T]) (Uncertain[T], error) {
	return uform(sandiaCellSpec, sandiaCellPlain[T], sandiaCellGrad, poaGlobal, tempAir, windSpeed, a, b, deltaT)
}

// SandiaCellTemperaturePropagate is SandiaCellTemperature with slices, an optional correlation matrix and the full gradient.
func SandiaCellTemperaturePropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return pform(sandiaCellSpec, sandiaCellPlain[T], sandiaCellGrad, values, stdDevs, correlation)
}

// FaimanTemperatureU is FaimanTemperature for measured inputs.
func FaimanTemperatureU[T Float](poaGlobal, tempAir, windSpeed, u0, u1 Measured[T]) (Uncertain[T], error) {
	return uform(faimanSpec, faimanPlain[T], faimanGrad, poaGlobal, tempAir, windSpeed, u0, u1)
}

// FaimanTemperaturePropagate is FaimanTemperature with slices, an optional correlation matrix and the full gradient.
func FaimanTemperaturePropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return pform(faimanSpec, faimanPlain[T], faimanGrad, values, stdDevs, correlation)
}

// PvsystTemperatureU is PvsystTemperature for measured inputs.
func PvsystTemperatureU[T Float](poaGlobal, tempAir, windSpeed, uc, uv, moduleEfficiency, alphaAbsorption Measured[T]) (Uncertain[T], error) {
	return uform(pvsystSpec, pvsystPlain[T], pvsystGrad, poaGlobal, tempAir, windSpeed, uc, uv, moduleEfficiency, alphaAbsorption)
}

// PvsystTemperaturePropagate is PvsystTemperature with slices, an optional correlation matrix and the full gradient.
func PvsystTemperaturePropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return pform(pvsystSpec, pvsystPlain[T], pvsystGrad, values, stdDevs, correlation)
}

// RossTemperatureU is RossTemperature for measured inputs.
func RossTemperatureU[T Float](poaGlobal, tempAir, noct Measured[T]) (Uncertain[T], error) {
	return uform(rossSpec, rossPlain[T], rossGrad, poaGlobal, tempAir, noct)
}

// RossTemperaturePropagate is RossTemperature with slices, an optional correlation matrix and the full gradient.
func RossTemperaturePropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return pform(rossSpec, rossPlain[T], rossGrad, values, stdDevs, correlation)
}

// NoctSimpleTemperatureU is NoctSimpleTemperature for measured inputs.
func NoctSimpleTemperatureU[T Float](poaGlobal, tempAir, noct, moduleEfficiency, transmittanceAbsorptance Measured[T]) (Uncertain[T], error) {
	return uform(noctSimpleSpec, noctSimplePlain[T], noctSimpleGrad, poaGlobal, tempAir, noct, moduleEfficiency, transmittanceAbsorptance)
}

// NoctSimpleTemperaturePropagate is NoctSimpleTemperature with slices, an optional correlation matrix and the full gradient.
func NoctSimpleTemperaturePropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return pform(noctSimpleSpec, noctSimplePlain[T], noctSimpleGrad, values, stdDevs, correlation)
}

// GenericLinearTemperatureU is GenericLinearTemperature for measured inputs.
func GenericLinearTemperatureU[T Float](poaGlobal, tempAir, windSpeed, uConst, duWind, moduleEfficiency, absorptance Measured[T]) (Uncertain[T], error) {
	return uform(genericLinSpec, genericLinPlain[T], genericLinGrad, poaGlobal, tempAir, windSpeed, uConst, duWind, moduleEfficiency, absorptance)
}

// GenericLinearTemperaturePropagate is GenericLinearTemperature with slices, an optional correlation matrix and the full gradient.
func GenericLinearTemperaturePropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return pform(genericLinSpec, genericLinPlain[T], genericLinGrad, values, stdDevs, correlation)
}
