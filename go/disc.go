package solar

import "math"

// The DISC model of Maxwell, SERI/TR-215-3087 (1987), eqs (3-3) and (3-8) to (3-17). The first
// constant of Knc is 0.866 (the scanned report prints 0.886, struck out by hand and written as 0.866).
// Both float types compute in float64 and round once, as the Rust crate does.

// discHorner evaluates a polynomial with the highest power first.
func discHorner(c []float64, x float64) float64 {
	t := 0.0
	for _, k := range c {
		t = float64(t*x) + k
	}
	return t
}

func discKnc(am float64) float64 {
	return discHorner([]float64{0.000014, -0.000653, 0.0121, -0.122, 0.866}, am)
}

func discDeltaKn(kt, am float64) float64 {
	var a, b, c float64
	if kt <= 0.60 {
		a = discHorner([]float64{-2.222, 2.286, -1.56, 0.512}, kt)
		b = discHorner([]float64{0.962, 0.370}, kt)
		c = discHorner([]float64{-2.048, 0.932, -0.280}, kt)
	} else {
		a = discHorner([]float64{11.56, -27.49, 21.77, -5.743}, kt)
		b = discHorner([]float64{31.90, 66.05, -118.5, 41.40}, kt)
		c = discHorner([]float64{73.81, -222.0, 184.2, -47.01}, kt)
	}
	return a + float64(b*math.Exp(float64(c*am)))
}

// discFit returns Kn = max(Knc - dKn, 0) with the air mass capped at 12.
func discFit(kt, am float64) float64 {
	am = math.Min(am, 12)
	return math.Max(discKnc(am)-discDeltaKn(kt, am), 0)
}

// AirmassKasten1966 returns the dimensionless relative air mass 1/(cos z + 0.15*(93.885-z)^-1.253) of
// the DISC report; zenith is degrees in [0, 90) and the result is at least 1.
// It returns InvalidInputError for a nonfinite zenith or one outside [0, 90) and NoValueError for a nonfinite result.
func AirmassKasten1966[T Float](zenith T) (T, error) {
	if err := checkHalfOpen("zenith", zenith, 0, 90); err != nil {
		return 0, err
	}
	z := float64(zenith)
	return value(T(1 / (math.Cos(z*math.Pi/180) + float64(0.15*math.Pow(93.885-z, -1.253))))) //nolint:mnd // constants of the report
}

// DiscKn returns the dimensionless DISC beam transmittance Kn = Knc - dKn, never below 0.
// kt is the clearness index in [0, 1]; airmass is the absolute air mass, above 0 (a value above 12 is set to 12).
// kt <= 0.60 uses the low coefficient set. It returns InvalidInputError for the first bad input (kt, airmass)
// and NoValueError for a nonfinite result.
func DiscKn[T Float](kt, airmass T) (T, error) {
	if err := temperatureChecks(checkRange("kt", kt, 0, 1), checkPositive("airmass", airmass)); err != nil {
		return 0, err
	}
	return value(T(discFit(float64(kt), float64(airmass))))
}

// Disc returns direct normal irradiance in W/m² from the DISC model: i0Normal*Kn, never below 0.
// ghi is W/m² >= 0; zenith is degrees in [0, 90); i0Normal is W/m² > 0; airmassAbsolute is > 0 (above 12 is set to 12).
// The clearness index above 1 is set to 1, and ghi = 0 gives 0.
// It returns InvalidInputError for the first bad input in argument order and NoValueError for a nonfinite result.
func Disc[T Float](ghi, zenith, i0Normal, airmassAbsolute T) (T, error) {
	if err := temperatureChecks(checkRange("ghi", ghi, 0, T(math.MaxFloat64)), checkHalfOpen("zenith", zenith, 0, 90), checkPositive("i0_normal", i0Normal), checkPositive("airmass_absolute", airmassAbsolute)); err != nil {
		return 0, err
	}
	if ghi == 0 {
		return value(T(0))
	}
	g, i0 := float64(ghi), float64(i0Normal)
	kt := math.Min(g/float64(i0*math.Cos(float64(zenith)*math.Pi/180)), 1)
	return value(T(float64(i0 * discFit(kt, float64(airmassAbsolute)))))
}
