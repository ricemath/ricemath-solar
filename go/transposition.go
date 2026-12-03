package solar

import "math"

func checkIrradiance[T Float](name string, v T) error { return checkRange(name, v, 0, T(math.Inf(1))) }
func square[T Float](v T) T                           { return v * v }

// IsotropicSkyDiffuse returns dhi*cos²(tilt/2) in W/m², using degrees. InvalidInputError checks finite surface_tilt [0,180], then nonnegative finite dhi. NoValueError reports a nonfinite result.
func IsotropicSkyDiffuse[T Float](surfaceTilt, dhi T) (T, error) {
	return checkedTemperature(geometryInputs(checkRange("surface_tilt", surfaceTilt, 0, 180), checkRange("dhi", dhi, 0, T(math.Inf(1)))), func() (T, error) { return value(dhi * square(cos(radians(surfaceTilt)/2))) })
}

// GroundDiffuse returns ghi*albedo*sin²(tilt/2) in W/m², using degrees. InvalidInputError checks finite surface_tilt [0,180], nonnegative finite ghi, then finite albedo [0,1]. NoValueError reports a nonfinite result.
func GroundDiffuse[T Float](surfaceTilt, ghi, albedo T) (T, error) {
	return checkedTemperature(geometryInputs(checkRange("surface_tilt", surfaceTilt, 0, 180), checkRange("ghi", ghi, 0, T(math.Inf(1))), checkRange("albedo", albedo, 0, 1)), func() (T, error) { return value(T(ghi*albedo) * square(sin(radians(surfaceTilt)/2))) })
}

// BeamComponent returns dni*max(cos(aoi),0) in W/m². Angles are degrees. InvalidInputError checks tilt and zenith [0,180], azimuths [-360,360], in signature order, then nonnegative finite dni. NoValueError reports overflow.
func BeamComponent[T Float](surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, dni T) (T, error) {
	ca, err := CosAngleOfIncidence(surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth)
	return checkedTemperature(geometryInputs(err, checkRange("dni", dni, 0, T(math.Inf(1)))), func() (T, error) { return value(dni * fmax(ca, 0)) })
}

// HayDaviesSkyDiffuse returns dhi*(Ai*Rb+(1-Ai)*cos²(tilt/2)) in W/m². Ai=dni/dniExtra is unclamped; Rb=max(cos(aoi),0)/max(cos(zenith),0.01745). InvalidInputError checks degree angles as BeamComponent, then nonnegative finite dni and dhi, then positive finite dni_extra. NoValueError reports overflow.
func HayDaviesSkyDiffuse[T Float](surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, dni, dhi, dniExtra T) (T, error) {
	ca, err := CosAngleOfIncidence(surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth)
	return checkedTemperature(geometryInputs(err, checkRange("dni", dni, 0, T(math.Inf(1))), checkRange("dhi", dhi, 0, T(math.Inf(1))), checkPositive("dni_extra", dniExtra)), func() (T, error) {
		ai := dni / dniExtra
		cz := fmax(cos(radians(solarZenith)), T(0.01745))
		rb := fmax(ca, 0) / cz
		c := cos(radians(surfaceTilt) / 2)
		return value(dhi * (T(ai*rb) + T((1-ai)*T(c*c))))
	})
}

// ReindlSkyDiffuse returns the Hay-Davies form with horizon factor 1+sqrt(dni*cos(z)/ghi)*sin³(tilt/2), in W/m², clamped to zero. The factor is 1 at ghi=0. InvalidInputError checks degree angles as BeamComponent, then nonnegative finite dni, ghi, dhi, then positive finite dni_extra. NoValueError reports nonfinite arithmetic, including a negative root.
func ReindlSkyDiffuse[T Float](surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, dni, ghi, dhi, dniExtra T) (T, error) {
	ca, err := CosAngleOfIncidence(surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth)
	if err = geometryInputs(err, checkRange("dni", dni, 0, T(math.Inf(1))), checkRange("ghi", ghi, 0, T(math.Inf(1))), checkRange("dhi", dhi, 0, T(math.Inf(1))), checkPositive("dni_extra", dniExtra)); err != nil {
		return 0, err
	}
	ai, err := value(dni / dniExtra)
	if err != nil {
		return 0, err
	}
	cz := cos(radians(solarZenith))
	rb := fmax(ca, 0) / fmax(cz, T(0.01745))
	f := T(0)
	if ghi != 0 {
		f, err = value(sqrt(T(dni*cz) / ghi))
		if err != nil {
			return 0, err
		}
	}
	s := sin(radians(surfaceTilt) / 2)
	c := cos(radians(surfaceTilt) / 2)
	sky := T(c * c)
	y, err := value(dhi * (T(ai*rb) + T(T((1-ai)*sky)*(1+T(f*T(T(s*s)*s))))))
	return fmax(y, 0), err
}

// KlucherSkyDiffuse returns dhi*cos²(b/2)*(1+F*sin³(b/2))* (1+F*cos²(aoi)*sin³(z)) in W/m², clamped to zero; F=1-(dhi/ghi)², or zero at ghi=0. InvalidInputError checks degree angles as BeamComponent, then nonnegative finite ghi and dhi. NoValueError reports nonfinite arithmetic.
func KlucherSkyDiffuse[T Float](surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, ghi, dhi T) (T, error) {
	ca, err := CosAngleOfIncidence(surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth)
	if err = geometryInputs(err, checkRange("ghi", ghi, 0, T(math.Inf(1))), checkRange("dhi", dhi, 0, T(math.Inf(1)))); err != nil {
		return 0, err
	}
	ratio := T(1)
	if ghi != 0 {
		ratio = dhi / ghi
	}
	f, err := value(1 - T(ratio*ratio))
	if err != nil {
		return 0, err
	}
	s, sz := sin(radians(surfaceTilt)/2), sin(radians(solarZenith))
	c := cos(radians(surfaceTilt) / 2)
	sky := T(c * c)
	y, err := value(T(T(dhi*sky)*(1+T(f*T(T(s*s)*s)))) * (1 + T(T(f*T(ca*ca))*T(T(sz*sz)*sz))))
	return fmax(y, 0), err
}

// KingSkyDiffuse returns dhi*cos²(b/2)+ghi*(0.012*z-0.04)*sin²(b/2) in W/m², clamped to zero. InvalidInputError checks finite surface_tilt and solar_zenith in [0,180] degrees, then nonnegative finite ghi and dhi. NoValueError reports nonfinite arithmetic.
func KingSkyDiffuse[T Float](surfaceTilt, solarZenith, ghi, dhi T) (T, error) {
	return checkedTemperature(geometryInputs(checkRange("surface_tilt", surfaceTilt, 0, 180), checkRange("solar_zenith", solarZenith, 0, 180), checkRange("ghi", ghi, 0, T(math.Inf(1))), checkRange("dhi", dhi, 0, T(math.Inf(1)))), func() (T, error) {
		y, err := value(dhi*square(cos(radians(surfaceTilt)/2)) + T(T(ghi*(T(T(0.012)*solarZenith)-T(0.04)))*square(sin(radians(surfaceTilt)/2))))
		return fmax(y, 0), err
	})
}
