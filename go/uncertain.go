package solar

import (
	"fmt"
	"math"
)

// Measured is a measured number: a nominal Value and its StdDev, in the unit of the value.
// A StdDev of 0 is an exact input.
type Measured[T Float] struct{ Value, StdDev T }

// Exact returns an input with no uncertainty.
func Exact[T Float](value T) Measured[T] { return Measured[T]{Value: value} }

// Warning accompanies a full result that is near a limit.
type Warning struct{ Kind, Input string }

// String renders the warning and names the input.
func (w Warning) String() string {
	return w.Kind + ": " + w.Input + " plus or minus 2 standard deviations leaves its range"
}

// Uncertain is a result with a standard deviation. Value has the bits of the plain result.
// Warning is nil unless the result is near a limit.
type Uncertain[T Float] struct {
	Value, StdDev T
	Warning       *Warning
}

// String renders the value, the standard deviation and any warning.
func (u Uncertain[T]) String() string {
	s := fmt.Sprintf("%v +/- %v", u.Value, u.StdDev)
	if u.Warning != nil {
		s += " (" + u.Warning.String() + ")"
	}
	return s
}

// Propagated is the result of a Propagate call: the value, the standard deviation and the full
// gradient, one partial derivative per input in argument order (also for an exact input).
type Propagated[T Float] struct {
	Value, StdDev T
	Gradient      []T
	Warning       *Warning
}

// String renders the result like Uncertain.
func (p Propagated[T]) String() string { return p.Uncertain().String() }

// Uncertain drops the gradient.
func (p Propagated[T]) Uncertain() Uncertain[T] {
	return Uncertain[T]{Value: p.Value, StdDev: p.StdDev, Warning: p.Warning}
}

// InvalidStdDevError names the input (std_dev) with a negative, infinite or NaN standard deviation.
type InvalidStdDevError struct {
	Name  string
	Index int
}

func (e *InvalidStdDevError) Error() string {
	return "invalid std_dev for " + e.Name + ": must be finite and not negative"
}

// Is matches any InvalidStdDevError.
func (*InvalidStdDevError) Is(target error) bool { _, ok := target.(*InvalidStdDevError); return ok }

// InvalidCorrelationError says why a correlation matrix is not accepted.
type InvalidCorrelationError struct{ Reason string }

func (e *InvalidCorrelationError) Error() string { return "invalid correlation: " + e.Reason }

// Is matches any InvalidCorrelationError.
func (*InvalidCorrelationError) Is(target error) bool {
	_, ok := target.(*InvalidCorrelationError)
	return ok
}

// UnavailableError reports that the slope of an input is not finite.
type UnavailableError struct{ Reason string }

func (e *UnavailableError) Error() string { return "unavailable: " + e.Reason }

// Is matches any UnavailableError.
func (*UnavailableError) Is(target error) bool { _, ok := target.(*UnavailableError); return ok }

// ShapeError reports a slice whose length is not the number of inputs.
type ShapeError struct {
	Name      string
	Want, Got int
}

func (e *ShapeError) Error() string {
	return fmt.Sprintf("invalid shape for %s: want %d, got %d", e.Name, e.Want, e.Got)
}

// Is matches ErrInvalidInput, as a shape fault is an invalid argument.
func (*ShapeError) Is(target error) bool { return target == ErrInvalidInput }

type limit struct {
	lo, hi       float64
	hasLo, hasHi bool
}

var (
	noLimit   = limit{}
	nonNeg    = limit{lo: 0, hasLo: true}
	unitRange = limit{lo: 0, hi: 1, hasLo: true, hasHi: true}
)

type spec struct {
	names  []string
	limits []limit
}

func checkCorrelation[T Float](r [][]T, n int) error {
	const tol = 1e-12
	if len(r) != n {
		return &ShapeError{"correlation", n, len(r)}
	}
	for _, row := range r {
		if len(row) != n {
			return &ShapeError{"correlation", n, len(row)}
		}
	}
	c := make([][]float64, n)
	for i := range c {
		c[i] = make([]float64, n)
		for j := range c[i] {
			c[i][j] = float64(r[i][j])
		}
	}
	bad := func(why string) error { return &InvalidCorrelationError{why} }
	for i := 0; i < n; i++ {
		if c[i][i] != 1 {
			return bad("diagonal must be 1")
		}
		for j := 0; j < i; j++ {
			if math.IsNaN(c[i][j]) || math.IsInf(c[i][j], 0) || math.Abs(c[i][j]-c[j][i]) > tol {
				return bad("matrix must be finite and symmetric")
			}
		}
	}
	l := make([][]float64, n)
	for i := range l {
		l[i] = make([]float64, n)
	}
	for j := 0; j < n; j++ {
		d := c[j][j]
		for k := 0; k < j; k++ {
			d -= l[j][k] * l[j][k]
		}
		if d < -tol {
			return bad("matrix must be positive semidefinite")
		}
		piv := 0.0
		if d > tol {
			piv = math.Sqrt(d)
		}
		l[j][j] = piv
		for i := j + 1; i < n; i++ {
			s := c[i][j]
			for k := 0; k < j; k++ {
				s -= l[i][k] * l[j][k]
			}
			if piv > 0 {
				l[i][j] = s / piv
			} else if math.Abs(s) > tol {
				return bad("matrix must be positive semidefinite")
			}
		}
	}
	return nil
}

// assemble is the shared work of every U and Propagate function. strict is true for Propagate:
// the full gradient is promised, so a nonfinite derivative is an error also for an exact input.
func assemble[T Float](sp spec, plain func() (T, error), values, stdDevs []T, corr [][]T, gradient []float64, strict bool) (Propagated[T], error) {
	n := len(sp.names)
	if len(values) != n {
		return Propagated[T]{}, &ShapeError{"values", n, len(values)}
	}
	if len(stdDevs) != n {
		return Propagated[T]{}, &ShapeError{"std_devs", n, len(stdDevs)}
	}
	for i, s := range stdDevs {
		if !(isFinite(s) && s >= 0) {
			return Propagated[T]{}, &InvalidStdDevError{Name: sp.names[i], Index: i}
		}
	}
	if corr != nil {
		if err := checkCorrelation(corr, n); err != nil {
			return Propagated[T]{}, err
		}
	}
	v, err := plain()
	if err != nil {
		return Propagated[T]{}, err
	}
	u := make([]float64, n)
	for i := range u {
		u[i] = float64(stdDevs[i])
	}
	g := append([]float64(nil), gradient...)
	for i := range g {
		if math.IsNaN(g[i]) || math.IsInf(g[i], 0) {
			if strict || u[i] > 0 {
				return Propagated[T]{}, &UnavailableError{Reason: sp.names[i]}
			}
			g[i] = 0
		}
	}
	variance := 0.0
	for i := 0; i < n; i++ {
		for j := 0; j < n; j++ {
			c := 0.0
			switch {
			case corr != nil:
				c = float64(corr[i][j])
			case i == j:
				c = 1
			}
			variance += g[i] * g[j] * u[i] * u[j] * c
		}
	}
	sd := 0.0
	if variance > 0 {
		sd = math.Sqrt(variance)
	}
	if math.IsNaN(sd) || math.IsInf(sd, 0) {
		return Propagated[T]{}, &UnavailableError{Reason: "std_dev"}
	}
	var warn *Warning
	for i := 0; i < n && warn == nil; i++ {
		x, lim := float64(values[i]), sp.limits[i]
		if u[i] > 0 && ((lim.hasLo && x-2*u[i] < lim.lo) || (lim.hasHi && x+2*u[i] > lim.hi)) {
			warn = &Warning{Kind: "near_limit", Input: sp.names[i]}
		}
	}
	grad := make([]T, n)
	for i := range grad {
		grad[i] = T(g[i])
	}
	return Propagated[T]{Value: v, StdDev: T(sd), Gradient: grad, Warning: warn}, nil
}

func split[T Float](m ...Measured[T]) (vals, sds []T) {
	vals, sds = make([]T, len(m)), make([]T, len(m))
	for i, x := range m {
		vals[i], sds[i] = x.Value, x.StdDev
	}
	return
}

func f64s[T Float](v []T) []float64 {
	out := make([]float64, len(v))
	for i, x := range v {
		out[i] = float64(x)
	}
	return out
}

// uform builds the U result of a function from its plain call and gradient.
func uform[T Float](sp spec, plain func(v []T) (T, error), grad func([]float64) []float64, m ...Measured[T]) (Uncertain[T], error) {
	vals, sds := split(m...)
	p, err := assemble(sp, func() (T, error) { return plain(vals) }, vals, sds, nil, grad(f64s(vals)), false)
	if err != nil {
		return Uncertain[T]{}, err
	}
	return p.Uncertain(), nil
}

// pform builds the Propagate result of a function from its plain call and gradient.
func pform[T Float](sp spec, plain func(v []T) (T, error), grad func([]float64) []float64, values, stdDevs []T, corr [][]T) (Propagated[T], error) {
	if len(values) != len(sp.names) {
		return Propagated[T]{}, &ShapeError{"values", len(sp.names), len(values)}
	}
	return assemble(sp, func() (T, error) { return plain(values) }, values, stdDevs, corr, grad(f64s(values)), true)
}
