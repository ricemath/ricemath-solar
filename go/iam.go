package solar

import (
	"math"
	"sort"
)

func iamValue[T Float](aoi T, err error, f func() T) (T, error) {
	if err = temperatureChecks(checkRange("aoi", aoi, 0, 180), err); err != nil {
		return 0, err
	}
	if aoi >= 90 {
		return 0, nil
	}
	return value(f())
}

// AshraeIam returns max(1-b0*(1/cos(aoi)-1),0), dimensionless.
// aoi is degrees in [0,180]; b0 is finite and nonnegative.
// Angles at least 90 degrees return zero after all arguments are checked.
// InvalidInputError identifies aoi then b0; NoValueError reports nonfinite output.
func AshraeIam[T Float](aoi, b0 T) (T, error) {
	return iamValue(aoi, checkRange("b0", b0, 0, T(math.Inf(1))), func() T {
		t := radians(aoi)
		s := sin(t / 2)
		return fmax(1-b0*(2*(s*s))/cos(t), 0)
	})
}

// MartinRuizIam returns expm1(-cos(aoi)/ar)/expm1(-1/ar), dimensionless.
// aoi is degrees in [0,180]; ar is finite and positive.
// Angles at least 90 degrees return zero after all arguments are checked.
// InvalidInputError identifies aoi then a_r; NoValueError reports nonfinite output.
func MartinRuizIam[T Float](aoi, ar T) (T, error) {
	return iamValue(aoi, checkPositive("a_r", ar), func() T { return expM1(-(cos(radians(aoi)) / ar)) / expM1(-(1 / ar)) })
}

// PhysicalIam returns the Fresnel transmission and absorption ratio, dimensionless.
// It uses exp(-extinction*thickness*(1/cos(tr)-1)) and the unpolarized
// Fresnel transmission normalized at normal incidence, with tr=asin(sin(aoi)/n).
// aoi is degrees in [0,180], n>=1, extinction>=0 in 1/m, thickness>=0 in m.
// All inputs must be finite. InvalidInputError names the first invalid argument;
// NoValueError reports nonfinite output.
func PhysicalIam[T Float](aoi, n, extinction, thickness T) (T, error) {
	return iamValue(aoi, temperatureChecks(checkRange("n", n, 1, T(math.Inf(1))), checkRange("extinction", extinction, 0, T(math.Inf(1))), checkRange("thickness", thickness, 0, T(math.Inf(1)))), func() T {
		if aoi == 0 {
			return 1
		}
		t := radians(aoi)
		tr := asin(sin(t) / n)
		sm, sp, tm, tp := sin(tr-t), sin(tr+t), tan(tr-t), tan(tr+t)
		rs, rp := (sm*sm)/(sp*sp), (tm*tm)/(tp*tp)
		sh := sin(tr / 2)
		absorb := exp(-(extinction * thickness) * (2 * (sh * sh)) / cos(tr))
		n1 := n + 1
		return absorb * (1 - (rs+rp)/2) * ((n1 * n1) / (4 * n))
	})
}

// SchlickIam returns 1-(1-cos(aoi))^5, dimensionless, or zero for aoi>=90.
// aoi is degrees in [0,180]. InvalidInputError identifies invalid aoi;
// NoValueError reports nonfinite output.
func SchlickIam[T Float](aoi T) (T, error) {
	return iamValue(aoi, nil, func() T {
		s := sin(radians(aoi) / 2)
		r := 2 * (s * s)
		r2 := r * r
		return 1 - T(r2*r2*r)
	})
}

// SapmIam returns max(sum(b[i]*aoi^i),0), dimensionless, or zero for aoi>=90.
// aoi is degrees in [0,180]; b contains six finite polynomial coefficients.
// InvalidInputError identifies aoi then b, including at angles at least 90;
// NoValueError reports nonfinite output.
func SapmIam[T Float](aoi T, b [6]T) (T, error) {
	return iamValue(aoi, temperatureChecks(checkFinite("b", b[0]), checkFinite("b", b[1]), checkFinite("b", b[2]), checkFinite("b", b[3]), checkFinite("b", b[4]), checkFinite("b", b[5])), func() T { return fmax(spaPoly(aoi, b[:]), 0) })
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
// InvalidInputError identifies aoi, lengths, angles, then values in that order;
// NoValueError reports nonfinite output.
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
	i := sort.Search(len(angles), func(i int) bool { return aoi < angles[i] })
	t := (aoi - angles[i-1]) / (angles[i] - angles[i-1])
	return value(values[i-1] + T((values[i]-values[i-1])*t))
}
