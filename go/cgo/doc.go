// Package solarcgo provides the Rust solar results through the optional C ABI.
// This package needs cgo, a C compiler, and target/release/libricemath_solar_capi.a, built first with cargo build --release -p ricemath-solar-capi.
// Types are solar.Site, solar.Geocentric, solar.Topocentric and solar.Components; errors are solar.InvalidInputError and solar.NoValueError. Scalar models also have F32 functions; time and SPA use float64.
// The pure Go package is the default. Pure-Go-only functions: AnalyticSunPosition, Boland, BolandDiffuseFraction, ClearskyIndex, ClosureDhi, ClosureDni, ClosureGhi, DailyExtraterrestrialHorizontal, GenericLinearTemperature, HourAngle, KingSkyDiffuse, KlucherSkyDiffuse, MaskedSkyViewFactor, MaskingAngle, NoctSimpleTemperature, OrgillHollands, OrgillHollandsDiffuseFraction, ProfileAngle, ReindlSkyDiffuse, RossTemperature, RowShadedFraction, SapmIam, SchlickIam, SunRiseTransitSet, SunsetHourAngle, TableIam, TrackerIdealRotation, TrackerRotation, TrackerSurface.
//
// This package is for tests in a clone of this repository. Build the C library first (cargo build --release of the capi crate, as tools/gate.sh does). Then run go test -tags ricemath_capi ./cgo/... in go/. It does not work from the module cache.
package solarcgo
