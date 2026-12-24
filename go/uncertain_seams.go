package solar

import "math"

// The uncertain forms of the functions whose formula has seams (floors, caps, branches). They port
// the Rust forms: each model is written with dual numbers and every branch is a decision that
// the engine in uncertain_seam.go flips, so a corner is told from a jump at run time.

func duals(x []float64) []dual {
	d := make([]dual, len(x))
	for i := range x {
		d[i] = dvar(len(x), x[i], i)
	}
	return d
}

func cn(n int, v float64) dual { return dconst(n, v) }

var (
	angleRange = limit{lo: 0, hi: 180, hasLo: true, hasHi: true}
	oneUp      = limit{lo: 1, hasLo: true}
	fractionLm = limit{lo: 0, hi: 1, hasLo: true, hasHi: true}
	ktLimits   = []limit{nonNeg, angleRange, nonNeg}

	haurwitzSpec  = spec{[]string{"zenith"}, []limit{angleRange}}
	ineichenSpec  = spec{[]string{"zenith", "air_mass", "linke_turbidity", "altitude", "dni_extra"}, []limit{angleRange, nonNeg, oneUp, {lo: -1000, hi: 10000, hasLo: true, hasHi: true}, nonNeg}}
	clearnessSpec = spec{[]string{"ghi", "zenith", "dni_extra"}, ktLimits}
	fractionSpec  = spec{[]string{"clearness_index"}, []limit{fractionLm}}
	bolandSpec    = spec{[]string{"ghi", "zenith", "dni_extra", "a", "b"}, []limit{nonNeg, angleRange, nonNeg, noLimit, noLimit}}
	ashraeSpec    = spec{[]string{"aoi", "b0"}, []limit{angleRange, nonNeg}}
	martinSpec    = spec{[]string{"aoi", "a_r"}, []limit{angleRange, nonNeg}}
	physicalSpec  = spec{[]string{"aoi", "n", "extinction", "thickness"}, []limit{angleRange, oneUp, nonNeg, nonNeg}}
	schlickSpec   = spec{[]string{"aoi"}, []limit{angleRange}}
	aoiSeam       = seam{"aoi", "the modifier is 0 from 90 degrees"}
	aoiClampSeam  = seam{"aoi", "the modifier is clamped at 0"}
	ktFloorSeam   = seam{"zenith", "cos(zenith) floor of the clearness index"}
	ktCapSeam     = seam{"ghi", "clearness index capped at 1"}
	erbsSeams     = []seam{{"clearness_index", "jump at clearness_index 0.22"}, {"clearness_index", "jump at clearness_index 0.8"}}
	ohSeams       = []seam{{"clearness_index", "jump at clearness_index 0.35"}, {"clearness_index", "jump at clearness_index 0.75"}}
	ineichenSeams = []seam{{"zenith", "zenith 90 degrees: the output changes to 0"}, {"zenith", "the direct beam changes from the Perez form to the Ineichen form"}}
)

func componentsPlain[T Float](c Components[T], err error) ([]T, error) {
	return []T{c.Ghi, c.Dni, c.Dhi}, err
}

func componentsOf[T Float](o []OutputP[T], err error) (ComponentsP[T], error) {
	if err != nil {
		return ComponentsP[T]{}, err
	}
	return ComponentsP[T]{Ghi: o[0], Dni: o[1], Dhi: o[2]}, nil
}

func componentsU[T Float](o []OutputP[T], err error) (ComponentsU[T], error) {
	c, err := componentsOf(o, err)
	if err != nil {
		return ComponentsU[T]{}, err
	}
	return c.Components(), nil
}

// ---- haurwitz_ghi: the seam at 90 degrees is a corner (step 0, both slopes 0).

func haurwitzGrad(v []float64) []float64 {
	if v[0] >= 90 {
		return []float64{0}
	}
	r := v[0] * math.Pi / 180
	cz := math.Cos(r)
	e := math.Exp(-0.059 / cz)
	return []float64{1098 * e * (1 + 0.059/cz) * -math.Sin(r) * math.Pi / 180}
}

// HaurwitzGhiPropagate is HaurwitzGhi with slices, an optional correlation matrix and the full gradient.
func HaurwitzGhiPropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	p, err := pform(haurwitzSpec, func(v []T) (T, error) { return HaurwitzGhi(v[0]) }, haurwitzGrad, values, stdDevs, correlation)
	if err != nil {
		return p, err
	}
	if sd := float64(stdDevs[0]); p.Warning == nil && sd > 0 && math.Abs(float64(values[0])-90) <= 2*sd {
		p.Warning = &Warning{Kind: "near_limit", Input: "zenith"}
	}
	return p, nil
}

// HaurwitzGhiU is HaurwitzGhi for a measured zenith.
func HaurwitzGhiU[T Float](zenith Measured[T]) (Uncertain[T], error) {
	p, err := HaurwitzGhiPropagate([]T{zenith.Value}, []T{zenith.StdDev}, nil)
	if err != nil {
		return Uncertain[T]{}, err
	}
	return p.Uncertain(), nil
}

// ---- ineichen_perez

func ineichenModel(x []float64, sel uint32) seamModel {
	const n = 5
	c := func(v float64) dual { return cn(n, v) }
	d := duals(x)
	zen, am, lt, alt, ex := d[0], d[1], d[2], d[3], d[4]
	cz := zen.cosDeg()
	fh1 := alt.neg().div(c(8000)).exp()
	fh2 := alt.neg().div(c(1250)).exp()
	cg1 := c(5.09e-5).mul(alt).add(c(0.868))
	cg2 := c(3.92e-5).mul(alt).add(c(0.0387))
	tl1 := lt.sub(c(1))
	ghi := cg1.mul(ex).mul(cz).mul(cg2.mul(am).mul(fh1.add(fh2.mul(tl1))).neg().exp())
	b := c(0.664).add(c(0.163).div(fh1))
	dni1 := b.mul(ex).mul(c(0.09).mul(am).mul(tl1).neg().exp())
	q := c(0.1).sub(c(0.2).mul(lt.neg().exp())).div(c(0.1).add(c(0.882).div(fh1)))
	dni2 := ghi.mul(c(1).sub(q)).div(cz)
	var dni, dhi dual
	if pick(dni2.v <= dni1.v, sel, 1) {
		dni, dhi = dni2, ghi.mul(q)
	} else {
		dni, dhi = dni1, ghi.sub(dni1.mul(cz))
	}
	out := []dual{ghi, dni, dhi}
	if pick(zen.v >= 90, sel, 0) {
		out = []dual{c(0), c(0), c(0)}
	}
	return seamModel{out: out, dec: []dual{zen.sub(c(90)), dni1.sub(dni2)}}
}

func ineichenPropagate[T Float](values, stdDevs []T, corr [][]T, strict bool) (ComponentsP[T], error) {
	if len(values) != 5 {
		return ComponentsP[T]{}, &ShapeError{"values", 5, len(values)}
	}
	return componentsOf(seamMulti(ineichenSpec, func() ([]T, error) {
		return componentsPlain(IneichenPerez(values[0], values[1], values[2], values[3], values[4]))
	}, values, stdDevs, corr, ineichenSeams, ineichenModel, 3, strict))
}

// IneichenPerezPropagate is IneichenPerez with slices, an optional correlation matrix and the full gradients.
// An output that a jump makes unavailable has NaN values and an *UnavailableError in Err.
func IneichenPerezPropagate[T Float](values, stdDevs []T, correlation [][]T) (ComponentsP[T], error) {
	return ineichenPropagate(values, stdDevs, correlation, true)
}

// IneichenPerezU is IneichenPerez for measured inputs.
func IneichenPerezU[T Float](zenith, airMass, linkeTurbidity, altitude, dniExtra Measured[T]) (ComponentsU[T], error) {
	vals, sds := split(zenith, airMass, linkeTurbidity, altitude, dniExtra)
	c, err := ineichenPropagate(vals, sds, nil, false)
	if err != nil {
		return ComponentsU[T]{}, err
	}
	return c.Components(), nil
}

// ---- decomposition

func ktDual(ghi, zen, ex dual, sel uint32, k0 int) (dual, [2]dual) {
	n := len(ghi.g)
	cz := zen.cosDeg()
	floor := cn(n, 0.065)
	czc := floor
	if pick(cz.v >= 0.065, sel, k0) {
		czc = cz
	}
	ratio := ghi.div(ex.mul(czc))
	one := cn(n, 1)
	kt := one
	if pick(ratio.v <= 1, sel, k0+1) {
		kt = ratio
	}
	return kt, [2]dual{cz.sub(floor), one.sub(ratio)}
}

func erbsDfDual(kt dual, sel uint32, k0 int) (dual, [2]dual) {
	n := len(kt.g)
	var df dual
	switch {
	case pick(kt.v <= 0.22, sel, k0):
		df = cn(n, 1).sub(cn(n, 0.09).mul(kt))
	case pick(kt.v <= 0.8, sel, k0+1):
		t := cn(n, 0)
		for _, c := range []float64{12.336, -16.638, 4.388, -0.1604, 0.9511} {
			t = t.mul(kt).add(cn(n, c))
		}
		df = t
	default:
		df = cn(n, 0.165)
	}
	return df, [2]dual{cn(n, 0.22).sub(kt), cn(n, 0.8).sub(kt)}
}

func ohDfDual(kt dual, sel uint32, k0 int) (dual, [2]dual) {
	n := len(kt.g)
	var df dual
	switch {
	case pick(kt.v < 0.35, sel, k0):
		df = cn(n, 1).sub(cn(n, 0.249).mul(kt))
	case pick(kt.v <= 0.75, sel, k0+1):
		df = cn(n, 1.557).sub(cn(n, 1.84).mul(kt))
	default:
		df = cn(n, 0.177)
	}
	return df, [2]dual{cn(n, 0.35).sub(kt), cn(n, 0.75).sub(kt)}
}

// decompositionModel is the model of Erbs (kind 0), OrgillHollands (1) and Boland (2, five inputs).
func decompositionModel(kind int) seamEval {
	return func(x []float64, sel uint32) seamModel {
		n := len(x)
		d := duals(x)
		ghi, zen, ex := d[0], d[1], d[2]
		kt, kd := ktDual(ghi, zen, ex, sel, 0)
		var df dual
		var dd [2]dual
		switch kind {
		case 0:
			df, dd = erbsDfDual(kt, sel, 2)
		case 1:
			df, dd = ohDfDual(kt, sel, 2)
		default:
			a, b := d[3], d[4]
			df = cn(n, 1).div(cn(n, 1).add(a.mul(kt.sub(b)).exp()))
			dd = [2]dual{cn(n, 1), cn(n, 1)}
		}
		cz := zen.cosDeg()
		var dni, dhi dual
		if pick(zen.v >= 87, sel, 4) {
			dni, dhi = cn(n, 0), ghi
		} else {
			dni, dhi = ghi.mul(cn(n, 1).sub(df)).div(cz), ghi.mul(df)
		}
		return seamModel{out: []dual{ghi, dni, dhi}, dec: []dual{kd[0], kd[1], dd[0], dd[1], zen.sub(cn(n, 87))}}
	}
}

func decompositionSeams(names [2]string) []seam {
	return []seam{ktFloorSeam, ktCapSeam, {"ghi", names[0]}, {"ghi", names[1]}, {"zenith", "zenith 87 degrees: the split changes to the fraction-only branch"}}
}

func decompositionPropagate[T Float](sp spec, kind int, names [2]string, plain func() (Components[T], error), values, stdDevs []T, corr [][]T, strict bool) (ComponentsP[T], error) {
	if len(values) != len(sp.names) {
		return ComponentsP[T]{}, &ShapeError{"values", len(sp.names), len(values)}
	}
	return componentsOf(seamMulti(sp, func() ([]T, error) { return componentsPlain(plain()) }, values, stdDevs, corr, decompositionSeams(names), decompositionModel(kind), 3, strict))
}

var (
	erbsNames = [2]string{"jump at clearness_index 0.22", "jump at clearness_index 0.8"}
	ohNames   = [2]string{"jump at clearness_index 0.35", "jump at clearness_index 0.75"}
	bolandNms = [2]string{"", ""}
)

// ErbsPropagate is Erbs with slices, an optional correlation matrix and the full gradients.
func ErbsPropagate[T Float](values, stdDevs []T, correlation [][]T) (ComponentsP[T], error) {
	return decompositionPropagate(clearnessSpec, 0, erbsNames, func() (Components[T], error) { return Erbs(values[0], values[1], values[2]) }, values, stdDevs, correlation, true)
}

// ErbsU is Erbs for measured inputs.
func ErbsU[T Float](ghi, zenith, dniExtra Measured[T]) (ComponentsU[T], error) {
	v, s := split(ghi, zenith, dniExtra)
	c, err := decompositionPropagate(clearnessSpec, 0, erbsNames, func() (Components[T], error) { return Erbs(v[0], v[1], v[2]) }, v, s, nil, false)
	return unwrapComponents(c, err)
}

// OrgillHollandsPropagate is OrgillHollands with slices, an optional correlation matrix and the full gradients.
func OrgillHollandsPropagate[T Float](values, stdDevs []T, correlation [][]T) (ComponentsP[T], error) {
	return decompositionPropagate(clearnessSpec, 1, ohNames, func() (Components[T], error) { return OrgillHollands(values[0], values[1], values[2]) }, values, stdDevs, correlation, true)
}

// OrgillHollandsU is OrgillHollands for measured inputs.
func OrgillHollandsU[T Float](ghi, zenith, dniExtra Measured[T]) (ComponentsU[T], error) {
	v, s := split(ghi, zenith, dniExtra)
	c, err := decompositionPropagate(clearnessSpec, 1, ohNames, func() (Components[T], error) { return OrgillHollands(v[0], v[1], v[2]) }, v, s, nil, false)
	return unwrapComponents(c, err)
}

// BolandPropagate is Boland with slices, an optional correlation matrix and the full gradients.
func BolandPropagate[T Float](values, stdDevs []T, correlation [][]T) (ComponentsP[T], error) {
	return decompositionPropagate(bolandSpec, 2, bolandNms, func() (Components[T], error) { return Boland(values[0], values[1], values[2], values[3], values[4]) }, values, stdDevs, correlation, true)
}

// BolandU is Boland for measured inputs.
func BolandU[T Float](ghi, zenith, dniExtra, a, b Measured[T]) (ComponentsU[T], error) {
	v, s := split(ghi, zenith, dniExtra, a, b)
	c, err := decompositionPropagate(bolandSpec, 2, bolandNms, func() (Components[T], error) { return Boland(v[0], v[1], v[2], v[3], v[4]) }, v, s, nil, false)
	return unwrapComponents(c, err)
}

func unwrapComponents[T Float](c ComponentsP[T], err error) (ComponentsU[T], error) {
	if err != nil {
		return ComponentsU[T]{}, err
	}
	return c.Components(), nil
}

func clearnessModel(x []float64, sel uint32) seamModel {
	d := duals(x)
	kt, kd := ktDual(d[0], d[1], d[2], sel, 0)
	return seamModel{out: []dual{kt}, dec: []dual{kd[0], kd[1]}}
}

// ClearnessIndexPropagate is ClearnessIndex with slices, an optional correlation matrix and the full gradient.
func ClearnessIndexPropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return seamP(clearnessSpec, func(v []T) (T, error) { return ClearnessIndex(v[0], v[1], v[2]) }, []seam{ktFloorSeam, ktCapSeam}, clearnessModel, values, stdDevs, correlation)
}

// ClearnessIndexU is ClearnessIndex for measured inputs.
func ClearnessIndexU[T Float](ghi, zenith, dniExtra Measured[T]) (Uncertain[T], error) {
	return seamU(clearnessSpec, func(v []T) (T, error) { return ClearnessIndex(v[0], v[1], v[2]) }, []seam{ktFloorSeam, ktCapSeam}, clearnessModel, ghi, zenith, dniExtra)
}

func fractionModel(f func(kt dual, sel uint32, k0 int) (dual, [2]dual)) seamEval {
	return func(x []float64, sel uint32) seamModel {
		df, dd := f(duals(x)[0], sel, 0)
		return seamModel{out: []dual{df}, dec: []dual{dd[0], dd[1]}}
	}
}

// ErbsDiffuseFractionPropagate is ErbsDiffuseFraction with slices, an optional correlation matrix and the full gradient.
func ErbsDiffuseFractionPropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return seamP(fractionSpec, func(v []T) (T, error) { return ErbsDiffuseFraction(v[0]) }, erbsSeams, fractionModel(erbsDfDual), values, stdDevs, correlation)
}

// ErbsDiffuseFractionU is ErbsDiffuseFraction for a measured clearness index.
func ErbsDiffuseFractionU[T Float](clearnessIndex Measured[T]) (Uncertain[T], error) {
	return seamU(fractionSpec, func(v []T) (T, error) { return ErbsDiffuseFraction(v[0]) }, erbsSeams, fractionModel(erbsDfDual), clearnessIndex)
}

// OrgillHollandsDiffuseFractionPropagate is OrgillHollandsDiffuseFraction with slices, an optional correlation matrix and the full gradient.
func OrgillHollandsDiffuseFractionPropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return seamP(fractionSpec, func(v []T) (T, error) { return OrgillHollandsDiffuseFraction(v[0]) }, ohSeams, fractionModel(ohDfDual), values, stdDevs, correlation)
}

// OrgillHollandsDiffuseFractionU is OrgillHollandsDiffuseFraction for a measured clearness index.
func OrgillHollandsDiffuseFractionU[T Float](clearnessIndex Measured[T]) (Uncertain[T], error) {
	return seamU(fractionSpec, func(v []T) (T, error) { return OrgillHollandsDiffuseFraction(v[0]) }, ohSeams, fractionModel(ohDfDual), clearnessIndex)
}

// ---- incidence angle modifiers

func halfSinSq(t dual) dual { s := t.scale(0.5).sin(); return s.mul(s).scale(2) }

func ashraeModel(x []float64, sel uint32) seamModel {
	d := duals(x)
	aoi := d[0]
	t := aoi.rad()
	v := cn(2, 1).sub(d[1].mul(halfSinSq(t)).div(t.cos()))
	out := v
	if !pick(aoi.v < 90, sel, 0) || !pick(v.v >= 0, sel, 1) {
		out = cn(2, 0)
	}
	return seamModel{out: []dual{out}, dec: []dual{aoi.sub(cn(2, 90)), v}}
}

func martinModel(x []float64, sel uint32) seamModel {
	d := duals(x)
	aoi, a := d[0], d[1]
	em1 := func(q dual) dual { return q.exp().sub(cn(2, 1)) }
	v := em1(aoi.rad().cos().div(a).neg()).div(em1(cn(2, 1).div(a).neg()))
	out := cn(2, 0)
	if pick(aoi.v < 90, sel, 0) {
		out = v
	}
	return seamModel{out: []dual{out}, dec: []dual{aoi.sub(cn(2, 90))}}
}

func physicalModel(x []float64, sel uint32) seamModel {
	d := duals(x)
	aoi, n, ext, th := d[0], d[1], d[2], d[3]
	c := func(v float64) dual { return cn(4, v) }
	t := aoi.rad()
	var out dual
	switch {
	case !pick(aoi.v < 90, sel, 0):
		out = c(0)
	case aoi.v == 0:
		out = c(1)
	default:
		tr := t.sin().div(n).asin()
		sm, sp := tr.sub(t).sin(), tr.add(t).sin()
		tm, tp := tr.sub(t).tan(), tr.add(t).tan()
		rs := sm.mul(sm).div(sp.mul(sp))
		rp := tm.mul(tm).div(tp.mul(tp))
		absorb := ext.mul(th).neg().mul(halfSinSq(tr)).div(tr.cos()).exp()
		n1 := n.add(c(1))
		out = absorb.mul(c(1).sub(rs.add(rp).scale(0.5))).mul(n1.mul(n1).div(n.scale(4)))
	}
	return seamModel{out: []dual{out}, dec: []dual{aoi.sub(c(90))}}
}

func schlickModel(x []float64, sel uint32) seamModel {
	aoi := duals(x)[0]
	r := halfSinSq(aoi.rad())
	r2 := r.mul(r)
	v := cn(1, 1).sub(r2.mul(r2).mul(r))
	out := cn(1, 0)
	if pick(aoi.v < 90, sel, 0) {
		out = v
	}
	return seamModel{out: []dual{out}, dec: []dual{aoi.sub(cn(1, 90))}}
}

// AshraeIamU is AshraeIam for measured inputs.
func AshraeIamU[T Float](aoi, b0 Measured[T]) (Uncertain[T], error) {
	return seamU(ashraeSpec, func(v []T) (T, error) { return AshraeIam(v[0], v[1]) }, []seam{aoiSeam, aoiClampSeam}, ashraeModel, aoi, b0)
}

// AshraeIamPropagate is AshraeIam with slices, an optional correlation matrix and the full gradient.
func AshraeIamPropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return seamP(ashraeSpec, func(v []T) (T, error) { return AshraeIam(v[0], v[1]) }, []seam{aoiSeam, aoiClampSeam}, ashraeModel, values, stdDevs, correlation)
}

// MartinRuizIamU is MartinRuizIam for measured inputs.
func MartinRuizIamU[T Float](aoi, ar Measured[T]) (Uncertain[T], error) {
	return seamU(martinSpec, func(v []T) (T, error) { return MartinRuizIam(v[0], v[1]) }, []seam{aoiSeam}, martinModel, aoi, ar)
}

// MartinRuizIamPropagate is MartinRuizIam with slices, an optional correlation matrix and the full gradient.
func MartinRuizIamPropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return seamP(martinSpec, func(v []T) (T, error) { return MartinRuizIam(v[0], v[1]) }, []seam{aoiSeam}, martinModel, values, stdDevs, correlation)
}

// PhysicalIamU is PhysicalIam for measured inputs.
func PhysicalIamU[T Float](aoi, n, extinction, thickness Measured[T]) (Uncertain[T], error) {
	return seamU(physicalSpec, func(v []T) (T, error) { return PhysicalIam(v[0], v[1], v[2], v[3]) }, []seam{aoiSeam}, physicalModel, aoi, n, extinction, thickness)
}

// PhysicalIamPropagate is PhysicalIam with slices, an optional correlation matrix and the full gradient.
func PhysicalIamPropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return seamP(physicalSpec, func(v []T) (T, error) { return PhysicalIam(v[0], v[1], v[2], v[3]) }, []seam{aoiSeam}, physicalModel, values, stdDevs, correlation)
}

// SchlickIamU is SchlickIam for a measured angle of incidence.
func SchlickIamU[T Float](aoi Measured[T]) (Uncertain[T], error) {
	return seamU(schlickSpec, func(v []T) (T, error) { return SchlickIam(v[0]) }, []seam{aoiSeam}, schlickModel, aoi)
}

// SchlickIamPropagate is SchlickIam with slices, an optional correlation matrix and the full gradient.
func SchlickIamPropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return seamP(schlickSpec, func(v []T) (T, error) { return SchlickIam(v[0]) }, []seam{aoiSeam}, schlickModel, values, stdDevs, correlation)
}
