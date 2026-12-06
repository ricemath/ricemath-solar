package solar

// Site holds SPA observer inputs. Angles are degrees, longitude east positive,
// elevation meters, pressure millibars, and temperature degrees Celsius.
// Fields are unvalidated, as in Rust; solar functions report InvalidInputError
// in field order for nonfinite or out-of-range inputs. The zero pressure is invalid.
type Site struct {
	// Latitude is north positive, in [-90, 90] degrees.
	Latitude float64
	// Longitude is east positive, in [-180, 180] degrees.
	Longitude float64
	// Elevation is height above sea level, at least -6500000 meters.
	Elevation float64
	// Pressure is local air pressure, in (0, 5000] millibars.
	Pressure float64
	// Temperature is local air temperature, in [-273, 6000] Celsius.
	Temperature float64
	// AtmosphericRefraction is sunrise/sunset refraction, in [-5, 5] degrees.
	AtmosphericRefraction float64
}

// Geocentric holds the SPA quantities for one instant. Angles are degrees,
// RadiusVector is in AU, and EquationOfTime is in minutes. This plain result
// type performs no checks and returns no errors. Topocentric calculations read
// only RightAscension, Declination, RadiusVector and ApparentSiderealTime.
type Geocentric struct {
	// HeliocentricLongitude is Earth's longitude, in [0, 360] degrees.
	HeliocentricLongitude float64
	// HeliocentricLatitude is Earth's latitude in degrees.
	HeliocentricLatitude float64
	// RadiusVector is the Earth-Sun distance in astronomical units.
	RadiusVector float64
	// NutationLongitude is nutation in longitude in degrees.
	NutationLongitude float64
	// NutationObliquity is nutation in obliquity in degrees.
	NutationObliquity float64
	// TrueObliquity is the ecliptic obliquity in degrees.
	TrueObliquity float64
	// ApparentLongitude is the Sun's apparent geocentric longitude in degrees.
	ApparentLongitude float64
	// ApparentSiderealTime is apparent sidereal time at Greenwich in degrees.
	ApparentSiderealTime float64
	// RightAscension is the Sun's geocentric right ascension in [0, 360] degrees.
	RightAscension float64
	// Declination is the Sun's geocentric declination in degrees.
	Declination float64
	// EquationOfTime is apparent minus mean solar time, in [-20, 20] minutes.
	EquationOfTime float64
}

// Topocentric holds the Sun's position for one site and instant, in degrees.
// This plain result type performs no checks and returns no errors.
type Topocentric struct {
	// HourAngle is the topocentric local hour angle in degrees.
	HourAngle float64
	// RightAscension is topocentric right ascension in degrees.
	RightAscension float64
	// Declination is topocentric declination in degrees.
	Declination float64
	// ElevationUncorrected is elevation before refraction, in degrees.
	ElevationUncorrected float64
	// Elevation is elevation after refraction, in degrees.
	Elevation float64
	// Zenith is 90 - Elevation in degrees.
	Zenith float64
	// Azimuth is eastward from north, in [0, 360] degrees.
	Azimuth float64
}

// Components holds irradiance in the unit of the inputs (W/m² for clear sky).
// Horizontal closure is Ghi = Dni*cos(zenith) + Dhi for zenith in radians.
// This plain result type performs no checks and returns no errors.
type Components[T Float] struct {
	// Ghi is global horizontal irradiance.
	Ghi T
	// Dni is direct normal irradiance.
	Dni T
	// Dhi is diffuse horizontal irradiance.
	Dhi T
}
