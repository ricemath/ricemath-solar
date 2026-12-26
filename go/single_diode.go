package solar

import "math"

const (
	sdSRef   = 1000.0
	sdTRef   = 25.0
	sdKelvin = 273.15
	sdKEv    = 1.380649e-23 / 1.602176634e-19
	sdSteps  = 500
)

// DesotoParametersResult holds the five single-diode values at one irradiance and cell temperature.
// Il and I0 are A, A is V, Rs and Rsh are ohm. Rsh is infinite at zero irradiance.
type DesotoParametersResult[T Float] struct{ Il, I0, A, Rs, Rsh T }

// MaxPowerPointResult holds the maximum power point and the end points of a curve.
// Voltages are V, currents are A, power is W. FillFactor is 0 when ISc*VOc is 0.
type MaxPowerPointResult[T Float] struct{ VMp, IMp, PMp, ISc, VOc, FillFactor T }

func maxFloat[T Float]() T {
	if is32[T]() {
		return T(math.MaxFloat32)
	}
	m := math.MaxFloat64
	return T(m)
}

func checkShunt[T Float](name string, rsh T) error {
	if rsh > 0 {
		return nil
	}
	return &InvalidInputError{Name: name, Reason: "must be greater than 0 (infinite is allowed)"}
}

func checkCircuit[T Float](il, i0, a, rs, rsh T) error {
	return temperatureChecks(checkRange("il", il, 0, maxFloat[T]()), checkPositive("i0", i0), checkPositive("a", a), checkRange("rs", rs, 0, maxFloat[T]()), checkShunt("rsh", rsh))
}

type sdCircuit[T Float] struct{ il, i0, a, rs, invRsh T }

func newCircuit[T Float](il, i0, a, rs, rsh T) sdCircuit[T] {
	return sdCircuit[T]{il, i0, a, rs, T(1) / rsh}
}

func (c sdCircuit[T]) i(w T) T { return c.il - T(c.i0*expM1(T(w/c.a))) - T(w*c.invRsh) }
func (c sdCircuit[T]) di(w T) T {
	return -T(T(c.i0/c.a)*exp(T(w/c.a))) - c.invRsh
}
func (c sdCircuit[T]) v(w T) T   { return w - T(c.i(w)*c.rs) }
func (c sdCircuit[T]) dv(w T) T  { return 1 - T(c.di(w)*c.rs) }
func (c sdCircuit[T]) d2i(w T) T { return -T(T(c.i0/T(c.a*c.a)) * exp(T(w/c.a))) }

func (c sdCircuit[T]) wOc() T {
	hi := c.a * ln1p(T(c.il/c.i0))
	return sdSolve(0, hi, func(w T) (T, T) { return -c.i(w), -c.di(w) })
}

func (c sdCircuit[T]) wSc() T {
	return sdSolve(0, T(c.il*c.rs), func(w T) (T, T) { return c.v(w), c.dv(w) })
}

// sdSolve finds the root of an increasing f with f(lo) <= 0 <= f(hi): Newton step inside
// the bracket, bisection otherwise. It ends within 500 steps.
func sdSolve[T Float](lo, hi T, f func(T) (T, T)) T {
	if isNaN(hi) || hi <= lo {
		return lo
	}
	w, widthBefore := hi, hi-lo
	for step := 0; step < sdSteps; step++ {
		fw, dfw := f(w)
		if fw == 0 {
			return w
		}
		if fw > 0 || isNaN(fw) {
			hi = w
		} else {
			lo = w
		}
		width := hi - lo
		mid := lo + T(width*0.5)
		if mid <= lo || mid >= hi {
			return mid
		}
		newton := w - T(fw/dfw)
		stalled := step%2 == 1 && width > T(widthBefore*0.5)
		if step%2 == 1 {
			widthBefore = width
		}
		next := mid
		ok := isFinite(newton) && newton > lo && newton < hi && !stalled
		if ok {
			next = newton
			if abs(next-w) <= T(epsilon[T]()*2*abs(next)) {
				return next
			}
		}
		w = next
	}
	return w
}

// DesotoParameters calculates the five single-diode values from module reference values (De Soto model).
// s is W/m², tCell is degrees C, alphaSc is A/K, aRef is V, ilRef and i0Ref are A, rshRef and rs are ohm
// (rshRef may be infinite), egRef is eV and degDt is 1/K. Errors identify the first invalid input or a nonfinite result.
func DesotoParameters[T Float](s, tCell, alphaSc, aRef, ilRef, i0Ref, rshRef, rs, egRef, degDt T) (DesotoParametersResult[T], error) {
	if err := temperatureChecks(checkRange("s", s, 0, maxFloat[T]()), checkRange("t_cell", tCell, T(-sdKelvin+1e-6), maxFloat[T]()), checkFinite("alpha_sc", alphaSc), checkPositive("a_ref", aRef), checkRange("il_ref", ilRef, 0, maxFloat[T]()), checkPositive("i0_ref", i0Ref), checkShunt("rsh_ref", rshRef), checkRange("rs", rs, 0, maxFloat[T]()), checkPositive("eg_ref", egRef), checkFinite("deg_dt", degDt)); err != nil {
		return DesotoParametersResult[T]{}, err
	}
	dt := tCell - T(sdTRef)
	tK := tCell + T(sdKelvin)
	tRefK := T(sdTRef + sdKelvin)
	il := T(s/T(sdSRef)) * (ilRef + T(alphaSc*dt))
	if il < 0 {
		return DesotoParametersResult[T]{}, &NoValueError{Reason: "the photocurrent is below 0"}
	}
	eg := egRef * (1 + T(degDt*dt))
	ratio := tK / tRefK
	expo := (T(egRef/tRefK) - T(eg/tK)) / T(sdKEv)
	i0 := T(i0Ref*ratio) * ratio * ratio * exp(expo)
	rsh := T(math.Inf(1))
	if s != 0 {
		rsh = T(rshRef*T(sdSRef)) / s
	}
	out := DesotoParametersResult[T]{Rs: rs, Rsh: rsh}
	var err error
	if out.Il, err = value(il); err != nil {
		return DesotoParametersResult[T]{}, err
	}
	if out.I0, err = value(i0); err != nil {
		return DesotoParametersResult[T]{}, err
	}
	if out.A, err = value(T(aRef * ratio)); err != nil {
		return DesotoParametersResult[T]{}, err
	}
	return out, nil
}

// CurrentAtVoltage returns the module current in A at terminal voltage v (V, at least 0).
// il, i0 are A, a is V, rs and rsh are ohm (rsh may be infinite). Errors identify the first invalid input or a nonfinite result.
func CurrentAtVoltage[T Float](v, il, i0, a, rs, rsh T) (T, error) {
	if err := temperatureChecks(checkRange("v", v, 0, maxFloat[T]()), checkCircuit(il, i0, a, rs, rsh)); err != nil {
		return 0, err
	}
	c := newCircuit(il, i0, a, rs, rsh)
	w := sdSolve(0, v+T(il*rs), func(w T) (T, T) { return c.v(w) - v, c.dv(w) })
	return value(c.i(w))
}

// VoltageAtCurrent returns the module voltage in V at current i (A, in [0, il]).
// The other inputs are as for CurrentAtVoltage. Errors identify the first invalid input or a nonfinite result.
func VoltageAtCurrent[T Float](i, il, i0, a, rs, rsh T) (T, error) {
	if err := temperatureChecks(checkCircuit(il, i0, a, rs, rsh), checkRange("i", i, 0, il)); err != nil {
		return 0, err
	}
	c := newCircuit(il, i0, a, rs, rsh)
	gap := il - i
	w := sdSolve(0, c.wOc(), func(w T) (T, T) {
		return T(c.i0*expM1(T(w/c.a))) + T(w*c.invRsh) - gap, -c.di(w)
	})
	return value(w - T(i*rs))
}

// OpenCircuitVoltage returns the voltage in V at zero current. Inputs are as for CurrentAtVoltage without v.
// Errors identify the first invalid input or a nonfinite result.
func OpenCircuitVoltage[T Float](il, i0, a, rs, rsh T) (T, error) {
	if err := checkCircuit(il, i0, a, rs, rsh); err != nil {
		return 0, err
	}
	return value(newCircuit(il, i0, a, rs, rsh).wOc())
}

// ShortCircuitCurrent returns the current in A at zero voltage. Inputs are as for OpenCircuitVoltage.
// Errors identify the first invalid input or a nonfinite result.
func ShortCircuitCurrent[T Float](il, i0, a, rs, rsh T) (T, error) {
	if err := checkCircuit(il, i0, a, rs, rsh); err != nil {
		return 0, err
	}
	c := newCircuit(il, i0, a, rs, rsh)
	return value(c.i(c.wSc()))
}

// MaxPowerPoint returns the maximum power point with the short-circuit current, open-circuit voltage and fill factor.
// Inputs are as for OpenCircuitVoltage. Errors identify the first invalid input or a nonfinite result.
func MaxPowerPoint[T Float](il, i0, a, rs, rsh T) (MaxPowerPointResult[T], error) {
	if err := checkCircuit(il, i0, a, rs, rsh); err != nil {
		return MaxPowerPointResult[T]{}, err
	}
	c := newCircuit(il, i0, a, rs, rsh)
	wShort, wOpen := c.wSc(), c.wOc()
	wMp := sdSolve(wShort, wOpen, func(w T) (T, T) {
		i, di, v, dv, d2i := c.i(w), c.di(w), c.v(w), c.dv(w), c.d2i(w)
		return -(T(di*v) + T(i*dv)), -(T(d2i*v) + T(T(2*di)*dv) - T(T(i*d2i)*c.rs))
	})
	iMp, vMp, iSc, vOc := c.i(wMp), c.v(wMp), c.i(wShort), c.v(wOpen)
	pMp := T(iMp * vMp)
	ff := T(0)
	if denom := T(iSc * vOc); denom > 0 {
		ff = pMp / denom
	}
	out := MaxPowerPointResult[T]{}
	for _, p := range []struct {
		dst *T
		src T
	}{{&out.VMp, vMp}, {&out.IMp, iMp}, {&out.PMp, pMp}, {&out.ISc, iSc}, {&out.VOc, vOc}, {&out.FillFactor, ff}} {
		var err error
		if *p.dst, err = value(p.src); err != nil {
			return MaxPowerPointResult[T]{}, err
		}
	}
	return out, nil
}
