# ricemath-solar
**Languages:** [Rust](https://github.com/ricemath/ricemath-solar/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-solar/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-solar/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-solar/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-solar/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-solar/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-solar/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-solar/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-solar/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-solar/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-solar/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-solar/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-solar/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-solar/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-solar/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-solar/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-solar/blob/main/docs/pages/under-construction.md#vb)

This library helps you estimate sunlight on a solar panel.
It tells you where the Sun will be for a place and time.
It estimates how much sunlight reaches the panel.
It also estimates how hot the panel will get.
Engineers and programmers can use these results to plan a solar energy system.
For example, you can compare a flat panel with one that slopes toward the south.

- `no_std` when you disable the default `std` feature.
- No allocation. Transcendental functions use `libm`.
- No unsafe code in the Rust crate.
- Most functions accept `f32` or `f64`.
- Every function returns `Result<_, Error>`.

Angles are in degrees, irradiance is in W/m² and temperature is in °C.
The methods are Reda and Andreas SPA, Haurwitz, Ineichen and Perez, Erbs, Hay-Davies, ASHRAE,
Martin and Ruiz, Sandia, Faiman and PVsyst.

## Install

```sh
cargo add ricemath-solar
```

Or add this line to the `[dependencies]` section of your `Cargo.toml`:

```toml
ricemath-solar = "0.1"
```

- The crate needs Rust 1.85 or newer (edition 2024).
- It runs on every platform that Rust supports. Results are the same on all of them, because all math goes through `libm`.
- For `no_std`, add `default-features = false` to the dependency entry.

Import what you use:

```rust,ignore
use ricemath_solar::{Error, Site, julian_day, solar_position};
```

## Quick start

This program calculates the solar zenith and azimuth at a site. Give the local pressure in millibar (hPa).
The other site fields use defaults: sea-level elevation, 0 °C and zero atmospheric refraction.
The block is a test body. In an application, put it in a function that returns `Result<(), Error>`.

```rust
use ricemath_solar::{Error, Site, julian_day, solar_position};
let site = Site {
    latitude: 39.742_476,
    longitude: -105.1786,
    pressure: 820.0,
    ..Site::default()
};
let jd = julian_day(2003, 10, 17.0 + 70_230.0 / 86_400.0)?;
let sun = solar_position(jd, 67.0, &site)?;
println!(
    "Zenith: {:.3} deg, azimuth: {:.3} deg",
    sun.zenith, sun.azimuth
);
Ok::<(), Error>(())
```

Printed result:

```text
Zenith: 50.111 deg, azimuth: 194.340 deg
```

This program shows an error. Month 13 does not exist, so the call returns `Error::InvalidInput`.

```rust
use ricemath_solar::{Error, julian_day};
match julian_day(2003, 13, 1.0) {
    Ok(jd) => println!("Julian day: {jd}"),
    Err(error) => println!("Error: {error}"),
}
Ok::<(), Error>(())
```

Printed result:

```text
Error: invalid input month: must be in [1, 12]
```

The [guide index](https://github.com/ricemath/ricemath-solar/blob/main/docs/guide/index.md) maps common questions to functions and runnable examples.

- [Convert calendar dates and Unix time to Julian day](https://github.com/ricemath/ricemath-solar/blob/main/docs/guide/julian-day-from-calendar-date.md).
- [Calculate solar zenith, azimuth and equation of time with SPA](https://github.com/ricemath/ricemath-solar/blob/main/docs/guide/solar-position-spa.md).
- [Calculate incidence angle, air mass and extraterrestrial irradiance](https://github.com/ricemath/ricemath-solar/blob/main/docs/guide/air-mass-and-extraterrestrial-irradiance.md).
- [Calculate clear-sky GHI, DNI and DHI](https://github.com/ricemath/ricemath-solar/blob/main/docs/guide/clear-sky-irradiance.md).
- [Decompose global horizontal irradiance with Erbs](https://github.com/ricemath/ricemath-solar/blob/main/docs/guide/erbs-irradiance-decomposition.md).
- [Transpose irradiance to a tilted plane](https://github.com/ricemath/ricemath-solar/blob/main/docs/guide/irradiance-on-a-tilted-plane.md).
- [Calculate incidence angle modifiers](https://github.com/ricemath/ricemath-solar/blob/main/docs/guide/incidence-angle-modifiers.md).
- [Calculate photovoltaic module and cell temperature](https://github.com/ricemath/ricemath-solar/blob/main/docs/guide/photovoltaic-cell-temperature.md).

## Functions

This table lists every function that [the crate root](https://github.com/ricemath/ricemath-solar/blob/main/src/lib.rs) re-exports and links each name to its section. All return `Result<_, Error>`.
Angles are in degrees. Zenith is from vertical. Azimuth is eastward from north. Irradiance is in W/m².
`Components` holds global horizontal (GHI), direct normal (DNI) and diffuse horizontal (DHI) irradiance.
Decomposition and transposition keep the input irradiance unit when all inputs use the same unit.
AOI means angle of incidence. POA means plane of array. The caller supplies the coefficients.

| Function | Returns (units) | Main inputs (units) | Method or input note |
|---|---|---|---|
| [`julian_day`](#julian_day) | Julian day (days) | Year, month, fractional day of month | Julian calendar before 1582-10-15; Gregorian after; astronomical year numbering. |
| [`unix_to_julian_day`](#unix_to_julian_day) | Julian day (days) | Unix time (s since 1970-01-01 UTC) | No leap seconds in the Unix count. |
| [`spa_geocentric`](#spa_geocentric) | `Geocentric`: angles (°), Earth–Sun distance (AU), equation of time (min) | Julian day (UT days), delta-T = TT − UT (s) | Reda and Andreas SPA; caller supplies delta-T. |
| [`spa_topocentric`](#spa_topocentric) | `Topocentric`: hour angle, right ascension, declination, elevations, zenith, azimuth (°) | `Geocentric`; `Site`: latitude/longitude/refraction (°), elevation (m), pressure (mbar), temperature (°C) | SPA parallax and refraction; elevations with and without correction. |
| [`solar_position`](#solar_position) | `Topocentric` angles (°), including zenith and azimuth | Julian day (UT days), delta-T (s), `Site` as above | Both SPA parts in one call; `f64` only. |
| [`cos_angle_of_incidence`](#cos_angle_of_incidence) | AOI cosine (dimensionless) | Surface tilt/azimuth, solar zenith/azimuth (°) | Negative when the Sun is behind the plane. |
| [`relative_air_mass`](#relative_air_mass) | Relative air mass (dimensionless) | Solar zenith (°) | Kasten and Young; `NoValue` above 90°. |
| [`absolute_air_mass`](#absolute_air_mass) | Pressure-corrected air mass (dimensionless) | Relative air mass (dimensionless), pressure (Pa) | Pressure is in Pa here, unlike SPA. |
| [`extraterrestrial_irradiance`](#extraterrestrial_irradiance) | Direct normal extraterrestrial irradiance (W/m²) | Fractional day of year (days), solar constant (W/m²) | Spencer Fourier series. |
| [`haurwitz_ghi`](#haurwitz_ghi) | Clear-sky GHI (W/m²) | Solar zenith (°) | Haurwitz; zero at zenith ≥ 90°. |
| [`ineichen_perez`](#ineichen_perez) | `Components`: GHI, DNI, DHI (W/m²) | Zenith (°), absolute air mass, Linke turbidity (dimensionless), altitude (m), extraterrestrial DNI (W/m²) | Ineichen and Perez; no Perez enhancement factor or turbidity data. |
| [`clearness_index`](#clearness_index) | Clearness index (dimensionless) | GHI (W/m²), zenith (°), extraterrestrial DNI (W/m²) | Clamped to [0, 1]; denominator cosine floor 0.065. |
| [`erbs_diffuse_fraction`](#erbs_diffuse_fraction) | Diffuse fraction (dimensionless) | Clearness index (dimensionless) | Erbs, Klein and Duffie piecewise correlation. |
| [`erbs`](#erbs) | `Components`: GHI, DNI, DHI (W/m²) | GHI (W/m²), zenith (°), extraterrestrial DNI (W/m²) | Erbs decomposition; DNI set to zero at zenith ≥ 87°. |
| [`isotropic_sky_diffuse`](#isotropic_sky_diffuse) | POA sky diffuse irradiance (W/m²) | Surface tilt (°), DHI (W/m²) | Isotropic sky; stable half-angle form. |
| [`ground_diffuse`](#ground_diffuse) | POA ground-reflected irradiance (W/m²) | Tilt (°), GHI (W/m²), albedo (dimensionless) | Stable half-angle form. |
| [`beam_component`](#beam_component) | POA beam irradiance (W/m²) | Tilt/azimuth, solar zenith/azimuth (°), DNI (W/m²) | Zero when the Sun is behind the plane. |
| [`hay_davies_sky_diffuse`](#hay_davies_sky_diffuse) | POA sky diffuse irradiance (W/m²) | Tilt/azimuth, solar zenith/azimuth (°), DNI, DHI, extraterrestrial DNI (W/m²) | Hay and Davies; denominator cosine floor 0.01745. |
| [`ashrae_iam`](#ashrae_iam) | Incidence angle modifier (dimensionless) | AOI (°), b0 (dimensionless) | ASHRAE correlation; zero at AOI ≥ 90°. |
| [`martin_ruiz_iam`](#martin_ruiz_iam) | Incidence angle modifier (dimensionless) | AOI (°), a_r (dimensionless) | Martin and Ruiz; zero at AOI ≥ 90°. |
| [`physical_iam`](#physical_iam) | Incidence angle modifier (dimensionless) | AOI (°), refractive index (dimensionless), extinction (1/m), thickness (m) | Fresnel reflection and Beer–Lambert absorption. |
| [`sandia_module_temperature`](#sandia_module_temperature) | Module temperature (°C) | POA irradiance (W/m²), air temperature (°C), wind (m/s), a, b | Sandia; a + b × wind is dimensionless. |
| [`sandia_cell_temperature`](#sandia_cell_temperature) | Cell temperature (°C) | Same as Sandia module, plus cell–module delta-T (°C) | Sandia; delta-T is referenced to 1000 W/m². |
| [`faiman_temperature`](#faiman_temperature) | Module temperature (°C) | POA (W/m²), air temperature (°C), wind (m/s), u0 (W/(m²·K)), u1 (W/(m²·K) per m/s) | Faiman heat-loss correlation. |
| [`pvsyst_temperature`](#pvsyst_temperature) | Cell temperature (°C) | POA (W/m²), air temperature (°C), wind (m/s), u_c (W/(m²·K)), u_v (W/(m²·K) per m/s), efficiency/absorption (dimensionless) | PVsyst thermal model. |

The number methods of the `Float` trait have sections at the end of this list: [`from_f64`](#from_f64), [`to_f64`](#to_f64), [`abs`](#abs), [`min`](#min), [`max`](#max), [`floor`](#floor), [`sqrt`](#sqrt), [`powf`](#powf), [`exp`](#exp), [`exp_m1`](#exp_m1), [`ln`](#ln), [`ln_1p`](#ln_1p), [`sin`](#sin), [`cos`](#cos), [`tan`](#tan), [`asin`](#asin), [`acos`](#acos), [`atan`](#atan), [`atan2`](#atan2), [`radians`](#radians), [`degrees`](#degrees), [`is_nan`](#is_nan), [`is_finite`](#is_finite).

### Reach the other functions by module path

The crate has 54 public functions. The 25 functions in the table above are re-exported at the crate
root. The other 29 are reached by their module path only, for example
`ricemath_solar::position::sun_rise_transit_set`. Each one has its own section below.

| Module | Functions reached by module path only |
|---|---|
| `geometry` | `masked_sky_view_factor`, `masking_angle`, `profile_angle`, `row_shaded_fraction`, `tracker_ideal_rotation`, `tracker_rotation`, `tracker_surface` |
| `position` | `sun_rise_transit_set`, `hour_angle`, `analytic_sun_position`, `sunset_hour_angle`, `daily_extraterrestrial_horizontal` |
| `decomposition` | `boland`, `boland_diffuse_fraction`, `clearsky_index`, `closure_dhi`, `closure_dni`, `closure_ghi`, `orgill_hollands`, `orgill_hollands_diffuse_fraction` |
| `transposition` | `king_sky_diffuse`, `klucher_sky_diffuse`, `reindl_sky_diffuse` |
| `iam` | `sapm_iam`, `schlick_iam`, `table_iam` |
| `cell_temperature` | `generic_linear_temperature`, `noct_simple_temperature`, `ross_temperature` |

### `julian_day`

- **In plain words:** Turns a calendar date into a continuous day count. Use it to supply a time to a Sun position calculation.

- **Call:**

```rust,ignore
pub fn julian_day(year: i32, month: u32, day: f64)-> Result<f64, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `year` | `i32` | year number | calendar year | integer [-2000, 6000] |
| `month` | `u32` | month number | January is 1 | integer [1, 12] |
| `day` | `f64` | days | day of month with a fraction for time | [1, 32) |

- **Result:** `Result<f64, Error>`. Julian day in days. Year 0 means 1 BCE. Days after the end of a month roll into the next month.

- **Errors:**
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limits. `name` shows the first bad input. Give it a finite value inside the limits of the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid but the result is not finite. Use less extreme inputs.

- **Example:**

```rust
use ricemath_solar::{Error, julian_day};
let jd = julian_day(2000, 1, 1.5)?;
println!("Julian day: {jd}");
Ok::<(), Error>(())
```

Printed result:

```text
Julian day: 2451545
```

- **Method:** Uses the Julian calendar before 1582-10-15 and the Gregorian calendar from that date.

### `unix_to_julian_day`

- **In plain words:** Turns a computer time stamp into a continuous day count. Use it when your time is in seconds since 1970.

- **Call:**

```rust,ignore
pub fn unix_to_julian_day(seconds: f64)-> Result<f64, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `seconds` | `f64` | seconds since 1970-01-01 00:00 UTC | any finite value | leap seconds are not counted |

- **Result:** `Result<f64, Error>`. Julian day in days.

- **Errors:**
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limits. `name` shows the first bad input. Give it a finite value inside the limits of the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid but the result is not finite. Use less extreme inputs.

- **Example:**

```rust
use ricemath_solar::{Error, unix_to_julian_day};
let jd = unix_to_julian_day(1_000_000_000.0)?;
println!("Julian day: {jd}");
Ok::<(), Error>(())
```

Printed result:

```text
Julian day: 2452161.574074074
```

- **Method:** Converts Unix seconds to days and adds the epoch offset.

### `spa_geocentric`

- **In plain words:** Finds the Sun position as seen from the centre of Earth. Calculate it once when several sites need the position at the same time.

- **Call:**

```rust,ignore
pub fn spa_geocentric(jd: f64, delta_t: f64)-> Result<Geocentric, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd` | `f64` | UT days | Julian day | [990557.5, 3912880.5] |
| `delta_t` | `f64` | seconds | TT minus UT | [-8000, 8000] |

- **Result:** `Result<Geocentric, Error>`. `Geocentric`: heliocentric_longitude, heliocentric_latitude, nutation_longitude, nutation_obliquity, true_obliquity, apparent_longitude, apparent_sidereal_time, right_ascension and declination in degrees; radius_vector in AU; equation_of_time in minutes.

`Geocentric` has these `f64` fields. Angles are in degrees, `radius_vector` is in AU and `equation_of_time` is in minutes: `heliocentric_longitude`, `heliocentric_latitude`, `radius_vector`, `nutation_longitude`, `nutation_obliquity`, `true_obliquity`, `apparent_longitude`, `apparent_sidereal_time`, `right_ascension`, `declination`, `equation_of_time`.

- **Errors:**
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limits. `name` shows the first bad input. Give it a finite value inside the limits of the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid but the result is not finite. Use less extreme inputs.

- **Example:**

```rust
use ricemath_solar::{Error, julian_day, spa_geocentric};
let jd = julian_day(2003, 10, 17.0 + 70_230.0 / 86_400.0)?;
let g = spa_geocentric(jd, 67.0)?;
println!("Distance: {:.6} AU", g.radius_vector);
println!("Equation of time: {:.3} min", g.equation_of_time);
Ok::<(), Error>(())
```

Printed result:

```text
Distance: 0.996542 AU
Equation of time: 14.642 min
```

- **Method:** Uses the geocentric part of the Reda and Andreas solar position algorithm.

### `spa_topocentric`

- **In plain words:** Finds where the Sun appears in the sky at your site. Use it after you calculate the position from the centre of Earth.

- **Call:**

```rust,ignore
pub fn spa_topocentric(geocentric: &Geocentric, site: &Site)-> Result<Topocentric, Error>
```

- **Inputs:** `T` is `f32` or `f64`. The result has the same type as the inputs.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `geocentric` | `&Geocentric` | `Geocentric` | right_ascension and apparent_sidereal_time: any finite degrees | declination: [-90, 90] degrees; radius_vector: greater than 0 AU; other fields are unused |
| `site` | `&Site` | `Site`, the observer location and air conditions: | `Site`, the observer location and air conditions: | see the meaning |

- **Result:** `Result<Topocentric, Error>`. `Topocentric`: hour_angle, right_ascension, declination, elevation_uncorrected, elevation, zenith and azimuth in degrees; azimuth runs eastward from north.

`Site` has these `f64` fields: `latitude` (degrees north), `longitude` (degrees east), `elevation` (m), `pressure` (millibar), `temperature` (°C) and `atmospheric_refraction` (degrees). `Site::default()` gives sea level, 0 °C and zero refraction.

`Topocentric` has these `f64` fields, all in degrees: `hour_angle`, `right_ascension`, `declination`, `elevation_uncorrected`, `elevation`, `zenith` and `azimuth`.

- **Errors:**
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limits. `name` shows the first bad input. Give it a finite value inside the limits of the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid but the result is not finite. Use less extreme inputs.

- **Example:**

```rust
use ricemath_solar::{Error, Site, julian_day, spa_geocentric, spa_topocentric};
let jd = julian_day(2003, 10, 17.0 + 70_230.0 / 86_400.0)?;
let site = Site {
    latitude: 39.742_476,
    longitude: -105.1786,
    pressure: 820.0,
    ..Site::default()
};
let g = spa_geocentric(jd, 67.0)?;
let t = spa_topocentric(&g, &site)?;
println!("Zenith: {:.3} deg, azimuth: {:.3} deg", t.zenith, t.azimuth);
Ok::<(), Error>(())
```

Printed result:

```text
Zenith: 50.111 deg, azimuth: 194.340 deg
```

- **Method:** Applies SPA parallax and air refraction corrections.

### `solar_position`

- **In plain words:** Finds where the Sun appears in the sky at a place and time. Use it to choose the direction of a panel.

- **Call:**

```rust,ignore
pub fn solar_position(jd: f64, delta_t: f64, site: &Site)-> Result<Topocentric, Error>
```

- **Inputs:** `T` is `f32` or `f64`. The result has the same type as the inputs.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd` | `f64` | UT days | Julian day | [990557.5, 3912880.5] |
| `delta_t` | `f64` | seconds | TT minus UT | [-8000, 8000] |
| `site` | `&Site` | `Site`, the observer location and air conditions: | `Site`, the observer location and air conditions: | see the meaning |

- **Result:** `Result<Topocentric, Error>`. `Topocentric`: hour_angle, right_ascension, declination, elevation_uncorrected, elevation, zenith and azimuth in degrees.

- **Errors:**
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limits. `name` shows the first bad input. Give it a finite value inside the limits of the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid but the result is not finite. Use less extreme inputs.

- **Example:**

```rust
use ricemath_solar::{Error, Site, julian_day, solar_position};
let jd = julian_day(2003, 10, 17.0 + 70_230.0 / 86_400.0)?;
let site = Site {
    latitude: 39.742_476,
    longitude: -105.1786,
    pressure: 820.0,
    ..Site::default()
};
let t = solar_position(jd, 67.0, &site)?;
println!("Zenith: {:.3} deg, azimuth: {:.3} deg", t.zenith, t.azimuth);
Ok::<(), Error>(())
```

Printed result:

```text
Zenith: 50.111 deg, azimuth: 194.340 deg
```

- **Method:** Runs both parts of the Reda and Andreas solar position algorithm.

### `sun_rise_transit_set`

- **In plain words:** Estimates sunrise, local solar noon and sunset for one day. Use it to find the hours with daylight.

- **Call:**

```rust,ignore
pub fn sun_rise_transit_set(jd_0h_ut: f64, delta_t: f64, site: &Site)-> Result<SunTimes, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd_0h_ut` | `f64` | UT days | Julian day at midnight, ending in .5 | [990557.5, 3912880.5], with both neighbouring days in that range |
| `delta_t` | `f64` | seconds | TT minus UT | [-8000, 8000] |
| `site` | `&Site` | `Site`, the observer location and air conditions: | `Site`, the observer location and air conditions: | see the meaning |

- **Result:** `Result<SunTimes, Error>`. `SunTimes`: sunrise, transit and sunset as UT day fractions relative to the supplied midnight; corrections may move events outside [0, 1), and events can cross midnight.

`SunTimes` has three `f64` fields: `transit`, `sunrise` and `sunset`. The Result line above gives their unit.

- **Errors:**
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limits. `name` shows the first bad input. Give it a finite value inside the limits of the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid but the result is not finite. Use less extreme inputs.

- **Example:**

```rust
use ricemath_solar::position::sun_rise_transit_set;
use ricemath_solar::{Error, Site, julian_day};
let jd = julian_day(2003, 10, 17.0)?;
let site = Site {
    latitude: 39.742_476,
    longitude: -105.1786,
    pressure: 820.0,
    ..Site::default()
};
let times = sun_rise_transit_set(jd, 67.0, &site)?;
println!("Sunrise: {:.3}", times.sunrise);
println!("Transit: {:.3}", times.transit);
println!("Sunset: {:.3}", times.sunset);
Ok::<(), Error>(())
```

Printed result:

```text
Sunrise: 0.551
Transit: 0.782
Sunset: 0.014
```

- **Method:** Interpolates three SPA days and applies one event correction at a fixed -0.8333 degree horizon.

### `hour_angle`

- **In plain words:** Tells you how far the Sun is from local solar noon. Use it before a simple Sun direction calculation.

- **Call:**

```rust,ignore
pub fn hour_angle<T: Float>(hours_ut: T, longitude: T, equation_of_time: T)-> Result<T, Error>
```

- **Inputs:** `T` is `f32` or `f64`. The result has the same type as the inputs.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `hours_ut` | `f32` or `f64` | UT hours since midnight | [0, 24] | see the meaning |
| `longitude` | `f32` or `f64` | degrees east | site longitude | [-180, 180] |
| `equation_of_time` | `f32` or `f64` | minutes | apparent minus mean solar time | [-30, 30] |

- **Result:** `Result<T, Error>`. Hour angle in degrees, [-180, 180).

- **Errors:**
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limits. `name` shows the first bad input. Give it a finite value inside the limits of the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid but the result is not finite. Use less extreme inputs.

- **Example:**

```rust
use ricemath_solar::Error;
use ricemath_solar::position::hour_angle;
let h = hour_angle(18.0_f64, -105.0, 14.2)?;
println!("Hour angle: {h} deg");
Ok::<(), Error>(())
```

Printed result:

```text
Hour angle: -11.45 deg
```

- **Method:** Adjusts UT for longitude and the equation of time.

### `analytic_sun_position`

- **In plain words:** Finds a simple Sun direction from its seasonal position and time of day. Use it when you do not need air bending or observer-distance corrections.

- **Call:**

```rust,ignore
pub fn analytic_sun_position<T: Float>(latitude: T, declination: T, hour_angle: T,)-> Result<(T, T), Error>
```

- **Inputs:** `T` is `f32` or `f64`. The result has the same type as the inputs.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `latitude` | `f32` or `f64` | degrees north | site latitude | [-90, 90] |
| `declination` | `f32` or `f64` | degrees | Sun angle north of the equator | [-24, 24] |
| `hour_angle` | `T,)-> Result<(T` | degrees | Sun angle relative to local noon | [-180, 180] |

- **Result:** `Result<(T, T), Error>`. Pair (zenith, azimuth) in degrees; azimuth [0, 360), using the SPA direction convention at straight up or straight down.

- **Errors:**
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limits. `name` shows the first bad input. Give it a finite value inside the limits of the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid but the result is not finite. Use less extreme inputs.

- **Example:**

```rust
use ricemath_solar::Error;
use ricemath_solar::position::analytic_sun_position;
let (zenith, azimuth) = analytic_sun_position(40.0_f64, 10.0, 30.0)?;
println!("Zenith: {zenith:.3} deg, azimuth: {azimuth:.3} deg");
Ok::<(), Error>(())
```

Printed result:

```text
Zenith: 40.097 deg, azimuth: 229.863 deg
```

- **Method:** Rotates equatorial coordinates into the local sky.

### `sunset_hour_angle`

- **In plain words:** Finds how far after solar noon sunset occurs. Use it to estimate day length without air bending.

- **Call:**

```rust,ignore
pub fn sunset_hour_angle<T: Float>(latitude: T, declination: T)-> Result<T, Error>
```

- **Inputs:** `T` is `f32` or `f64`. The result has the same type as the inputs.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `latitude` | `f32` or `f64` | degrees north | site latitude | [-90, 90] |
| `declination` | `f32` or `f64` | degrees | Sun angle north of the equator | [-24, 24] |

- **Result:** `Result<T, Error>`. Sunset hour angle in degrees; 180 for polar day and 0 for polar night.

- **Errors:**
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limits. `name` shows the first bad input. Give it a finite value inside the limits of the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid but the result is not finite. Use less extreme inputs.

- **Example:**

```rust
use ricemath_solar::Error;
use ricemath_solar::position::sunset_hour_angle;
let h = sunset_hour_angle(40.0_f64, 10.0)?;
println!("Sunset hour angle: {h:.3} deg");
Ok::<(), Error>(())
```

Printed result:

```text
Sunset hour angle: 98.508 deg
```

- **Method:** Uses the geometric horizon with polar limits.

### `daily_extraterrestrial_horizontal`

- **In plain words:** Estimates the sunlight energy for a whole day before air weakens it. Use it as a reference for daily sunlight on level ground.

- **Call:**

```rust,ignore
pub fn daily_extraterrestrial_horizontal<T: Float>(latitude: T, declination: T, dni_extra: T,)-> Result<T, Error>
```

- **Inputs:** `T` is `f32` or `f64`. The result has the same type as the inputs.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `latitude` | `f32` or `f64` | degrees north | site latitude | [-90, 90] |
| `declination` | `f32` or `f64` | degrees | Sun angle north of the equator | [-24, 24] |
| `dni_extra` | `T,` | W/m² | sunlight outside the atmosphere, held constant for the day | at least 0 |

- **Result:** `Result<T, Error>`. Daily horizontal irradiation in Wh/m².

- **Errors:**
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limits. `name` shows the first bad input. Give it a finite value inside the limits of the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid but the result is not finite. Use less extreme inputs.

- **Example:**

```rust
use ricemath_solar::Error;
use ricemath_solar::position::daily_extraterrestrial_horizontal;
let h = daily_extraterrestrial_horizontal(40.0_f64, 10.0, 1361.0)?;
println!("Daily energy: {h:.1} Wh/m2");
Ok::<(), Error>(())
```

Printed result:

```text
Daily energy: 9752.7 Wh/m2
```

- **Method:** Integrates geometric sunlight from sunrise to sunset.

### `cos_angle_of_incidence`

- **In plain words:** Tells you how directly sunlight strikes a surface. Use it to compare panel directions.

- **Call:**

```rust,ignore
pub fn cos_angle_of_incidence<T: Float>(surface_tilt: T, surface_azimuth: T, solar_zenith: T, solar_azimuth: T,)-> Result<T, Error>
```

- **Inputs:** `T` is `f32` or `f64`. The result has the same type as the inputs.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `surface_tilt` | `f32` or `f64` | degrees | surface slope | [0, 180] |
| `surface_azimuth` | `f32` or `f64` | degrees eastward from north | surface direction | [-360, 360] |
| `solar_zenith` | `f32` or `f64` | degrees from vertical | Sun position | [0, 180] |
| `solar_azimuth` | `T,` | degrees eastward from north | Sun direction | [-360, 360] |

- **Result:** `Result<T, Error>`. Dimensionless cosine in [-1, 1]; negative means the Sun is behind the surface.

- **Errors:**
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limits. `name` shows the first bad input. Give it a finite value inside the limits of the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid but the result is not finite. Use less extreme inputs.

- **Example:**

```rust
use ricemath_solar::{Error, cos_angle_of_incidence};
let c = cos_angle_of_incidence(30.0_f64, 180.0, 40.0, 170.0)?;
println!("Cosine of AOI: {c:.4}");
Ok::<(), Error>(())
```

Printed result:

```text
Cosine of AOI: 0.9799
```

- **Method:** Takes the dot product of the Sun direction and the surface normal.

### `relative_air_mass`

- **In plain words:** Estimates how much air sunlight passes through. Use it to estimate how strongly the air weakens sunlight.

- **Call:**

```rust,ignore
pub fn relative_air_mass<T: Float>(zenith: T)-> Result<T, Error>
```

- **Inputs:** `T` is `f32` or `f64`. The result has the same type as the inputs.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `zenith` | `f32` or `f64` | degrees from vertical | Sun position | [0, 180] |

- **Result:** `Result<T, Error>`. Relative air mass, dimensionless.

- **Errors:**
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limits. `name` shows the first bad input. Give it a finite value inside the limits of the Inputs table.
  - `Error::NoValue { reason }`: Zenith is not finite or outside [0, 180], or the Sun is below the horizon (zenith greater than 90 degrees). Change the inputs so that the condition does not hold.

- **Example:**

```rust
use ricemath_solar::{Error, relative_air_mass};
let m = relative_air_mass(60.0_f64)?;
println!("Relative air mass: {m:.4}");
Ok::<(), Error>(())
```

Printed result:

```text
Relative air mass: 1.9943
```

- **Method:** Uses the Kasten and Young model.

### `absolute_air_mass`

- **In plain words:** Adjusts the sunlight path through air for local pressure. Use it at a site above or below sea level.

- **Call:**

```rust,ignore
pub fn absolute_air_mass<T: Float>(relative_air_mass: T, pressure: T)-> Result<T, Error>
```

- **Inputs:** `T` is `f32` or `f64`. The result has the same type as the inputs.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `relative_air_mass` | `f32` or `f64` | dimensionless | uncorrected air mass | greater than 0 |
| `pressure` | `f32` or `f64` | Pa | local air pressure | greater than 0 |

- **Result:** `Result<T, Error>`. Pressure-corrected air mass, dimensionless.

- **Errors:**
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limits. `name` shows the first bad input. Give it a finite value inside the limits of the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid but the result is not finite. Use less extreme inputs.

- **Example:**

```rust
use ricemath_solar::{Error, absolute_air_mass};
let m = absolute_air_mass(2.0_f64, 101_325.0)?;
println!("Absolute air mass: {m:.4}");
Ok::<(), Error>(())
```

Printed result:

```text
Absolute air mass: 2.0000
```

- **Method:** Scales relative air mass by pressure relative to 101325 Pa.

### `extraterrestrial_irradiance`

- **In plain words:** Estimates sunlight power outside the air around Earth for a day of the year. Use it as the starting light level for a sunlight model.

- **Call:**

```rust,ignore
pub fn extraterrestrial_irradiance<T: Float>(day_of_year: T, solar_constant: T,)-> Result<T, Error>
```

- **Inputs:** `T` is `f32` or `f64`. The result has the same type as the inputs.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `day_of_year` | `f32` or `f64` | days | January 1 at midnight is 1 | [1, 367) |
| `solar_constant` | `T,` | W/m² | reference sunlight power | greater than 0 |

- **Result:** `Result<T, Error>`. Direct normal irradiance in W/m².

- **Errors:**
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limits. `name` shows the first bad input. Give it a finite value inside the limits of the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid but the result is not finite. Use less extreme inputs.

- **Example:**

```rust
use ricemath_solar::{Error, extraterrestrial_irradiance};
let e = extraterrestrial_irradiance(172.0_f64, 1361.0)?;
println!("Irradiance: {e:.2} W/m2");
Ok::<(), Error>(())
```

Printed result:

```text
Irradiance: 1316.69 W/m2
```

- **Method:** Uses the Spencer seasonal series.

### `tracker_ideal_rotation`

- **In plain words:** Finds the turn that points a panel toward the Sun around one axis. Use it before you apply movement limits or row shade control.

- **Call:**

```rust,ignore
pub fn tracker_ideal_rotation<T: Float>(solar_zenith: T, solar_azimuth: T, axis_tilt: T, axis_azimuth: T,)-> Result<T, Error>
```

- **Inputs:** `T` is `f32` or `f64`. The result has the same type as the inputs.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `solar_zenith` | `f32` or `f64` | degrees from vertical | Sun position | [0, 180] |
| `solar_azimuth` | `f32` or `f64` | degrees eastward from north | Sun direction | [-360, 360] |
| `axis_tilt` | `f32` or `f64` | degrees | axis slope above horizontal | [0, 90) |
| `axis_azimuth` | `T,` | degrees eastward from north | direction in which axis rises | [-360, 360] |

- **Result:** `Result<T, Error>`. Rotation in degrees; positive is clockwise when looking along the axis azimuth.

- **Errors:**
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limits. `name` shows the first bad input. Give it a finite value inside the limits of the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid but the result is not finite. Use less extreme inputs.

- **Example:**

```rust
use ricemath_solar::Error;
use ricemath_solar::geometry::tracker_ideal_rotation;
let r = tracker_ideal_rotation(40.0_f64, 100.0, 0.0, 180.0)?;
println!("Rotation: {r:.3} deg");
Ok::<(), Error>(())
```

Printed result:

```text
Rotation: -39.569 deg
```

- **Method:** Projects the Sun direction into the tracker frame.

### `tracker_rotation`

- **In plain words:** Finds a panel turn within its movement limits. You can also reduce shade between rows.

- **Call:**

```rust,ignore
pub fn tracker_rotation<T: Float>(solar_zenith: T, solar_azimuth: T, axis_tilt: T, axis_azimuth: T, max_angle: T, gcr: T, backtrack: bool,)-> Result<T, Error>
```

- **Inputs:** `T` is `f32` or `f64`. The result has the same type as the inputs.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `solar_zenith` | `f32` or `f64` | degrees from vertical | Sun position | [0, 180] |
| `solar_azimuth` | `f32` or `f64` | degrees eastward from north | Sun direction | [-360, 360] |
| `axis_tilt` | `f32` or `f64` | degrees | axis slope above horizontal | [0, 90) |
| `axis_azimuth` | `f32` or `f64` | degrees eastward from north | direction in which axis rises | [-360, 360] |
| `max_angle` | `f32` or `f64` | degrees | maximum movement each way | (0, 90] |
| `gcr` | `f32` or `f64` | dimensionless | row width divided by row spacing | (0, 1] |
| `backtrack` | `bool,` | boolean, no unit | true enables row shade control, false disables it | see the meaning |

- **Result:** `Result<T, Error>`. Rotation in degrees, within ±max_angle.

- **Errors:**
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limits. `name` shows the first bad input. Give it a finite value inside the limits of the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid but the result is not finite. Use less extreme inputs.

- **Example:**

```rust
use ricemath_solar::Error;
use ricemath_solar::geometry::tracker_rotation;
let r = tracker_rotation(40.0_f64, 100.0, 0.0, 180.0, 60.0, 0.4, true)?;
println!("Rotation: {r:.3} deg");
Ok::<(), Error>(())
```

Printed result:

```text
Rotation: -39.569 deg
```

- **Method:** Applies optional backtracking to the ideal turn, then limits the movement.

### `tracker_surface`

- **In plain words:** Tells you the slope and direction of a panel after a tracker turns it. Use these angles to calculate light on the panel.

- **Call:**

```rust,ignore
pub fn tracker_surface<T: Float>(rotation: T, axis_tilt: T, axis_azimuth: T,)-> Result<(T, T), Error>
```

- **Inputs:** `T` is `f32` or `f64`. The result has the same type as the inputs.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rotation` | `f32` or `f64` | degrees | tracker turn | [-180, 180] |
| `axis_tilt` | `f32` or `f64` | degrees | axis slope above horizontal | [0, 90) |
| `axis_azimuth` | `T,)-> Result<(T` | degrees eastward from north | direction in which axis rises | [-360, 360] |

- **Result:** `Result<(T, T), Error>`. Pair (tilt, azimuth) in degrees; azimuth [0, 360).

- **Errors:**
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limits. `name` shows the first bad input. Give it a finite value inside the limits of the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid but the result is not finite. Use less extreme inputs.

- **Example:**

```rust
use ricemath_solar::Error;
use ricemath_solar::geometry::tracker_surface;
let (tilt, azimuth) = tracker_surface(20.0_f64, 0.0, 180.0)?;
println!("Tilt: {tilt:.3} deg, azimuth: {azimuth:.3} deg");
Ok::<(), Error>(())
```

Printed result:

```text
Tilt: 20.000 deg, azimuth: 270.000 deg
```

- **Method:** Rotates the panel normal around the tracker axis.

### `profile_angle`

- **In plain words:** Finds the Sun height in a vertical slice across a panel row. Use it to calculate shade from the row in front.

- **Call:**

```rust,ignore
pub fn profile_angle<T: Float>(solar_zenith: T, solar_azimuth: T, surface_azimuth: T,)-> Result<T, Error>
```

- **Inputs:** `T` is `f32` or `f64`. The result has the same type as the inputs.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `solar_zenith` | `f32` or `f64` | degrees from vertical | Sun position | [0, 180] |
| `solar_azimuth` | `f32` or `f64` | degrees eastward from north | Sun direction | [-360, 360] |
| `surface_azimuth` | `T,` | degrees eastward from north | surface direction | [-360, 360] |

- **Result:** `Result<T, Error>`. Profile angle in degrees.

- **Errors:**
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limits. `name` shows the first bad input. Give it a finite value inside the limits of the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid but the result is not finite. Use less extreme inputs.

- **Example:**

```rust
use ricemath_solar::Error;
use ricemath_solar::geometry::profile_angle;
let p = profile_angle(40.0_f64, 100.0, 180.0)?;
println!("Profile angle: {p:.3} deg");
Ok::<(), Error>(())
```

Printed result:

```text
Profile angle: 81.710 deg
```

- **Method:** Projects the Sun direction onto the vertical plane across the row.

### `masking_angle`

- **In plain words:** Finds how high the next row blocks the sky from a point on a panel. Use it to estimate lost sky light.

- **Call:**

```rust,ignore
pub fn masking_angle<T: Float>(surface_tilt: T, gcr: T, slant_height: T)-> Result<T, Error>
```

- **Inputs:** `T` is `f32` or `f64`. The result has the same type as the inputs.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `surface_tilt` | `f32` or `f64` | degrees | row slope | [0, 90] |
| `gcr` | `f32` or `f64` | dimensionless | row width divided by row spacing | (0, 1] |
| `slant_height` | `f32` or `f64` | dimensionless | point height along the panel, 0 at bottom and 1 at top | [0, 1] |

- **Result:** `Result<T, Error>`. Masking angle in degrees.

- **Errors:**
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limits. `name` shows the first bad input. Give it a finite value inside the limits of the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid but the result is not finite. Use less extreme inputs.

- **Example:**

```rust
use ricemath_solar::Error;
use ricemath_solar::geometry::masking_angle;
let m = masking_angle(30.0_f64, 0.4, 1.0)?;
println!("Masking angle: {m:.3} deg");
Ok::<(), Error>(())
```

Printed result:

```text
Masking angle: 0.000 deg
```

- **Method:** Uses the line from the panel point to the neighbouring row edge.

### `row_shaded_fraction`

- **In plain words:** Estimates what part of a panel row is shaded by the row in front. Use it for long rows on flat ground.

- **Call:**

```rust,ignore
pub fn row_shaded_fraction<T: Float>(profile_angle: T, surface_tilt: T, gcr: T,)-> Result<T, Error>
```

- **Inputs:** `T` is `f32` or `f64`. The result has the same type as the inputs.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `profile_angle` | `f32` or `f64` | degrees | Sun height in the row slice | [0, 180] |
| `surface_tilt` | `f32` or `f64` | degrees | row slope | [0, 90] |
| `gcr` | `T,` | dimensionless | row width divided by row spacing | (0, 1] |

- **Result:** `Result<T, Error>`. Shaded fraction, dimensionless, [0, 1].

- **Errors:**
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limits. `name` shows the first bad input. Give it a finite value inside the limits of the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid but the result is not finite. Use less extreme inputs.

- **Example:**

```rust
use ricemath_solar::Error;
use ricemath_solar::geometry::row_shaded_fraction;
let f = row_shaded_fraction(30.0_f64, 30.0, 0.4)?;
println!("Shaded fraction: {f:.4}");
Ok::<(), Error>(())
```

Printed result:

```text
Shaded fraction: 0.0000
```

- **Method:** Intersects the Sun ray with the next row in a vertical slice.

### `masked_sky_view_factor`

- **In plain words:** Estimates how much sky light remains after another row blocks part of the view. Use it to reduce sky light on a fixed row.

- **Call:**

```rust,ignore
pub fn masked_sky_view_factor<T: Float>(surface_tilt: T, masking_angle: T)-> Result<T, Error>
```

- **Inputs:** `T` is `f32` or `f64`. The result has the same type as the inputs.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `surface_tilt` | `f32` or `f64` | degrees | row slope | [0, 90] |
| `masking_angle` | `f32` or `f64` | degrees | obstruction height | [0, 90] |

- **Result:** `Result<T, Error>`. Sky view factor, dimensionless.

- **Errors:**
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limits. `name` shows the first bad input. Give it a finite value inside the limits of the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid but the result is not finite. Use less extreme inputs.

- **Example:**

```rust
use ricemath_solar::Error;
use ricemath_solar::geometry::masked_sky_view_factor;
let f = masked_sky_view_factor(30.0_f64, 10.0)?;
println!("Sky view factor: {f:.4}");
Ok::<(), Error>(())
```

Printed result:

```text
Sky view factor: 0.8830
```

- **Method:** Uses the cosine half-angle form for the visible sky.

### `haurwitz_ghi`

- **In plain words:** Estimates sunlight on level ground when the sky is clear. Use it when only the Sun height is available.

- **Call:**

```rust,ignore
pub fn haurwitz_ghi<T: Float>(zenith: T)-> Result<T, Error>
```

- **Inputs:** `T` is `f32` or `f64`. The result has the same type as the inputs.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `zenith` | `f32` or `f64` | degrees from vertical | Sun position | [0, 180] |

- **Result:** `Result<T, Error>`. GHI in W/m²; zero at zenith at least 90 degrees.

- **Errors:**
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limits. `name` shows the first bad input. Give it a finite value inside the limits of the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid but the result is not finite. Use less extreme inputs.

- **Example:**

```rust
use ricemath_solar::{Error, haurwitz_ghi};
let ghi = haurwitz_ghi(40.0_f64)?;
println!("GHI: {ghi:.1} W/m2");
Ok::<(), Error>(())
```

Printed result:

```text
GHI: 778.8 W/m2
```

- **Method:** Uses the Haurwitz clear-sky model.

### `ineichen_perez`

- **In plain words:** Estimates direct and scattered sunlight under a clear sky. Use it when you know the site height and air clarity.

- **Call:**

```rust,ignore
pub fn ineichen_perez<T: Float>(zenith: T, air_mass: T, linke_turbidity: T, altitude: T, dni_extra: T,)-> Result<Components<T>, Error>
```

- **Inputs:** `T` is `f32` or `f64`. The result has the same type as the inputs.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `zenith` | `f32` or `f64` | degrees from vertical | Sun position | [0, 180] |
| `air_mass` | `f32` or `f64` | dimensionless | pressure-corrected air mass | greater than 0 |
| `linke_turbidity` | `f32` or `f64` | dimensionless | air weakening factor | at least 1 |
| `altitude` | `f32` or `f64` | m above sea level | site height | [-1000, 10000] |
| `dni_extra` | `T,` | W/m² | direct sunlight outside the atmosphere | greater than 0 |

- **Result:** `Result<Components<T>, Error>`. `Components` with ghi, dni and dhi in W/m²; all zero at zenith at least 90 degrees.

`Components<T>` has three fields of type `T`: `ghi`, `dni` and `dhi`. All are in W/m².

- **Errors:**
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limits. `name` shows the first bad input. Give it a finite value inside the limits of the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid but the result is not finite. Use less extreme inputs.

- **Example:**

```rust
use ricemath_solar::{Error, ineichen_perez};
let c = ineichen_perez(40.0_f64, 1.3, 3.0, 0.0, 1361.0)?;
println!(
    "GHI: {:.1}, DNI: {:.1}, DHI: {:.1} W/m2",
    c.ghi, c.dni, c.dhi
);
Ok::<(), Error>(())
```

Printed result:

```text
GHI: 778.2, DNI: 890.7, DHI: 95.9 W/m2
```

- **Method:** Uses Ineichen and Perez without the Perez enhancement factor.

### `clearness_index`

- **In plain words:** Compares sunlight on level ground with sunlight before it enters the air. Use it to estimate the share of scattered light.

- **Call:**

```rust,ignore
pub fn clearness_index<T: Float>(ghi: T, zenith: T, dni_extra: T)-> Result<T, Error>
```

- **Inputs:** `T` is `f32` or `f64`. The result has the same type as the inputs.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ghi` | `f32` or `f64` | W/m² | all sunlight on a horizontal surface | at least 0 |
| `zenith` | `f32` or `f64` | degrees from vertical | Sun position | [0, 180] |
| `dni_extra` | `f32` or `f64` | W/m² | direct sunlight outside the atmosphere | greater than 0 |

- **Result:** `Result<T, Error>`. Clearness index, dimensionless, capped at 1.

- **Errors:**
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limits. `name` shows the first bad input. Give it a finite value inside the limits of the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid but the result is not finite. Use less extreme inputs.

- **Example:**

```rust
use ricemath_solar::{Error, clearness_index};
let kt = clearness_index(500.0_f64, 60.0, 1361.0)?;
println!("Clearness index: {kt:.4}");
Ok::<(), Error>(())
```

Printed result:

```text
Clearness index: 0.7348
```

- **Method:** Uses a zenith cosine floor of 0.065 and caps the ratio.

### `erbs_diffuse_fraction`

- **In plain words:** Estimates the share of sunlight that comes from the sky rather than straight from the Sun. Use it with an existing clearness index and the Erbs model.

- **Call:**

```rust,ignore
pub fn erbs_diffuse_fraction<T: Float>(clearness_index: T)-> Result<T, Error>
```

- **Inputs:** `T` is `f32` or `f64`. The result has the same type as the inputs.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `clearness_index` | `f32` or `f64` | dimensionless | sunlight fraction relative to outside the atmosphere | [0, 1] |

- **Result:** `Result<T, Error>`. Diffuse fraction, dimensionless.

- **Errors:**
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limits. `name` shows the first bad input. Give it a finite value inside the limits of the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid but the result is not finite. Use less extreme inputs.

- **Example:**

```rust
use ricemath_solar::{Error, erbs_diffuse_fraction};
let f = erbs_diffuse_fraction(0.4_f64)?;
println!("Diffuse fraction: {f:.4}");
Ok::<(), Error>(())
```

Printed result:

```text
Diffuse fraction: 0.8400
```

- **Method:** Uses the Erbs diffuse-fraction fit.

### `erbs`

- **In plain words:** Splits measured sunlight on level ground into direct and scattered parts. Use it when you have total sunlight but need both parts with the Erbs model.

- **Call:**

```rust,ignore
pub fn erbs<T: Float>(ghi: T, zenith: T, dni_extra: T)-> Result<Components<T>, Error>
```

- **Inputs:** `T` is `f32` or `f64`. The result has the same type as the inputs.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ghi` | `f32` or `f64` | W/m² | all sunlight on a horizontal surface | at least 0 |
| `zenith` | `f32` or `f64` | degrees from vertical | Sun position | [0, 180] |
| `dni_extra` | `f32` or `f64` | W/m² | direct sunlight outside the atmosphere | greater than 0 |

- **Result:** `Result<Components<T>, Error>`. `Components` with ghi, dni and dhi in the input irradiance unit; at zenith at least 87 degrees dni is zero and dhi equals ghi.

- **Errors:**
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limits. `name` shows the first bad input. Give it a finite value inside the limits of the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid but the result is not finite. Use less extreme inputs.

- **Example:**

```rust
use ricemath_solar::{Error, erbs};
let c = erbs(500.0_f64, 60.0, 1361.0)?;
println!(
    "GHI: {:.1}, DNI: {:.1}, DHI: {:.1} W/m2",
    c.ghi, c.dni, c.dhi
);
Ok::<(), Error>(())
```

Printed result:

```text
GHI: 500.0, DNI: 802.2, DHI: 98.9 W/m2
```

- **Method:** Applies the Erbs diffuse fraction and the 87-degree direct-light cutoff.

### `boland_diffuse_fraction`

- **In plain words:** Estimates the share of sunlight that comes from the sky rather than straight from the Sun. Use it with an existing clearness index and the Boland model.

- **Call:**

```rust,ignore
pub fn boland_diffuse_fraction<T: Float>(clearness_index: T, a: T, b: T)-> Result<T, Error>
```

- **Inputs:** `T` is `f32` or `f64`. The result has the same type as the inputs.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `clearness_index` | `f32` or `f64` | dimensionless | sunlight fraction relative to outside the atmosphere | [0, 1] |
| `a` | `f32` or `f64` | dimensionless | model fit coefficient | any finite value |
| `b` | `f32` or `f64` | dimensionless | model fit coefficient | any finite value |

- **Result:** `Result<T, Error>`. Diffuse fraction, dimensionless.

- **Errors:**
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limits. `name` shows the first bad input. Give it a finite value inside the limits of the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid but the result is not finite. Use less extreme inputs.

- **Example:**

```rust
use ricemath_solar::Error;
use ricemath_solar::decomposition::boland_diffuse_fraction;
let f = boland_diffuse_fraction(0.4_f64, 8.6, 0.6)?;
println!("Diffuse fraction: {f:.4}");
Ok::<(), Error>(())
```

Printed result:

```text
Diffuse fraction: 0.8481
```

- **Method:** Uses the Boland diffuse-fraction fit.

### `boland`

- **In plain words:** Splits measured sunlight on level ground into direct and scattered parts. Use it when you have total sunlight but need both parts with the Boland model.

- **Call:**

```rust,ignore
pub fn boland<T: Float>(ghi: T, zenith: T, dni_extra: T, a: T, b: T,)-> Result<Components<T>, Error>
```

- **Inputs:** `T` is `f32` or `f64`. The result has the same type as the inputs.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ghi` | `f32` or `f64` | W/m² | all sunlight on a horizontal surface | at least 0 |
| `zenith` | `f32` or `f64` | degrees from vertical | Sun position | [0, 180] |
| `dni_extra` | `f32` or `f64` | W/m² | direct sunlight outside the atmosphere | greater than 0 |
| `a` | `f32` or `f64` | dimensionless | model fit coefficient | any finite value |
| `b` | `T,` | dimensionless | model fit coefficient | any finite value |

- **Result:** `Result<Components<T>, Error>`. `Components` with ghi, dni and dhi in the input irradiance unit; at zenith at least 87 degrees dni is zero and dhi equals ghi.

- **Errors:**
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limits. `name` shows the first bad input. Give it a finite value inside the limits of the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid but the result is not finite. Use less extreme inputs.

- **Example:**

```rust
use ricemath_solar::Error;
use ricemath_solar::decomposition::boland;
let c = boland(500.0_f64, 60.0, 1361.0, 8.6, 0.6)?;
println!(
    "GHI: {:.1}, DNI: {:.1}, DHI: {:.1} W/m2",
    c.ghi, c.dni, c.dhi
);
Ok::<(), Error>(())
```

Printed result:

```text
GHI: 500.0, DNI: 761.1, DHI: 119.4 W/m2
```

- **Method:** Applies the Boland diffuse fraction and the 87-degree direct-light cutoff.

### `orgill_hollands_diffuse_fraction`

- **In plain words:** Estimates the share of sunlight that comes from the sky rather than straight from the Sun. Use it with an existing clearness index and the Orgill and Hollands model.

- **Call:**

```rust,ignore
pub fn orgill_hollands_diffuse_fraction<T: Float>(clearness_index: T)-> Result<T, Error>
```

- **Inputs:** `T` is `f32` or `f64`. The result has the same type as the inputs.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `clearness_index` | `f32` or `f64` | dimensionless | sunlight fraction relative to outside the atmosphere | [0, 1] |

- **Result:** `Result<T, Error>`. Diffuse fraction, dimensionless.

- **Errors:**
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limits. `name` shows the first bad input. Give it a finite value inside the limits of the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid but the result is not finite. Use less extreme inputs.

- **Example:**

```rust
use ricemath_solar::Error;
use ricemath_solar::decomposition::orgill_hollands_diffuse_fraction;
let f = orgill_hollands_diffuse_fraction(0.4_f64)?;
println!("Diffuse fraction: {f:.4}");
Ok::<(), Error>(())
```

Printed result:

```text
Diffuse fraction: 0.8210
```

- **Method:** Uses the Orgill and Hollands diffuse-fraction fit.

### `orgill_hollands`

- **In plain words:** Splits measured sunlight on level ground into direct and scattered parts. Use it when you have total sunlight but need both parts with the Orgill and Hollands model.

- **Call:**

```rust,ignore
pub fn orgill_hollands<T: Float>(ghi: T, zenith: T, dni_extra: T)-> Result<Components<T>, Error>
```

- **Inputs:** `T` is `f32` or `f64`. The result has the same type as the inputs.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ghi` | `f32` or `f64` | W/m² | all sunlight on a horizontal surface | at least 0 |
| `zenith` | `f32` or `f64` | degrees from vertical | Sun position | [0, 180] |
| `dni_extra` | `f32` or `f64` | W/m² | direct sunlight outside the atmosphere | greater than 0 |

- **Result:** `Result<Components<T>, Error>`. `Components` with ghi, dni and dhi in the input irradiance unit; at zenith at least 87 degrees dni is zero and dhi equals ghi.

- **Errors:**
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limits. `name` shows the first bad input. Give it a finite value inside the limits of the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid but the result is not finite. Use less extreme inputs.

- **Example:**

```rust
use ricemath_solar::Error;
use ricemath_solar::decomposition::orgill_hollands;
let c = orgill_hollands(500.0_f64, 60.0, 1361.0)?;
println!(
    "GHI: {:.1}, DNI: {:.1}, DHI: {:.1} W/m2",
    c.ghi, c.dni, c.dhi
);
Ok::<(), Error>(())
```

Printed result:

```text
GHI: 500.0, DNI: 794.9, DHI: 102.5 W/m2
```

- **Method:** Applies the Orgill and Hollands diffuse fraction and the 87-degree direct-light cutoff.

### `closure_dni`

- **In plain words:** Finds direct sunlight when total and scattered sunlight are known. Use it to fill a missing measurement.

- **Call:**

```rust,ignore
pub fn closure_dni<T: Float>(ghi: T, dhi: T, zenith: T)-> Result<T, Error>
```

- **Inputs:** `T` is `f32` or `f64`. The result has the same type as the inputs.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ghi` | `f32` or `f64` | W/m² | all sunlight on a horizontal surface | at least 0 |
| `dhi` | `f32` or `f64` | W/m² | scattered horizontal sunlight | [0, ghi] |
| `zenith` | `f32` or `f64` | degrees from vertical | Sun position | [0, 180] |

- **Result:** `Result<T, Error>`. DNI in the input irradiance unit.

- **Errors:**
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limits. `name` shows the first bad input. Give it a finite value inside the limits of the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid but the result is not finite. Use less extreme inputs.

- **Example:**

```rust
use ricemath_solar::Error;
use ricemath_solar::decomposition::closure_dni;
let dni = closure_dni(500.0_f64, 150.0, 60.0)?;
println!("DNI: {dni:.1} W/m2");
Ok::<(), Error>(())
```

Printed result:

```text
DNI: 700.0 W/m2
```

- **Method:** Solves the horizontal light balance for direct normal light.

### `closure_ghi`

- **In plain words:** Finds total sunlight on level ground from direct and scattered light. Use it to combine the two measured parts.

- **Call:**

```rust,ignore
pub fn closure_ghi<T: Float>(dni: T, dhi: T, zenith: T)-> Result<T, Error>
```

- **Inputs:** `T` is `f32` or `f64`. The result has the same type as the inputs.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `dni` | `f32` or `f64` | W/m² | direct sunlight on a surface facing the Sun | at least 0 |
| `dhi` | `f32` or `f64` | W/m² | scattered sunlight on a horizontal surface | at least 0 |
| `zenith` | `f32` or `f64` | degrees from vertical | Sun position | [0, 180] |

- **Result:** `Result<T, Error>`. GHI in the input irradiance unit.

- **Errors:**
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limits. `name` shows the first bad input. Give it a finite value inside the limits of the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid but the result is not finite. Use less extreme inputs.

- **Example:**

```rust
use ricemath_solar::Error;
use ricemath_solar::decomposition::closure_ghi;
let ghi = closure_ghi(700.0_f64, 150.0, 60.0)?;
println!("GHI: {ghi:.1} W/m2");
Ok::<(), Error>(())
```

Printed result:

```text
GHI: 500.0 W/m2
```

- **Method:** Adds scattered light to the nonnegative horizontal projection of direct light.

### `closure_dhi`

- **In plain words:** Finds scattered sunlight when total and direct sunlight are known. Use it to fill a missing measurement.

- **Call:**

```rust,ignore
pub fn closure_dhi<T: Float>(ghi: T, dni: T, zenith: T)-> Result<T, Error>
```

- **Inputs:** `T` is `f32` or `f64`. The result has the same type as the inputs.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ghi` | `f32` or `f64` | W/m² | all sunlight on a horizontal surface | at least 0 |
| `dni` | `f32` or `f64` | W/m² | direct sunlight on a surface facing the Sun | at least 0 |
| `zenith` | `f32` or `f64` | degrees from vertical | Sun position | [0, 180] |

- **Result:** `Result<T, Error>`. DHI in the input irradiance unit.

- **Errors:**
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limits. `name` shows the first bad input. Give it a finite value inside the limits of the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid but the result is not finite. Use less extreme inputs.

- **Example:**

```rust
use ricemath_solar::Error;
use ricemath_solar::decomposition::closure_dhi;
let dhi = closure_dhi(500.0_f64, 700.0, 60.0)?;
println!("DHI: {dhi:.1} W/m2");
Ok::<(), Error>(())
```

Printed result:

```text
DHI: 150.0 W/m2
```

- **Method:** Subtracts the nonnegative horizontal projection of direct light from total light.

### `clearsky_index`

- **In plain words:** Compares measured sunlight with a clear-sky estimate. Use it to see how much clouds reduce sunlight.

- **Call:**

```rust,ignore
pub fn clearsky_index<T: Float>(ghi: T, clearsky_ghi: T, max_index: T)-> Result<T, Error>
```

- **Inputs:** `T` is `f32` or `f64`. The result has the same type as the inputs.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ghi` | `f32` or `f64` | W/m² | all sunlight on a horizontal surface | at least 0 |
| `clearsky_ghi` | `f32` or `f64` | W/m² | modelled clear-sky horizontal sunlight | at least 0 |
| `max_index` | `f32` or `f64` | dimensionless | upper limit for the returned ratio | greater than 0 |

- **Result:** `Result<T, Error>`. Dimensionless ratio capped at max_index; zero if clearsky_ghi is zero.

- **Errors:**
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limits. `name` shows the first bad input. Give it a finite value inside the limits of the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid but the result is not finite. Use less extreme inputs.

- **Example:**

```rust
use ricemath_solar::Error;
use ricemath_solar::decomposition::clearsky_index;
let k = clearsky_index(450.0_f64, 600.0, 1.1)?;
println!("Clear-sky index: {k:.4}");
Ok::<(), Error>(())
```

Printed result:

```text
Clear-sky index: 0.7500
```

- **Method:** Divides measured GHI by clear-sky GHI and caps the ratio.

### `isotropic_sky_diffuse`

- **In plain words:** Estimates scattered sky light on a sloped panel. Use it when you assume the sky is equally bright in every direction.

- **Call:**

```rust,ignore
pub fn isotropic_sky_diffuse<T: Float>(surface_tilt: T, dhi: T)-> Result<T, Error>
```

- **Inputs:** `T` is `f32` or `f64`. The result has the same type as the inputs.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `surface_tilt` | `f32` or `f64` | degrees | surface slope | [0, 180] |
| `dhi` | `f32` or `f64` | W/m² | scattered sunlight on a horizontal surface | at least 0 |

- **Result:** `Result<T, Error>`. Sky diffuse irradiance on the panel, in the input irradiance unit.

- **Errors:**
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limits. `name` shows the first bad input. Give it a finite value inside the limits of the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid but the result is not finite. Use less extreme inputs.

- **Example:**

```rust
use ricemath_solar::{Error, isotropic_sky_diffuse};
let d = isotropic_sky_diffuse(30.0_f64, 150.0)?;
println!("Sky diffuse: {d:.2} W/m2");
Ok::<(), Error>(())
```

Printed result:

```text
Sky diffuse: 139.95 W/m2
```

- **Method:** Uses the visible-sky share of a uniformly bright sky.

### `ground_diffuse`

- **In plain words:** Estimates light that reflects from the ground onto a panel. Add it to the direct and sky light on the panel.

- **Call:**

```rust,ignore
pub fn ground_diffuse<T: Float>(surface_tilt: T, ghi: T, albedo: T)-> Result<T, Error>
```

- **Inputs:** `T` is `f32` or `f64`. The result has the same type as the inputs.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `surface_tilt` | `f32` or `f64` | degrees | surface slope | [0, 180] |
| `ghi` | `f32` or `f64` | W/m² | all sunlight on a horizontal surface | at least 0 |
| `albedo` | `f32` or `f64` | dimensionless | fraction reflected by the ground | [0, 1] |

- **Result:** `Result<T, Error>`. Ground-reflected irradiance on the panel, in the input irradiance unit.

- **Errors:**
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limits. `name` shows the first bad input. Give it a finite value inside the limits of the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid but the result is not finite. Use less extreme inputs.

- **Example:**

```rust
use ricemath_solar::{Error, ground_diffuse};
let g = ground_diffuse(30.0_f64, 500.0, 0.2)?;
println!("Ground diffuse: {g:.2} W/m2");
Ok::<(), Error>(())
```

Printed result:

```text
Ground diffuse: 6.70 W/m2
```

- **Method:** Uses ground reflection and the surface view of the ground.

### `beam_component`

- **In plain words:** Finds direct sunlight power on a panel with a given slope and direction. Use it to account for light that strikes at an angle.

- **Call:**

```rust,ignore
pub fn beam_component<T: Float>(surface_tilt: T, surface_azimuth: T, solar_zenith: T, solar_azimuth: T, dni: T,)-> Result<T, Error>
```

- **Inputs:** `T` is `f32` or `f64`. The result has the same type as the inputs.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `surface_tilt` | `f32` or `f64` | degrees | surface slope | [0, 180] |
| `surface_azimuth` | `f32` or `f64` | degrees eastward from north | surface direction | [-360, 360] |
| `solar_zenith` | `f32` or `f64` | degrees from vertical | Sun position | [0, 180] |
| `solar_azimuth` | `f32` or `f64` | degrees eastward from north | Sun direction | [-360, 360] |
| `dni` | `T,` | W/m² | direct sunlight on a surface facing the Sun | at least 0 |

- **Result:** `Result<T, Error>`. Beam irradiance on the panel, in the input irradiance unit; zero for light from behind.

- **Errors:**
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limits. `name` shows the first bad input. Give it a finite value inside the limits of the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid but the result is not finite. Use less extreme inputs.

- **Example:**

```rust
use ricemath_solar::{Error, beam_component};
let b = beam_component(30.0_f64, 180.0, 40.0, 170.0, 700.0)?;
println!("Beam: {b:.2} W/m2");
Ok::<(), Error>(())
```

Printed result:

```text
Beam: 685.95 W/m2
```

- **Method:** Projects direct normal light onto the front of the panel.

### `hay_davies_sky_diffuse`

- **In plain words:** Estimates scattered sky light on a sloped panel with extra brightness around the Sun. Use it as the Hay and Davies alternative to a uniformly bright sky.

- **Call:**

```rust,ignore
pub fn hay_davies_sky_diffuse<T: Float>(surface_tilt: T, surface_azimuth: T, solar_zenith: T, solar_azimuth: T, dni: T, dhi: T, dni_extra: T,)-> Result<T, Error>
```

- **Inputs:** `T` is `f32` or `f64`. The result has the same type as the inputs.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `surface_tilt` | `f32` or `f64` | degrees | surface slope | [0, 180] |
| `surface_azimuth` | `f32` or `f64` | degrees eastward from north | surface direction | [-360, 360] |
| `solar_zenith` | `f32` or `f64` | degrees from vertical | Sun position | [0, 180] |
| `solar_azimuth` | `f32` or `f64` | degrees eastward from north | Sun direction | [-360, 360] |
| `dni` | `f32` or `f64` | W/m² | direct sunlight on a surface facing the Sun | at least 0 |
| `dhi` | `f32` or `f64` | W/m² | scattered sunlight on a horizontal surface | at least 0 |
| `dni_extra` | `T,` | W/m² | direct sunlight outside the atmosphere | greater than 0 |

- **Result:** `Result<T, Error>`. Sky diffuse irradiance on the panel, in the input irradiance unit.

- **Errors:**
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limits. `name` shows the first bad input. Give it a finite value inside the limits of the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid but the result is not finite. Use less extreme inputs.

- **Example:**

```rust
use ricemath_solar::{Error, hay_davies_sky_diffuse};
let d = hay_davies_sky_diffuse(30.0_f64, 180.0, 40.0, 170.0, 700.0, 150.0, 1361.0)?;
println!("Sky diffuse: {d:.2} W/m2");
Ok::<(), Error>(())
```

Printed result:

```text
Sky diffuse: 166.66 W/m2
```

- **Method:** Uses the Hay and Davies sky-light model.

### `reindl_sky_diffuse`

- **In plain words:** Estimates scattered sky light on a sloped panel with extra brightness near the Sun and horizon. Use it as the Reindl alternative to a uniformly bright sky.

- **Call:**

```rust,ignore
pub fn reindl_sky_diffuse<T: Float>(surface_tilt: T, surface_azimuth: T, solar_zenith: T, solar_azimuth: T, dni: T, ghi: T, dhi: T, dni_extra: T,)-> Result<T, Error>
```

- **Inputs:** `T` is `f32` or `f64`. The result has the same type as the inputs.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `surface_tilt` | `f32` or `f64` | degrees | surface slope | [0, 180] |
| `surface_azimuth` | `f32` or `f64` | degrees eastward from north | surface direction | [-360, 360] |
| `solar_zenith` | `f32` or `f64` | degrees from vertical | Sun position | [0, 180] |
| `solar_azimuth` | `f32` or `f64` | degrees eastward from north | Sun direction | [-360, 360] |
| `dni` | `f32` or `f64` | W/m² | direct sunlight on a surface facing the Sun | at least 0 |
| `ghi` | `f32` or `f64` | W/m² | all sunlight on a horizontal surface | at least 0 |
| `dhi` | `f32` or `f64` | W/m² | scattered sunlight on a horizontal surface | at least 0 |
| `dni_extra` | `T,` | W/m² | direct sunlight outside the atmosphere | greater than 0 |

- **Result:** `Result<T, Error>`. Sky diffuse irradiance on the panel, in the input irradiance unit.

- **Errors:**
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limits. `name` shows the first bad input. Give it a finite value inside the limits of the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid but the result is not finite. Use less extreme inputs.

- **Example:**

```rust
use ricemath_solar::Error;
use ricemath_solar::transposition::reindl_sky_diffuse;
let d = reindl_sky_diffuse(30.0_f64, 180.0, 40.0, 170.0, 700.0, 690.0, 150.0, 1361.0)?;
println!("Sky diffuse: {d:.2} W/m2");
Ok::<(), Error>(())
```

Printed result:

```text
Sky diffuse: 167.70 W/m2
```

- **Method:** Uses the Reindl sky-light model.

### `klucher_sky_diffuse`

- **In plain words:** Estimates scattered sky light on a sloped panel with uneven sky brightness. Use it as the Klucher alternative to a uniformly bright sky.

- **Call:**

```rust,ignore
pub fn klucher_sky_diffuse<T: Float>(surface_tilt: T, surface_azimuth: T, solar_zenith: T, solar_azimuth: T, ghi: T, dhi: T,)-> Result<T, Error>
```

- **Inputs:** `T` is `f32` or `f64`. The result has the same type as the inputs.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `surface_tilt` | `f32` or `f64` | degrees | surface slope | [0, 180] |
| `surface_azimuth` | `f32` or `f64` | degrees eastward from north | surface direction | [-360, 360] |
| `solar_zenith` | `f32` or `f64` | degrees from vertical | Sun position | [0, 180] |
| `solar_azimuth` | `f32` or `f64` | degrees eastward from north | Sun direction | [-360, 360] |
| `ghi` | `f32` or `f64` | W/m² | all sunlight on a horizontal surface | at least 0 |
| `dhi` | `T,` | W/m² | scattered sunlight on a horizontal surface | at least 0 |

- **Result:** `Result<T, Error>`. Sky diffuse irradiance on the panel, in the input irradiance unit.

- **Errors:**
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limits. `name` shows the first bad input. Give it a finite value inside the limits of the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid but the result is not finite. Use less extreme inputs.

- **Example:**

```rust
use ricemath_solar::Error;
use ricemath_solar::transposition::klucher_sky_diffuse;
let d = klucher_sky_diffuse(30.0_f64, 180.0, 40.0, 170.0, 690.0, 150.0)?;
println!("Sky diffuse: {d:.2} W/m2");
Ok::<(), Error>(())
```

Printed result:

```text
Sky diffuse: 176.83 W/m2
```

- **Method:** Uses the Klucher sky-light model.

### `king_sky_diffuse`

- **In plain words:** Estimates scattered sky light on a sloped panel with a correction based on Sun height. Use it as the King alternative to a uniformly bright sky.

- **Call:**

```rust,ignore
pub fn king_sky_diffuse<T: Float>(surface_tilt: T, solar_zenith: T, ghi: T, dhi: T,)-> Result<T, Error>
```

- **Inputs:** `T` is `f32` or `f64`. The result has the same type as the inputs.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `surface_tilt` | `f32` or `f64` | degrees | surface slope | [0, 180] |
| `solar_zenith` | `f32` or `f64` | degrees from vertical | Sun position | [0, 180] |
| `ghi` | `f32` or `f64` | W/m² | all sunlight on a horizontal surface | at least 0 |
| `dhi` | `T,` | W/m² | scattered sunlight on a horizontal surface | at least 0 |

- **Result:** `Result<T, Error>`. Sky diffuse irradiance on the panel, in the input irradiance unit.

- **Errors:**
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limits. `name` shows the first bad input. Give it a finite value inside the limits of the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid but the result is not finite. Use less extreme inputs.

- **Example:**

```rust
use ricemath_solar::Error;
use ricemath_solar::transposition::king_sky_diffuse;
let d = king_sky_diffuse(30.0_f64, 40.0, 690.0, 150.0)?;
println!("Sky diffuse: {d:.2} W/m2");
Ok::<(), Error>(())
```

Printed result:

```text
Sky diffuse: 160.29 W/m2
```

- **Method:** Uses the King sky-light model.

### `ashrae_iam`

- **In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the ASHRAE model to adjust direct light for this loss.

- **Call:**

```rust,ignore
pub fn ashrae_iam<T: Float>(aoi: T, b0: T)-> Result<T, Error>
```

- **Inputs:** `T` is `f32` or `f64`. The result has the same type as the inputs.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `aoi` | `f32` or `f64` | degrees from the surface normal | light entry angle | [0, 180] |
| `b0` | `f32` or `f64` | dimensionless | angle-loss coefficient | at least 0 |

- **Result:** `Result<T, Error>`. IAM, dimensionless; zero at AOI at least 90 degrees.

- **Errors:**
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limits. `name` shows the first bad input. Give it a finite value inside the limits of the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid but the result is not finite. Use less extreme inputs.

- **Example:**

```rust
use ricemath_solar::{Error, ashrae_iam};
let m = ashrae_iam(40.0_f64, 0.05)?;
println!("IAM: {m:.4}");
Ok::<(), Error>(())
```

Printed result:

```text
IAM: 0.9847
```

- **Method:** Uses the ASHRAE light-entry fit based on the incidence angle cosine.

### `martin_ruiz_iam`

- **In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the Martin and Ruiz model to adjust direct light for this loss.

- **Call:**

```rust,ignore
pub fn martin_ruiz_iam<T: Float>(aoi: T, a_r: T)-> Result<T, Error>
```

- **Inputs:** `T` is `f32` or `f64`. The result has the same type as the inputs.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `aoi` | `f32` or `f64` | degrees from the surface normal | light entry angle | [0, 180] |
| `a_r` | `f32` or `f64` | dimensionless | angle-loss coefficient | greater than 0 |

- **Result:** `Result<T, Error>`. IAM, dimensionless; zero at AOI at least 90 degrees.

- **Errors:**
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limits. `name` shows the first bad input. Give it a finite value inside the limits of the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid but the result is not finite. Use less extreme inputs.

- **Example:**

```rust
use ricemath_solar::{Error, martin_ruiz_iam};
let m = martin_ruiz_iam(40.0_f64, 0.16)?;
println!("IAM: {m:.4}");
Ok::<(), Error>(())
```

Printed result:

```text
IAM: 0.9936
```

- **Method:** Uses the Martin and Ruiz angle-loss model.

### `physical_iam`

- **In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the physical glass model to adjust direct light for this loss.

- **Call:**

```rust,ignore
pub fn physical_iam<T: Float>(aoi: T, n: T, extinction: T, thickness: T)-> Result<T, Error>
```

- **Inputs:** `T` is `f32` or `f64`. The result has the same type as the inputs.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `aoi` | `f32` or `f64` | degrees from the surface normal | light entry angle | [0, 180] |
| `n` | `f32` or `f64` | dimensionless | glass refractive index | at least 1 |
| `extinction` | `f32` or `f64` | 1/m | glass light absorption rate | at least 0 |
| `thickness` | `f32` or `f64` | m | glass thickness | at least 0 |

- **Result:** `Result<T, Error>`. IAM, dimensionless; zero at AOI at least 90 degrees.

- **Errors:**
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limits. `name` shows the first bad input. Give it a finite value inside the limits of the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid but the result is not finite. Use less extreme inputs.

- **Example:**

```rust
use ricemath_solar::{Error, physical_iam};
let m = physical_iam(40.0_f64, 1.526, 4.0, 0.002)?;
println!("IAM: {m:.4}");
Ok::<(), Error>(())
```

Printed result:

```text
IAM: 0.9930
```

- **Method:** Combines Fresnel reflection at glass surfaces with Beer–Lambert absorption within the glass.

### `schlick_iam`

- **In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the Schlick model to adjust direct light for this loss.

- **Call:**

```rust,ignore
pub fn schlick_iam<T: Float>(aoi: T)-> Result<T, Error>
```

- **Inputs:** `T` is `f32` or `f64`. The result has the same type as the inputs.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `aoi` | `f32` or `f64` | degrees from the surface normal | light entry angle | [0, 180] |

- **Result:** `Result<T, Error>`. IAM, dimensionless; zero at AOI at least 90 degrees.

- **Errors:**
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limits. `name` shows the first bad input. Give it a finite value inside the limits of the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid but the result is not finite. Use less extreme inputs.

- **Example:**

```rust
use ricemath_solar::Error;
use ricemath_solar::iam::schlick_iam;
let m = schlick_iam(40.0_f64)?;
println!("IAM: {m:.4}");
Ok::<(), Error>(())
```

Printed result:

```text
IAM: 0.9993
```

- **Method:** Uses the Schlick angle-loss model.

### `sapm_iam`

- **In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the Sandia polynomial model to adjust direct light for this loss.

- **Call:**

```rust,ignore
pub fn sapm_iam<T: Float>(aoi: T, b: &[T; 6])-> Result<T, Error>
```

- **Inputs:** `T` is `f32` or `f64`. The result has the same type as the inputs.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `aoi` | `f32` or `f64` | degrees from the surface normal | light entry angle | [0, 180] |
| `b` | `&[T; 6]` | six coefficients, all finite | coefficient i has units degrees raised to -i | see the meaning |

- **Result:** `Result<T, Error>`. IAM, dimensionless; zero at AOI at least 90 degrees.

- **Errors:**
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limits. `name` shows the first bad input. Give it a finite value inside the limits of the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid but the result is not finite. Use less extreme inputs.

- **Example:**

```rust
use ricemath_solar::Error;
use ricemath_solar::iam::sapm_iam;
let b = [1.0_f64, -0.002, 3.0e-4, -1.2e-5, 2.0e-7, -1.3e-9];
let m = sapm_iam(40.0_f64, &b)?;
println!("IAM: {m:.4}");
Ok::<(), Error>(())
```

Printed result:

```text
IAM: 1.0109
```

- **Method:** Evaluates the six supplied Sandia coefficients as a polynomial in the incidence angle.

### `table_iam`

- **In plain words:** Finds an angle loss factor from your own measurements. Use it when you have a table for the panel instead of model coefficients.

- **Call:**

```rust,ignore
pub fn table_iam<T: Float>(aoi: T, angles: &[T], values: &[T])-> Result<T, Error>
```

- **Inputs:** `T` is `f32` or `f64`. The result has the same type as the inputs.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `aoi` | `f32` or `f64` | degrees from the surface normal | light entry angle | [0, 180] |
| `angles` | `&[T]` | degrees | at least two strictly increasing table angles in [0, 90] | see the meaning |
| `values` | `&[T]` | dimensionless | one finite nonnegative loss factor per angle | see the meaning |

- **Result:** `Result<T, Error>`. IAM, dimensionless; uses the first or last value outside the table angle span, including beyond 90 degrees.

- **Errors:**
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limits. `name` shows the first bad input. Give it a finite value inside the limits of the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid but the result is not finite. Use less extreme inputs.

- **Example:**

```rust
use ricemath_solar::Error;
use ricemath_solar::iam::table_iam;
let angles = [0.0_f64, 30.0, 60.0, 90.0];
let values = [1.0_f64, 0.99, 0.9, 0.0];
let m = table_iam(45.0, &angles, &values)?;
println!("IAM: {m:.4}");
Ok::<(), Error>(())
```

Printed result:

```text
IAM: 0.9450
```

- **Method:** Uses straight-line interpolation between adjacent table points.

### `sandia_module_temperature`

- **In plain words:** Estimates how hot the panel back will get in sunlight. Use it to account for sunlight heating and wind cooling.

- **Call:**

```rust,ignore
pub fn sandia_module_temperature<T: Float>(poa_global: T, temp_air: T, wind_speed: T, a: T, b: T,)-> Result<T, Error>
```

- **Inputs:** `T` is `f32` or `f64`. The result has the same type as the inputs.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `poa_global` | `f32` or `f64` | W/m² | all sunlight on the panel | at least 0 |
| `temp_air` | `f32` or `f64` | °C | surrounding air temperature | any finite value |
| `wind_speed` | `f32` or `f64` | m/s | wind speed | at least 0 |
| `a` | `f32` or `f64` | logarithmic fit coefficient | any finite value | a + b × wind_speed is dimensionless |
| `b` | `T,` | s/m | wind fit coefficient | any finite value |

- **Result:** `Result<T, Error>`. Temperature in °C.

- **Errors:**
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limits. `name` shows the first bad input. Give it a finite value inside the limits of the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid but the result is not finite. Use less extreme inputs.

- **Example:**

```rust
use ricemath_solar::{Error, sandia_module_temperature};
let t = sandia_module_temperature(800.0_f64, 20.0, 2.0, -3.47, -0.0594)?;
println!("Module: {t:.2} C");
Ok::<(), Error>(())
```

Printed result:

```text
Module: 42.11 C
```

- **Method:** Uses the Sandia module model.

### `sandia_cell_temperature`

- **In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating and wind cooling.

- **Call:**

```rust,ignore
pub fn sandia_cell_temperature<T: Float>(poa_global: T, temp_air: T, wind_speed: T, a: T, b: T, delta_t: T,)-> Result<T, Error>
```

- **Inputs:** `T` is `f32` or `f64`. The result has the same type as the inputs.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `poa_global` | `f32` or `f64` | W/m² | all sunlight on the panel | at least 0 |
| `temp_air` | `f32` or `f64` | °C | surrounding air temperature | any finite value |
| `wind_speed` | `f32` or `f64` | m/s | wind speed | at least 0 |
| `a` | `f32` or `f64` | logarithmic fit coefficient | any finite value | a + b × wind_speed is dimensionless |
| `b` | `f32` or `f64` | s/m | wind fit coefficient | any finite value |
| `delta_t` | `T,` | °C | cell minus module temperature at 1000 W/m² | any finite value |

- **Result:** `Result<T, Error>`. Temperature in °C.

- **Errors:**
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limits. `name` shows the first bad input. Give it a finite value inside the limits of the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid but the result is not finite. Use less extreme inputs.

- **Example:**

```rust
use ricemath_solar::{Error, sandia_cell_temperature};
let t = sandia_cell_temperature(800.0_f64, 20.0, 2.0, -3.47, -0.0594, 3.0)?;
println!("Cell: {t:.2} C");
Ok::<(), Error>(())
```

Printed result:

```text
Cell: 44.51 C
```

- **Method:** Uses the Sandia module model with the cell temperature offset.

### `faiman_temperature`

- **In plain words:** Estimates how hot the panel will get in sunlight. Use it to account for sunlight heating and wind cooling.

- **Call:**

```rust,ignore
pub fn faiman_temperature<T: Float>(poa_global: T, temp_air: T, wind_speed: T, u0: T, u1: T,)-> Result<T, Error>
```

- **Inputs:** `T` is `f32` or `f64`. The result has the same type as the inputs.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `poa_global` | `f32` or `f64` | W/m² | all sunlight on the panel | at least 0 |
| `temp_air` | `f32` or `f64` | °C | surrounding air temperature | any finite value |
| `wind_speed` | `f32` or `f64` | m/s | wind speed | at least 0 |
| `u0` | `f32` or `f64` | W/(m²·K) | heat loss without wind | greater than 0 |
| `u1` | `T,` | W/(m²·K) per m/s | added heat loss from wind | at least 0 |

- **Result:** `Result<T, Error>`. Temperature in °C.

- **Errors:**
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limits. `name` shows the first bad input. Give it a finite value inside the limits of the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid but the result is not finite. Use less extreme inputs.

- **Example:**

```rust
use ricemath_solar::{Error, faiman_temperature};
let t = faiman_temperature(800.0_f64, 20.0, 2.0, 25.0, 6.84)?;
println!("Module: {t:.2} C");
Ok::<(), Error>(())
```

Printed result:

```text
Module: 40.68 C
```

- **Method:** Uses the Faiman heat-loss model.

### `pvsyst_temperature`

- **In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating and wind cooling.

- **Call:**

```rust,ignore
pub fn pvsyst_temperature<T: Float>(poa_global: T, temp_air: T, wind_speed: T, u_c: T, u_v: T, module_efficiency: T, alpha_absorption: T,)-> Result<T, Error>
```

- **Inputs:** `T` is `f32` or `f64`. The result has the same type as the inputs.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `poa_global` | `f32` or `f64` | W/m² | all sunlight on the panel | at least 0 |
| `temp_air` | `f32` or `f64` | °C | surrounding air temperature | any finite value |
| `wind_speed` | `f32` or `f64` | m/s | wind speed | at least 0 |
| `u_c` | `f32` or `f64` | W/(m²·K) | heat loss without wind | greater than 0 |
| `u_v` | `f32` or `f64` | W/(m²·K) per m/s | added heat loss from wind | at least 0 |
| `module_efficiency` | `f32` or `f64` | dimensionless | fraction converted to electricity | [0, 1) |
| `alpha_absorption` | `T,` | dimensionless | fraction of light absorbed | [0, 1] |

- **Result:** `Result<T, Error>`. Temperature in °C.

- **Errors:**
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limits. `name` shows the first bad input. Give it a finite value inside the limits of the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid but the result is not finite. Use less extreme inputs.

- **Example:**

```rust
use ricemath_solar::{Error, pvsyst_temperature};
let t = pvsyst_temperature(800.0_f64, 20.0, 2.0, 29.0, 0.0, 0.15, 0.9)?;
println!("Cell: {t:.2} C");
Ok::<(), Error>(())
```

Printed result:

```text
Cell: 41.10 C
```

- **Method:** Uses the PVsyst heat balance.

### `ross_temperature`

- **In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating with a panel temperature rating.

- **Call:**

```rust,ignore
pub fn ross_temperature<T: Float>(poa_global: T, temp_air: T, noct: T)-> Result<T, Error>
```

- **Inputs:** `T` is `f32` or `f64`. The result has the same type as the inputs.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `poa_global` | `f32` or `f64` | W/m² | all sunlight on the panel | at least 0 |
| `temp_air` | `f32` or `f64` | °C | surrounding air temperature | any finite value |
| `noct` | `f32` or `f64` | °C | nominal operating cell temperature | greater than 20, with a finite difference from 20 |

- **Result:** `Result<T, Error>`. Temperature in °C.

- **Errors:**
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limits. `name` shows the first bad input. Give it a finite value inside the limits of the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid but the result is not finite. Use less extreme inputs.

- **Example:**

```rust
use ricemath_solar::Error;
use ricemath_solar::cell_temperature::ross_temperature;
let t = ross_temperature(800.0_f64, 20.0, 45.0)?;
println!("Cell: {t:.2} C");
Ok::<(), Error>(())
```

Printed result:

```text
Cell: 45.00 C
```

- **Method:** Uses the Ross NOCT model.

### `noct_simple_temperature`

- **In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating with a panel temperature rating.

- **Call:**

```rust,ignore
pub fn noct_simple_temperature<T: Float>(poa_global: T, temp_air: T, noct: T, module_efficiency: T, transmittance_absorptance: T,)-> Result<T, Error>
```

- **Inputs:** `T` is `f32` or `f64`. The result has the same type as the inputs.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `poa_global` | `f32` or `f64` | W/m² | all sunlight on the panel | at least 0 |
| `temp_air` | `f32` or `f64` | °C | surrounding air temperature | any finite value |
| `noct` | `f32` or `f64` | °C | nominal operating cell temperature | greater than 20, with a finite difference from 20 |
| `module_efficiency` | `f32` or `f64` | dimensionless | fraction converted to electricity | [0, 1) |
| `transmittance_absorptance` | `T,` | dimensionless | combined glass transmission and cell absorption | [T::MIN_POSITIVE, 1] |

- **Result:** `Result<T, Error>`. Temperature in °C.

- **Errors:**
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limits. `name` shows the first bad input. Give it a finite value inside the limits of the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid but the result is not finite. Use less extreme inputs.

- **Example:**

```rust
use ricemath_solar::Error;
use ricemath_solar::cell_temperature::noct_simple_temperature;
let t = noct_simple_temperature(800.0_f64, 20.0, 45.0, 0.15, 0.9)?;
println!("Cell: {t:.2} C");
Ok::<(), Error>(())
```

Printed result:

```text
Cell: 40.83 C
```

- **Method:** Uses the simple NOCT heat balance.

### `generic_linear_temperature`

- **In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating and wind cooling.

- **Call:**

```rust,ignore
pub fn generic_linear_temperature<T: Float>(poa_global: T, temp_air: T, wind_speed: T, u_const: T, du_wind: T, module_efficiency: T, absorptance: T,)-> Result<T, Error>
```

- **Inputs:** `T` is `f32` or `f64`. The result has the same type as the inputs.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `poa_global` | `f32` or `f64` | W/m² | all sunlight on the panel | at least 0 |
| `temp_air` | `f32` or `f64` | °C | surrounding air temperature | any finite value |
| `wind_speed` | `f32` or `f64` | m/s | wind speed | at least 0 |
| `u_const` | `f32` or `f64` | W/(m²·K) | heat loss without wind | greater than 0 |
| `du_wind` | `f32` or `f64` | W/(m²·K) per m/s | added heat loss from wind | at least 0 |
| `module_efficiency` | `f32` or `f64` | dimensionless | fraction converted to electricity | [0, 1) |
| `absorptance` | `T,` | dimensionless | fraction absorbed | [T::MIN_POSITIVE, 1] |

- **Result:** `Result<T, Error>`. Temperature in °C.

- **Errors:**
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limits. `name` shows the first bad input. Give it a finite value inside the limits of the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid but the result is not finite. Use less extreme inputs.

- **Example:**

```rust
use ricemath_solar::Error;
use ricemath_solar::cell_temperature::generic_linear_temperature;
let t = generic_linear_temperature(800.0_f64, 20.0, 2.0, 25.0, 6.84, 0.15, 0.9)?;
println!("Cell: {t:.2} C");
Ok::<(), Error>(())
```

Printed result:

```text
Cell: 35.51 C
```

- **Method:** Uses the linear absorbed-power heat balance.

### `from_f64`

- **In plain words:** Converts a number to your selected precision. Use it to create a value in generic code.

- **Call:**

```rust,ignore
fn from_f64(v: f64) -> Self
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | `f64` | f64 number, no fixed unit | any floating-point value | see the meaning |

- **Result:** `f32` or `f64`. Nearest value of the selected type; a large value can become infinity.

- **Errors:** None. This function returns the value, not a `Result`. Never returns an error.

- **Example:**

```rust
use ricemath_solar::{Error, Float};
println!("{}", <f32 as Float>::from_f64(16_777_217.0));
Ok::<(), Error>(())
```

Printed result:

```text
16777216
```

- **Method:** Rounds to nearest, with ties to even.

### `to_f64`

- **In plain words:** Converts a number to double precision. Use it to pass a value to a calculation that requires f64.

- **Call:**

```rust,ignore
fn to_f64(self) -> f64
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `f32` or `f64` | f32 or f64 number, no fixed unit | any floating-point value | see the meaning |

- **Result:** `f64`. Same value as f64; finite conversion is exact.

- **Errors:** None. This function returns the value, not a `Result`. Never returns an error.

- **Example:**

```rust
use ricemath_solar::{Error, Float};
println!("{}", Float::to_f64(0.5_f32));
Ok::<(), Error>(())
```

Printed result:

```text
0.5
```

- **Method:** Widens f32 or keeps f64.

### `abs`

- **In plain words:** Removes the sign of a number. Use it to compare the size of an error.

- **Call:**

```rust,ignore
fn abs(self) -> Self
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `f32` or `f64` | number, any unit | any floating-point value | see the meaning |

- **Result:** `f32` or `f64`. Magnitude in the input unit.

- **Errors:** None. This function returns the value, not a `Result`. NaN gives NaN.

- **Example:**

```rust
use ricemath_solar::{Error, Float};
println!("{}", Float::abs(-2.5_f64));
Ok::<(), Error>(())
```

Printed result:

```text
2.5
```

- **Method:** Uses the libm absolute-value operation.

### `min`

- **In plain words:** Chooses the smaller of two numbers. Use it to apply an upper limit.

- **Call:**

```rust,ignore
fn min(self, other: Self) -> Self
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `other` | `f32` or `f64` | numbers in the same unit | any floating-point values | see the meaning |

- **Result:** `f32` or `f64`. Smaller value; other if self is NaN or values compare equal; a NaN other gives NaN.

- **Errors:** None. This function returns the value, not a `Result`. Never returns an error; NaN follows the stated selection rule.

- **Example:**

```rust
use ricemath_solar::{Error, Float};
println!("{}", Float::min(3.0_f64, 2.0));
Ok::<(), Error>(())
```

Printed result:

```text
2
```

- **Method:** Compares the two values.

### `max`

- **In plain words:** Chooses the larger of two numbers. Use it to apply a lower limit.

- **Call:**

```rust,ignore
fn max(self, other: Self) -> Self
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `other` | `f32` or `f64` | numbers in the same unit | any floating-point values | see the meaning |

- **Result:** `f32` or `f64`. Larger value; other if self is NaN or values compare equal; a NaN other gives NaN.

- **Errors:** None. This function returns the value, not a `Result`. Never returns an error; NaN follows the stated selection rule.

- **Example:**

```rust
use ricemath_solar::{Error, Float};
println!("{}", Float::max(3.0_f64, 2.0));
Ok::<(), Error>(())
```

Printed result:

```text
3
```

- **Method:** Compares the two values.

### `floor`

- **In plain words:** Rounds down to a whole number. Use it to find the start of a counted interval.

- **Call:**

```rust,ignore
fn floor(self) -> Self
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `f32` or `f64` | number, no fixed unit | any floating-point value | see the meaning |

- **Result:** `f32` or `f64`. Greatest integer value no greater than the input, in the same unit.

- **Errors:** None. This function returns the value, not a `Result`. NaN gives NaN; infinity stays infinite.

- **Example:**

```rust
use ricemath_solar::{Error, Float};
println!("{}", Float::floor(2.7_f64));
Ok::<(), Error>(())
```

Printed result:

```text
2
```

- **Method:** Uses libm floor.

### `sqrt`

- **In plain words:** Finds a number whose square is the input. Use it to recover a length from its squared value.

- **Call:**

```rust,ignore
fn sqrt(self) -> Self
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `f32` or `f64` | number in a squared unit | at least 0 for a real result | see the meaning |

- **Result:** `f32` or `f64`. Square root, in the square-root unit.

- **Errors:** None. This function returns the value, not a `Result`. A negative nonzero input or NaN gives NaN.

- **Example:**

```rust
use ricemath_solar::{Error, Float};
println!("{}", Float::sqrt(2.0_f64));
Ok::<(), Error>(())
```

Printed result:

```text
1.4142135623730951
```

- **Method:** Uses libm square root.

### `powf`

- **In plain words:** Raises a number to a chosen power. Use it for a power-based model.

- **Call:**

```rust,ignore
fn powf(self, e: Self) -> Self
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `f32` or `f64` | base, unit chosen by the calculation | base, unit chosen by the calculation | see the meaning |
| `e` | `f32` or `f64` | dimensionless exponent | any floating-point values, subject to the real-number power domain | see the meaning |

- **Result:** `f32` or `f64`. Power result; units are the base unit raised to e.

- **Errors:** None. This function returns the value, not a `Result`. A negative base with a noninteger exponent gives NaN; zero with a negative exponent can give infinity; overflow can give infinity.

- **Example:**

```rust
use ricemath_solar::{Error, Float};
println!("{}", Float::powf(2.0_f64, 10.0));
Ok::<(), Error>(())
```

Printed result:

```text
1024
```

- **Method:** Uses libm power.

### `exp`

- **In plain words:** Finds the growth factor for a given amount of exponential growth. Use it for growth or decay models.

- **Call:**

```rust,ignore
fn exp(self) -> Self
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `f32` or `f64` | dimensionless exponent | any floating-point value | see the meaning |

- **Result:** `f32` or `f64`. Dimensionless exponential value.

- **Errors:** None. This function returns the value, not a `Result`. NaN gives NaN; overflow gives infinity.

- **Example:**

```rust
use ricemath_solar::{Error, Float};
println!("{}", Float::exp(1.0_f64));
Ok::<(), Error>(())
```

Printed result:

```text
2.7182818284590455
```

- **Method:** Uses libm exponential.

### `exp_m1`

- **In plain words:** Finds a small exponential change without losing the small difference. Use it when a growth factor is close to one.

- **Call:**

```rust,ignore
fn exp_m1(self) -> Self
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `f32` or `f64` | dimensionless exponent | any floating-point value | see the meaning |

- **Result:** `f32` or `f64`. Dimensionless exponential value minus one.

- **Errors:** None. This function returns the value, not a `Result`. NaN gives NaN; overflow gives infinity.

- **Example:**

```rust
use ricemath_solar::{Error, Float};
println!("{}", Float::exp_m1(1.0e-10_f64));
Ok::<(), Error>(())
```

Printed result:

```text
0.000000000100000000005
```

- **Method:** Uses libm expm1.

### `ln`

- **In plain words:** Finds the exponent that produces a positive number with natural exponential growth. Use it to reverse an exponential calculation.

- **Call:**

```rust,ignore
fn ln(self) -> Self
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `f32` or `f64` | dimensionless number | greater than 0 for a finite result | see the meaning |

- **Result:** `f32` or `f64`. Dimensionless natural logarithm.

- **Errors:** None. This function returns the value, not a `Result`. Negative input gives NaN; zero gives negative infinity; NaN gives NaN.

- **Example:**

```rust
use ricemath_solar::{Error, Float};
println!("{}", Float::ln(10.0_f64));
Ok::<(), Error>(())
```

Printed result:

```text
2.302585092994046
```

- **Method:** Uses libm natural logarithm.

### `ln_1p`

- **In plain words:** Finds the natural logarithm after adding one to a small change. Use it when that change is close to zero.

- **Call:**

```rust,ignore
fn ln_1p(self) -> Self
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `f32` or `f64` | dimensionless change | greater than -1 for a finite result | see the meaning |

- **Result:** `f32` or `f64`. Dimensionless natural logarithm of one plus the input.

- **Errors:** None. This function returns the value, not a `Result`. Input below -1 gives NaN; -1 gives negative infinity; NaN gives NaN.

- **Example:**

```rust
use ricemath_solar::{Error, Float};
println!("{}", Float::ln_1p(1.0e-10_f64));
Ok::<(), Error>(())
```

Printed result:

```text
0.00000000009999999999500001
```

- **Method:** Uses libm log1p.

### `sin`

- **In plain words:** Finds the sine of an angle. Use it to calculate direction or slope from an angle in radians.

- **Call:**

```rust,ignore
fn sin(self) -> Self
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `f32` or `f64` | angle in radians | any finite value | see the meaning |

- **Result:** `f32` or `f64`. Dimensionless angle ratio.

- **Errors:** None. This function returns the value, not a `Result`. NaN or infinite input gives NaN; tangent grows very large near odd quarter turns.

- **Example:**

```rust
use ricemath_solar::{Error, Float};
println!("{}", Float::sin(0.5_f64));
Ok::<(), Error>(())
```

Printed result:

```text
0.479425538604203
```

- **Method:** Uses libm sine.

### `cos`

- **In plain words:** Finds the cosine of an angle. Use it to calculate direction or slope from an angle in radians.

- **Call:**

```rust,ignore
fn cos(self) -> Self
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `f32` or `f64` | angle in radians | any finite value | see the meaning |

- **Result:** `f32` or `f64`. Dimensionless angle ratio.

- **Errors:** None. This function returns the value, not a `Result`. NaN or infinite input gives NaN; tangent grows very large near odd quarter turns.

- **Example:**

```rust
use ricemath_solar::{Error, Float};
println!("{}", Float::cos(0.5_f64));
Ok::<(), Error>(())
```

Printed result:

```text
0.8775825618903728
```

- **Method:** Uses libm cosine.

### `tan`

- **In plain words:** Finds the tangent of an angle. Use it to calculate direction or slope from an angle in radians.

- **Call:**

```rust,ignore
fn tan(self) -> Self
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `f32` or `f64` | angle in radians | any finite value | see the meaning |

- **Result:** `f32` or `f64`. Dimensionless angle ratio.

- **Errors:** None. This function returns the value, not a `Result`. NaN or infinite input gives NaN; tangent grows very large near odd quarter turns.

- **Example:**

```rust
use ricemath_solar::{Error, Float};
println!("{}", Float::tan(0.5_f64));
Ok::<(), Error>(())
```

Printed result:

```text
0.5463024898437905
```

- **Method:** Uses libm tangent.

### `asin`

- **In plain words:** Finds an angle from its sine. Use it to turn a direction ratio into an angle.

- **Call:**

```rust,ignore
fn asin(self) -> Self
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `f32` or `f64` | dimensionless ratio | [-1, 1] | see the meaning |

- **Result:** `f32` or `f64`. Angle in radians; [-π/2, π/2].

- **Errors:** None. This function returns the value, not a `Result`. NaN gives NaN. A value outside [-1, 1] gives NaN.

- **Example:**

```rust
use ricemath_solar::{Error, Float};
println!("{}", Float::asin(0.5_f64));
Ok::<(), Error>(())
```

Printed result:

```text
0.5235987755982989
```

- **Method:** Uses libm inverse sine.

### `acos`

- **In plain words:** Finds an angle from its cosine. Use it to turn a direction ratio into an angle.

- **Call:**

```rust,ignore
fn acos(self) -> Self
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `f32` or `f64` | dimensionless ratio | [-1, 1] | see the meaning |

- **Result:** `f32` or `f64`. Angle in radians; [0, π].

- **Errors:** None. This function returns the value, not a `Result`. NaN gives NaN. A value outside [-1, 1] gives NaN.

- **Example:**

```rust
use ricemath_solar::{Error, Float};
println!("{}", Float::acos(0.5_f64));
Ok::<(), Error>(())
```

Printed result:

```text
1.0471975511965979
```

- **Method:** Uses libm inverse cosine.

### `atan`

- **In plain words:** Finds an angle from its tangent. Use it to turn a direction ratio into an angle.

- **Call:**

```rust,ignore
fn atan(self) -> Self
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `f32` or `f64` | dimensionless ratio | any floating-point value | see the meaning |

- **Result:** `f32` or `f64`. Angle in radians; [-π/2, π/2].

- **Errors:** None. This function returns the value, not a `Result`. NaN gives NaN. Infinite inputs give the corresponding ±π/2 limit.

- **Example:**

```rust
use ricemath_solar::{Error, Float};
println!("{}", Float::atan(1.0_f64));
Ok::<(), Error>(())
```

Printed result:

```text
0.7853981633974483
```

- **Method:** Uses libm inverse tangent.

### `atan2`

- **In plain words:** Finds a direction from two coordinates. Use it when the direction can lie in any quarter of a circle.

- **Call:**

```rust,ignore
fn atan2(self, x: Self) -> Self
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `f32` or `f64` | y coordinate | y coordinate | see the meaning |
| `x` | `f32` or `f64` | x coordinate | same unit, any floating-point values | see the meaning |

- **Result:** `f32` or `f64`. Angle in radians in [-π, π], with signed-zero conventions.

- **Errors:** None. This function returns the value, not a `Result`. A NaN coordinate gives NaN.

- **Example:**

```rust
use ricemath_solar::{Error, Float};
println!("{}", Float::atan2(1.0_f64, -1.0));
Ok::<(), Error>(())
```

Printed result:

```text
2.356194490192345
```

- **Method:** Uses libm two-argument inverse tangent.

### `radians`

- **In plain words:** Changes an angle from degrees to radians. Use it before the Float angle operations.

- **Call:**

```rust,ignore
fn radians(self) -> Self
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `f32` or `f64` | degrees | any floating-point value | see the meaning |

- **Result:** `f32` or `f64`. Angle in radians.

- **Errors:** None. This function returns the value, not a `Result`. NaN gives NaN; infinite input stays infinite.

- **Example:**

```rust
use ricemath_solar::{Error, Float};
println!("{}", Float::radians(180.0_f64));
Ok::<(), Error>(())
```

Printed result:

```text
3.141592653589793
```

- **Method:** Multiplies by the degrees-to-radians constant.

### `degrees`

- **In plain words:** Changes an angle from radians to degrees. Use it to read a calculated angle in degrees.

- **Call:**

```rust,ignore
fn degrees(self) -> Self
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `f32` or `f64` | radians | any floating-point value | see the meaning |

- **Result:** `f32` or `f64`. Angle in degrees.

- **Errors:** None. This function returns the value, not a `Result`. NaN gives NaN; overflow can give infinity.

- **Example:**

```rust
use ricemath_solar::{Error, Float};
println!("{}", Float::degrees(1.0_f64));
Ok::<(), Error>(())
```

Printed result:

```text
57.29577951308232
```

- **Method:** Multiplies by the radians-to-degrees constant.

### `is_nan`

- **In plain words:** Checks whether a value marks an undefined number. Use it to detect a failed raw number operation.

- **Call:**

```rust,ignore
fn is_nan(self) -> bool
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `f32` or `f64` | number, any unit | any floating-point value | see the meaning |

- **Result:** `bool`. Boolean: true for NaN.

- **Errors:** None. This function returns the value, not a `Result`. Never fails.

- **Example:**

```rust
use ricemath_solar::{Error, Float};
println!("{}", Float::is_nan(f64::NAN));
Ok::<(), Error>(())
```

Printed result:

```text
true
```

- **Method:** Uses the floating-point NaN test.

### `is_finite`

- **In plain words:** Checks whether a value is an ordinary bounded number. Use it before you accept a raw calculation result.

- **Call:**

```rust,ignore
fn is_finite(self) -> bool
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `f32` or `f64` | number, any unit | any floating-point value | see the meaning |

- **Result:** `bool`. Boolean: false for NaN and infinity.

- **Errors:** None. This function returns the value, not a `Result`. Never fails.

- **Example:**

```rust
use ricemath_solar::{Error, Float};
println!("{}", Float::is_finite(1.0_f64 / 3.0));
Ok::<(), Error>(())
```

Printed result:

```text
true
```

- **Method:** Uses the floating-point finiteness test.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-solar/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-solar/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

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
[geometry](https://github.com/ricemath/ricemath-solar/blob/main/spec/geometry.yaml), [clear sky](https://github.com/ricemath/ricemath-solar/blob/main/spec/clearsky.yaml), [decomposition](https://github.com/ricemath/ricemath-solar/blob/main/spec/decomposition.yaml),
[transposition](https://github.com/ricemath/ricemath-solar/blob/main/spec/transposition.yaml), [IAM](https://github.com/ricemath/ricemath-solar/blob/main/spec/iam.yaml) and [temperature](https://github.com/ricemath/ricemath-solar/blob/main/spec/cell_temperature.yaml).
At night, clear-sky irradiance is zero, not an error. The input checks still run first.

[Calendar conversion](https://github.com/ricemath/ricemath-solar/blob/main/spec/time.yaml) accepts years [−2000, 6000], months [1, 12] and days [1, 32).
A day after the end of the month rolls into the next month. This is not a civil-date validator.
[SPA](https://github.com/ricemath/ricemath-solar/blob/main/spec/spa_geocentric.yaml) accepts JD [990557.5, 3912880.5] and delta-T [−8000, 8000] s.
The [site rules](https://github.com/ricemath/ricemath-solar/blob/main/spec/spa_topocentric.yaml) include latitude [−90, 90]°, longitude [−180, 180]°,
elevation ≥ −6500000 m, pressure (0, 5000] mbar, temperature [−273, 6000] °C and refraction [−5, 5]°.

## Number types

Six functions use `f64` only: `julian_day`, `unix_to_julian_day`, `spa_geocentric`, `spa_topocentric`,
`solar_position` and `position::sun_rise_transit_set`. The other 48 functions accept `f32` or `f64`
through the sealed `Float` trait. Select a type with a literal such as `48.2_f32` or `48.2_f64`.

Some functions evaluate a published `f64` coefficient set (decision D45). They calculate in `f64` and
round the result once to the type of the caller. A general algorithm calculates in the type of the caller.
`relative_air_mass`, `extraterrestrial_irradiance`, `haurwitz_ghi` and
`transposition::king_sky_diffuse` follow this rule (finding F3 in
[docs/sverif/report.md](https://github.com/ricemath/ricemath-solar/blob/main/docs/sverif/report.md)). Known gap: `ineichen_perez`, `erbs`,
`erbs_diffuse_fraction` and the two Orgill and Hollands functions still calculate in the type of the
caller, because they compare their breakpoints in that type. The documentation of each function has an
`f32 rule` section. This section states its rule, or says that the function is `f64` only.

## Accuracy

The authors compared the 25 root functions with independent calculations. The [validation report](https://github.com/ricemath/ricemath-solar/blob/main/docs/validation-report.json) has the results.
It has 2941 `f64` rows (350 of them check errors) and 1994 `f32` rows (264 of them check errors).

- Each function was compared with the mpmath library at 70 digits of precision.
- Some functions were also compared with a second form of the formula, with higher precision, or with the SPA values of the fluids Python package.
- Each function was also checked for known properties, such as limits and symmetry.

The report gives each error as a multiple of `eps × scale`. Here `eps` is the smallest step of the number type and `scale` is the size of the result.
It is not an error in degrees and not a general bound on relative error.
The largest value is 82.17 for `f64` and 70.56 for `f32`.
The [specs](https://github.com/ricemath/ricemath-solar/blob/main/spec/) give the bound that each function has to meet.

## Sources

The methods come from published papers and reports:

- Solar position: Reda and Andreas (2004).
- Air mass: Kasten and Young (1989).
- Extraterrestrial irradiance: Spencer (1971).
- Clear sky: Haurwitz (1945) and Ineichen and Perez (2002).
- Splitting sunlight: Erbs, Klein and Duffie (1982), Boland, Ridley and Brown (2008), and Orgill and Hollands (1977).
- Tilted panels: Hay and Davies (1980).
- Light entry losses: Martin and Ruiz (2001), the Fresnel equations and the Beer–Lambert law.
- Temperature: King, Boyson and Kratochvil (2004), Faiman (2008) and the PVsyst documentation.

The code is new. No upstream code was ported. The authors recorded for each source whether they read its text. For most sources they did not.
[PROVENANCE.md](https://github.com/ricemath/ricemath-solar/blob/main/PROVENANCE.md) lists each source, what it is used for and whether it was read.

## Release notes

Newest first. [CHANGELOG.md](https://github.com/ricemath/ricemath-solar/blob/main/CHANGELOG.md) has the full list for all languages.

### Unreleased

- More Rust functions are available through their module paths. They calculate sunrise and sunset, simple Sun directions, daily sunlight energy, tracker movement and shade between panel rows.
- More models split sunlight into direct and scattered parts. New helpers combine measured sunlight parts or calculate a missing part.
- More models estimate scattered light on sloped panels, light entry losses and cell temperature.

### Rust 0.1.1 — 2026-12-08

- Available on crates.io as `ricemath-solar` 0.1.1.

### Rust 0.1.0 — 2026-12-08

The first release has 25 functions at the crate root:

- Convert dates and Unix time with `julian_day` and `unix_to_julian_day`.
- Find the Sun position with `spa_geocentric`, `spa_topocentric` and `solar_position`.
- Calculate panel alignment, air path and sunlight outside the atmosphere with `cos_angle_of_incidence`, `relative_air_mass`, `absolute_air_mass` and `extraterrestrial_irradiance`.
- Estimate clear-sky sunlight with `haurwitz_ghi` and `ineichen_perez`.
- Split sunlight into direct and scattered light with `clearness_index`, `erbs_diffuse_fraction` and `erbs`.
- Calculate sunlight on a sloped panel with `isotropic_sky_diffuse`, `ground_diffuse`, `beam_component` and `hay_davies_sky_diffuse`.
- Estimate light entry losses with `ashrae_iam`, `martin_ruiz_iam` and `physical_iam`.
- Estimate panel and cell temperature with `sandia_module_temperature`, `sandia_cell_temperature`, `faiman_temperature` and `pvsyst_temperature`.

Sun position and time use `f64`. The other functions accept `f32` or `f64`. Errors identify invalid inputs or a result that has no finite value.
The library can run without the Rust standard library. It allocates no memory.

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-solar/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-solar/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-solar/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
