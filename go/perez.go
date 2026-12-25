package solar

import "math"

// PerezComponentsResult holds the three parts of the Perez sky diffuse irradiance in W/m². The parts are not clamped.
type PerezComponentsResult[T Float] struct {
	Isotropic   T // dhi*(1-F1)*cos²(tilt/2)
	Circumsolar T // dhi*F1*a/b
	Horizon     T // dhi*F2*sin(tilt)
}

// perezBins are the lower bounds of the sky clearness bins 2 to 8; bin 1 starts at 1.
var perezBins = [7]float64{1.065, 1.230, 1.500, 1.950, 2.800, 4.500, 6.200}

// perezCoef holds f11 f12 f13 f21 f22 f23 of bins 1 to 8.
var perezCoef = [8][6]float64{
	{-0.008, 0.588, -0.062, -0.060, 0.072, -0.022},
	{0.130, 0.683, -0.151, -0.019, 0.066, -0.029},
	{0.330, 0.487, -0.221, 0.055, -0.064, -0.026},
	{0.568, 0.187, -0.295, 0.109, -0.152, -0.014},
	{0.873, -0.392, -0.362, 0.226, -0.462, 0.001},
	{1.132, -1.237, -0.412, 0.288, -0.823, 0.056},
	{1.060, -1.600, -0.359, 0.264, -1.127, 0.131},
	{0.678, -0.327, -0.250, 0.156, -1.377, 0.251},
}

// PerezComponents splits the Perez 1990 sky diffuse irradiance on a tilted plane into isotropic, circumsolar and horizon parts, in W/m². Angles are degrees; dni, dhi and dniExtra are W/m²; airmassAbsolute has no unit. With dhi=0 every part is 0. The parts are not clamped. InvalidInputError checks degree angles as BeamComponent, then nonnegative finite dni and dhi, positive finite dni_extra, then nonnegative finite airmass_absolute. NoValueError reports a nonfinite result.
func PerezComponents[T Float](surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, dni, dhi, dniExtra, airmassAbsolute T) (PerezComponentsResult[T], error) {
	ca, caErr := CosAngleOfIncidence(surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth)
	if err := geometryInputs(caErr, checkRange("dni", dni, 0, T(math.Inf(1))), checkRange("dhi", dhi, 0, T(math.Inf(1))), checkPositive("dni_extra", dniExtra), checkRange("airmass_absolute", airmassAbsolute, 0, T(math.Inf(1)))); err != nil {
		return PerezComponentsResult[T]{}, err
	}
	if dhi == 0 {
		return PerezComponentsResult[T]{}, nil
	}
	z := radians(solarZenith)
	kz3 := T(T(1.041) * T(T(z*z)*z))
	e, err := value(T(T(T(dhi+dni)/dhi)+kz3) / (1 + kz3))
	if err != nil {
		return PerezComponentsResult[T]{}, err
	}
	bin := 0
	for _, b := range perezBins {
		if e >= T(b) {
			bin++
		}
	}
	var c [6]T
	for i, v := range perezCoef[bin] {
		c[i] = T(v)
	}
	d, err := value(T(dhi*airmassAbsolute) / dniExtra)
	if err != nil {
		return PerezComponentsResult[T]{}, err
	}
	f1 := fmax(T(T(c[0]+T(c[1]*d))+T(z*c[2])), 0)
	f2 := T(T(c[3]+T(c[4]*d)) + T(z*c[5]))
	a := fmax(ca, 0)
	b := fmax(cos(z), cos(radians(T(85))))
	t := radians(surfaceTilt)
	half := cos(t / 2)
	iso, err := value(T(dhi*(1-f1)) * T(half*half))
	if err != nil {
		return PerezComponentsResult[T]{}, err
	}
	circ, err := value(T(T(dhi*f1)*a) / b)
	if err != nil {
		return PerezComponentsResult[T]{}, err
	}
	hor, err := value(T(dhi*f2) * sin(t))
	if err != nil {
		return PerezComponentsResult[T]{}, err
	}
	return PerezComponentsResult[T]{Isotropic: iso, Circumsolar: circ, Horizon: hor}, nil
}

// PerezSkyDiffuse returns the Perez 1990 sky diffuse irradiance on a tilted plane in W/m²: the sum of the three PerezComponents parts, clamped to zero. Angles are degrees; dni, dhi and dniExtra are W/m²; airmassAbsolute is the absolute air mass. Errors are those of PerezComponents.
func PerezSkyDiffuse[T Float](surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, dni, dhi, dniExtra, airmassAbsolute T) (T, error) {
	p, err := PerezComponents(surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, dni, dhi, dniExtra, airmassAbsolute)
	if err != nil {
		return 0, err
	}
	y, err := value(T(p.Isotropic+p.Circumsolar) + p.Horizon)
	return fmax(y, 0), err
}
