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

func toMatrix[T Float](r [][]T, n int) ([][]float64, error) {
	if len(r) != n {
		return nil, &ShapeError{"correlation", n, len(r)}
	}
	c := make([][]float64, n)
	for i, row := range r {
		if len(row) != n {
			return nil, &ShapeError{"correlation", n, len(row)}
		}
		c[i] = f64s(row)
	}
	return c, nil
}

const corrTol = 1e-12

func checkSymmetric(c [][]float64) error {
	for i := range c {
		if c[i][i] != 1 {
			return &InvalidCorrelationError{"diagonal must be 1"}
		}
		for j := 0; j < i; j++ {
			if !finite64(c[i][j]) || math.Abs(c[i][j]-c[j][i]) > corrTol {
				return &InvalidCorrelationError{"matrix must be finite and symmetric"}
			}
		}
	}
	return nil
}

func finite64(x float64) bool { return !math.IsNaN(x) && !math.IsInf(x, 0) }

// checkSemidefinite runs a Cholesky factorisation with a tolerance.
func checkSemidefinite(c [][]float64) error {
	n := len(c)
	bad := &InvalidCorrelationError{"matrix must be positive semidefinite"}
	l := make([][]float64, n)
	for i := range l {
		l[i] = make([]float64, n)
	}
	for j := 0; j < n; j++ {
		d := c[j][j]
		for k := 0; k < j; k++ {
			d -= l[j][k] * l[j][k]
		}
		if d < -corrTol {
			return bad
		}
		if d > corrTol {
			l[j][j] = math.Sqrt(d)
		}
		for i := j + 1; i < n; i++ {
			s := c[i][j]
			for k := 0; k < j; k++ {
				s -= l[i][k] * l[j][k]
			}
			switch {
			case l[j][j] > 0:
				l[i][j] = s / l[j][j]
			case math.Abs(s) > corrTol:
				return bad
			}
		}
	}
	return nil
}

func checkCorrelation[T Float](r [][]T, n int) error {
	c, err := toMatrix(r, n)
	if err != nil {
		return err
	}
	if err := checkSymmetric(c); err != nil {
		return err
	}
	return checkSemidefinite(c)
}

func validateInputs[T Float](sp spec, values, stdDevs []T, corr [][]T) error {
	n := len(sp.names)
	if len(values) != n {
		return &ShapeError{"values", n, len(values)}
	}
	if len(stdDevs) != n {
		return &ShapeError{"std_devs", n, len(stdDevs)}
	}
	for i, s := range stdDevs {
		if !isFinite(s) || s < 0 {
			return &InvalidStdDevError{Name: sp.names[i], Index: i}
		}
	}
	if corr != nil {
		return checkCorrelation(corr, n)
	}
	return nil
}

// covarianceSum is the standard deviation of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j];
// nil r is the identity. A term with a zero deviation or a zero correlation is skipped, so inf * 0
// never appears. When the plain sum is not finite it is redone by scaledCovarianceSum.
func covarianceSum[T Float](g, u []float64, corr [][]T) float64 {
	variance := 0.0
	for i := range g {
		for j := range g {
			c := correlationAt(corr, i, j)
			if u[i] == 0 || u[j] == 0 || c == 0 {
				continue
			}
			variance += g[i] * g[j] * u[i] * u[j] * c
		}
	}
	if math.IsNaN(variance) || math.IsInf(variance, 0) {
		return scaledCovarianceSum(g, u, corr)
	}
	if variance > 0 {
		return math.Sqrt(variance)
	}
	return 0
}

// scaledCovarianceSum is the standard deviation with every term divided by m, the largest
// |g[i] u[i]|: m * sqrt(max(0, sum)). It returns +Inf when m or the sum is not finite, so that the caller
// reports "not available" and a NaN never reaches a comparison.
func scaledCovarianceSum[T Float](g, u []float64, corr [][]T) float64 {
	m := 0.0
	for i := range g {
		if u[i] != 0 {
			m = math.Max(m, math.Abs(g[i]*u[i]))
		}
	}
	if math.IsInf(m, 0) || math.IsNaN(m) {
		return math.Inf(1)
	}
	if m == 0 {
		return 0
	}
	sum := 0.0
	for i := range g {
		for j := range g {
			c := correlationAt(corr, i, j)
			if u[i] == 0 || u[j] == 0 || c == 0 {
				continue
			}
			sum += (g[i] * u[i] / m) * (g[j] * u[j] / m) * c
		}
	}
	if math.IsNaN(sum) {
		return math.Inf(1)
	}
	result := m * math.Sqrt(math.Max(0, sum))
	if math.IsInf(result, 0) || math.IsNaN(result) {
		return math.Inf(1)
	}
	return result
}

// correlationAt is r[i][j] when a matrix is given, and the identity otherwise.
func correlationAt[T Float](corr [][]T, i, j int) float64 {
	switch {
	case corr != nil:
		return float64(corr[i][j])
	case i == j:
		return 1
	}
	return 0
}

func nearLimit[T Float](sp spec, values []T, u []float64) *Warning {
	for i := range u {
		x, lim := float64(values[i]), sp.limits[i]
		if u[i] > 0 && ((lim.hasLo && x-2*u[i] < lim.lo) || (lim.hasHi && x+2*u[i] > lim.hi)) {
			return &Warning{Kind: "near_limit", Input: sp.names[i]}
		}
	}
	return nil
}

// assemble is the shared work of every U and Propagate function. strict is true for Propagate:
// the full gradient is promised, so a nonfinite derivative is an error also for an exact input.
func assemble[T Float](sp spec, plain func() (T, error), values, stdDevs []T, corr [][]T, gradient []float64, strict bool) (Propagated[T], error) {
	if err := validateInputs(sp, values, stdDevs, corr); err != nil {
		return Propagated[T]{}, err
	}
	v, err := plain()
	if err != nil {
		return Propagated[T]{}, err
	}
	u := f64s(stdDevs)
	g := append([]float64(nil), gradient...)
	for i := range g {
		if !finite64(g[i]) {
			if strict || u[i] > 0 {
				return Propagated[T]{}, &UnavailableError{Reason: sp.names[i]}
			}
			g[i] = 0
		}
	}
	sd := covarianceSum(g, u, corr)
	if !finite64(sd) {
		return Propagated[T]{}, &UnavailableError{Reason: "std_dev"}
	}
	grad := make([]T, len(g))
	for i := range grad {
		grad[i] = T(g[i])
	}
	return Propagated[T]{Value: v, StdDev: T(sd), Gradient: grad, Warning: nearLimit(sp, values, u)}, nil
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
