package solar

import "math"

// The uncertain forms of the remaining functions whose formula has seams: the closure and
// clearness-index helpers, the incidence angle, the transposition models and the geometry helpers.
// Each model is written with dual numbers; the engine in uncertain_seam.go flips its decisions.

var (
	azRange    = limit{lo: -360, hi: 360, hasLo: true, hasHi: true}
	tiltRange  = limit{lo: 0, hi: 90, hasLo: true, hasHi: true}
	cosSeams   = []seam{{"surface_tilt", "cosine of the incidence angle clamped at 1"}, {"surface_tilt", "cosine of the incidence angle clamped at -1"}}
	cosAoiSeam = seam{"surface_tilt", "cosine of the incidence angle clamped at 0"}
	czSeam     = seam{"solar_zenith", "cosine of the zenith floor"}
	yClamp     = seam{"dhi", "result clamped at 0"}

	cosAoiSpec  = spec{[]string{"surface_tilt", "surface_azimuth", "solar_zenith", "solar_azimuth"}, []limit{angleRange, azRange, angleRange, azRange}}
	beamSpec    = spec{[]string{"surface_tilt", "surface_azimuth", "solar_zenith", "solar_azimuth", "dni"}, []limit{angleRange, azRange, angleRange, azRange, nonNeg}}
	haySpec     = spec{[]string{"surface_tilt", "surface_azimuth", "solar_zenith", "solar_azimuth", "dni", "dhi", "dni_extra"}, []limit{angleRange, azRange, angleRange, azRange, nonNeg, nonNeg, nonNeg}}
	reindlSpec  = spec{[]string{"surface_tilt", "surface_azimuth", "solar_zenith", "solar_azimuth", "dni", "ghi", "dhi", "dni_extra"}, []limit{angleRange, azRange, angleRange, azRange, nonNeg, nonNeg, nonNeg, nonNeg}}
	klucherSpec = spec{[]string{"surface_tilt", "surface_azimuth", "solar_zenith", "solar_azimuth", "ghi", "dhi"}, []limit{angleRange, azRange, angleRange, azRange, nonNeg, nonNeg}}
	kingSpec    = spec{[]string{"surface_tilt", "solar_zenith", "ghi", "dhi"}, []limit{angleRange, angleRange, nonNeg, nonNeg}}
	closDniSpec = spec{[]string{"ghi", "dhi", "zenith"}, []limit{nonNeg, nonNeg, angleRange}}
	closGhiSpec = spec{[]string{"dni", "dhi", "zenith"}, []limit{nonNeg, nonNeg, angleRange}}
	closDhiSpec = spec{[]string{"ghi", "dni", "zenith"}, []limit{nonNeg, nonNeg, angleRange}}
	csIdxSpec   = spec{[]string{"ghi", "clearsky_ghi", "max_index"}, []limit{nonNeg, nonNeg, nonNeg}}
	airMassSpec = spec{[]string{"zenith"}, []limit{angleRange}}
	profileSpec = spec{[]string{"solar_zenith", "solar_azimuth", "surface_azimuth"}, []limit{angleRange, azRange, azRange}}
	rowShadeSpc = spec{[]string{"profile_angle", "surface_tilt", "gcr"}, []limit{angleRange, tiltRange, fractionLm}}
)

// dmax0 is max(a, 0); the decision is a >= 0.
func dmax0(a dual, sel uint32, k int) dual {
	if pick(a.v >= 0, sel, k) {
		return a
	}
	return dconst(len(a.g), 0)
}

// cosAoiDual is the clamped cosine of the incidence angle; its decisions start at k0.
func cosAoiDual(tilt, saz, zen, az dual, sel uint32, k0 int) (dual, [2]dual) {
	n := len(tilt.g)
	v := tilt.cosDeg().mul(zen.cosDeg()).add(tilt.sinDeg().mul(zen.sinDeg()).mul(az.sub(saz).cosDeg()))
	one := cn(n, 1)
	out := v
	if !pick(v.v <= 1, sel, k0) {
		out = one
	} else if !pick(v.v >= -1, sel, k0+1) {
		out = one.neg()
	}
	return out, [2]dual{one.sub(v), v.add(one)}
}

func cosAoiModel(x []float64, sel uint32) seamModel {
	d := duals(x)
	ca, dd := cosAoiDual(d[0], d[1], d[2], d[3], sel, 0)
	return seamModel{out: []dual{ca}, dec: dd[:]}
}

func beamModel(x []float64, sel uint32) seamModel {
	d := duals(x)
	ca, dd := cosAoiDual(d[0], d[1], d[2], d[3], sel, 0)
	return seamModel{out: []dual{d[4].mul(dmax0(ca, sel, 2))}, dec: []dual{dd[0], dd[1], ca}}
}

func hayParts(d []dual, sel uint32) (ca, cz dual, dec []dual) {
	ca, dd := cosAoiDual(d[0], d[1], d[2], d[3], sel, 0)
	n := len(ca.g)
	raw := d[2].cosDeg()
	floor := cn(n, 0.01745)
	cz = floor
	if pick(raw.v >= 0.01745, sel, 3) {
		cz = raw
	}
	return ca, cz, []dual{dd[0], dd[1], ca, raw.sub(floor)}
}

func hayModel(x []float64, sel uint32) seamModel {
	d := duals(x)
	n := len(x)
	ca, cz, dec := hayParts(d, sel)
	ai := d[4].div(d[6])
	rb := dmax0(ca, sel, 2).div(cz)
	c := d[0].scale(0.5).cosDeg()
	out := d[5].mul(ai.mul(rb).add(cn(n, 1).sub(ai).mul(c.mul(c))))
	return seamModel{out: []dual{out}, dec: dec}
}

func reindlModel(x []float64, sel uint32) seamModel {
	d := duals(x)
	n := len(x)
	ca, cz, dec := hayParts(d, sel)
	ai := d[4].div(d[7])
	rb := dmax0(ca, sel, 2).div(cz)
	f := cn(n, 0)
	if d[5].v != 0 {
		f = d[4].mul(d[2].cosDeg()).div(d[5]).sqrt()
	}
	s, c := d[0].scale(0.5).sinDeg(), d[0].scale(0.5).cosDeg()
	sky := c.mul(c)
	y := d[6].mul(ai.mul(rb).add(cn(n, 1).sub(ai).mul(sky).mul(cn(n, 1).add(f.mul(s.mul(s).mul(s))))))
	return seamModel{out: []dual{dmax0(y, sel, 4)}, dec: append(dec, y)}
}

func klucherModel(x []float64, sel uint32) seamModel {
	d := duals(x)
	n := len(x)
	ca, dd := cosAoiDual(d[0], d[1], d[2], d[3], sel, 0)
	ratio := cn(n, 1)
	if d[4].v != 0 {
		ratio = d[5].div(d[4])
	}
	f := cn(n, 1).sub(ratio.mul(ratio))
	s, c := d[0].scale(0.5).sinDeg(), d[0].scale(0.5).cosDeg()
	sz := d[2].sinDeg()
	one := cn(n, 1)
	y := d[5].mul(c.mul(c)).mul(one.add(f.mul(s.mul(s).mul(s)))).mul(one.add(f.mul(ca.mul(ca)).mul(sz.mul(sz).mul(sz))))
	return seamModel{out: []dual{dmax0(y, sel, 2)}, dec: []dual{dd[0], dd[1], y}}
}

func kingModel(x []float64, sel uint32) seamModel {
	d := duals(x)
	n := len(x)
	s, c := d[0].scale(0.5).sinDeg(), d[0].scale(0.5).cosDeg()
	y := d[3].mul(c.mul(c)).add(d[2].mul(d[1].scale(0.012).sub(cn(n, 0.04))).mul(s.mul(s)))
	return seamModel{out: []dual{dmax0(y, sel, 0)}, dec: []dual{y}}
}

func closureDniModel(x []float64, sel uint32) seamModel {
	d := duals(x)
	return seamModel{out: []dual{d[0].sub(d[1]).div(d[2].cosDeg())}}
}

func closureGhiModel(x []float64, sel uint32) seamModel {
	d := duals(x)
	cz := d[2].cosDeg()
	return seamModel{out: []dual{d[1].add(d[0].mul(dmax0(cz, sel, 0)))}, dec: []dual{cz}}
}

func closureDhiModel(x []float64, sel uint32) seamModel {
	d := duals(x)
	cz := d[2].cosDeg()
	return seamModel{out: []dual{d[0].sub(d[1].mul(dmax0(cz, sel, 0)))}, dec: []dual{cz}}
}

func clearskyIndexModel(x []float64, sel uint32) seamModel {
	d := duals(x)
	if d[1].v == 0 {
		return seamModel{out: []dual{cn(3, 0)}, dec: []dual{cn(3, 1)}}
	}
	r := d[0].div(d[1])
	out := r
	if !pick(r.v <= d[2].v, sel, 0) {
		out = d[2]
	}
	return seamModel{out: []dual{out}, dec: []dual{d[2].sub(r)}}
}

func airMassModel(x []float64, sel uint32) seamModel {
	z := duals(x)[0]
	tail := cn(1, 96.07995).sub(z).powc(-1.6364)
	return seamModel{out: []dual{cn(1, 1).div(z.cosDeg().add(tail.scale(0.50572)))}}
}

// atan2 is the angle of the point (b, a) in degrees.
func (a dual) atan2(b dual) dual {
	den := a.v*a.v + b.v*b.v
	k := 180 / math.Pi
	g := make([]float64, len(a.g))
	for i := range g {
		g[i] = k * (b.v*a.g[i] - a.v*b.g[i]) / den
	}
	return dual{k * math.Atan2(a.v, b.v), g}
}

func profileModel(x []float64, sel uint32) seamModel {
	d := duals(x)
	cz := d[0].cosDeg()
	across := d[0].sinDeg().mul(d[1].sub(d[2]).cosDeg())
	return seamModel{out: []dual{dmax0(cz, sel, 0).atan2(across)}, dec: []dual{cz}}
}

func rowShadeModel(x []float64, sel uint32) seamModel {
	d := duals(x)
	n := len(x)
	v := cn(n, 1).sub(d[0].sinDeg().div(d[2].mul(d[0].add(d[1]).sinDeg())))
	out := v
	if !pick(v.v >= 0, sel, 0) {
		out = cn(n, 0)
	} else if !pick(v.v <= 1, sel, 1) {
		out = cn(n, 1)
	}
	return seamModel{out: []dual{out}, dec: []dual{v, cn(n, 1).sub(v)}}
}

// CosAngleOfIncidenceU is CosAngleOfIncidence for measured inputs.
func CosAngleOfIncidenceU[T Float](surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth Measured[T]) (Uncertain[T], error) {
	return seamU(cosAoiSpec, func(v []T) (T, error) { return CosAngleOfIncidence(v[0], v[1], v[2], v[3]) }, cosSeams, cosAoiModel, surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth)
}

// CosAngleOfIncidencePropagate is CosAngleOfIncidence with slices, an optional correlation matrix and the full gradient.
func CosAngleOfIncidencePropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return seamP(cosAoiSpec, func(v []T) (T, error) { return CosAngleOfIncidence(v[0], v[1], v[2], v[3]) }, cosSeams, cosAoiModel, values, stdDevs, correlation)
}

var beamSeams = append(append([]seam{}, cosSeams...), cosAoiSeam)

// BeamComponentU is BeamComponent for measured inputs.
func BeamComponentU[T Float](surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, dni Measured[T]) (Uncertain[T], error) {
	return seamU(beamSpec, func(v []T) (T, error) { return BeamComponent(v[0], v[1], v[2], v[3], v[4]) }, beamSeams, beamModel, surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, dni)
}

// BeamComponentPropagate is BeamComponent with slices, an optional correlation matrix and the full gradient.
func BeamComponentPropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return seamP(beamSpec, func(v []T) (T, error) { return BeamComponent(v[0], v[1], v[2], v[3], v[4]) }, beamSeams, beamModel, values, stdDevs, correlation)
}

var haySeams = append(append([]seam{}, beamSeams...), czSeam)

// HayDaviesSkyDiffuseU is HayDaviesSkyDiffuse for measured inputs.
func HayDaviesSkyDiffuseU[T Float](surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, dni, dhi, dniExtra Measured[T]) (Uncertain[T], error) {
	return seamU(haySpec, func(v []T) (T, error) { return HayDaviesSkyDiffuse(v[0], v[1], v[2], v[3], v[4], v[5], v[6]) }, haySeams, hayModel, surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, dni, dhi, dniExtra)
}

// HayDaviesSkyDiffusePropagate is HayDaviesSkyDiffuse with slices, an optional correlation matrix and the full gradient.
func HayDaviesSkyDiffusePropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return seamP(haySpec, func(v []T) (T, error) { return HayDaviesSkyDiffuse(v[0], v[1], v[2], v[3], v[4], v[5], v[6]) }, haySeams, hayModel, values, stdDevs, correlation)
}

var reindlSeams = append(append([]seam{}, haySeams...), yClamp)

// ReindlSkyDiffuseU is ReindlSkyDiffuse for measured inputs.
func ReindlSkyDiffuseU[T Float](surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, dni, ghi, dhi, dniExtra Measured[T]) (Uncertain[T], error) {
	return seamU(reindlSpec, func(v []T) (T, error) {
		return ReindlSkyDiffuse(v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7])
	}, reindlSeams, reindlModel, surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, dni, ghi, dhi, dniExtra)
}

// ReindlSkyDiffusePropagate is ReindlSkyDiffuse with slices, an optional correlation matrix and the full gradient.
func ReindlSkyDiffusePropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return seamP(reindlSpec, func(v []T) (T, error) {
		return ReindlSkyDiffuse(v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7])
	}, reindlSeams, reindlModel, values, stdDevs, correlation)
}

var klucherSeams = append(append([]seam{}, cosSeams...), yClamp)

// KlucherSkyDiffuseU is KlucherSkyDiffuse for measured inputs.
func KlucherSkyDiffuseU[T Float](surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, ghi, dhi Measured[T]) (Uncertain[T], error) {
	return seamU(klucherSpec, func(v []T) (T, error) { return KlucherSkyDiffuse(v[0], v[1], v[2], v[3], v[4], v[5]) }, klucherSeams, klucherModel, surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, ghi, dhi)
}

// KlucherSkyDiffusePropagate is KlucherSkyDiffuse with slices, an optional correlation matrix and the full gradient.
func KlucherSkyDiffusePropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return seamP(klucherSpec, func(v []T) (T, error) { return KlucherSkyDiffuse(v[0], v[1], v[2], v[3], v[4], v[5]) }, klucherSeams, klucherModel, values, stdDevs, correlation)
}

// KingSkyDiffuseU is KingSkyDiffuse for measured inputs.
func KingSkyDiffuseU[T Float](surfaceTilt, solarZenith, ghi, dhi Measured[T]) (Uncertain[T], error) {
	return seamU(kingSpec, func(v []T) (T, error) { return KingSkyDiffuse(v[0], v[1], v[2], v[3]) }, []seam{yClamp}, kingModel, surfaceTilt, solarZenith, ghi, dhi)
}

// KingSkyDiffusePropagate is KingSkyDiffuse with slices, an optional correlation matrix and the full gradient.
func KingSkyDiffusePropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return seamP(kingSpec, func(v []T) (T, error) { return KingSkyDiffuse(v[0], v[1], v[2], v[3]) }, []seam{yClamp}, kingModel, values, stdDevs, correlation)
}

// ClosureDniU is ClosureDni for measured inputs. Its seam, zenith 90, is an error in the plain function.
func ClosureDniU[T Float](ghi, dhi, zenith Measured[T]) (Uncertain[T], error) {
	return seamU(closDniSpec, func(v []T) (T, error) { return ClosureDni(v[0], v[1], v[2]) }, nil, closureDniModel, ghi, dhi, zenith)
}

// ClosureDniPropagate is ClosureDni with slices, an optional correlation matrix and the full gradient.
func ClosureDniPropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return seamP(closDniSpec, func(v []T) (T, error) { return ClosureDni(v[0], v[1], v[2]) }, nil, closureDniModel, values, stdDevs, correlation)
}

var closureClamp = []seam{{"zenith", "cosine of the zenith clamped at 0"}}

// ClosureGhiU is ClosureGhi for measured inputs.
func ClosureGhiU[T Float](dni, dhi, zenith Measured[T]) (Uncertain[T], error) {
	return seamU(closGhiSpec, func(v []T) (T, error) { return ClosureGhi(v[0], v[1], v[2]) }, closureClamp, closureGhiModel, dni, dhi, zenith)
}

// ClosureGhiPropagate is ClosureGhi with slices, an optional correlation matrix and the full gradient.
func ClosureGhiPropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return seamP(closGhiSpec, func(v []T) (T, error) { return ClosureGhi(v[0], v[1], v[2]) }, closureClamp, closureGhiModel, values, stdDevs, correlation)
}

// ClosureDhiU is ClosureDhi for measured inputs.
func ClosureDhiU[T Float](ghi, dni, zenith Measured[T]) (Uncertain[T], error) {
	return seamU(closDhiSpec, func(v []T) (T, error) { return ClosureDhi(v[0], v[1], v[2]) }, closureClamp, closureDhiModel, ghi, dni, zenith)
}

// ClosureDhiPropagate is ClosureDhi with slices, an optional correlation matrix and the full gradient.
func ClosureDhiPropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return seamP(closDhiSpec, func(v []T) (T, error) { return ClosureDhi(v[0], v[1], v[2]) }, closureClamp, closureDhiModel, values, stdDevs, correlation)
}

var csSeams = []seam{{"ghi", "ratio capped at max_index"}}

// ClearskyIndexU is ClearskyIndex for measured inputs.
func ClearskyIndexU[T Float](ghi, clearskyGhi, maxIndex Measured[T]) (Uncertain[T], error) {
	return seamU(csIdxSpec, func(v []T) (T, error) { return ClearskyIndex(v[0], v[1], v[2]) }, csSeams, clearskyIndexModel, ghi, clearskyGhi, maxIndex)
}

// ClearskyIndexPropagate is ClearskyIndex with slices, an optional correlation matrix and the full gradient.
func ClearskyIndexPropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return seamP(csIdxSpec, func(v []T) (T, error) { return ClearskyIndex(v[0], v[1], v[2]) }, csSeams, clearskyIndexModel, values, stdDevs, correlation)
}

// RelativeAirMassU is RelativeAirMass for a measured zenith. Its seam, zenith 90, is an error in the plain function.
func RelativeAirMassU[T Float](zenith Measured[T]) (Uncertain[T], error) {
	return seamU(airMassSpec, func(v []T) (T, error) { return RelativeAirMass(v[0]) }, nil, airMassModel, zenith)
}

// RelativeAirMassPropagate is RelativeAirMass with slices, an optional correlation matrix and the full gradient.
func RelativeAirMassPropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return seamP(airMassSpec, func(v []T) (T, error) { return RelativeAirMass(v[0]) }, nil, airMassModel, values, stdDevs, correlation)
}

var profileSeams = []seam{{"solar_zenith", "cosine of the zenith clamped at 0"}}

// ProfileAngleU is ProfileAngle for measured inputs.
func ProfileAngleU[T Float](solarZenith, solarAzimuth, surfaceAzimuth Measured[T]) (Uncertain[T], error) {
	return seamU(profileSpec, func(v []T) (T, error) { return ProfileAngle(v[0], v[1], v[2]) }, profileSeams, profileModel, solarZenith, solarAzimuth, surfaceAzimuth)
}

// ProfileAnglePropagate is ProfileAngle with slices, an optional correlation matrix and the full gradient.
func ProfileAnglePropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return seamP(profileSpec, func(v []T) (T, error) { return ProfileAngle(v[0], v[1], v[2]) }, profileSeams, profileModel, values, stdDevs, correlation)
}

var rowShadeSeams = []seam{{"profile_angle", "result clamped at 0"}, {"profile_angle", "result clamped at 1"}}

// RowShadedFractionU is RowShadedFraction for measured inputs.
func RowShadedFractionU[T Float](profileAngle, surfaceTilt, gcr Measured[T]) (Uncertain[T], error) {
	return seamU(rowShadeSpc, func(v []T) (T, error) { return RowShadedFraction(v[0], v[1], v[2]) }, rowShadeSeams, rowShadeModel, profileAngle, surfaceTilt, gcr)
}

// RowShadedFractionPropagate is RowShadedFraction with slices, an optional correlation matrix and the full gradient.
func RowShadedFractionPropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return seamP(rowShadeSpc, func(v []T) (T, error) { return RowShadedFraction(v[0], v[1], v[2]) }, rowShadeSeams, rowShadeModel, values, stdDevs, correlation)
}
