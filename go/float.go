// Package solar uses standard-library math wrappers for the Go port.
// Abs and floor are exact for finite inputs; sqrt is correctly rounded in
// float64, as in libm. For float32, abs and floor stay exact; sqrt is evaluated
// in float64 then rounded to float32 (double rounding is possible). The other
// math wrappers use Go algorithms rather than Rust libm, also evaluating
// float32 inputs in float64 before rounding. Agreement is within the model
// fixture tolerances, rather than a promise of identical transcendental bits.
package solar

import "math"

func is32[T Float]() bool { return T(16777217) == T(16777216) }

func epsilon[T Float]() T {
	if is32[T]() {
		return T(0x1p-23)
	}
	return T(0x1p-52)
}

func fromF64[T Float](v float64) T { return T(v) }
func toF64[T Float](v T) float64   { return float64(v) }

func fmin[T Float](x, y T) T {
	if x < y {
		return x
	}
	return y
}

func fmax[T Float](x, y T) T {
	if x > y {
		return x
	}
	return y
}

func isNaN[T Float](x T) bool    { return math.IsNaN(float64(x)) }
func isFinite[T Float](x T) bool { return !isNaN(x) && !math.IsInf(float64(x), 0) }
func abs[T Float](x T) T         { return T(math.Abs(float64(x))) }
func floor[T Float](x T) T       { return T(math.Floor(float64(x))) }
func sqrt[T Float](x T) T        { return T(math.Sqrt(float64(x))) }
func powf[T Float](x, y T) T     { return T(math.Pow(float64(x), float64(y))) }
func exp[T Float](x T) T         { return T(math.Exp(float64(x))) }

//nolint:revive // Keep the helper name of the Rust Float trait.
func exp_m1[T Float](x T) T { return T(math.Expm1(float64(x))) }
func ln[T Float](x T) T     { return T(math.Log(float64(x))) }

//nolint:revive // Keep the helper name of the Rust Float trait.
func ln_1p[T Float](x T) T    { return T(math.Log1p(float64(x))) }
func sin[T Float](x T) T      { return T(math.Sin(float64(x))) }
func cos[T Float](x T) T      { return T(math.Cos(float64(x))) }
func tan[T Float](x T) T      { return T(math.Tan(float64(x))) }
func asin[T Float](x T) T     { return T(math.Asin(float64(x))) }
func acos[T Float](x T) T     { return T(math.Acos(float64(x))) }
func atan[T Float](x T) T     { return T(math.Atan(float64(x))) }
func atan2[T Float](y, x T) T { return T(math.Atan2(float64(y), float64(x))) }
func radians[T Float](x T) T  { return x * T(fromF64[T](math.Pi)/180) }
func degrees[T Float](x T) T  { return x * T(180/fromF64[T](math.Pi)) }

func checkFinite[T Float](name string, v T) error {
	if isFinite(v) {
		return nil
	}
	return &InvalidInputError{Name: name, Reason: "must be finite"}
}

func checkRange[T Float](name string, v, lo, hi T) error {
	if isFinite(v) && v >= lo && v <= hi {
		return nil
	}
	return &InvalidInputError{Name: name, Reason: "must be finite and in its stated interval"}
}

func checkHalfOpen[T Float](name string, v, lo, hi T) error {
	if isFinite(v) && v >= lo && v < hi {
		return nil
	}
	return &InvalidInputError{Name: name, Reason: "must be finite and in its stated half-open interval"}
}

func checkPositive[T Float](name string, v T) error {
	if isFinite(v) && v > 0 {
		return nil
	}
	return &InvalidInputError{Name: name, Reason: "must be finite and greater than 0"}
}

func value[T Float](v T) (T, error) {
	if isFinite(v) {
		return v, nil
	}
	return 0, &NoValueError{Reason: "the result is not a finite value of the type"}
}
