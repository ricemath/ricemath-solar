# ricemath-solar

Compute solar position in degrees, solar irradiance in W/m² and photovoltaic module temperature in °C
in Rust for engineers and scientists, using Reda and Andreas SPA, Haurwitz, Ineichen and Perez, Erbs,
Hay-Davies, ASHRAE, Martin and Ruiz, Sandia, Faiman and PVsyst models.

## What you can compute

The [guide index](docs/guide/index.md) maps common questions to functions and runnable examples.

- [Convert calendar dates and Unix time to Julian day](docs/guide/julian-day-from-calendar-date.md).
- [Compute solar zenith, azimuth and equation of time with SPA](docs/guide/solar-position-spa.md).
- [Compute incidence angle, air mass and extraterrestrial irradiance](docs/guide/air-mass-and-extraterrestrial-irradiance.md).
- [Compute clear-sky GHI, DNI and DHI](docs/guide/clear-sky-irradiance.md).
- [Decompose global horizontal irradiance with Erbs](docs/guide/erbs-irradiance-decomposition.md).
- [Transpose irradiance to a tilted plane](docs/guide/irradiance-on-a-tilted-plane.md).
- [Compute incidence angle modifiers](docs/guide/incidence-angle-modifiers.md).
- [Compute photovoltaic module and cell temperature](docs/guide/photovoltaic-cell-temperature.md).

## Install and compute solar position

Version 0.1.0 is prepared for owner release; it is not published and has `publish = false`.
For now, add a local checkout to your application's `Cargo.toml` (adjust the path):

```toml
[dependencies]
ricemath-solar = { path = "../ricemath-solar-rust" }
```

This quick start computes solar zenith and azimuth at a site. Supply local pressure in millibar (hPa).
The remaining site fields use defaults: sea-level elevation, 0 °C and zero atmospheric refraction.
The block is a test body; in an application, put it in a function returning `Result<(), Error>`.

```rust
use ricemath_solar::{Error, Site, julian_day, solar_position};
let site = Site { latitude: 39.742_476,
    longitude: -105.1786,
    pressure: 820.0,
    ..Site::default()
};
let jd = julian_day(2003, 10, 17.0 + 70_230.0 / 86_400.0)?;
let sun = solar_position(jd, 67.0, &site)?;
assert!(sun.zenith.is_finite() && (0.0..360.0).contains(&sun.azimuth));
Ok::<(), Error>(())
```

## Find a function by quantity

Every function re-exported by [the crate root](src/lib.rs) is listed here. All return `Result<_, Error>`.
Angles are in degrees: zenith from vertical, azimuth eastward from north. Irradiance uses W/m² below;
`Components` holds global horizontal (GHI), direct normal (DNI) and diffuse horizontal (DHI) irradiance.
Decomposition and transposition preserve the input irradiance unit when inputs use a consistent unit.
AOI means angle of incidence; POA means plane of array. Coefficients come from the caller.

| Function | Returns (units) | Main inputs (units) | Method or input note |
|---|---|---|---|
| `julian_day` | Julian day (days) | Year, month, fractional day of month | Julian calendar before 1582-10-15; Gregorian after; astronomical year numbering. |
| `unix_to_julian_day` | Julian day (days) | Unix time (s since 1970-01-01 UTC) | No leap seconds in the Unix count. |
| `spa_geocentric` | `Geocentric`: angles (°), Earth–Sun distance (AU), equation of time (min) | Julian day (UT days), delta-T = TT − UT (s) | Reda and Andreas SPA; caller supplies delta-T. |
| `spa_topocentric` | `Topocentric`: hour angle, right ascension, declination, elevations, zenith, azimuth (°) | `Geocentric`; `Site`: latitude/longitude/refraction (°), elevation (m), pressure (mbar), temperature (°C) | SPA parallax and refraction; elevations with and without correction. |
| `solar_position` | `Topocentric` angles (°), including zenith and azimuth | Julian day (UT days), delta-T (s), `Site` as above | Both SPA parts in one call; `f64` only. |
| `cos_angle_of_incidence` | AOI cosine (dimensionless) | Surface tilt/azimuth, solar zenith/azimuth (°) | Negative when the Sun is behind the plane. |
| `relative_air_mass` | Relative air mass (dimensionless) | Solar zenith (°) | Kasten and Young; `NoValue` above 90°. |
| `absolute_air_mass` | Pressure-corrected air mass (dimensionless) | Relative air mass (dimensionless), pressure (Pa) | Pressure is in Pa here, unlike SPA. |
| `extraterrestrial_irradiance` | Direct normal extraterrestrial irradiance (W/m²) | Fractional day of year (days), solar constant (W/m²) | Spencer Fourier series. |
| `haurwitz_ghi` | Clear-sky GHI (W/m²) | Solar zenith (°) | Haurwitz; zero at zenith ≥ 90°. |
| `ineichen_perez` | `Components`: GHI, DNI, DHI (W/m²) | Zenith (°), absolute air mass, Linke turbidity (dimensionless), altitude (m), extraterrestrial DNI (W/m²) | Ineichen and Perez; no Perez enhancement factor or turbidity data. |
| `clearness_index` | Clearness index (dimensionless) | GHI (W/m²), zenith (°), extraterrestrial DNI (W/m²) | Clamped to [0, 1]; denominator cosine floor 0.065. |
| `erbs_diffuse_fraction` | Diffuse fraction (dimensionless) | Clearness index (dimensionless) | Erbs, Klein and Duffie piecewise correlation. |
| `erbs` | `Components`: GHI, DNI, DHI (W/m²) | GHI (W/m²), zenith (°), extraterrestrial DNI (W/m²) | Erbs decomposition; DNI set to zero at zenith ≥ 87°. |
| `isotropic_sky_diffuse` | POA sky diffuse irradiance (W/m²) | Surface tilt (°), DHI (W/m²) | Isotropic sky; stable half-angle form. |
| `ground_diffuse` | POA ground-reflected irradiance (W/m²) | Tilt (°), GHI (W/m²), albedo (dimensionless) | Stable half-angle form. |
| `beam_component` | POA beam irradiance (W/m²) | Tilt/azimuth, solar zenith/azimuth (°), DNI (W/m²) | Zero when the Sun is behind the plane. |
| `hay_davies_sky_diffuse` | POA sky diffuse irradiance (W/m²) | Tilt/azimuth, solar zenith/azimuth (°), DNI, DHI, extraterrestrial DNI (W/m²) | Hay and Davies; denominator cosine floor 0.01745. |
| `ashrae_iam` | Incidence angle modifier (dimensionless) | AOI (°), b0 (dimensionless) | ASHRAE correlation; zero at AOI ≥ 90°. |
| `martin_ruiz_iam` | Incidence angle modifier (dimensionless) | AOI (°), a_r (dimensionless) | Martin and Ruiz; zero at AOI ≥ 90°. |
| `physical_iam` | Incidence angle modifier (dimensionless) | AOI (°), refractive index (dimensionless), extinction (1/m), thickness (m) | Fresnel reflection and Beer–Lambert absorption. |
| `sandia_module_temperature` | Module temperature (°C) | POA irradiance (W/m²), air temperature (°C), wind (m/s), a, b | Sandia; a + b × wind is dimensionless. |
| `sandia_cell_temperature` | Cell temperature (°C) | Same as Sandia module, plus cell–module delta-T (°C) | Sandia; delta-T is referenced to 1000 W/m². |
| `faiman_temperature` | Module temperature (°C) | POA (W/m²), air temperature (°C), wind (m/s), u0 (W/(m²·K)), u1 (W/(m²·K) per m/s) | Faiman heat-loss correlation. |
| `pvsyst_temperature` | Cell temperature (°C) | POA (W/m²), air temperature (°C), wind (m/s), u_c (W/(m²·K)), u_v (W/(m²·K) per m/s), efficiency/absorption (dimensionless) | PVsyst thermal model. |

## Reach the other functions by module path

The crate has 54 public functions. The 25 functions in the table above are re-exported at the crate
root. The other 29 are reached by their module path only, for example
`ricemath_solar::position::sun_rise_transit_set`; see [PLAN.md](PLAN.md) and [spec/](spec/) for their
units, ranges and citations.

| Module | Functions reached by module path only |
|---|---|
| `geometry` | `masked_sky_view_factor`, `masking_angle`, `profile_angle`, `row_shaded_fraction`, `tracker_ideal_rotation`, `tracker_rotation`, `tracker_surface` |
| `position` | `sun_rise_transit_set`, `hour_angle`, `analytic_sun_position`, `sunset_hour_angle`, `daily_extraterrestrial_horizontal` |
| `decomposition` | `boland`, `boland_diffuse_fraction`, `clearsky_index`, `closure_dhi`, `closure_dni`, `closure_ghi`, `orgill_hollands`, `orgill_hollands_diffuse_fraction` |
| `transposition` | `king_sky_diffuse`, `klucher_sky_diffuse`, `reindl_sky_diffuse` |
| `iam` | `sapm_iam`, `schlick_iam`, `table_iam` |
| `cell_temperature` | `generic_linear_temperature`, `noct_simple_temperature`, `ross_temperature` |

## Handle errors and choose input types

Every function returns the root `Error` type, a non-exhaustive enum implementing `Display` and
`core::error::Error`. `InvalidInput { name, reason }` identifies the first invalid argument or field;
NaN, infinity and values outside the specified domain are rejected. `NoValue { reason }` means valid
inputs produced no finite result, including overflow or relative air mass below the horizon.

Tilt, zenith and AOI accept [0, 180]°; surface and solar azimuth inputs accept [−360, 360]°.
Irradiance and wind speed must be nonnegative; pressure, relative air mass and extraterrestrial DNI
must be positive. Albedo accepts [0, 1]. Model-specific coefficient rules are in the linked specs:
[geometry](spec/geometry.yaml), [clear sky](spec/clearsky.yaml), [decomposition](spec/decomposition.yaml),
[transposition](spec/transposition.yaml), [IAM](spec/iam.yaml) and [temperature](spec/cell_temperature.yaml).
Nighttime clear-sky irradiance is zero, rather than an error; input checks still run first.

[Calendar conversion](spec/time.yaml) accepts years [−2000, 6000], months [1, 12] and days [1, 32).
A day past the month's end rolls into the next month; this is not a civil-date validator.
[SPA](spec/spa_geocentric.yaml) accepts JD [990557.5, 3912880.5] and delta-T [−8000, 8000] s.
[Site rules](spec/spa_topocentric.yaml) include latitude [−90, 90]°, longitude [−180, 180]°,
elevation ≥ −6500000 m, pressure (0, 5000] mbar, temperature [−273, 6000] °C and refraction [−5, 5]°.

Six functions use `f64` only: `julian_day`, `unix_to_julian_day`, `spa_geocentric`, `spa_topocentric`,
`solar_position` and `position::sun_rise_transit_set`. The other 48 functions accept `f32` or `f64`
through the sealed `Float` trait; choose a type with a literal such as `48.2_f32` or `48.2_f64`.
Under owner decision D45, a function that evaluates a published `f64` coefficient set computes in `f64`
and rounds the result once to the caller's type; a general algorithm computes in the caller's type.
`relative_air_mass`, `extraterrestrial_irradiance`, `haurwitz_ghi` and
`transposition::king_sky_diffuse` follow this rule (finding F3 in
[docs/sverif/report.md](docs/sverif/report.md)). Known gap: `ineichen_perez`, `erbs`,
`erbs_diffuse_fraction` and the two Orgill and Hollands functions still compute in the caller's
type, because their breakpoints are compared in that type. Each function doc has an `f32 rule`
section that states its rule, or says that the function is `f64` only.
For `no_std`, add `default-features = false` to the dependency entry. The library allocates nothing;
transcendental functions go through `libm`. The default `std` feature is enabled otherwise.

## Understand accuracy and validation

The [validation report](docs/validation-report.json) covers 25 root functions: 2941 `f64` rows (including 350 error rows)
and 1994 `f32` rows (including 264 error rows); struct fields count separately.
Route O compares with mpmath at 70 digits; route S cross-checks with independent forms or higher precision.
Route X uses fluids SPA values or NumPy textbook forms where available; route P checks properties and limits.
The report's `worst` is error divided by `eps × scale`, not degrees or a universal relative-error bound;
row-specific bounds and route limitations are in [PLAN.md](PLAN.md) and [spec/](spec/).

## C library

The C library `capi/` gives every function to C with the bits of the Rust result. It uses `unsafe` only at the C boundary; the Rust crate has no unsafe code. It is not published. See [docs/c-api.md](docs/c-api.md).

A pure Go port of every function is in `go/` (package `solar`, standard library only, `float32` and `float64`); see [docs/go.md](docs/go.md).

## JavaScript and WebAssembly

The WebAssembly module in `wasm/` has a JavaScript wrapper for Node and browsers, with f64 and f32 calls. The package is private and is not published; see [docs/wasm.md](docs/wasm.md) for build instructions and the runnable example.

## Python

The Python package `pyrmathsolar` in `python/` uses standard-library ctypes over the C library; see [docs/python.md](docs/python.md) for setup and the checked example.
The PyPI package is `pyrmathsolar` (`pip install pyrmathsolar`): platform wheels with the C library inside.
At run time the package loads the C shared library with `ctypes.CDLL`, from `target/release/` or from the
path in `RICEMATH_SOLAR_LIB`. This is the only file it opens, and it uses no network.
The Perl binding `Math::RiceMath::Solar` in `perl/` uses FFI::Platypus over the C library; see [docs/perl.md](docs/perl.md) for setup and the checked example.
- [Excel add-in](docs/excel.md)
- [Excel XLL](docs/excel-xll.md)
- MATLAB/Octave functions: [docs/matlab.md](docs/matlab.md).

## Citations and licence

The [specs](spec/) record these sources. Every citation has `read: none`: source text was not read.
Paper and documentation locators are `missing`; no equation or page references are asserted here.

| Source | Used for | Read state |
|---|---|---|
| Reda and Andreas, *Solar position algorithm for solar radiation applications* (2004) | SPA and Julian day | none |
| Kasten and Young, *Revised optical air mass tables and approximation formula* (1989) | Relative air mass | none |
| Spencer, *Fourier series representation of the position of the sun* (1971) | Extraterrestrial irradiance | none |
| Haurwitz, *Insolation in relation to cloudiness and cloud density* (1945) | Clear-sky GHI | none |
| Ineichen and Perez, *A new airmass independent formulation for the Linke turbidity coefficient* (2002) | Clear-sky components | none |
| Erbs, Klein and Duffie, *Estimation of the diffuse radiation fraction for hourly, daily and monthly-average global radiation* (1982) | Erbs decomposition | none |
| Hay and Davies, *Calculation of the solar radiation incident on an inclined surface* (1980) | Tilted-plane sky diffuse | none |
| Martin and Ruiz, *Calculation of the PV modules angular losses under field conditions by means of an analytical model* (2001) | Angular losses | none |
| Fresnel equations and Beer–Lambert law (no specific text recorded) | Physical IAM | none |
| King, Boyson and Kratochvil, *Photovoltaic array performance model*, SAND2004-3535 (2004) | Sandia temperatures | none |
| Faiman, *Assessing the outdoor operating temperature of photovoltaic modules* (2008) | Faiman temperature | none |
| PVsyst user documentation of the thermal model | PVsyst temperature | none |
| Boland, Ridley and Brown (2008); Orgill and Hollands (1977) | Additional module-level decomposition models; see [spec](spec/decomposition_more.yaml) | none |
| NumPy 2.5.5; fluids 1.3.1 (`fluids.optional.spa`) | Route X values; fluids functions called, source not read | none |

[PROVENANCE.md](PROVENANCE.md) also records mpmath 1.4.1 for oracle calculations. No upstream code was
ported. See the [release checklist](docs/release-checklist-0.1.md) for release checks and remaining limits.

Licence: MIT OR Apache-2.0, as declared in [Cargo.toml](Cargo.toml).
