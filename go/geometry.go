package solar

import "math"

// CosAngleOfIncidence returns cos(tilt) cos(zenith) + sin(tilt) sin(zenith)
// cos(solarAzimuth-surfaceAzimuth), clamped to [-1,1]. All angles are degrees.
// InvalidInputError checks finite tilt/zenith in [0,180] and azimuths in
// [-360,360], in argument order.
func CosAngleOfIncidence[T Float](surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth T) (T, error) {
	for _, c := range []struct {
		name      string
		v, lo, hi T
	}{
		{"surface_tilt", surfaceTilt, 0, 180},
		{"surface_azimuth", surfaceAzimuth, -360, 360},
		{"solar_zenith", solarZenith, 0, 180},
		{"solar_azimuth", solarAzimuth, -360, 360},
	} {
		if err := checkRange(c.name, c.v, c.lo, c.hi); err != nil {
			return 0, err
		}
	}
	b, z, d := radians(surfaceTilt), radians(solarZenith), radians(solarAzimuth-surfaceAzimuth)
	v := T(cos(b)*cos(z)) + T(T(sin(b)*sin(z))*cos(d))
	return fmax(fmin(v, 1), -1), nil
}

// RelativeAirMass returns dimensionless Kasten-Young air mass:
// 1/(cos(zenith) + 0.50572 (96.07995-zenith)^(-1.6364)), with degrees.
// InvalidInputError rejects nonfinite zenith or values outside [0,180].
// NoValueError reports zenith above 90 degrees or a nonfinite result.
func RelativeAirMass[T Float](zenith T) (T, error) {
	if err := checkRange("zenith", zenith, 0, 180); err != nil {
		return 0, err
	}
	if zenith > 90 {
		return 0, &NoValueError{Reason: "the zenith angle is above 90 degrees"}
	}
	tail := powf(T(96.07995)-zenith, T(-1.6364))
	return value(1 / (cos(radians(zenith)) + T(T(0.50572)*tail)))
}

// AbsoluteAirMass returns relativeAirMass * (pressure/101325), dimensionless,
// with pressure in Pa. InvalidInputError rejects nonpositive or nonfinite
// inputs in argument order; NoValueError reports a nonfinite result.
func AbsoluteAirMass[T Float](relativeAirMass, pressure T) (T, error) {
	if err := checkPositive("relative_air_mass", relativeAirMass); err != nil {
		return 0, err
	}
	if err := checkPositive("pressure", pressure); err != nil {
		return 0, err
	}
	return value(relativeAirMass * (pressure / T(101325)))
}

// ExtraterrestrialIrradiance returns Spencer normal irradiance in the unit of
// solarConstant: solarConstant*(1.00011+0.034221 cos(g)+0.00128 sin(g)
// +0.000719 cos(2g)+0.000077 sin(2g)), g=(dayOfYear-1)*2*pi/365.
// InvalidInputError checks finite dayOfYear in [1,367), then finite positive
// solarConstant. NoValueError reports a nonfinite result.
func ExtraterrestrialIrradiance[T Float](dayOfYear, solarConstant T) (T, error) {
	if err := checkHalfOpen("day_of_year", dayOfYear, 1, 367); err != nil {
		return 0, err
	}
	if err := checkPositive("solar_constant", solarConstant); err != nil {
		return 0, err
	}
	g := (dayOfYear - 1) * (T(2) * T(math.Pi) / T(365))
	g2 := T(2) * g
	f := T(1.00011) + T(T(0.034221)*cos(g))
	f = f + T(T(0.00128)*sin(g))
	f = f + T(T(0.000719)*cos(g2))
	f = f + T(T(0.000077)*sin(g2))
	return value(solarConstant * f)
}

func checkTrackerFrame[T Float](solarZenith, solarAzimuth, axisTilt, axisAzimuth T) error {
	if err := checkRange("solar_zenith", solarZenith, 0, 180); err != nil {
		return err
	}
	if err := checkRange("solar_azimuth", solarAzimuth, -360, 360); err != nil {
		return err
	}
	if err := checkHalfOpen("axis_tilt", axisTilt, 0, 90); err != nil {
		return err
	}
	return checkRange("axis_azimuth", axisAzimuth, -360, 360)
}

func idealAngle[T Float](solarZenith, solarAzimuth, axisTilt, axisAzimuth T) T {
	z, d, b := radians(solarZenith), radians(solarAzimuth-axisAzimuth), radians(axisTilt)
	across := sin(z) * sin(d)
	normal := T(cos(b)*cos(z)) - T(T(sin(b)*sin(z))*cos(d))
	return degrees(atan2(across, normal))
}

// TrackerIdealRotation returns atan2(across,normal) of the sun in the tracker
// frame, in degrees. Axis rises toward axisAzimuth; positive rotation is
// clockwise looking along that azimuth. InvalidInputError checks finite
// solarZenith in [0,180], solarAzimuth in [-360,360], axisTilt in [0,90),
// axisAzimuth in [-360,360], in order. NoValueError reports a nonfinite result.
func TrackerIdealRotation[T Float](solarZenith, solarAzimuth, axisTilt, axisAzimuth T) (T, error) {
	if err := checkTrackerFrame(solarZenith, solarAzimuth, axisTilt, axisAzimuth); err != nil {
		return 0, err
	}
	return value(idealAngle(solarZenith, solarAzimuth, axisTilt, axisAzimuth))
}

// TrackerRotation optionally backtracks theta from TrackerIdealRotation by
// theta-sign(theta)*acos(abs(cos(theta))/gcr), then clamps to +/-maxAngle.
// Angles are degrees; gcr is dimensionless. InvalidInputError checks the
// tracker frame, maxAngle in (0,90], then gcr in (0,1], all finite.
// NoValueError reports solarZenith >=90 degrees or a nonfinite result.
func TrackerRotation[T Float](solarZenith, solarAzimuth, axisTilt, axisAzimuth, maxAngle, gcr T, backtrack bool) (T, error) {
	if err := checkTrackerFrame(solarZenith, solarAzimuth, axisTilt, axisAzimuth); err != nil {
		return 0, err
	}
	if err := checkPositive("max_angle", maxAngle); err != nil {
		return 0, err
	}
	if err := checkRange("max_angle", maxAngle, 0, 90); err != nil {
		return 0, err
	}
	if err := checkPositive("gcr", gcr); err != nil {
		return 0, err
	}
	if err := checkRange("gcr", gcr, 0, 1); err != nil {
		return 0, err
	}
	if solarZenith >= 90 {
		return 0, &NoValueError{Reason: "the solar zenith angle is 90 degrees or more"}
	}
	theta := idealAngle(solarZenith, solarAzimuth, axisTilt, axisAzimuth)
	ratio := abs(cos(radians(theta))) / gcr
	if backtrack && ratio < 1 {
		turn := degrees(acos(ratio))
		if theta < 0 {
			theta += turn
		} else {
			theta -= turn
		}
	}
	return value(fmin(fmax(theta, -maxAngle), maxAngle))
}

// TrackerSurface rotates the panel normal about the tracker axis, returning
// tilt=atan2(hypot(east,north),up) and azimuth=atan2(east,north) in degrees.
// Azimuth is normalized to [0,360). InvalidInputError checks finite rotation
// in [-180,180], axisTilt in [0,90), axisAzimuth in [-360,360], in order.
// NoValueError reports a nonfinite tilt or azimuth.
func TrackerSurface[T Float](rotation, axisTilt, axisAzimuth T) (T, T, error) {
	if err := checkRange("rotation", rotation, -180, 180); err != nil {
		return 0, 0, err
	}
	if err := checkHalfOpen("axis_tilt", axisTilt, 0, 90); err != nil {
		return 0, 0, err
	}
	if err := checkRange("axis_azimuth", axisAzimuth, -360, 360); err != nil {
		return 0, 0, err
	}
	sb, cb := sin(radians(axisTilt)), cos(radians(axisTilt))
	sg, cg := sin(radians(axisAzimuth)), cos(radians(axisAzimuth))
	st, ct := sin(radians(rotation)), cos(radians(rotation))
	east := T(cg*st) - T(T(sb*sg)*ct)
	north := -T(T(sb*cg)*ct) - T(sg*st)
	up := cb * ct
	tilt := degrees(atan2(sqrt(T(east*east)+T(north*north)), up))
	azimuth := degrees(atan2(east, north))
	if azimuth < 0 {
		azimuth += 360
	}
	if _, err := value(tilt); err != nil {
		return 0, 0, err
	}
	azimuth, err := value(azimuth)
	return tilt, azimuth, err
}

// ProfileAngle returns atan2(max(cos(z),0),sin(z)*cos(azimuth difference)),
// in degrees in [0,180]. InvalidInputError checks finite solarZenith in
// [0,180], then both azimuths in [-360,360], in argument order.
// NoValueError reports solarZenith above 90 degrees or a nonfinite result.
func ProfileAngle[T Float](solarZenith, solarAzimuth, surfaceAzimuth T) (T, error) {
	if err := checkRange("solar_zenith", solarZenith, 0, 180); err != nil {
		return 0, err
	}
	if err := checkRange("solar_azimuth", solarAzimuth, -360, 360); err != nil {
		return 0, err
	}
	if err := checkRange("surface_azimuth", surfaceAzimuth, -360, 360); err != nil {
		return 0, err
	}
	if solarZenith > 90 {
		return 0, &NoValueError{Reason: "the sun is below the horizon"}
	}
	z := radians(solarZenith)
	across := sin(z) * cos(radians(solarAzimuth-surfaceAzimuth))
	return value(degrees(atan2(fmax(cos(z), 0), across)))
}

// MaskingAngle returns atan2(span*sin(tilt),1-span*cos(tilt)), in degrees,
// where span=gcr*(1-slantHeight). InvalidInputError checks finite surfaceTilt
// in [0,90] degrees, dimensionless gcr in (0,1], then slantHeight in [0,1].
// NoValueError reports a nonfinite result.
func MaskingAngle[T Float](surfaceTilt, gcr, slantHeight T) (T, error) {
	if err := checkRange("surface_tilt", surfaceTilt, 0, 90); err != nil {
		return 0, err
	}
	if err := checkPositive("gcr", gcr); err != nil {
		return 0, err
	}
	if err := checkRange("gcr", gcr, 0, 1); err != nil {
		return 0, err
	}
	if err := checkRange("slant_height", slantHeight, 0, 1); err != nil {
		return 0, err
	}
	b, span := radians(surfaceTilt), gcr*(1-slantHeight)
	return value(degrees(atan2(span*sin(b), 1-T(span*cos(b)))))
}

// RowShadedFraction returns 1-sin(profileAngle)/(gcr*sin(profileAngle+tilt)),
// clamped to [0,1]. InvalidInputError checks finite profileAngle in [0,180]
// degrees, surfaceTilt in [0,90] degrees, then dimensionless gcr in (0,1].
// NoValueError reports a zero angle sum or a sum >=180 degrees.
func RowShadedFraction[T Float](profileAngle, surfaceTilt, gcr T) (T, error) {
	if err := checkRange("profile_angle", profileAngle, 0, 180); err != nil {
		return 0, err
	}
	if err := checkRange("surface_tilt", surfaceTilt, 0, 90); err != nil {
		return 0, err
	}
	if err := checkPositive("gcr", gcr); err != nil {
		return 0, err
	}
	if err := checkRange("gcr", gcr, 0, 1); err != nil {
		return 0, err
	}
	sum := profileAngle + surfaceTilt
	if sum >= 180 || sum == 0 {
		return 0, &NoValueError{Reason: "the sun is behind or parallel to the module plane"}
	}
	return fmin(fmax(1-sin(radians(profileAngle))/(gcr*sin(radians(sum))), 0), 1), nil
}

// MaskedSkyViewFactor returns the dimensionless isotropic view factor
// cos((surfaceTilt+maskingAngle)/2)^2. Both angles are degrees.
// InvalidInputError checks finite angles in [0,90], in argument order.
func MaskedSkyViewFactor[T Float](surfaceTilt, maskingAngle T) (T, error) {
	if err := checkRange("surface_tilt", surfaceTilt, 0, 90); err != nil {
		return 0, err
	}
	if err := checkRange("masking_angle", maskingAngle, 0, 90); err != nil {
		return 0, err
	}
	c := cos(radians(surfaceTilt+maskingAngle) * T(0.5))
	return c * c, nil
}
