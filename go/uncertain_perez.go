package solar

import "math"

// PerezComponentsU is the U result of PerezComponents: the three parts, each with a standard deviation.
type PerezComponentsU[T Float] struct{ Isotropic, Circumsolar, Horizon Output[T] }

// PerezComponentsP is the Propagate result of PerezComponents: the three parts with their gradients.
type PerezComponentsP[T Float] struct{ Isotropic, Circumsolar, Horizon OutputP[T] }

// Parts drops the gradients.
func (c PerezComponentsP[T]) Parts() PerezComponentsU[T] {
	return PerezComponentsU[T]{c.Isotropic.Output(), c.Circumsolar.Output(), c.Horizon.Output()}
}

var (
	perezSpec = spec{[]string{"surface_tilt", "surface_azimuth", "solar_zenith", "solar_azimuth", "dni", "dhi", "dni_extra", "airmass_absolute"},
		[]limit{angleRange, azRange, angleRange, azRange, nonNeg, nonNeg, nonNeg, nonNeg}}
	perezBinSeam = seam{"dni", "the sky clearness crosses a bound of a Perez bin and the coefficients change"}
	perezSeams   = []seam{cosSeams[0], cosSeams[1], cosAoiSeam, {"dhi", "the formula changes at dhi 0"},
		perezBinSeam, perezBinSeam, perezBinSeam, perezBinSeam, perezBinSeam, perezBinSeam, perezBinSeam,
		{"airmass_absolute", "the circumsolar factor F1 is clamped at 0"},
		{"solar_zenith", "the cosine of the zenith has the floor cos 85 degrees"}}
)

func perezModel(x []float64, sel uint32) seamModel {
	d := duals(x)
	n := len(x)
	ca, dd := cosAoiDual(d[0], d[1], d[2], d[3], sel)
	a := dmax0(ca, sel, 2)
	zr := d[2].rad()
	dni, dhi := d[4], d[5]
	kz3 := zr.mul(zr).mul(zr).scale(1.041)
	e := cn(n, 1)
	if pick(x[5] > 0, sel, 3) {
		e = dhi.add(dni).div(dhi).add(kz3).div(cn(n, 1).add(kz3))
	}
	bin := 0
	bins := make([]dual, len(perezBins))
	for i, bound := range perezBins {
		if pick(e.v >= bound, sel, 4+i) {
			bin++
		}
		bins[i] = e.sub(cn(n, bound))
	}
	k := perezCoef[bin]
	dd2 := dhi.mul(d[7]).div(d[6])
	f1raw := cn(n, k[0]).add(dd2.scale(k[1])).add(zr.scale(k[2]))
	f1 := f1raw
	if !pick(f1raw.v >= 0, sel, 11) {
		f1 = cn(n, 0)
	}
	f2 := cn(n, k[3]).add(dd2.scale(k[4])).add(zr.scale(k[5]))
	floor85 := math.Cos(85 * (math.Pi / 180))
	cz := zr.cos()
	b := cz
	if !pick(cz.v >= floor85, sel, 12) {
		b = cn(n, floor85)
	}
	hc := d[0].rad().scale(0.5).cos()
	tiltSin := d[0].rad().sin()
	one := cn(n, 1)
	dec := []dual{dd[0], dd[1], ca, dhi}
	dec = append(dec, bins...)
	dec = append(dec, f1raw, cz.sub(cn(n, floor85)))
	return seamModel{
		out: []dual{dhi.mul(one.sub(f1)).mul(hc).mul(hc), dhi.mul(f1).mul(a).div(b), dhi.mul(f2).mul(tiltSin)},
		dec: dec,
	}
}

func perezPropagate[T Float](values, stdDevs []T, corr [][]T, strict bool) (PerezComponentsP[T], error) {
	if len(values) != 8 {
		return PerezComponentsP[T]{}, &ShapeError{"values", 8, len(values)}
	}
	o, err := seamMulti(perezSpec, func() ([]T, error) {
		r, err := PerezComponents(values[0], values[1], values[2], values[3], values[4], values[5], values[6], values[7])
		return []T{r.Isotropic, r.Circumsolar, r.Horizon}, err
	}, values, stdDevs, corr, perezSeams, perezModel, 3, strict)
	if err != nil {
		return PerezComponentsP[T]{}, err
	}
	return PerezComponentsP[T]{Isotropic: o[0], Circumsolar: o[1], Horizon: o[2]}, nil
}

// PerezComponentsPropagate is PerezComponents with slices, an optional correlation matrix and the full gradients.
// The clamps are corners; a bound of a sky clearness bin is a jump and makes the outputs unavailable when it is within the uncertainty.
func PerezComponentsPropagate[T Float](values, stdDevs []T, correlation [][]T) (PerezComponentsP[T], error) {
	return perezPropagate(values, stdDevs, correlation, true)
}

// PerezComponentsU is PerezComponents for measured inputs.
func PerezComponentsU[T Float](surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, dni, dhi, dniExtra, airmassAbsolute Measured[T]) (PerezComponentsU[T], error) {
	vals, sds := split(surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, dni, dhi, dniExtra, airmassAbsolute)
	c, err := perezPropagate(vals, sds, nil, false)
	if err != nil {
		return PerezComponentsU[T]{}, err
	}
	return c.Parts(), nil
}
