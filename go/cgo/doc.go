// Package solarcgo provides the Rust solar results through the optional C ABI.
// The pure Go package solar is the default and needs no compiler or static library.
// This package needs cgo, a C compiler, and target/release/libricemath_solar_capi.a,
// built first with cargo build --release -p ricemath-solar-capi.
// It uses solar.Site, solar.Geocentric, solar.Topocentric, solar.Components,
// solar.InvalidInputError and solar.NoValueError. Scalar models have float64
// functions and float32 functions with an F32 suffix; time and SPA use float64.
// With cgo disabled, only this package documentation is built.
//
// These functions have no C entry point and remain in the pure Go package only:
// AnalyticSunPosition, Boland, BolandDiffuseFraction,
// ClearskyIndex, ClosureDhi, ClosureDni,
// ClosureGhi, DailyExtraterrestrialHorizontal, GenericLinearTemperature,
// HourAngle, KingSkyDiffuse, KlucherSkyDiffuse,
// MaskedSkyViewFactor, MaskingAngle, NoctSimpleTemperature,
// OrgillHollands, OrgillHollandsDiffuseFraction, ProfileAngle,
// ReindlSkyDiffuse, RossTemperature, RowShadedFraction,
// SapmIam, SchlickIam, SunRiseTransitSet,
// SunsetHourAngle, TableIam, TrackerIdealRotation,
// TrackerRotation, TrackerSurface.
package solarcgo
