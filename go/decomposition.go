package solar

import "math"

func positiveInf[T Float]() T { return T(math.Inf(1)) }

// ClearnessIndex returns min(ghi/(dniExtra*max(cos(radians(zenith)), 0.065)), 1), dimensionless.
// ghi and dniExtra are W/m² (ghi >= 0, dniExtra > 0); zenith is degrees in [0, 180].
// It returns InvalidInputError for the first bad input in that order and NoValueError for a nonfinite result.
func ClearnessIndex[T Float](ghi, zenith, dniExtra T) (T, error) {
	if err := temperatureChecks(checkRange("ghi", ghi, 0, positiveInf[T]()), checkRange("zenith", zenith, 0, 180), checkPositive("dni_extra", dniExtra)); err != nil {
		return 0, err
	}
	cz := fmax(cos(radians(zenith)), 0.065)
	return value(fmin(ghi/T(dniExtra*cz), 1))
}

// ErbsDiffuseFraction returns the dimensionless Erbs diffuse fraction for clearnessIndex in [0, 1]:
// 1-0.09*kt up to 0.22, a quartic in kt (Horner form) up to 0.8, else 0.165.
// It returns InvalidInputError for a clearnessIndex outside [0, 1] and NoValueError for a nonfinite result.
func ErbsDiffuseFraction[T Float](clearnessIndex T) (T, error) {
	if err := checkRange("clearness_index", clearnessIndex, 0, 1); err != nil {
		return 0, err
	}
	kt, df := clearnessIndex, T(0.165)
	if kt <= T(0.22) {
		df = 1 - T(0.09*kt)
	} else if kt <= T(0.8) {
		df = 0
		for _, c := range [...]float64{12.336, -16.638, 4.388, -0.1604, 0.9511} {
			df = T(df*kt) + T(c)
		}
	}
	return value(df)
}

func decomposeComponents[T Float](ghi, zenith, df T) (Components[T], error) {
	dni, dhi := T(0), ghi
	if zenith < 87 {
		dni, dhi = T(ghi*(1-df))/cos(radians(zenith)), T(ghi*df)
	}
	return componentsValue(ghi, dni, dhi)
}

func decompose[T Float](ghi, zenith, dniExtra T, fraction func(T) (T, error)) (Components[T], error) {
	kt, err := ClearnessIndex(ghi, zenith, dniExtra)
	if err != nil {
		return Components[T]{}, err
	}
	df, err := fraction(kt)
	if err != nil {
		return Components[T]{}, err
	}
	return decomposeComponents(ghi, zenith, df)
}

// Erbs splits ghi into Components using the Erbs fraction; irradiances are W/m², zenith is degrees.
// Zenith >= 87 gives Dni 0 and Dhi = ghi; else Dni = ghi*(1-df)/cos(zenith) and Dhi = ghi*df. Ghi is the input.
// It returns InvalidInputError as ClearnessIndex does and NoValueError for a nonfinite value.
func Erbs[T Float](ghi, zenith, dniExtra T) (Components[T], error) {
	return decompose(ghi, zenith, dniExtra, ErbsDiffuseFraction[T])
}

// BolandDiffuseFraction returns the dimensionless 1/(1+exp(a*(kt-b))) for clearnessIndex in [0, 1] and finite a, b.
// It returns InvalidInputError for the first bad input (clearness_index, a, b) and NoValueError for a nonfinite result.
func BolandDiffuseFraction[T Float](clearnessIndex, a, b T) (T, error) {
	if err := temperatureChecks(checkRange("clearness_index", clearnessIndex, 0, 1), checkFinite("a", a), checkFinite("b", b)); err != nil {
		return 0, err
	}
	return value(1 / (1 + exp(T(a*(clearnessIndex-b)))))
}

// Boland splits ghi into Components with the Boland fraction (parameters a and b), like Erbs; W/m² and degrees.
// It returns InvalidInputError for the first bad input in signature order and NoValueError for a nonfinite value.
func Boland[T Float](ghi, zenith, dniExtra, a, b T) (Components[T], error) {
	return decompose(ghi, zenith, dniExtra, func(kt T) (T, error) { return BolandDiffuseFraction(kt, a, b) })
}

// OrgillHollandsDiffuseFraction returns the dimensionless diffuse fraction for clearnessIndex in [0, 1]:
// 1-0.249*kt below 0.35, 1.557-1.84*kt through 0.75, else 0.177.
// It returns InvalidInputError for a bad clearnessIndex and NoValueError for a nonfinite result.
func OrgillHollandsDiffuseFraction[T Float](clearnessIndex T) (T, error) {
	if err := checkRange("clearness_index", clearnessIndex, 0, 1); err != nil {
		return 0, err
	}
	df := T(0.177)
	if clearnessIndex < T(0.35) {
		df = 1 - T(0.249*clearnessIndex)
	} else if clearnessIndex <= T(0.75) {
		df = T(1.557) - T(1.84*clearnessIndex)
	}
	return value(df)
}

// OrgillHollands splits ghi into Components with the Orgill-Hollands fraction, like Erbs; W/m² and degrees.
// It returns InvalidInputError for the first bad input in signature order and NoValueError for a nonfinite value.
func OrgillHollands[T Float](ghi, zenith, dniExtra T) (Components[T], error) {
	return decompose(ghi, zenith, dniExtra, OrgillHollandsDiffuseFraction[T])
}

// ClosureDni returns (ghi-dhi)/cos(zenith) in W/m²; ghi >= 0, 0 <= dhi <= ghi, zenith degrees in [0, 180].
// It returns InvalidInputError for the first bad input and NoValueError for zenith >= 90 or a nonfinite result.
func ClosureDni[T Float](ghi, dhi, zenith T) (T, error) {
	if err := temperatureChecks(checkRange("ghi", ghi, 0, positiveInf[T]()), checkRange("dhi", dhi, 0, ghi), checkRange("zenith", zenith, 0, 180)); err != nil {
		return 0, err
	}
	if zenith >= 90 {
		return 0, &NoValueError{Reason: "DNI closure requires zenith below 90 degrees"}
	}
	return value((ghi - dhi) / cos(radians(zenith)))
}

// ClosureGhi returns dhi+dni*max(cos(zenith), 0) in W/m²; dni, dhi >= 0, zenith degrees in [0, 180].
// It returns InvalidInputError for the first bad input and NoValueError for a nonfinite result.
func ClosureGhi[T Float](dni, dhi, zenith T) (T, error) {
	if err := temperatureChecks(checkRange("dni", dni, 0, positiveInf[T]()), checkRange("dhi", dhi, 0, positiveInf[T]()), checkRange("zenith", zenith, 0, 180)); err != nil {
		return 0, err
	}
	return value(dhi + T(dni*fmax(cos(radians(zenith)), 0)))
}

// ClosureDhi returns ghi-dni*max(cos(zenith), 0) in W/m²; ghi, dni >= 0, zenith degrees in [0, 180].
// It returns InvalidInputError for the first bad input and NoValueError for a negative or nonfinite result.
func ClosureDhi[T Float](ghi, dni, zenith T) (T, error) {
	if err := temperatureChecks(checkRange("ghi", ghi, 0, positiveInf[T]()), checkRange("dni", dni, 0, positiveInf[T]()), checkRange("zenith", zenith, 0, 180)); err != nil {
		return 0, err
	}
	dhi := ghi - T(dni*fmax(cos(radians(zenith)), 0))
	if dhi < 0 {
		return 0, &NoValueError{Reason: "closure gives negative diffuse irradiance"}
	}
	return value(dhi)
}

// ClearskyIndex returns the dimensionless min(ghi/clearskyGhi, maxIndex), or 0 for zero clearskyGhi.
// ghi and clearskyGhi are W/m² >= 0; maxIndex > 0 is checked even when clearskyGhi is 0.
// It returns InvalidInputError for the first bad input and NoValueError for a nonfinite result.
func ClearskyIndex[T Float](ghi, clearskyGhi, maxIndex T) (T, error) {
	if err := temperatureChecks(checkRange("ghi", ghi, 0, positiveInf[T]()), checkRange("clearsky_ghi", clearskyGhi, 0, positiveInf[T]()), checkPositive("max_index", maxIndex)); err != nil {
		return 0, err
	}
	if clearskyGhi == 0 {
		return value(T(0))
	}
	return value(fmin(ghi/clearskyGhi, maxIndex))
}
