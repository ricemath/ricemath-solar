package solar

import "math"

// HaurwitzGhi returns the Haurwitz clear-sky global horizontal irradiance in W/m²:
// 0 for zenith >= 90, else 1098*cz*exp(-0.059/cz) with cz = cos(radians(zenith)).
// zenith is the apparent zenith angle in degrees, in [0, 180].
// It returns InvalidInputError for a zenith outside that range and NoValueError for a nonfinite result.
func HaurwitzGhi[T Float](zenith T) (T, error) {
	if err := checkRange("zenith", zenith, 0, 180); err != nil {
		return 0, err
	}
	if zenith >= 90 {
		return value(T(0))
	}
	cz := cos(radians(zenith))
	return value(T(1098*cz) * exp(-T(0.059)/cz))
}

func ineichenInputs[T Float](zenith, airMass, linkeTurbidity, altitude, dniExtra T) error {
	return temperatureChecks(
		checkRange("zenith", zenith, 0, 180),
		checkPositive("air_mass", airMass),
		checkRange("linke_turbidity", linkeTurbidity, 1, T(math.Inf(1))),
		checkRange("altitude", altitude, -1000, 10000),
		checkPositive("dni_extra", dniExtra),
	)
}

func componentsValue[T Float](ghi, dni, dhi T) (Components[T], error) {
	var c Components[T]
	var err error
	if c.Ghi, err = value(ghi); err != nil {
		return Components[T]{}, err
	}
	if c.Dni, err = value(dni); err != nil {
		return Components[T]{}, err
	}
	if c.Dhi, err = value(dhi); err != nil {
		return Components[T]{}, err
	}
	return c, nil
}

// IneichenPerez returns the Ineichen-Perez clear-sky GHI, DNI and DHI in W/m², without Perez enhancement.
// With cz = cos(radians(zenith)), fh1 = exp(-altitude/8000), fh2 = exp(-altitude/1250) and tl1 = linkeTurbidity-1:
// ghi = (5.09e-5*altitude+0.868)*dniExtra*cz*exp(-(cg2*airMass*(fh1+fh2*tl1))), with cg2 = 3.92e-5*altitude+0.0387;
// dni is the smaller of ghi*(1-q)/cz and (0.664+0.163/fh1)*dniExtra*exp(-0.09*airMass*tl1);
// dhi is ghi*q for the first, else ghi-dni*cz. Zenith >= 90 gives zero components.
// Units: zenith degrees in [0, 180], airMass > 0 (absolute), linkeTurbidity >= 1, altitude metres in [-1000, 10000], dniExtra W/m² > 0.
// It returns InvalidInputError for the first bad input in argument order, and NoValueError for a nonfinite component.
func IneichenPerez[T Float](zenith, airMass, linkeTurbidity, altitude, dniExtra T) (Components[T], error) {
	if err := ineichenInputs(zenith, airMass, linkeTurbidity, altitude, dniExtra); err != nil {
		return Components[T]{}, err
	}
	if zenith >= 90 {
		return componentsValue[T](0, 0, 0)
	}
	cz := cos(radians(zenith))
	fh1, fh2 := exp(-altitude/8000), exp(-altitude/1250)
	cg1, cg2 := T(5.09e-5*altitude)+0.868, T(3.92e-5*altitude)+0.0387
	tl1 := linkeTurbidity - 1
	ghi := T(T(cg1*dniExtra)*cz) * exp(-(T(cg2*airMass) * (fh1 + T(fh2*tl1))))
	b := T(0.664) + T(0.163)/fh1
	dni1 := T(b*dniExtra) * exp(-T(T(0.09*airMass)*tl1))
	q := (T(0.1) - T(0.2)*exp(-linkeTurbidity)) / (T(0.1) + T(0.882)/fh1)
	if dni2 := T(ghi*(1-q)) / cz; dni2 <= dni1 {
		return componentsValue(ghi, dni2, T(ghi*q))
	}
	return componentsValue(ghi, dni1, ghi-T(dni1*cz))
}
