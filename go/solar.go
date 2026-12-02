// Package solar provides solar position and irradiance models for float32 and
// float64. It ports the Rust crate ricemath-solar in this repository.
// Angles are in degrees. Irradiance has the unit of the inputs (W/m² for
// clear-sky models). Temperatures are in degrees Celsius, wind speeds in m/s,
// elevations in metres, and pressure in Pa for absolute air mass or millibars
// for solar position. Solar position uses float64.
package solar

// Version is the version of the Rust crate ported by this package.
const Version = "0.1.0"

// Float permits the floating-point types supported by the models.
type Float interface{ ~float32 | ~float64 }
