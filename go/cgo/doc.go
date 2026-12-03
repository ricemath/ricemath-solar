// Package solarcgo provides the Rust solar results through the optional C ABI.
// This package needs cgo, a C compiler, and target/release/libricemath_solar_capi.a,
// built first with cargo build --release -p ricemath-solar-capi.
// Types and errors are those of solar. Scalar models also have F32 functions; time and SPA use float64.
//
// The pure Go package is the default. Pure-Go-only functions: AnalyticSunPosition, Boland, BolandDiffuseFraction,
// ClearskyIndex, ClosureDhi, ClosureDni, ClosureGhi, DailyExtraterrestrialHorizontal,
// GenericLinearTemperature, HourAngle, KingSkyDiffuse, KlucherSkyDiffuse, MaskedSkyViewFactor, MaskingAngle, NoctSimpleTemperature, OrgillHollands, OrgillHollandsDiffuseFraction,
// ProfileAngle, ReindlSkyDiffuse, RossTemperature, RowShadedFraction, SapmIam, SchlickIam,
// SunRiseTransitSet, SunsetHourAngle, TableIam, TrackerIdealRotation, TrackerRotation, TrackerSurface.
package solarcgo
