// Package solar provides solar position and irradiance models for float32 and
// float64. It ports the Rust crate ricemath-solar in this repository.
// Angles are in degrees. Irradiance has the unit of the inputs (W/m² for
// clear-sky models). Temperatures are in degrees Celsius, wind speeds in m/s,
// elevations in meters, and pressure in Pa for absolute air mass or millibars
// for solar position. Solar position uses float64.
//
// The package is pure Go. It uses the standard library only and does not need cgo.
// It also calculates air mass, clear sky, irradiance components, tilted-plane
// irradiance, incidence angle losses, cell temperature, tracker movement and shade.
//
// # Number types
//
// Generic functions use [Float], the type set ~float32 | ~float64.
// [JulianDay], [UnixToJulianDay], [SpaGeocentric], [SpaTopocentric], [Position]
// and [SunRiseTransitSet] use float64 for their floating-point inputs.
// [Site] holds the observer inputs. [Geocentric], [Topocentric], [Components]
// and [SunTimes] hold results.
//
// # Errors
//
// Each calculation returns a result and an error. A nil error means success.
// Use errors.Is with [ErrInvalidInput] or [ErrNoValue] to test the kind.
// Use errors.As with [InvalidInputError] or [NoValueError] to read the details.
//
// # Examples
//
// See the examples for [SandiaModuleTemperature], [HaurwitzGhi],
// [CosAngleOfIncidence] and [AshraeIam]. The README has complete programs.
package solar
