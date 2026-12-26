package solar

import "math"

// Constants and fits of the DISC model: Maxwell, SERI/TR-215-3087 (1987), equations (3-3) and
// (3-8) to (3-17). The first constant of Knc is 0.866: the scanned report prints 0.886, struck out
// by hand and written as 0.866. Every function computes in float64 and rounds once to T.

// discHorner evaluates a polynomial with the highest power first.
func discHorner(c []float64, x float64) float64 {
	t := 0.0
	for _, k := range c {
		t = t*x + k
	}
	return t
}

// discKnFit returns Kn = max(Knc - dKn, 0) with the air mass capped at 12.
func discKnFit(kt, am float64) float64 {
	am = math.Min(am, 12)
	knc := discHorner([]float64{0.000014, -0.000653, 0.0121, -0.122, 0.866}, am)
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
	return math.Max(knc-(a+b*math.Exp(c*am)), 0)
}

func discZenith[T Float](zenith T) error {
	if err := checkRange("zenith", zenith, 0, 90); err != nil {
		return err
	}
	if zenith >= 90 {
		return &InvalidInputError{Name: "zenith", Reason: "must be below 90 degrees"}
	}
	return nil
}

// AirmassKasten1966 returns the dimensionless relative air mass 1/(cos z + 0.15 (93.885 - z)^-1.253)
// of the DISC report, with zenith z in degrees in [0, 90). The result is at least 1.
// It returns InvalidInputError for a nonfinite zenith or one outside [0, 90) and NoValueError for a
// nonfinite result.
func AirmassKasten1966[T Float](zenith T) (T, error) {
	if err := discZenith(zenith); err != nil {
		return 0, err
	}
	z := float64(zenith)
	return value(T(1 / (math.Cos(z*math.Pi/180) + 0.15*math.Pow(93.885-z, -1.253))))
}

// DiscKn returns the dimensionless DISC direct beam transmittance Kn, never below 0, for the
// clearness index kt in [0, 1] and the absolute air mass airmass > 0 (a value above 12 is set to 12).
// The coefficients change at kt = 0.60 (kt <= 0.60 uses the low set).
// It returns InvalidInputError for the first bad input (kt, then airmass) and NoValueError for a
// nonfinite result.
func DiscKn[T Float](kt, airmass T) (T, error) {
	if err := checkRange("kt", kt, 0, 1); err != nil {
		return 0, err
	}
	if err := checkPositive("airmass", airmass); err != nil {
		return 0, err
	}
	return value(T(discKnFit(float64(kt), float64(airmass))))
}

// Disc returns the direct normal irradiance in W/m² from the global horizontal irradiance ghi (>= 0,
// W/m²), the zenith in degrees in [0, 90), the extraterrestrial normal irradiance i0Normal (> 0, W/m²)
// and the absolute air mass airmassAbsolute (> 0, above 12 set to 12): I0n * Kn, never below 0.
// The clearness index above 1 is set to 1, and ghi = 0 gives 0.
// It returns InvalidInputError for the first bad input in argument order and NoValueError for a
// nonfinite result.
func Disc[T Float](ghi, zenith, i0Normal, airmassAbsolute T) (T, error) {
	if err := checkRange("ghi", ghi, 0, positiveInf[T]()); err != nil {
		return 0, err
	}
	if err := discZenith(zenith); err != nil {
		return 0, err
	}
	if err := checkPositive("i0_normal", i0Normal); err != nil {
		return 0, err
	}
	if err := checkPositive("airmass_absolute", airmassAbsolute); err != nil {
		return 0, err
	}
	g, i0 := float64(ghi), float64(i0Normal)
	if g == 0 {
		return value(T(0))
	}
	kt := math.Min(g/(i0*math.Cos(float64(zenith)*math.Pi/180)), 1)
	return value(T(i0 * discKnFit(kt, float64(airmassAbsolute))))
}
