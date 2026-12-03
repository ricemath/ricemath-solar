package solar

import "math"

// SunTimes holds transit, sunrise and sunset as UT day fractions relative to
// the supplied midnight. Events use a fixed -0.8333 degree centre altitude.
// Values can leave [0,1) after correction and need not be ordered.
type SunTimes struct{ Transit, Sunrise, Sunset float64 }

// Position composes SpaGeocentric and SpaTopocentric to return angles in degrees.
// InvalidInputError checks jd, delta_t, then site fields in SPA order. A nil site
// is invalid. NoValueError reports a nonfinite geocentric or topocentric result.
func Position(jd, deltaT float64, site *Site) (Topocentric, error) {
	g, err := SpaGeocentric(jd, deltaT)
	if err != nil {
		return Topocentric{}, err
	}
	return SpaTopocentric(&g, site)
}

func signedAngle(a float64) float64 { return a - 360*floor((a+180)/360) }

// SunRiseTransitSet uses one-step SPA interpolation and event corrections.
// jd0hUt is midnight UT, deltaT is TT minus UT in seconds. Results are UT day
// fractions with a fixed -0.8333 degree horizon, without refraction or parallax.
// InvalidInputError checks jd_0h_ut, midnight alignment, delta_t, site fields,
// then neighbouring days. NoValueError reports polar day/night, tangency, or
// nonfinite arithmetic. Neighbouring days must remain in the SPA date range.
func SunRiseTransitSet(jd0hUt, deltaT float64, site *Site) (SunTimes, error) {
	if err := checkRange("jd_0h_ut", jd0hUt, 990557.5, 3912880.5); err != nil {
		return SunTimes{}, err
	}
	if jd0hUt-floor(jd0hUt) != 0.5 {
		return SunTimes{}, &InvalidInputError{Name: "jd_0h_ut", Reason: "must be midnight UT (Julian day ending in .5)"}
	}
	midnight, err := SpaGeocentric(jd0hUt, deltaT)
	if err != nil {
		return SunTimes{}, err
	}
	if _, err = SpaTopocentric(&midnight, site); err != nil {
		return SunTimes{}, err
	}
	previous, err := SpaGeocentric(jd0hUt-1, 0)
	if err != nil {
		return SunTimes{}, err
	}
	current, err := SpaGeocentric(jd0hUt, 0)
	if err != nil {
		return SunTimes{}, err
	}
	next, err := SpaGeocentric(jd0hUt+1, 0)
	if err != nil {
		return SunTimes{}, err
	}
	phi, delta := radians(site.Latitude), radians(current.Declination)
	argument := (sin(radians(-0.8333)) - float64(sin(phi)*sin(delta))) / float64(cos(phi)*cos(delta))
	if abs(argument) >= 1 {
		return SunTimes{}, &NoValueError{Reason: "no sunrise and sunset crossing on this day"}
	}
	h0 := degrees(acos(argument))
	m0 := (current.RightAscension - site.Longitude - midnight.ApparentSiderealTime) / 360
	events := [3]float64{m0, m0 - h0/360, m0 + h0/360}
	for i, m := range events {
		m -= floor(m)
		nu := midnight.ApparentSiderealTime + float64(360.985647*m)
		n := m + deltaT/86400
		alpha := interpolateSunEvent(previous.RightAscension, current.RightAscension, next.RightAscension, n)
		d := radians(interpolateSunEvent(previous.Declination, current.Declination, next.Declination, n))
		h := signedAngle(nu + site.Longitude - alpha)
		if i == 0 {
			m += -h / 360
		} else {
			altitude := degrees(asin(float64(sin(phi)*sin(d)) + float64(float64(cos(phi)*cos(d))*cos(radians(h)))))
			m += (altitude + 0.8333) / float64(float64(float64(360*cos(d))*cos(phi))*sin(radians(h)))
		}
		events[i] = m
	}
	for _, m := range events {
		if _, err := value(m); err != nil {
			return SunTimes{}, err
		}
	}
	return SunTimes{events[0], events[1], events[2]}, nil
}

// HourAngle returns 15*(hoursUt-12)+longitude+equationOfTime/4, wrapped
// to [-180,180) degrees. InvalidInputError checks finite UT hours [0,24],
// east longitude [-180,180] degrees, then equation of time [-30,30] minutes.
func HourAngle[T Float](hoursUt, longitude, equationOfTime T) (T, error) {
	if err := geometryInputs(checkRange("hours_ut", hoursUt, 0, 24), checkRange("longitude", longitude, -180, 180), checkRange("equation_of_time", equationOfTime, -30, 30)); err != nil {
		return 0, err
	}
	a := T(15*(hoursUt-12)) + longitude + equationOfTime/4
	return a - T(360*floor((a+180)/360)), nil
}

// AnalyticSunPosition returns geometric zenith=acos(sin(p)*sin(d)+cos(p)*cos(d)*cos(h))
// and SPA-convention azimuth, in degrees. InvalidInputError checks finite latitude
// [-90,90], declination [-24,24], then hour_angle [-180,180], all in degrees.
func AnalyticSunPosition[T Float](latitude, declination, hourAngle T) (T, T, error) {
	if err := geometryInputs(checkRange("latitude", latitude, -90, 90), checkRange("declination", declination, -24, 24)); err != nil {
		return 0, 0, err
	}
	p, d := radians(latitude), radians(declination)
	if err := checkRange("hour_angle", hourAngle, -180, 180); err != nil {
		return 0, 0, err
	}
	h := radians(hourAngle)
	cosine := T(sin(p)*sin(d)) + T(T(cos(p)*cos(d))*cos(h))
	z := degrees(acos(fmin(fmax(cosine, -1), 1)))
	south := T(cos(h)*sin(p)) - T(tan(d)*cos(p))
	a := degrees(atan2(sin(h), south)) + 180
	return z, a - T(360*floor(a/360)), nil
}

// SunsetHourAngle returns acos(-sin(p)*sin(d)/(cos(p)*cos(d))) in degrees,
// or 180 for polar day and 0 for polar night. InvalidInputError checks finite
// latitude [-90,90] then declination [-24,24], both in degrees.
func SunsetHourAngle[T Float](latitude, declination T) (T, error) {
	if err := geometryInputs(checkRange("latitude", latitude, -90, 90), checkRange("declination", declination, -24, 24)); err != nil {
		return 0, err
	}
	p, d := radians(latitude), radians(declination)
	a, b := sin(p)*sin(d), cos(p)*cos(d)
	if a >= b {
		return 180, nil
	}
	if -a >= b {
		return 0, nil
	}
	return degrees(acos(-a / b)), nil
}

// DailyExtraterrestrialHorizontal integrates dniExtra*cos(zenith) between sunrise
// and sunset, in Wh/m² per day. InvalidInputError checks finite latitude [-90,90]
// and declination [-24,24] degrees, then nonnegative finite dni_extra in W/m².
// NoValueError reports overflow.
func DailyExtraterrestrialHorizontal[T Float](latitude, declination, dniExtra T) (T, error) {
	if err := geometryInputs(checkRange("latitude", latitude, -90, 90), checkRange("declination", declination, -24, 24)); err != nil {
		return 0, err
	}
	p, d := radians(latitude), radians(declination)
	if err := checkIrradiance("dni_extra", dniExtra); err != nil {
		return 0, err
	}
	ws, err := SunsetHourAngle(latitude, declination)
	if err != nil {
		return 0, err
	}
	ws = radians(ws)
	integral := fmax(T(T(cos(p)*cos(d))*sin(ws))+T(T(ws*sin(p))*sin(d)), 0)
	return value(dniExtra * T(T(24/fromF64[T](math.Pi))*integral))
}

func interpolateSunEvent(prev, cur, next, n float64) float64 {
	a, b := signedAngle(cur-prev), signedAngle(next-cur)
	return cur + float64(n*(a+b+float64(n*(b-a)))/2)
}
