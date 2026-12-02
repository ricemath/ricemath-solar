package solar

import "math"

// temperatureChecks returns the first input error, preserving signature order.
func temperatureChecks(checks ...error) error {
	for _, err := range checks {
		if err != nil {
			return err
		}
	}
	return nil
}

func temperatureInputs[T Float](poa, air, wind T) error {
	return temperatureChecks(checkRange("poa_global", poa, 0, T(math.Inf(1))), checkFinite("temp_air", air), checkRange("wind_speed", wind, 0, T(math.Inf(1))))
}

func minNormal[T Float]() T {
	if is32[T]() {
		return T(0x1p-126)
	}
	return T(0x1p-1022)
}

func checkedTemperature[T Float](err error, f func() (T, error)) (T, error) {
	if err != nil {
		return 0, err
	}
	return f()
}

// SandiaModuleTemperature returns poaGlobal*exp(a+b*windSpeed)+tempAir in degrees C.
// Irradiance is W/m² and wind is m/s. Errors identify invalid inputs or a nonfinite result.
func SandiaModuleTemperature[T Float](poaGlobal, tempAir, windSpeed, a, b T) (T, error) {
	return checkedTemperature(temperatureChecks(temperatureInputs(poaGlobal, tempAir, windSpeed), checkFinite("a", a), checkFinite("b", b)), func() (T, error) { return value(T(poaGlobal*exp(a+T(b*windSpeed))) + tempAir) })
}

// SandiaCellTemperature adds poaGlobal/1000*deltaT to Sandia module temperature, in degrees C.
// Irradiance is W/m², wind is m/s and deltaT is degrees C. Errors identify invalid inputs or a nonfinite result.
func SandiaCellTemperature[T Float](poaGlobal, tempAir, windSpeed, a, b, deltaT T) (T, error) {
	if err := temperatureChecks(temperatureInputs(poaGlobal, tempAir, windSpeed), checkFinite("a", a), checkFinite("b", b), checkFinite("delta_t", deltaT)); err != nil {
		return 0, err
	}
	module, err := SandiaModuleTemperature(poaGlobal, tempAir, windSpeed, a, b)
	if err != nil {
		return 0, err
	}
	return value(module + T(poaGlobal/1000*deltaT))
}

// FaimanTemperature returns tempAir+poaGlobal/(u0+u1*windSpeed) in degrees C.
// Irradiance is W/m², wind is m/s and loss is W/(m² K). Errors identify invalid inputs or a nonfinite result.
func FaimanTemperature[T Float](poaGlobal, tempAir, windSpeed, u0, u1 T) (T, error) {
	return checkedTemperature(temperatureChecks(temperatureInputs(poaGlobal, tempAir, windSpeed), checkPositive("u0", u0), checkRange("u1", u1, 0, T(math.Inf(1)))), func() (T, error) { return value(tempAir + poaGlobal/(u0+T(u1*windSpeed))) })
}

// PvsystTemperature returns tempAir+poaGlobal*alphaAbsorption*(1-moduleEfficiency)/(uc+uv*windSpeed), in degrees C.
// Irradiance is W/m², wind is m/s; efficiency and absorption are fractions. Errors identify invalid inputs or a nonfinite result.
func PvsystTemperature[T Float](poaGlobal, tempAir, windSpeed, uc, uv, moduleEfficiency, alphaAbsorption T) (T, error) {
	return checkedTemperature(temperatureChecks(temperatureInputs(poaGlobal, tempAir, windSpeed), checkPositive("u_c", uc), checkRange("u_v", uv, 0, T(math.Inf(1))), checkHalfOpen("module_efficiency", moduleEfficiency, 0, 1), checkRange("alpha_absorption", alphaAbsorption, 0, 1)), func() (T, error) {
		return value(tempAir + poaGlobal*alphaAbsorption*(1-moduleEfficiency)/(uc+T(uv*windSpeed)))
	})
}

// RossTemperature returns tempAir+(noct-20)/800*poaGlobal in degrees C.
// Irradiance is W/m² and noct is degrees C (>20). Errors identify invalid inputs or a nonfinite result.
func RossTemperature[T Float](poaGlobal, tempAir, noct T) (T, error) {
	return checkedTemperature(temperatureChecks(checkRange("poa_global", poaGlobal, 0, T(math.Inf(1))), checkFinite("temp_air", tempAir), checkPositive("noct", noct-20)), func() (T, error) { return value(tempAir + T((noct-20)/800*poaGlobal)) })
}

// NoctSimpleTemperature returns tempAir+poaGlobal/800*(noct-20)*(1-moduleEfficiency/transmittanceAbsorptance), in degrees C.
// Irradiance is W/m²; efficiency and optical inputs are fractions. Errors identify invalid inputs or a nonfinite result.
func NoctSimpleTemperature[T Float](poaGlobal, tempAir, noct, moduleEfficiency, transmittanceAbsorptance T) (T, error) {
	return checkedTemperature(temperatureChecks(checkRange("poa_global", poaGlobal, 0, T(math.Inf(1))), checkFinite("temp_air", tempAir), checkPositive("noct", noct-20), checkHalfOpen("module_efficiency", moduleEfficiency, 0, 1), checkPositive("transmittance_absorptance", transmittanceAbsorptance), checkRange("transmittance_absorptance", transmittanceAbsorptance, minNormal[T](), 1)), func() (T, error) {
		return value(tempAir + T(poaGlobal/800*(noct-20)*(1-moduleEfficiency/transmittanceAbsorptance)))
	})
}

// GenericLinearTemperature returns tempAir+poaGlobal*(absorptance-moduleEfficiency)/(uConst+duWind*windSpeed), in degrees C.
// Irradiance is W/m², wind is m/s and absorptance and efficiency are fractions. Errors identify invalid inputs or a nonfinite result.
func GenericLinearTemperature[T Float](poaGlobal, tempAir, windSpeed, uConst, duWind, moduleEfficiency, absorptance T) (T, error) {
	return checkedTemperature(temperatureChecks(temperatureInputs(poaGlobal, tempAir, windSpeed), checkPositive("u_const", uConst), checkRange("du_wind", duWind, 0, T(math.Inf(1))), checkHalfOpen("module_efficiency", moduleEfficiency, 0, 1), checkPositive("absorptance", absorptance), checkRange("absorptance", absorptance, minNormal[T](), 1)), func() (T, error) {
		return value(tempAir + poaGlobal*(absorptance-moduleEfficiency)/(uConst+T(duWind*windSpeed)))
	})
}
