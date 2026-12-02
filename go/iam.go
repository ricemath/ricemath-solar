package solar

import "math"

// AshraeIam returns max(1-b0*(1/cos(aoi)-1),0), a dimensionless modifier.
// Angles are degrees in [0,180]; b0 is finite and nonnegative.
// Errors identify invalid inputs in argument order or a nonfinite result.
func AshraeIam[T Float](aoi, b0 T) (T, error) {
	if err := temperatureChecks(checkRange("aoi", aoi, 0, 180), checkRange("b0", b0, 0, T(math.Inf(1)))); err != nil {
		return 0, err
	}
	if aoi >= 90 {
		return 0, nil
	}
	t := radians(aoi)
	s := sin(t / 2)
	return value(fmax(1-b0*(2*(s*s))/cos(t), 0))
}

// MartinRuizIam returns expm1(-cos(aoi)/ar)/expm1(-1/ar), dimensionless.
// Angles are degrees in [0,180]; ar is finite and positive.
// Errors identify invalid aoi then a_r, or a nonfinite result.
func MartinRuizIam[T Float](aoi, ar T) (T, error) {
	if err := temperatureChecks(checkRange("aoi", aoi, 0, 180), checkPositive("a_r", ar)); err != nil {
		return 0, err
	}
	if aoi >= 90 {
		return 0, nil
	}
	return value(expM1(-(cos(radians(aoi)) / ar)) / expM1(-(1 / ar)))
}

// PhysicalIam returns the Fresnel transmission and absorption ratio, dimensionless.
// Angles are degrees in [0,180], n>=1, extinction>=0 in 1/m, thickness>=0 in m.
// Errors identify invalid inputs in argument order or a nonfinite result.
func PhysicalIam[T Float](aoi, n, extinction, thickness T) (T, error) {
	if err := temperatureChecks(checkRange("aoi", aoi, 0, 180), checkRange("n", n, 1, T(math.Inf(1))), checkRange("extinction", extinction, 0, T(math.Inf(1))), checkRange("thickness", thickness, 0, T(math.Inf(1)))); err != nil {
		return 0, err
	}
	if aoi >= 90 {
		return 0, nil
	}
	if aoi == 0 {
		return 1, nil
	}
	t := radians(aoi)
	tr := asin(sin(t) / n)
	sm, sp, tm, tp := sin(tr-t), sin(tr+t), tan(tr-t), tan(tr+t)
	rs, rp := (sm*sm)/(sp*sp), (tm*tm)/(tp*tp)
	sh := sin(tr / 2)
	absorb := exp(-(extinction * thickness) * (2 * (sh * sh)) / cos(tr))
	n1 := n + 1
	return value(absorb * (1 - (rs+rp)/2) * ((n1 * n1) / (4 * n)))
}

// SchlickIam returns 1-(1-cos(aoi))^5, dimensionless, or zero for aoi>=90.
// aoi is in degrees in [0,180]. Errors identify invalid aoi or a nonfinite result.
func SchlickIam[T Float](aoi T) (T, error) {
	if err := checkRange("aoi", aoi, 0, 180); err != nil {
		return 0, err
	}
	if aoi >= 90 {
		return 0, nil
	}
	s := sin(radians(aoi) / 2)
	r := 2 * (s * s)
	r2 := r * r
	return value(1 - T(r2*r2*r))
}

// SapmIam returns max(sum(b[i]*aoi^i),0), dimensionless, or zero for aoi>=90.
// aoi is degrees in [0,180]; b contains finite polynomial coefficients.
// Errors identify invalid aoi then b, or a nonfinite result.
func SapmIam[T Float](aoi T, b [6]T) (T, error) {
	if err := checkRange("aoi", aoi, 0, 180); err != nil {
		return 0, err
	}
	for _, c := range b {
		if err := checkFinite("b", c); err != nil {
			return 0, err
		}
	}
	if aoi >= 90 {
		return 0, nil
	}
	v := b[5]
	for i := 4; i >= 0; i-- {
		v = T(v*aoi) + b[i]
	}
	return value(fmax(v, 0))
}

func iamTableChecks[T Float](angles, values []T) error {
	if len(angles) < 2 {
		return &InvalidInputError{Name: "angles", Reason: "needs at least 2 knots"}
	}
	if len(values) != len(angles) {
		return &InvalidInputError{Name: "values", Reason: "must have the same length as angles"}
	}
	for _, a := range angles {
		if err := checkRange("angles", a, 0, 90); err != nil {
			return err
		}
	}
	for i := 1; i < len(angles); i++ {
		if angles[i] <= angles[i-1] {
			return &InvalidInputError{Name: "angles", Reason: "must be strictly rising"}
		}
	}
	for _, v := range values {
		if err := checkRange("values", v, 0, T(math.Inf(1))); err != nil {
			return err
		}
	}
	return nil
}

// TableIam linearly interpolates dimensionless values at angle knots in degrees,
// clamping to endpoint values. aoi is in [0,180]; at least two strictly rising
// angles in [0,90] and equally many nonnegative finite values are required.
// Errors identify aoi, lengths, angles, then values, or a nonfinite result.
func TableIam[T Float](aoi T, angles, values []T) (T, error) {
	if err := temperatureChecks(checkRange("aoi", aoi, 0, 180), iamTableChecks(angles, values)); err != nil {
		return 0, err
	}
	last := len(angles) - 1
	if aoi <= angles[0] {
		return value(values[0])
	}
	if aoi >= angles[last] {
		return value(values[last])
	}
	for i := 1; i < len(angles); i++ {
		if aoi < angles[i] {
			t := (aoi - angles[i-1]) / (angles[i] - angles[i-1])
			return value(values[i-1] + T((values[i]-values[i-1])*t))
		}
	}
	return value(values[last])
}
