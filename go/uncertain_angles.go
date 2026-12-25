package solar

import "math"

// The uncertain forms of the functions with two angle outputs: AnalyticSunPosition and
// TrackerSurface. Each output has its own value, standard deviation, gradient and warning.

// AnglesU is the U result of AnalyticSunPosition: each angle is available or has a reason.
type AnglesU[T Float] struct{ Zenith, Azimuth Output[T] }

// AnglesP is the Propagate result of AnalyticSunPosition, with the gradients.
type AnglesP[T Float] struct{ Zenith, Azimuth OutputP[T] }

// Angles drops the gradients.
func (a AnglesP[T]) Angles() AnglesU[T] { return AnglesU[T]{a.Zenith.Output(), a.Azimuth.Output()} }

// TrackerSurfaceOut is the U result of TrackerSurface.
type TrackerSurfaceOut[T Float] struct{ SurfaceTilt, SurfaceAzimuth Output[T] }

// TrackerSurfaceOutP is the Propagate result of TrackerSurface, with the gradients.
type TrackerSurfaceOutP[T Float] struct{ SurfaceTilt, SurfaceAzimuth OutputP[T] }

// Surface drops the gradients.
func (a TrackerSurfaceOutP[T]) Surface() TrackerSurfaceOut[T] {
	return TrackerSurfaceOut[T]{a.SurfaceTilt.Output(), a.SurfaceAzimuth.Output()}
}

var (
	analyticSpec  = spec{[]string{"latitude", "declination", "hour_angle"}, []limit{{lo: -90, hi: 90, hasLo: true, hasHi: true}, {lo: -24, hi: 24, hasLo: true, hasHi: true}, {lo: -180, hi: 180, hasLo: true, hasHi: true}}}
	analyticSeams = []seam{{"hour_angle", "the azimuth wraps by 360 degrees at north"}, {"hour_angle", "the cosine of the zenith is clamped at 1"}, {"hour_angle", "the cosine of the zenith is clamped at -1"}}
	surfaceSpec   = spec{[]string{"rotation", "axis_tilt", "axis_azimuth"}, []limit{{lo: -180, hi: 180, hasLo: true, hasHi: true}, tiltRange, azRange}}
	surfaceSeams  = []seam{{"rotation", "the azimuth wraps from 360 to 0 degrees"}}
)

func analyticModel(x []float64, sel uint32) seamModel {
	d := duals(x)
	p, dl, h := d[0].rad(), d[1].rad(), d[2].rad()
	cosine := p.sin().mul(dl.sin()).add(p.cos().mul(dl.cos()).mul(h.cos()))
	one := cn(3, 1)
	hi, lo := one.sub(cosine), one.add(cosine)
	var zenith dual
	switch {
	case !pick(hi.v >= 0, sel, 1):
		zenith = cn(3, 0)
	case !pick(lo.v >= 0, sel, 2):
		zenith = cn(3, 180)
	default:
		zenith = cosine.acos().scale(180 / math.Pi)
	}
	sinh := h.sin()
	south := h.cos().mul(p.sin()).sub(dl.tan().mul(p.cos()))
	a := sinh.atan2(south).add(cn(3, 180))
	cut := cn(3, 1e30)
	if south.v < 0 {
		cut = sinh
	}
	azimuth := a
	if !pick(true, sel, 0) {
		if cut.v >= 0 {
			azimuth = a.sub(cn(3, 360))
		} else {
			azimuth = a.add(cn(3, 360))
		}
	}
	return seamModel{out: []dual{zenith, azimuth}, dec: []dual{cut, hi, lo}}
}

func surfaceModel(x []float64, sel uint32) seamModel {
	d := duals(x)
	rot, tilt, az := d[0].rad(), d[1].rad(), d[2].rad()
	sb, cb, sg, cg, st, ct := tilt.sin(), tilt.cos(), az.sin(), az.cos(), rot.sin(), rot.cos()
	east := cg.mul(st).sub(sb.mul(sg).mul(ct))
	north := sb.mul(cg).mul(ct).neg().sub(sg.mul(st))
	up := cb.mul(ct)
	outTilt := east.mul(east).add(north.mul(north)).sqrt().atan2(up)
	raw := east.atan2(north)
	azimuth := raw
	if pick(raw.v < 0, sel, 0) {
		azimuth = raw.add(cn(3, 360))
	}
	return seamModel{out: []dual{outTilt, azimuth}, dec: []dual{raw}}
}

func anglesPropagate[T Float](sp spec, plain func() ([]T, error), seams []seam, eval seamEval, values, stdDevs []T, corr [][]T, strict bool) ([]OutputP[T], error) {
	if len(values) != len(sp.names) {
		return nil, &ShapeError{"values", len(sp.names), len(values)}
	}
	return seamMulti(sp, plain, values, stdDevs, corr, seams, eval, 2, strict)
}

func analyticAngles[T Float](values, stdDevs []T, corr [][]T, strict bool) (AnglesP[T], error) {
	o, err := anglesPropagate(analyticSpec, func() ([]T, error) {
		z, a, err := AnalyticSunPosition(values[0], values[1], values[2])
		return []T{z, a}, err
	}, analyticSeams, analyticModel, values, stdDevs, corr, strict)
	if err != nil {
		return AnglesP[T]{}, err
	}
	return AnglesP[T]{o[0], o[1]}, nil
}

// AnalyticSunPositionPropagate is AnalyticSunPosition with slices, an optional correlation matrix and the full gradients.
func AnalyticSunPositionPropagate[T Float](values, stdDevs []T, correlation [][]T) (AnglesP[T], error) {
	return analyticAngles(values, stdDevs, correlation, true)
}

// AnalyticSunPositionU is AnalyticSunPosition for measured inputs.
func AnalyticSunPositionU[T Float](latitude, declination, hourAngle Measured[T]) (AnglesU[T], error) {
	v, s := split(latitude, declination, hourAngle)
	a, err := analyticAngles(v, s, nil, false)
	if err != nil {
		return AnglesU[T]{}, err
	}
	return a.Angles(), nil
}

func surfaceAngles[T Float](values, stdDevs []T, corr [][]T, strict bool) (TrackerSurfaceOutP[T], error) {
	o, err := anglesPropagate(surfaceSpec, func() ([]T, error) {
		t, a, err := TrackerSurface(values[0], values[1], values[2])
		return []T{t, a}, err
	}, surfaceSeams, surfaceModel, values, stdDevs, corr, strict)
	if err != nil {
		return TrackerSurfaceOutP[T]{}, err
	}
	return TrackerSurfaceOutP[T]{o[0], o[1]}, nil
}

// TrackerSurfacePropagate is TrackerSurface with slices, an optional correlation matrix and the full gradients.
func TrackerSurfacePropagate[T Float](values, stdDevs []T, correlation [][]T) (TrackerSurfaceOutP[T], error) {
	return surfaceAngles(values, stdDevs, correlation, true)
}

// TrackerSurfaceU is TrackerSurface for measured inputs.
func TrackerSurfaceU[T Float](rotation, axisTilt, axisAzimuth Measured[T]) (TrackerSurfaceOut[T], error) {
	v, s := split(rotation, axisTilt, axisAzimuth)
	a, err := surfaceAngles(v, s, nil, false)
	if err != nil {
		return TrackerSurfaceOut[T]{}, err
	}
	return a.Surface(), nil
}
