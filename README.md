# ricemath-solar

This crate calculates the position of the Sun, solar irradiance and photovoltaic module temperature.
It is for engineers and scientists who model solar energy in Rust.
Angles are in degrees, irradiance is in W/m² and temperature is in °C.
The methods are Reda and Andreas SPA, Haurwitz, Ineichen and Perez, Erbs, Hay-Davies, ASHRAE,
Martin and Ruiz, Sandia, Faiman and PVsyst.

- `no_std` when you disable the default `std` feature.
- No allocation. Transcendental functions use `libm`.
- No unsafe code in the Rust crate.
- Most functions accept `f32` or `f64`.
- Every function returns `Result<_, Error>`.

## Install

```sh
cargo add ricemath-solar
```

Or add this line to the `[dependencies]` section of your `Cargo.toml`:

```toml
ricemath-solar = "0.1"
```

For `no_std`, add `default-features = false` to the dependency entry.

## Example

This example calculates the solar zenith and azimuth at a site. Give the local pressure in millibar (hPa).
The other site fields use defaults: sea-level elevation, 0 °C and zero atmospheric refraction.
The block is a test body. In an application, put it in a function that returns `Result<(), Error>`.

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

## What you can calculate

The [guide index](docs/guide/index.md) maps common questions to functions and runnable examples.

- [Convert calendar dates and Unix time to Julian day](docs/guide/julian-day-from-calendar-date.md).
- [Calculate solar zenith, azimuth and equation of time with SPA](docs/guide/solar-position-spa.md).
- [Calculate incidence angle, air mass and extraterrestrial irradiance](docs/guide/air-mass-and-extraterrestrial-irradiance.md).
- [Calculate clear-sky GHI, DNI and DHI](docs/guide/clear-sky-irradiance.md).
- [Decompose global horizontal irradiance with Erbs](docs/guide/erbs-irradiance-decomposition.md).
- [Transpose irradiance to a tilted plane](docs/guide/irradiance-on-a-tilted-plane.md).
- [Calculate incidence angle modifiers](docs/guide/incidence-angle-modifiers.md).
- [Calculate photovoltaic module and cell temperature](docs/guide/photovoltaic-cell-temperature.md).

## Find a function by quantity

This table lists every function that [the crate root](src/lib.rs) re-exports. All return `Result<_, Error>`.
Angles are in degrees. Zenith is from vertical. Azimuth is eastward from north. Irradiance is in W/m².
`Components` holds global horizontal (GHI), direct normal (DNI) and diffuse horizontal (DHI) irradiance.
Decomposition and transposition keep the input irradiance unit when all inputs use the same unit.
AOI means angle of incidence. POA means plane of array. The caller supplies the coefficients.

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
`ricemath_solar::position::sun_rise_transit_set`. See [PLAN.md](PLAN.md) and [spec/](spec/) for their
units, ranges and citations.

| Module | Functions reached by module path only |
|---|---|
| `geometry` | `masked_sky_view_factor`, `masking_angle`, `profile_angle`, `row_shaded_fraction`, `tracker_ideal_rotation`, `tracker_rotation`, `tracker_surface` |
| `position` | `sun_rise_transit_set`, `hour_angle`, `analytic_sun_position`, `sunset_hour_angle`, `daily_extraterrestrial_horizontal` |
| `decomposition` | `boland`, `boland_diffuse_fraction`, `clearsky_index`, `closure_dhi`, `closure_dni`, `closure_ghi`, `orgill_hollands`, `orgill_hollands_diffuse_fraction` |
| `transposition` | `king_sky_diffuse`, `klucher_sky_diffuse`, `reindl_sky_diffuse` |
| `iam` | `sapm_iam`, `schlick_iam`, `table_iam` |
| `cell_temperature` | `generic_linear_temperature`, `noct_simple_temperature`, `ross_temperature` |

## Errors

Every function returns the root `Error` type. It is a non-exhaustive enum that implements `Display`
and `core::error::Error`.

- `InvalidInput { name, reason }` identifies the first invalid argument or field. NaN, infinity and
  values outside the specified domain cause this error.
- `NoValue { reason }` means that valid inputs gave no finite result. Examples are overflow and
  relative air mass below the horizon.

Tilt, zenith and AOI accept [0, 180]°. Surface and solar azimuth inputs accept [−360, 360]°.
Irradiance and wind speed must be nonnegative. Pressure, relative air mass and extraterrestrial DNI
must be positive. Albedo accepts [0, 1]. The linked specs give the coefficient rules of each model:
[geometry](spec/geometry.yaml), [clear sky](spec/clearsky.yaml), [decomposition](spec/decomposition.yaml),
[transposition](spec/transposition.yaml), [IAM](spec/iam.yaml) and [temperature](spec/cell_temperature.yaml).
At night, clear-sky irradiance is zero, not an error. The input checks still run first.

[Calendar conversion](spec/time.yaml) accepts years [−2000, 6000], months [1, 12] and days [1, 32).
A day after the end of the month rolls into the next month. This is not a civil-date validator.
[SPA](spec/spa_geocentric.yaml) accepts JD [990557.5, 3912880.5] and delta-T [−8000, 8000] s.
The [site rules](spec/spa_topocentric.yaml) include latitude [−90, 90]°, longitude [−180, 180]°,
elevation ≥ −6500000 m, pressure (0, 5000] mbar, temperature [−273, 6000] °C and refraction [−5, 5]°.

## Number types

Six functions use `f64` only: `julian_day`, `unix_to_julian_day`, `spa_geocentric`, `spa_topocentric`,
`solar_position` and `position::sun_rise_transit_set`. The other 48 functions accept `f32` or `f64`
through the sealed `Float` trait. Select a type with a literal such as `48.2_f32` or `48.2_f64`.

Some functions evaluate a published `f64` coefficient set (decision D45). They calculate in `f64` and
round the result once to the type of the caller. A general algorithm calculates in the type of the caller.
`relative_air_mass`, `extraterrestrial_irradiance`, `haurwitz_ghi` and
`transposition::king_sky_diffuse` follow this rule (finding F3 in
[docs/sverif/report.md](docs/sverif/report.md)). Known gap: `ineichen_perez`, `erbs`,
`erbs_diffuse_fraction` and the two Orgill and Hollands functions still calculate in the type of the
caller, because they compare their breakpoints in that type. The documentation of each function has an
`f32 rule` section. This section states its rule, or says that the function is `f64` only.

## Accuracy and validation

The [validation report](docs/validation-report.json) covers 25 root functions.
It has 2941 `f64` rows (350 of them are error rows) and 1994 `f32` rows (264 of them are error rows).
Struct fields count separately.

- Route O compares with mpmath at 70 digits.
- Route S cross-checks with independent forms or higher precision.
- Route X uses fluids SPA values or NumPy textbook forms where they are available.
- Route P checks properties and limits.

The `worst` value of the report is the error divided by `eps × scale`. It is not in degrees, and it is
not a universal relative-error bound. [PLAN.md](PLAN.md) and [spec/](spec/) give the bounds of each row
and the limits of each route.

## Other languages

### Python

The repository of this crate also contains a binding over the C library for Python (`pyrmathsolar`).
Status: complete, not yet published. See [docs/python.md](docs/python.md).

### C

The repository of this crate also contains a C library over this crate for C. It uses `unsafe` only at
the C boundary. Status: complete, not yet published. See [docs/c-api.md](docs/c-api.md).

### WebAssembly and JavaScript

The repository of this crate also contains a binding over the C library for WebAssembly and JavaScript.
Status: complete, not yet published. This status line is for the Rust crate. The JavaScript package is on npm: install it with `npm install @ricemath/solar`. See [docs/wasm.md](docs/wasm.md).

### Go

The repository of this crate also contains a complete port for Go (package `solar`).
Status: complete, not yet published. See [docs/go.md](docs/go.md).

### Perl

The repository of this crate also contains a binding over the C library for Perl (`Math::RiceMath::Solar`).
Status: complete, not yet published. See [docs/perl.md](docs/perl.md).

### Excel (Office add-in)

The repository of this crate also contains a binding over the C library for Excel (Office.js add-in).
Status: complete, not yet published. See this document:

The Python package `pyrmathsolar` in `python/` uses standard-library ctypes over the C library; see [docs/python.md](docs/python.md) for setup and the checked example.
The PyPI package is `pyrmathsolar` (`pip install pyrmathsolar`): platform wheels with the C library inside.
At run time the package loads the C shared library with `ctypes.CDLL`, from `target/release/` or from the
path in `RICEMATH_SOLAR_LIB`. This is the only file it opens, and it uses no network.
The Perl binding `Math::RiceMath::Solar` in `perl/` uses FFI::Platypus over the C library; see [docs/perl.md](docs/perl.md) for setup and the checked example.
- [Excel add-in](docs/excel.md)

### Excel (XLL add-in)

The repository of this crate also contains a binding over the C library for Excel (XLL add-in).
Status: complete, not yet published. See [docs/excel-xll.md](docs/excel-xll.md).

### MATLAB and Octave

The repository of this crate also contains a binding over the C library for MATLAB and Octave.
Status: complete, not yet published. See [docs/matlab.md](docs/matlab.md).

## Citations and licence

The [specs](spec/) record these sources. Every citation has `read: none`: the source text was not read.
Paper and documentation locators are `missing`. This README asserts no equation or page reference.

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
ported. The [release checklist](docs/release-checklist-0.1.md) gives the release checks and the remaining limits.

Licence: MIT OR Apache-2.0, as declared in [Cargo.toml](Cargo.toml).
