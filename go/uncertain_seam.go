package solar

import (
	"errors"
	"math"
)

// Seam-aware propagation. A model is written with dual numbers (value and gradient). Every branch
// of the formula is a decision that the engine can flip, so the step across a seam and the
// standard deviation on each side are found at run time. The rules are those of the Rust engine.

// dual is a value with its partial derivatives (forward mode).
type dual struct {
	v float64
	g []float64
}

func dconst(n int, v float64) dual { return dual{v, make([]float64, n)} }

func dvar(n int, v float64, i int) dual {
	d := dconst(n, v)
	d.g[i] = 1
	return d
}

func (a dual) lift(v, d float64) dual {
	g := make([]float64, len(a.g))
	for i := range g {
		g[i] = d * a.g[i]
	}
	return dual{v, g}
}

func (a dual) add(o dual) dual {
	g := make([]float64, len(a.g))
	for i := range g {
		g[i] = a.g[i] + o.g[i]
	}
	return dual{a.v + o.v, g}
}

func (a dual) sub(o dual) dual {
	g := make([]float64, len(a.g))
	for i := range g {
		g[i] = a.g[i] - o.g[i]
	}
	return dual{a.v - o.v, g}
}

func (a dual) mul(o dual) dual {
	g := make([]float64, len(a.g))
	for i := range g {
		g[i] = a.g[i]*o.v + a.v*o.g[i]
	}
	return dual{a.v * o.v, g}
}

func (a dual) div(o dual) dual {
	q := a.v / o.v
	g := make([]float64, len(a.g))
	for i := range g {
		g[i] = (a.g[i] - q*o.g[i]) / o.v
	}
	return dual{q, g}
}

func (a dual) neg() dual            { return a.lift(-a.v, -1) }
func (a dual) scale(k float64) dual { return a.lift(a.v*k, k) }
func (a dual) exp() dual            { e := math.Exp(a.v); return a.lift(e, e) }
func (a dual) sin() dual            { return a.lift(math.Sin(a.v), math.Cos(a.v)) }
func (a dual) cos() dual            { return a.lift(math.Cos(a.v), -math.Sin(a.v)) }
func (a dual) tan() dual            { t := math.Tan(a.v); return a.lift(t, 1+t*t) }
func (a dual) sqrt() dual           { s := math.Sqrt(a.v); return a.lift(s, 0.5/s) }
func (a dual) rad() dual            { return a.lift(a.v*(math.Pi/180), math.Pi/180) }
func (a dual) powc(e float64) dual {
	return a.lift(math.Pow(a.v, e), e*math.Pow(a.v, e-1))
}

func (a dual) cosDeg() dual {
	r := a.v * (math.Pi / 180)
	return a.lift(math.Cos(r), -math.Sin(r)*math.Pi/180)
}

func (a dual) sinDeg() dual {
	r := a.v * (math.Pi / 180)
	return a.lift(math.Sin(r), math.Cos(r)*math.Pi/180)
}

func (a dual) acos() dual {
	x := math.Min(1, math.Max(-1, a.v))
	return a.lift(math.Acos(x), -1/math.Sqrt(1-x*x))
}

func (a dual) asin() dual {
	x := math.Min(1, math.Max(-1, a.v))
	return a.lift(math.Asin(x), 1/math.Sqrt(1-x*x))
}

func (a dual) abs() dual {
	if a.v < 0 {
		return a.neg()
	}
	return a
}

// pick is the branch taken at decision k: the natural one, or the other when bit k of sel is set.
func pick(natural bool, sel uint32, k int) bool { return natural != ((sel>>uint(k))&1 == 1) }

// seamModel holds the outputs of a model and the deciding quantity of each seam minus its
// threshold (read at sel 0 only).
type seamModel struct{ out, dec []dual }

// seam names the input of the warning and the reason when the seam is a jump.
type seam struct{ input, reason string }

type seamEval func(x []float64, sel uint32) seamModel

func variance(g, u []float64, r [][]float64) float64 {
	return covarianceSum(g, u, r)
}

type resolved struct {
	gradient [][]float64 // nil for a jump
	reason   []string
	warn     string
}

// seamSteps finds the point on seam q nearest to x and stores the output step across it.
func seamSteps(x []float64, q int, eval seamEval, m int, step [][]float64) {
	n := len(x)
	xs := append([]float64(nil), x...)
	for it := 0; it < 8; it++ {
		dk := eval(xs, 0).dec[q]
		n2 := 0.0
		for _, a := range dk.g {
			n2 += a * a
		}
		if n2 <= 0 || dk.v == 0 {
			break
		}
		for i := 0; i < n; i++ {
			xs[i] -= dk.v / n2 * dk.g[i]
		}
	}
	a := eval(xs, 0).out
	b := eval(xs, 1<<uint(q)).out
	for o := 0; o < m; o++ {
		s := math.Abs(a[o].v - b[o].v)
		if math.IsNaN(s) || math.IsInf(s, 0) {
			s = math.Inf(1)
		}
		step[o][q] = s
	}
}

// bestSides tries every side combination of the nearby seams and keeps, for each output, the
// complete gradient with the largest standard deviation.
func bestSides(x, u []float64, r [][]float64, mask uint32, eval seamEval, m int) (standardDevs []float64, gradients [][]float64) {
	bestSd := make([]float64, m)
	bestG := make([][]float64, m)
	for sub := mask; ; sub = (sub - 1) & mask {
		out := eval(x, sub).out
		for o := 0; o < m; o++ {
			sd := variance(out[o].g, u, r)
			if !allFinite(out[o].g) {
				// An infinite gradient is not a candidate; it counts as 0, as a NaN sum did before.
				sd = 0
			}
			if sd >= bestSd[o] {
				bestSd[o], bestG[o] = sd, out[o].g
			}
		}
		if sub == 0 {
			break
		}
	}
	return bestSd, bestG
}

// fillOutputs chooses, for each output, the nominal gradient, the scaled corner gradient or a jump.
func fillOutputs(res *resolved, step [][]float64, bestSd []float64, bestG [][]float64, base seamModel, seams []seam, mask uint32) {
	m, k := len(step), len(seams)
	n := len(base.out[0].g)
	for o := 0; o < m; o++ {
		s := 0.0
		for _, v := range step[o] {
			s = math.Max(s, v)
		}
		uu := bestSd[o]
		switch {
		case mask == 0:
			res.gradient[o] = base.out[o].g
		case s <= 0.01*uu:
			scale := 1.0
			if uu > 0 {
				scale = (uu + s) / uu
			}
			g := make([]float64, n)
			for i := range g {
				g[i] = bestG[o][i] * scale
			}
			res.gradient[o] = g
		default:
			worst := 0
			for q := 0; q < k; q++ {
				if step[o][q] > step[o][worst] {
					worst = q
				}
			}
			res.reason[o] = seams[worst].reason
		}
	}
}

func resolve(x, u []float64, r [][]float64, seams []seam, eval seamEval, m int) resolved {
	k := len(seams)
	base := eval(x, 0)
	var mask uint32
	step := make([][]float64, m)
	for i := range step {
		step[i] = make([]float64, k)
	}
	warn := ""
	for q := 0; q < k; q++ {
		d := base.dec[q]
		sd := variance(d.g, u, r)
		if !(sd > 0 && math.Abs(d.v) <= 2*sd) {
			continue
		}
		mask |= 1 << uint(q)
		if warn == "" {
			warn = seams[q].input
		}
		seamSteps(x, q, eval, m, step)
	}
	bestSd, bestG := bestSides(x, u, r, mask, eval, m)
	res := resolved{gradient: make([][]float64, m), reason: make([]string, m), warn: warn}
	fillOutputs(&res, step, bestSd, bestG, base, seams, mask)
	return res
}

// OutputP is one output of a multi-output Propagate call. When Err is not nil the output is
// unavailable: Value and StdDev are NaN, the gradient is nil, and Err is an *UnavailableError.
type OutputP[T Float] struct {
	Value, StdDev T
	Gradient      []T
	Warning       *Warning
	Err           error
}

// Output is one output of a multi-output U call; it follows the rules of OutputP.
type Output[T Float] struct {
	Value, StdDev T
	Warning       *Warning
	Err           error
}

// Output drops the gradient.
func (o OutputP[T]) Output() Output[T] {
	return Output[T]{Value: o.Value, StdDev: o.StdDev, Warning: o.Warning, Err: o.Err}
}

// ComponentsU is the U result of a function with the outputs Ghi, Dni and Dhi.
type ComponentsU[T Float] struct{ Ghi, Dni, Dhi Output[T] }

// ComponentsP is the Propagate result of a function with the outputs Ghi, Dni and Dhi.
type ComponentsP[T Float] struct{ Ghi, Dni, Dhi OutputP[T] }

// Components drops the gradients.
func (c ComponentsP[T]) Components() ComponentsU[T] {
	return ComponentsU[T]{c.Ghi.Output(), c.Dni.Output(), c.Dhi.Output()}
}

// seamMulti is the shared work of a function with several outputs and seams.
func seamMulti[T Float](sp spec, plain func() ([]T, error), values, stdDevs []T, corr [][]T, seams []seam, eval seamEval, m int, strict bool) ([]OutputP[T], error) {
	if err := validateInputs(sp, values, stdDevs, corr); err != nil {
		return nil, err
	}
	vals, err := plain()
	if err != nil {
		return nil, err
	}
	var r [][]float64
	if corr != nil {
		r, err = toMatrix(corr, len(values))
		if err != nil {
			return nil, err
		}
	}
	x, u := f64s(values), f64s(stdDevs)
	res := resolve(x, u, r, seams, eval, m)
	nan := T(math.NaN())
	out := make([]OutputP[T], m)
	first, anyOK := "", false
	for o := 0; o < m; o++ {
		unavailable := func(reason string) {
			if first == "" {
				first = reason
			}
			out[o] = OutputP[T]{Value: nan, StdDev: nan, Err: &UnavailableError{Reason: reason}}
		}
		if res.gradient[o] == nil {
			unavailable(res.reason[o])
			continue
		}
		o1 := o
		p, err := assemble(sp, func() (T, error) { return vals[o1], nil }, values, stdDevs, corr, res.gradient[o], strict)
		if err != nil {
			var ue *UnavailableError
			if errors.As(err, &ue) {
				unavailable(ue.Reason)
			} else {
				unavailable("std_dev")
			}
			continue
		}
		if p.Warning == nil && res.warn != "" {
			p.Warning = &Warning{Kind: "near_limit", Input: res.warn}
		}
		anyOK = true
		out[o] = OutputP[T]{Value: p.Value, StdDev: p.StdDev, Gradient: p.Gradient, Warning: p.Warning}
	}
	if !anyOK {
		if first == "" {
			first = "no output"
		}
		return nil, &UnavailableError{Reason: first}
	}
	return out, nil
}

// seamSingle is the shared work of a function with one output and seams.
func seamSingle[T Float](sp spec, plain func() (T, error), values, stdDevs []T, corr [][]T, seams []seam, eval seamEval, strict bool) (Propagated[T], error) {
	o, err := seamMulti(sp, func() ([]T, error) {
		v, err := plain()
		return []T{v}, err
	}, values, stdDevs, corr, seams, eval, 1, strict)
	if err != nil {
		return Propagated[T]{}, err
	}
	return Propagated[T]{Value: o[0].Value, StdDev: o[0].StdDev, Gradient: o[0].Gradient, Warning: o[0].Warning}, nil
}

// seamU builds the U form of a one-output function with seams.
func seamU[T Float](sp spec, plain func(v []T) (T, error), seams []seam, eval seamEval, m ...Measured[T]) (Uncertain[T], error) {
	vals, sds := split(m...)
	p, err := seamSingle(sp, func() (T, error) { return plain(vals) }, vals, sds, nil, seams, eval, false)
	if err != nil {
		return Uncertain[T]{}, err
	}
	return p.Uncertain(), nil
}

// seamP builds the Propagate form of a one-output function with seams.
func seamP[T Float](sp spec, plain func(v []T) (T, error), seams []seam, eval seamEval, values, stdDevs []T, corr [][]T) (Propagated[T], error) {
	if len(values) != len(sp.names) {
		return Propagated[T]{}, &ShapeError{"values", len(sp.names), len(values)}
	}
	return seamSingle(sp, func() (T, error) { return plain(values) }, values, stdDevs, corr, seams, eval, true)
}

// allFinite reports whether every entry of g is finite.
func allFinite(g []float64) bool {
	for _, x := range g {
		if !finite64(x) {
			return false
		}
	}
	return true
}
