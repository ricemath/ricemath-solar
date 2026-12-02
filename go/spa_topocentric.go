package solar

import "math"

func spaTopoChecks(g *Geocentric, s *Site) error {
	if g == nil {
		return &InvalidInputError{Name: "geocentric", Reason: "must not be nil"}
	}
	if s == nil {
		return &InvalidInputError{Name: "site", Reason: "must not be nil"}
	}
	return temperatureChecks(checkFinite("right_ascension", g.RightAscension), checkRange("declination", g.Declination, -90, 90), checkPositive("radius_vector", g.RadiusVector), checkFinite("apparent_sidereal_time", g.ApparentSiderealTime), checkRange("latitude", s.Latitude, -90, 90), checkRange("longitude", s.Longitude, -180, 180), checkRange("elevation", s.Elevation, -6500000, math.MaxFloat64), checkPositive("pressure", s.Pressure), checkRange("pressure", s.Pressure, 0, 5000), checkRange("temperature", s.Temperature, -273, 6000), checkRange("atmospheric_refraction", s.AtmosphericRefraction, -5, 5))
}

// SpaTopocentric applies SPA parallax and atmospheric refraction;
// zenith=90-elevation and azimuth is eastward from north in [0,360).
// Refraction is (P/1010)*(283/(273+T))*1.02/(60*tan(e0+10.3/(e0+5.11)))
// with the tangent argument converted from degrees, above -(0.26667+refr).
// Inputs and outputs use degrees, radius uses AU, elevation uses metres,
// pressure uses millibars and temperature uses Celsius.
// InvalidInputError identifies nil pointers, then the four geocentric inputs
// and site fields in declaration order. NoValueError reports nonfinite output.
func SpaTopocentric(geocentric *Geocentric, site *Site) (Topocentric, error) {
	if err := spaTopoChecks(geocentric, site); err != nil {
		return Topocentric{}, err
	}
	g, s := geocentric, site
	hourAngle := spaLimit(g.ApparentSiderealTime + s.Longitude - g.RightAscension)
	xi := radians(8.794 / (3600 * g.RadiusVector))
	phi := radians(s.Latitude)
	u := atan(0.99664719 * tan(phi))
	he := s.Elevation / 6378140
	x, y := cos(u)+float64(he*cos(phi)), float64(0.99664719*sin(u))+float64(he*sin(phi))
	h, d := radians(hourAngle), radians(g.Declination)
	sx := x * sin(xi)
	den := cos(d) - float64(sx*cos(h))
	dalpha := atan2(-sx*sin(h), den)
	dt := atan2((sin(d)-float64(y*sin(xi)))*cos(dalpha), den)
	da := degrees(dalpha)
	ht := hourAngle - da
	hr := radians(ht)
	e0, de := degrees(asin(float64(sin(phi)*sin(dt))+float64(cos(phi)*cos(dt)*cos(hr)))), 0.0
	if e0 >= -(0.26667 + s.AtmosphericRefraction) {
		de = (s.Pressure / 1010) * (283 / (273 + s.Temperature)) * (1.02 / (60 * tan(radians(e0+10.3/(e0+5.11)))))
	}
	elevation := e0 + de
	azimuth := spaLimit(degrees(atan2(sin(hr), float64(cos(hr)*sin(phi))-float64(tan(dt)*cos(phi)))) + 180)
	t := Topocentric{HourAngle: ht, RightAscension: g.RightAscension + da, Declination: degrees(dt), ElevationUncorrected: e0, Elevation: elevation, Zenith: 90 - elevation, Azimuth: azimuth}
	for _, v := range []float64{t.HourAngle, t.RightAscension, t.Declination, t.ElevationUncorrected, t.Elevation, t.Zenith, t.Azimuth} {
		if _, err := value(v); err != nil {
			return Topocentric{}, err
		}
	}
	return t, nil
}
