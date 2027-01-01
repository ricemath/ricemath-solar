# ricemath-solar
**Languages:** [Rust](https://github.com/ricemath/ricemath-solar/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-solar/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-solar/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-solar/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-solar/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-solar/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-solar/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-solar/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-solar/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-solar/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-solar/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-solar/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-solar/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-solar/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-solar/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-solar/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-solar/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-solar/blob/main/vb/README.md)

This library helps you estimate sunlight on a solar panel.
It tells you where the Sun will be for a place and time.
It estimates how much sunlight reaches the panel.
It also estimates how hot the panel will get.
Engineers and programmers can use these results to plan a solar energy system.
For example, you can compare a flat panel with one that slopes toward the south.

- `no_std` when you disable the default `std` feature.
- No allocation. Transcendental functions use `libm`.
- No unsafe code in the default build. The optional feature `simd` uses unsafe code for the processor instructions, in `src/simd/` only.
- Most functions accept `f32` or `f64`.
- Every function returns `Result<_, Error>`.
- Angles are in degrees, irradiance is in W/m² and temperature is in °C.
- The methods are Reda and Andreas SPA, Haurwitz, Ineichen and Perez, Erbs, Hay-Davies, ASHRAE,
  Martin and Ruiz, Sandia, Faiman and PVsyst.

## Install

Perl users can install the module with `cpanm Math::RiceMath::Solar`. See [docs/perl.md](https://github.com/ricemath/ricemath-solar/blob/main/docs/perl.md).

See [worked examples](https://github.com/ricemath/ricemath-solar/blob/main/docs/pages/examples.md) for Rust and Python code with printed results.

Run this command in your project:

```sh
cargo add ricemath-solar
```

Or add this line to the `[dependencies]` section of your `Cargo.toml`:

```toml
ricemath-solar = "0.1"
```

- Rust version: 1.85 or newer (edition 2024).
- Platforms: any platform that Rust supports. The crate has no system dependency and no C code.
  Results are the same on every platform, because all transcendental math goes through `libm`.
- For `no_std`, add `default-features = false` to the dependency entry.
- Feature `simd` (off by default): add `features = ["simd"]` to the dependency entry, or build with
  `cargo build --features simd`. No AVX2 or NEON kernel is active: none was faster than the
  scalar loop, so the three `*_temperature_batch` functions use the scalar kernel. A batch result
  has the same bits as the scalar function for each element. The measured speed is in
  [docs/benchmarks.md](https://github.com/ricemath/ricemath-solar/blob/main/docs/benchmarks.md).
- Import the items that you use from the crate root, for example:

```rust
use ricemath_solar::{Error, Site, julian_day, solar_position};
```

Releases 0.1.0, 0.1.1 and 0.1.2 on crates.io have the 25 functions at the crate root.
The other 33 functions are reached by module path, for example `ricemath_solar::position::sun_rise_transit_set`.
They are in the next release.

### Go

Install the pure Go module in your project:

```sh
go get ricemath.com/solar@latest
```

Read the [Go reference](https://pkg.go.dev/ricemath.com/solar) and the
[Go module README](https://github.com/ricemath/ricemath-solar/blob/HEAD/go/README.md).

### Ada

Use Alire to add the Ada package from a source checkout. Read the
[Ada page](https://github.com/ricemath/ricemath-solar/blob/main/docs/ada.md).

## Quick start

This program gets a result. It calculates the solar zenith and azimuth at a site. Give the local pressure
in millibar (hPa). The other site fields use defaults: sea-level elevation, 0 °C and zero atmospheric refraction.

```rust
use ricemath_solar::{Error, Site, julian_day, solar_position};

fn main() -> Result<(), Error> {
    let site = Site {
        latitude: 39.742_476,
        longitude: -105.1786,
        pressure: 820.0,
        ..Site::default()
    };
    let jd = julian_day(2003, 10, 17.0 + 70_230.0 / 86_400.0)?;
    let sun = solar_position(jd, 67.0, &site)?;
    println!("zenith {:.4} azimuth {:.4}", sun.zenith, sun.azimuth);
    Ok(())
}
```

The program prints:

```text
zenith 50.1110 azimuth 194.3402
```

This program shows an error. A zenith of 200° is outside [0, 180]°, so the function returns `InvalidInput`.

```rust
use ricemath_solar::haurwitz_ghi;

fn main() {
    match haurwitz_ghi(200.0_f64) {
        Ok(ghi) => println!("GHI {ghi} W/m²"),
        Err(error) => println!("error: {error}"),
    }
}
```

The program prints:

```text
error: invalid input zenith: must be finite and in its stated interval
```

## Functions

All functions return `Result<_, Error>`.
Angles are in degrees. Zenith is from vertical. Azimuth is eastward from north. Irradiance is in W/m².
`Components` holds global horizontal (GHI), direct normal (DNI) and diffuse horizontal (DHI) irradiance.
Decomposition and transposition keep the input irradiance unit when all inputs use the same unit.
AOI means angle of incidence. POA means plane of array. The caller supplies the coefficients.

The crate has 60 public functions. The 25 functions that [the crate root](https://github.com/ricemath/ricemath-solar/blob/main/src/lib.rs) re-exports
have `crate root` in the Where column of the index. The other 35 are reached by their module path only, for example
`ricemath_solar::position::sun_rise_transit_set`. Each name in the index links to its section.
The `Float` trait methods (`from_f64`, `to_f64`, `abs`, `min`, `max`, `floor`, `sqrt`, `powf`, `exp`, `exp_m1`,
`ln`, `ln_1p`, `sin`, `cos`, `tan`, `asin`, `acos`, `atan`, `atan2`, `radians`, `degrees`, `is_nan`, `is_finite`)
are helpers for your own code. They are described in [the function catalog](https://github.com/ricemath/ricemath-solar/blob/main/docs/pages/functions.md).

The batch functions are in the Rust library only.

Not in this language: from_f64, to_f64, abs, min, max, floor, sqrt, powf, exp, exp_m1, ln, ln_1p, sin, cos, tan, asin, acos, atan, atan2, radians, degrees, is_nan, is_finite, faiman_temperature_batch, pvsyst_temperature_batch, ross_temperature_batch

The guides map common questions to functions and runnable examples. Start with [the guide index](https://github.com/ricemath/ricemath-solar/blob/main/docs/guide/index.md).

- [Convert calendar dates and Unix time to Julian day](https://github.com/ricemath/ricemath-solar/blob/main/docs/guide/julian-day-from-calendar-date.md).
- [Calculate solar zenith, azimuth and equation of time with SPA](https://github.com/ricemath/ricemath-solar/blob/main/docs/guide/solar-position-spa.md).
- [Calculate incidence angle, air mass and extraterrestrial irradiance](https://github.com/ricemath/ricemath-solar/blob/main/docs/guide/air-mass-and-extraterrestrial-irradiance.md).
- [Calculate clear-sky GHI, DNI and DHI](https://github.com/ricemath/ricemath-solar/blob/main/docs/guide/clear-sky-irradiance.md).
- [Decompose global horizontal irradiance with Erbs](https://github.com/ricemath/ricemath-solar/blob/main/docs/guide/erbs-irradiance-decomposition.md).
- [Transpose irradiance to a tilted plane](https://github.com/ricemath/ricemath-solar/blob/main/docs/guide/irradiance-on-a-tilted-plane.md).
- [Calculate incidence angle modifiers](https://github.com/ricemath/ricemath-solar/blob/main/docs/guide/incidence-angle-modifiers.md).
- [Calculate photovoltaic module and cell temperature](https://github.com/ricemath/ricemath-solar/blob/main/docs/guide/photovoltaic-cell-temperature.md).

| Function | Where | In plain words |
|---|---|---|
| [`julian_day`](#julian_day) | crate root | Turns a calendar date into a continuous day count. |
| [`unix_to_julian_day`](#unix_to_julian_day) | crate root | Turns a computer time stamp into a continuous day count. |
| [`spa_geocentric`](#spa_geocentric) | crate root | Finds the Sun position as seen from the centre of Earth. |
| [`spa_topocentric`](#spa_topocentric) | crate root | Finds where the Sun appears in the sky at your site. |
| [`solar_position`](#solar_position) | crate root | Finds where the Sun appears in the sky at a place and time. |
| [`delta_t`](#delta_t) | `delta_t::` | Gives delta-T in seconds for a decimal year. |
| [`sun_rise_transit_set`](#sun_rise_transit_set) | `position::` | Estimates sunrise, local solar noon and sunset for one day. |
| [`hour_angle`](#hour_angle) | `position::` | Tells you how far the Sun is from local solar noon. |
| [`analytic_sun_position`](#analytic_sun_position) | `position::` | Finds a simple Sun direction from its seasonal position and time of day. |
| [`sunset_hour_angle`](#sunset_hour_angle) | `position::` | Finds how far after solar noon sunset occurs. |
| [`daily_extraterrestrial_horizontal`](#daily_extraterrestrial_horizontal) | `position::` | Estimates the sunlight energy for a whole day before air weakens it. |
| [`cos_angle_of_incidence`](#cos_angle_of_incidence) | crate root | Tells you how directly sunlight strikes a surface. |
| [`relative_air_mass`](#relative_air_mass) | crate root | Estimates how much air sunlight passes through. |
| [`absolute_air_mass`](#absolute_air_mass) | crate root | Adjusts the sunlight path through air for local pressure. |
| [`extraterrestrial_irradiance`](#extraterrestrial_irradiance) | crate root | Estimates sunlight power outside the air around Earth for a day of the year. |
| [`tracker_ideal_rotation`](#tracker_ideal_rotation) | `geometry::` | Finds the turn that points a panel toward the Sun around one axis. |
| [`tracker_rotation`](#tracker_rotation) | `geometry::` | Finds a panel turn within its movement limits. |
| [`tracker_surface`](#tracker_surface) | `geometry::` | Tells you the slope and direction of a panel after a tracker turns it. |
| [`profile_angle`](#profile_angle) | `geometry::` | Finds the Sun height in a vertical slice across a panel row. |
| [`masking_angle`](#masking_angle) | `geometry::` | Finds how high the next row blocks the sky from a point on a panel. |
| [`row_shaded_fraction`](#row_shaded_fraction) | `geometry::` | Estimates what part of a panel row is shaded by the row in front. |
| [`masked_sky_view_factor`](#masked_sky_view_factor) | `geometry::` | Estimates how much sky light remains after another row blocks part of the view. |
| [`haurwitz_ghi`](#haurwitz_ghi) | crate root | Estimates sunlight on level ground when the sky is clear. |
| [`ineichen_perez`](#ineichen_perez) | crate root | Estimates direct and scattered sunlight under a clear sky. |
| [`clearness_index`](#clearness_index) | crate root | Compares sunlight on level ground with sunlight before it enters the air. |
| [`erbs_diffuse_fraction`](#erbs_diffuse_fraction) | crate root | Estimates the share of sunlight that comes from the sky rather than straight from the Sun. |
| [`erbs`](#erbs) | crate root | Splits measured sunlight on level ground into direct and scattered parts. |
| [`boland_diffuse_fraction`](#boland_diffuse_fraction) | `decomposition::` | Estimates the share of sunlight that comes from the sky rather than straight from the Sun. |
| [`boland`](#boland) | `decomposition::` | Splits measured sunlight on level ground into direct and scattered parts. |
| [`orgill_hollands_diffuse_fraction`](#orgill_hollands_diffuse_fraction) | `decomposition::` | Estimates the share of sunlight that comes from the sky rather than straight from the Sun. |
| [`orgill_hollands`](#orgill_hollands) | `decomposition::` | Splits measured sunlight on level ground into direct and scattered parts. |
| [`airmass_kasten1966`](#airmass_kasten1966) | `decomposition::` | Estimates how much air the sunlight crosses compared with a Sun straight overhead. |
| [`disc_kn`](#disc_kn) | `decomposition::` | Gives the share of outside-air direct sunlight that reaches the ground in the DISC model. |
| [`disc`](#disc) | `decomposition::` | Splits measured sunlight on level ground into its direct beam part with the DISC model. |
| [`closure_dni`](#closure_dni) | `decomposition::` | Finds direct sunlight when total and scattered sunlight are known. |
| [`closure_ghi`](#closure_ghi) | `decomposition::` | Finds total sunlight on level ground from direct and scattered light. |
| [`closure_dhi`](#closure_dhi) | `decomposition::` | Finds scattered sunlight when total and direct sunlight are known. |
| [`clearsky_index`](#clearsky_index) | `decomposition::` | Compares measured sunlight with a clear-sky estimate. |
| [`isotropic_sky_diffuse`](#isotropic_sky_diffuse) | crate root | Estimates scattered sky light on a sloped panel. |
| [`ground_diffuse`](#ground_diffuse) | crate root | Estimates light that reflects from the ground onto a panel. |
| [`beam_component`](#beam_component) | crate root | Finds direct sunlight power on a panel with a given slope and direction. |
| [`hay_davies_sky_diffuse`](#hay_davies_sky_diffuse) | crate root | Estimates scattered sky light on a sloped panel with extra brightness around the Sun. |
| [`reindl_sky_diffuse`](#reindl_sky_diffuse) | `transposition::` | Estimates scattered sky light on a sloped panel with extra brightness near the Sun and horizon. |
| [`perez_sky_diffuse`](#perez_sky_diffuse) | `transposition::` | Estimates scattered sky light on a sloped panel with the Perez 1990 model. |
| [`perez_components`](#perez_components) | `transposition::` | Gives the three parts of the Perez sky light on a sloped panel. |
| [`klucher_sky_diffuse`](#klucher_sky_diffuse) | `transposition::` | Estimates scattered sky light on a sloped panel with uneven sky brightness. |
| [`king_sky_diffuse`](#king_sky_diffuse) | `transposition::` | Estimates scattered sky light on a sloped panel with a correction based on Sun height. |
| [`ashrae_iam`](#ashrae_iam) | crate root | Estimates how much light enters a panel when sunlight strikes at an angle. |
| [`martin_ruiz_iam`](#martin_ruiz_iam) | crate root | Estimates how much light enters a panel when sunlight strikes at an angle. |
| [`physical_iam`](#physical_iam) | crate root | Estimates how much light enters a panel when sunlight strikes at an angle. |
| [`schlick_iam`](#schlick_iam) | `iam::` | Estimates how much light enters a panel when sunlight strikes at an angle. |
| [`sapm_iam`](#sapm_iam) | `iam::` | Estimates how much light enters a panel when sunlight strikes at an angle. |
| [`table_iam`](#table_iam) | `iam::` | Finds an angle loss factor from your own measurements. |
| [`sandia_module_temperature`](#sandia_module_temperature) | crate root | Estimates how hot the panel back will get in sunlight. |
| [`sandia_cell_temperature`](#sandia_cell_temperature) | crate root | Estimates how hot the cells inside a panel will get in sunlight. |
| [`faiman_temperature`](#faiman_temperature) | crate root | Estimates how hot the panel will get in sunlight. |
| [`pvsyst_temperature`](#pvsyst_temperature) | crate root | Estimates how hot the cells inside a panel will get in sunlight. |
| [`ross_temperature`](#ross_temperature) | `cell_temperature::` | Estimates how hot the cells inside a panel will get in sunlight. |
| [`noct_simple_temperature`](#noct_simple_temperature) | `cell_temperature::` | Estimates how hot the cells inside a panel will get in sunlight. |
| [`generic_linear_temperature`](#generic_linear_temperature) | `cell_temperature::` | Estimates how hot the cells inside a panel will get in sunlight. |
| [`desoto_parameters`](#desoto_parameters) | `single_diode::` | Calculates the five circuit values of a solar module at the sunlight and cell temperature you give. |
| [`current_at_voltage`](#current_at_voltage) | `single_diode::` | Calculates the current a solar module gives at a terminal voltage. |
| [`voltage_at_current`](#voltage_at_current) | `single_diode::` | Calculates the voltage a solar module gives at a current. |
| [`open_circuit_voltage`](#open_circuit_voltage) | `single_diode::` | Calculates the voltage of a solar module with no current. |
| [`short_circuit_current`](#short_circuit_current) | `single_diode::` | Calculates the current of a solar module with no voltage. |
| [`max_power_point`](#max_power_point) | `single_diode::` | Finds the voltage and current where a solar module gives the most power. |

**Number types.** Each function `name` takes `f64`. The form `name_f32` takes `f32` and rounds one time. The form `name_u` takes measured numbers, each a value with its standard deviation. The form `name_ratio` takes integers and exact ratios. The ratio result is exact when the formula uses only `+ - * /` and whole powers. A 64-bit integer that `f64` cannot hold, above 2^53, is an error. Example of `name_f32`: `unix_to_julian_day_f32(946728000.0)` gives `2451545.0`. Example of `name_ratio`: `unix_to_julian_day_ratio(946_728_000)` gives the exact value `2451545`. Example of `name_u`: `faiman_temperature_u(Measured::new(800.0, 5.0)?, Measured::exact(25.0), Measured::exact(2.0), Measured::exact(25.0), Measured::exact(6.0))` gives 46.6216 +/- 0.1351. The list of every form, with its formula and reason, is in `docs/number-forms.tsv`.

### Reach the other functions by module path

| Module | Functions reached by module path only |
|---|---|
| `geometry` | `masked_sky_view_factor`, `masking_angle`, `profile_angle`, `row_shaded_fraction`, `tracker_ideal_rotation`, `tracker_rotation`, `tracker_surface` |
| `position` | `sun_rise_transit_set`, `hour_angle`, `analytic_sun_position`, `sunset_hour_angle`, `daily_extraterrestrial_horizontal` |
| `delta_t` | `delta_t` |
| `decomposition` | `airmass_kasten1966`, `boland`, `boland_diffuse_fraction`, `clearsky_index`, `closure_dhi`, `closure_dni`, `closure_ghi`, `disc`, `disc_kn`, `orgill_hollands`, `orgill_hollands_diffuse_fraction` |
| `transposition` | `king_sky_diffuse`, `klucher_sky_diffuse`, `perez_components`, `perez_sky_diffuse`, `reindl_sky_diffuse` |
| `iam` | `sapm_iam`, `schlick_iam`, `table_iam` |
| `cell_temperature` | `generic_linear_temperature`, `noct_simple_temperature`, `ross_temperature` |
| `single_diode` | `current_at_voltage`, `desoto_parameters`, `max_power_point`, `open_circuit_voltage`, `short_circuit_current`, `voltage_at_current` |

Each example below runs `println!("{:?}", ...)` on a call. The line after it is the real printed result.
Every example uses `f64`. Use `f32` by writing `_f32` on the number literals; the call is the same.
`Ok(...)` shows a `Result` that holds a value.

### julian_day

- **In plain words:** Turns a calendar date into a continuous day count. Use it to supply a time to a Sun position calculation.

- **Call:** `ricemath_solar::julian_day`. The function uses `f64` only.

```rust
pub fn julian_day(
    year: i32,
    month: u32,
    day: f64,
) -> Result<f64, Error>
```

- **Inputs:**

- `year`: type `i32`; unit year number; meaning calendar year; limits integer [-2000, 6000].
- `month`: type `u32`; unit month number; meaning January is 1; limits integer [1, 12].
- `day`: type `f64`; unit days; meaning day of month with a fraction for time; limits [1, 32).

- **Result:** `Ok` holds `f64`. Julian day in days. Year 0 means 1 BCE. Days after the end of a month roll into the next month.

- **Errors:** The function returns `Err(Error)` in two cases.
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limit in the Inputs table. `name` is the first input that fails. Give a finite value inside the limit.
  - `Error::NoValue { reason }`: a calculated result is not finite. Use inputs that are less extreme, so that the result stays finite.
- **Example:**

```rust
println!("{:?}", ricemath_solar::julian_day(2003, 10, 17.5));
```

The program prints:

```text
Ok(2452930.0)
```

- **Method:** Uses the Julian calendar before 1582-10-15 and the Gregorian calendar from that date.

### unix_to_julian_day

- **In plain words:** Turns a computer time stamp into a continuous day count. Use it when your time is in seconds since 1970.

- **Call:** `ricemath_solar::unix_to_julian_day`. The function uses `f64` only.

```rust
pub fn unix_to_julian_day(seconds: f64) -> Result<f64, Error>
```

- **Inputs:**

- `seconds`: type `f64`; unit seconds since 1970-01-01 00:00 UTC; meaning any finite value; limits leap seconds are not counted.

- **Result:** `Ok` holds `f64`. Julian day in days.

- **Errors:** The function returns `Err(Error)` in two cases.
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limit in the Inputs table. `name` is the first input that fails. Give a finite value inside the limit.
  - `Error::NoValue { reason }`: a calculated result is not finite. Use inputs that are less extreme, so that the result stays finite.
- **Example:**

```rust
println!("{:?}", ricemath_solar::unix_to_julian_day(1_000_000_000.0));
```

The program prints:

```text
Ok(2452161.574074074)
```

- **Method:** Converts Unix seconds to days and adds the epoch offset.

### spa_geocentric

- **In plain words:** Finds the Sun position as seen from the centre of Earth. Calculate it once when several sites need the position at the same time.

- **Call:** `ricemath_solar::spa_geocentric`. The function uses `f64` only.

```rust
pub fn spa_geocentric(
    jd: f64,
    delta_t: f64,
) -> Result<Geocentric, Error>
```

- **Inputs:**

- `jd`: type `f64`; unit UT days; meaning Julian day; limits [990557.5, 3912880.5].
- `delta_t`: type `f64`; unit seconds; meaning TT minus UT; limits [-8000, 8000].

- **Result:** `Ok` holds `Geocentric`. `Geocentric`: heliocentric_longitude, heliocentric_latitude, nutation_longitude, nutation_obliquity, true_obliquity, apparent_longitude, apparent_sidereal_time, right_ascension and declination in degrees; radius_vector in AU; equation_of_time in minutes.

  `Geocentric` holds `f64` fields. Angles are in degrees.

| Field | Unit |
|---|---|
| `heliocentric_longitude` | degrees |
| `heliocentric_latitude` | degrees |
| `radius_vector` | AU, the Earth–Sun distance |
| `nutation_longitude` | degrees |
| `nutation_obliquity` | degrees |
| `true_obliquity` | degrees |
| `apparent_longitude` | degrees |
| `apparent_sidereal_time` | degrees |
| `right_ascension` | degrees |
| `declination` | degrees |
| `equation_of_time` | minutes |

- **Errors:** The function returns `Err(Error)` in two cases.
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limit in the Inputs table. `name` is the first input that fails. Give a finite value inside the limit.
  - `Error::NoValue { reason }`: a calculated result is not finite. Use inputs that are less extreme, so that the result stays finite.
- **Example:**

```rust
println!(
    "{:?}",
    ricemath_solar::spa_geocentric(2_452_930.312_847, 67.0)
);
```

The program prints:

```text
Ok(Geocentric { heliocentric_longitude: 24.018261471265532, heliocentric_latitude: -0.00010112192066819765, radius_vector: 0.9965422974152249, nutation_longitude: -0.003998404307243907, nutation_obliquity: 0.0016665681766600254, true_obliquity: 23.440464519617016, apparent_longitude: 204.0085517076654, apparent_sidereal_time: 318.51182965888, right_ascension: 202.22740761953847, declination: -9.314340009687205, equation_of_time: 14.641510725751447 })
```

- **Method:** Uses the geocentric part of the Reda and Andreas solar position algorithm.

### spa_topocentric

- **In plain words:** Finds where the Sun appears in the sky at your site. Use it after you calculate the position from the centre of Earth.

- **Call:** `ricemath_solar::spa_topocentric`. The function uses `f64` only.

```rust
pub fn spa_topocentric(
    geocentric: &Geocentric,
    site: &Site,
) -> Result<Topocentric, Error>
```

- **Inputs:**

- `geocentric`: type `&Geocentric`; unit per field; meaning `Geocentric` from the previous step; limits right_ascension and apparent_sidereal_time: any finite degrees; declination: [-90, 90] degrees; radius_vector: greater than 0 AU; other fields are unused.
- `site`: type `&Site`; unit see fields; meaning `Site`, the observer location and air conditions; limits see fields.
- `site.latitude`: type `f64`; unit degrees north; meaning site latitude; limits [-90, 90].
- `site.longitude`: type `f64`; unit degrees east; meaning site longitude; limits [-180, 180].
- `site.elevation`: type `f64`; unit m above sea level; meaning site height; limits at least -6500000.
- `site.pressure`: type `f64`; unit millibar (hPa); meaning local air pressure; limits (0, 5000].
- `site.temperature`: type `f64`; unit °C; meaning local air temperature; limits [-273, 6000].
- `site.atmospheric_refraction`: type `f64`; unit degrees; meaning air bending at sunrise and sunset; limits [-5, 5].

- **Result:** `Ok` holds `Topocentric`. `Topocentric`: hour_angle, right_ascension, declination, elevation_uncorrected, elevation, zenith and azimuth in degrees; azimuth runs eastward from north.

  `Topocentric` holds `f64` fields in degrees. Azimuth runs eastward from north. Zenith is the angle from vertical.

| Field | Unit |
|---|---|
| `hour_angle` | degrees |
| `right_ascension` | degrees |
| `declination` | degrees |
| `elevation_uncorrected` | degrees, without air refraction |
| `elevation` | degrees, with air refraction |
| `zenith` | degrees |
| `azimuth` | degrees |

  `Site` is the observer type. The place of the observer and the air there. `Site::default()` sets every field to 0. A pressure of 0 is outside the limit, so always set `pressure`.

| Field | Unit |
|---|---|
| `latitude` | degrees north |
| `longitude` | degrees east |
| `elevation` | m above sea level |
| `pressure` | millibar (hPa) |
| `temperature` | °C |
| `atmospheric_refraction` | degrees |

- **Errors:** The function returns `Err(Error)` in two cases.
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limit in the Inputs table. `name` is the first input that fails. Give a finite value inside the limit.
  - `Error::NoValue { reason }`: a calculated result is not finite. Use inputs that are less extreme, so that the result stays finite.
- **Example:**

```rust
println!(
    "{:?}",
    ricemath_solar::spa_geocentric(2_452_930.312_847, 67.0)
        .and_then(|g| {
            ricemath_solar::spa_topocentric(
                &g,
                &ricemath_solar::Site {
                    latitude: 39.742_476,
                    longitude: -105.1786,
                    pressure: 820.0,
                    ..ricemath_solar::Site::default()
                },
            )
        })
);
```

The program prints:

```text
Ok(Topocentric { hour_angle: 11.106190466130146, right_ascension: 202.22703919274983, declination: -9.316178088952304, elevation_uncorrected: 39.872061754611714, elevation: 39.88905188608378, zenith: 50.11094811391622, azimuth: 194.34013963050342 })
```

- **Method:** Applies SPA parallax and air refraction corrections.

### solar_position

- **In plain words:** Finds where the Sun appears in the sky at a place and time. Use it to choose the direction of a panel.

- **Call:** `ricemath_solar::solar_position`. The function uses `f64` only.

```rust
pub fn solar_position(
    jd: f64,
    delta_t: f64,
    site: &Site,
) -> Result<Topocentric, Error>
```

- **Inputs:**

- `jd`: type `f64`; unit UT days; meaning Julian day; limits [990557.5, 3912880.5].
- `delta_t`: type `f64`; unit seconds; meaning TT minus UT; limits [-8000, 8000].
- `site`: type `&Site`; unit see fields; meaning `Site`, the observer location and air conditions; limits see fields.
- `site.latitude`: type `f64`; unit degrees north; meaning site latitude; limits [-90, 90].
- `site.longitude`: type `f64`; unit degrees east; meaning site longitude; limits [-180, 180].
- `site.elevation`: type `f64`; unit m above sea level; meaning site height; limits at least -6500000.
- `site.pressure`: type `f64`; unit millibar (hPa); meaning local air pressure; limits (0, 5000].
- `site.temperature`: type `f64`; unit °C; meaning local air temperature; limits [-273, 6000].
- `site.atmospheric_refraction`: type `f64`; unit degrees; meaning air bending at sunrise and sunset; limits [-5, 5].

- **Result:** `Ok` holds `Topocentric`. `Topocentric`: hour_angle, right_ascension, declination, elevation_uncorrected, elevation, zenith and azimuth in degrees.

- **Errors:** The function returns `Err(Error)` in two cases.
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limit in the Inputs table. `name` is the first input that fails. Give a finite value inside the limit.
  - `Error::NoValue { reason }`: a calculated result is not finite. Use inputs that are less extreme, so that the result stays finite.
- **Example:**

```rust
println!(
    "{:?}",
    ricemath_solar::solar_position(
        2_452_930.312_847,
        67.0,
        &ricemath_solar::Site {
            latitude: 39.742_476,
            longitude: -105.1786,
            pressure: 820.0,
            ..ricemath_solar::Site::default()
        },
    )
);
```

The program prints:

```text
Ok(Topocentric { hour_angle: 11.106190466130146, right_ascension: 202.22703919274983, declination: -9.316178088952304, elevation_uncorrected: 39.872061754611714, elevation: 39.88905188608378, zenith: 50.11094811391622, azimuth: 194.34013963050342 })
```

- **Method:** Runs both parts of the Reda and Andreas solar position algorithm.

### delta_t

- **In plain words:** Gives the difference between terrestrial time and universal time, in seconds, for a decimal year. Pass the result as `delta_t` to the Sun position functions.

- **Call:** `ricemath_solar::delta_t::delta_t`.

```rust
pub fn delta_t<T: Float>(year: T) -> Result<T, Error>
```

- **Inputs:** `year`, a decimal year such as 2024.5 (year + (month - 0.5) / 12); finite; [-2000, 6000].

- **Result:** seconds, TT minus UT. Values for years after the present are predictions, not measurements.

- **It fails when:** `year` is not finite or is outside its range, or the result is not finite.

- **Method:** Polynomial expressions by year range of Espenak and Meeus (NASA eclipse site).

```rust
let dt = ricemath_solar::delta_t::delta_t(2000.0_f64)?; // 63.86
```

### sun_rise_transit_set

- **In plain words:** Estimates sunrise, local solar noon and sunset for one day. Use it to find the hours with daylight.

- **Call:** `ricemath_solar::position::sun_rise_transit_set`. The function uses `f64` only.

```rust
pub fn sun_rise_transit_set(
    jd_0h_ut: f64,
    delta_t: f64,
    site: &Site,
) -> Result<SunTimes, Error>
```

- **Inputs:**

- `jd_0h_ut`: type `f64`; unit UT days; meaning Julian day at midnight, ending in .5; limits [990557.5, 3912880.5], with both neighbouring days in that range.
- `delta_t`: type `f64`; unit seconds; meaning TT minus UT; limits [-8000, 8000].
- `site`: type `&Site`; unit see fields; meaning `Site`, the observer location and air conditions; limits see fields.
- `site.latitude`: type `f64`; unit degrees north; meaning site latitude; limits [-90, 90].
- `site.longitude`: type `f64`; unit degrees east; meaning site longitude; limits [-180, 180].
- `site.elevation`: type `f64`; unit m above sea level; meaning site height; limits at least -6500000.
- `site.pressure`: type `f64`; unit millibar (hPa); meaning local air pressure; limits (0, 5000].
- `site.temperature`: type `f64`; unit °C; meaning local air temperature; limits [-273, 6000].
- `site.atmospheric_refraction`: type `f64`; unit degrees; meaning air bending at sunrise and sunset; limits [-5, 5].

- **Result:** `Ok` holds `SunTimes`. `SunTimes`: sunrise, transit and sunset as UT day fractions relative to the supplied midnight; corrections may move events outside [0, 1), and events can cross midnight.

  `SunTimes` holds `f64` fields. Each is a fraction of a day (UT) after the midnight that you give.

| Field | Unit |
|---|---|
| `transit` | day fraction, local solar noon |
| `sunrise` | day fraction |
| `sunset` | day fraction |

- **Errors:** The function returns `Err(Error)` in two cases.
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limit in the Inputs table. `name` is the first input that fails. Give a finite value inside the limit.
  - `Error::NoValue { reason }`: the model gives no value. The cause, in the words of the model: an input breaks its stated rule, a neighbouring day is outside the SPA range, no sunrise or sunset crossing exists (including polar day, polar night or tangency), or a result is not finite. Change the inputs so that this does not happen.
- **Example:**

```rust
println!(
    "{:?}",
    ricemath_solar::position::sun_rise_transit_set(
        2_452_929.5,
        67.0,
        &ricemath_solar::Site {
            latitude: 39.742_476,
            longitude: -105.1786,
            pressure: 820.0,
            ..ricemath_solar::Site::default()
        },
    )
);
```

The program prints:

```text
Ok(SunTimes { transit: 0.7820018762263464, sunrise: 0.5505030334595941, sunset: 0.014110847366029347 })
```

- **Method:** Interpolates three SPA days and applies one event correction at a fixed -0.8333 degree horizon.

### hour_angle

- **In plain words:** Tells you how far the Sun is from local solar noon. Use it before a simple Sun direction calculation.

- **Call:** `ricemath_solar::position::hour_angle`. `T` is `f32` or `f64`.

```rust
pub fn hour_angle<T: Float>(
    hours_ut: T,
    longitude: T,
    equation_of_time: T,
) -> Result<T, Error>
```

- **Inputs:**

- `hours_ut`: type `f32` or `f64`; unit UT hours since midnight; meaning [0, 24]; limits .
- `longitude`: type `f32` or `f64`; unit degrees east; meaning site longitude; limits [-180, 180].
- `equation_of_time`: type `f32` or `f64`; unit minutes; meaning apparent minus mean solar time; limits [-30, 30].

- **Result:** `Ok` holds `f32` or `f64`. Hour angle in degrees, [-180, 180).

- **Errors:** The function returns `Err(Error)` in two cases.
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limit in the Inputs table. `name` is the first input that fails. Give a finite value inside the limit.
  - `Error::NoValue { reason }`: a calculated result is not finite. Use inputs that are less extreme, so that the result stays finite.
- **Example:**

```rust
println!(
    "{:?}",
    ricemath_solar::position::hour_angle(18.0_f64, -105.1786, 14.2)
);
```

The program prints:

```text
Ok(-11.628600000000002)
```

- **Method:** Adjusts UT for longitude and the equation of time.

### analytic_sun_position

- **In plain words:** Finds a simple Sun direction from its seasonal position and time of day. Use it when you do not need air bending or observer-distance corrections.

- **Call:** `ricemath_solar::position::analytic_sun_position`. `T` is `f32` or `f64`.

```rust
pub fn analytic_sun_position<T: Float>(
    latitude: T,
    declination: T,
    hour_angle: T,
) -> Result<(T, T), Error>
```

- **Inputs:**

- `latitude`: type `f32` or `f64`; unit degrees north; meaning site latitude; limits [-90, 90].
- `declination`: type `f32` or `f64`; unit degrees; meaning Sun angle north of the equator; limits [-24, 24].
- `hour_angle`: type `f32` or `f64`; unit degrees; meaning Sun angle relative to local noon; limits [-180, 180].

- **Result:** `Ok` holds `(f32, f32)` or `(f64, f64)`. Pair (zenith, azimuth) in degrees; azimuth [0, 360), using the SPA direction convention at straight up or straight down.

- **Errors:** The function returns `Err(Error)` in two cases.
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limit in the Inputs table. `name` is the first input that fails. Give a finite value inside the limit.
  - `Error::NoValue { reason }`: a calculated result is not finite. Use inputs that are less extreme, so that the result stays finite.
- **Example:**

```rust
println!(
    "{:?}",
    ricemath_solar::position::analytic_sun_position(
        39.74_f64,
        10.0,
        15.0,
    )
);
```

The program prints:

```text
Ok((32.59685025654432, 208.23769955373487))
```

- **Method:** Rotates equatorial coordinates into the local sky.

### sunset_hour_angle

- **In plain words:** Finds how far after solar noon sunset occurs. Use it to estimate day length without air bending.

- **Call:** `ricemath_solar::position::sunset_hour_angle`. `T` is `f32` or `f64`.

```rust
pub fn sunset_hour_angle<T: Float>(
    latitude: T,
    declination: T,
) -> Result<T, Error>
```

- **Inputs:**

- `latitude`: type `f32` or `f64`; unit degrees north; meaning site latitude; limits [-90, 90].
- `declination`: type `f32` or `f64`; unit degrees; meaning Sun angle north of the equator; limits [-24, 24].

- **Result:** `Ok` holds `f32` or `f64`. Sunset hour angle in degrees; 180 for polar day and 0 for polar night.

- **Errors:** The function returns `Err(Error)` in two cases.
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limit in the Inputs table. `name` is the first input that fails. Give a finite value inside the limit.
  - `Error::NoValue { reason }`: a calculated result is not finite. Use inputs that are less extreme, so that the result stays finite.
- **Example:**

```rust
println!(
    "{:?}",
    ricemath_solar::position::sunset_hour_angle(39.74_f64, 10.0)
);
```

The program prints:

```text
Ok(98.4298005740329)
```

- **Method:** Uses the geometric horizon with polar limits.

### daily_extraterrestrial_horizontal

- **In plain words:** Estimates the sunlight energy for a whole day before air weakens it. Use it as a reference for daily sunlight on level ground.

- **Call:** `ricemath_solar::position::daily_extraterrestrial_horizontal`. `T` is `f32` or `f64`.

```rust
pub fn daily_extraterrestrial_horizontal<T: Float>(
    latitude: T,
    declination: T,
    dni_extra: T,
) -> Result<T, Error>
```

- **Inputs:**

- `latitude`: type `f32` or `f64`; unit degrees north; meaning site latitude; limits [-90, 90].
- `declination`: type `f32` or `f64`; unit degrees; meaning Sun angle north of the equator; limits [-24, 24].
- `dni_extra`: type `f32` or `f64`; unit W/m²; meaning sunlight outside the atmosphere, held constant for the day; limits at least 0.

- **Result:** `Ok` holds `f32` or `f64`. Daily horizontal irradiation in Wh/m².

- **Errors:** The function returns `Err(Error)` in two cases.
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limit in the Inputs table. `name` is the first input that fails. Give a finite value inside the limit.
  - `Error::NoValue { reason }`: a calculated result is not finite. Use inputs that are less extreme, so that the result stays finite.
- **Example:**

```rust
println!(
    "{:?}",
    ricemath_solar::position::daily_extraterrestrial_horizontal(
        39.74_f64,
        10.0,
        1361.0,
    )
);
```

The program prints:

```text
Ok(9771.396921054926)
```

- **Method:** Integrates geometric sunlight from sunrise to sunset.

### cos_angle_of_incidence

- **In plain words:** Tells you how directly sunlight strikes a surface. Use it to compare panel directions.

- **Call:** `ricemath_solar::cos_angle_of_incidence`. `T` is `f32` or `f64`.

```rust
pub fn cos_angle_of_incidence<T: Float>(
    surface_tilt: T,
    surface_azimuth: T,
    solar_zenith: T,
    solar_azimuth: T,
) -> Result<T, Error>
```

- **Inputs:**

- `surface_tilt`: type `f32` or `f64`; unit degrees; meaning surface slope; limits [0, 180].
- `surface_azimuth`: type `f32` or `f64`; unit degrees eastward from north; meaning surface direction; limits [-360, 360].
- `solar_zenith`: type `f32` or `f64`; unit degrees from vertical; meaning Sun position; limits [0, 180].
- `solar_azimuth`: type `f32` or `f64`; unit degrees eastward from north; meaning Sun direction; limits [-360, 360].

- **Result:** `Ok` holds `f32` or `f64`. Dimensionless cosine in [-1, 1]; negative means the Sun is behind the surface.

- **Errors:** The function returns `Err(Error)` in two cases.
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limit in the Inputs table. `name` is the first input that fails. Give a finite value inside the limit.
  - `Error::NoValue { reason }`: a calculated result is not finite. Use inputs that are less extreme, so that the result stays finite.
- **Example:**

```rust
println!(
    "{:?}",
    ricemath_solar::cos_angle_of_incidence(30.0_f64, 180.0, 40.0, 170.0)
);
```

The program prints:

```text
Ok(0.9799250589486828)
```

- **Method:** Takes the dot product of the Sun direction and the surface normal.

### relative_air_mass

- **In plain words:** Estimates how much air sunlight passes through. Use it to estimate how strongly the air weakens sunlight.

- **Call:** `ricemath_solar::relative_air_mass`. `T` is `f32` or `f64`.

```rust
pub fn relative_air_mass<T: Float>(zenith: T) -> Result<T, Error>
```

- **Inputs:**

- `zenith`: type `f32` or `f64`; unit degrees from vertical; meaning Sun position; limits [0, 180].

- **Result:** `Ok` holds `f32` or `f64`. Relative air mass, dimensionless.

- **Errors:** The function returns `Err(Error)` in two cases.
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limit in the Inputs table. `name` is the first input that fails. Give a finite value inside the limit.
  - `Error::NoValue { reason }`: the model gives no value. The cause, in the words of the model: zenith is not finite or outside [0, 180], or the Sun is below the horizon (zenith greater than 90 degrees). Change the inputs so that this does not happen.
- **Example:**

```rust
println!("{:?}", ricemath_solar::relative_air_mass(60.0_f64));
```

The program prints:

```text
Ok(1.9942928525292494)
```

- **Method:** Uses the Kasten and Young model.

### absolute_air_mass

- **In plain words:** Adjusts the sunlight path through air for local pressure. Use it at a site above or below sea level.

- **Call:** `ricemath_solar::absolute_air_mass`. `T` is `f32` or `f64`.

```rust
pub fn absolute_air_mass<T: Float>(
    relative_air_mass: T,
    pressure: T,
) -> Result<T, Error>
```

- **Inputs:**

- `relative_air_mass`: type `f32` or `f64`; unit dimensionless; meaning uncorrected air mass; limits greater than 0.
- `pressure`: type `f32` or `f64`; unit Pa; meaning local air pressure; limits greater than 0.

- **Result:** `Ok` holds `f32` or `f64`. Pressure-corrected air mass, dimensionless.

- **Errors:** The function returns `Err(Error)` in two cases.
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limit in the Inputs table. `name` is the first input that fails. Give a finite value inside the limit.
  - `Error::NoValue { reason }`: a calculated result is not finite. Use inputs that are less extreme, so that the result stays finite.
- **Example:**

```rust
println!("{:?}", ricemath_solar::absolute_air_mass(2.0_f64, 82_000.0));
```

The program prints:

```text
Ok(1.618554157414261)
```

- **Method:** Scales relative air mass by pressure relative to 101325 Pa.

### extraterrestrial_irradiance

- **In plain words:** Estimates sunlight power outside the air around Earth for a day of the year. Use it as the starting light level for a sunlight model.

- **Call:** `ricemath_solar::extraterrestrial_irradiance`. `T` is `f32` or `f64`.

```rust
pub fn extraterrestrial_irradiance<T: Float>(
    day_of_year: T,
    solar_constant: T,
) -> Result<T, Error>
```

- **Inputs:**

- `day_of_year`: type `f32` or `f64`; unit days; meaning January 1 at midnight is 1; limits [1, 367).
- `solar_constant`: type `f32` or `f64`; unit W/m²; meaning reference sunlight power; limits greater than 0.

- **Result:** `Ok` holds `f32` or `f64`. Direct normal irradiance in W/m².

- **Errors:** The function returns `Err(Error)` in two cases.
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limit in the Inputs table. `name` is the first input that fails. Give a finite value inside the limit.
  - `Error::NoValue { reason }`: a calculated result is not finite. Use inputs that are less extreme, so that the result stays finite.
- **Example:**

```rust
println!(
    "{:?}",
    ricemath_solar::extraterrestrial_irradiance(172.0_f64, 1361.0)
);
```

The program prints:

```text
Ok(1316.6896343530445)
```

- **Method:** Uses the Spencer seasonal series.

### tracker_ideal_rotation

- **In plain words:** Finds the turn that points a panel toward the Sun around one axis. Use it before you apply movement limits or row shade control.

- **Call:** `ricemath_solar::geometry::tracker_ideal_rotation`. `T` is `f32` or `f64`.

```rust
pub fn tracker_ideal_rotation<T: Float>(
    solar_zenith: T,
    solar_azimuth: T,
    axis_tilt: T,
    axis_azimuth: T,
) -> Result<T, Error>
```

- **Inputs:**

- `solar_zenith`: type `f32` or `f64`; unit degrees from vertical; meaning Sun position; limits [0, 180].
- `solar_azimuth`: type `f32` or `f64`; unit degrees eastward from north; meaning Sun direction; limits [-360, 360].
- `axis_tilt`: type `f32` or `f64`; unit degrees; meaning axis slope above horizontal; limits [0, 90).
- `axis_azimuth`: type `f32` or `f64`; unit degrees eastward from north; meaning direction in which axis rises; limits [-360, 360].

- **Result:** `Ok` holds `f32` or `f64`. Rotation in degrees; positive is clockwise when looking along the axis azimuth.

- **Errors:** The function returns `Err(Error)` in two cases.
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limit in the Inputs table. `name` is the first input that fails. Give a finite value inside the limit.
  - `Error::NoValue { reason }`: a calculated result is not finite. Use inputs that are less extreme, so that the result stays finite.
- **Example:**

```rust
println!(
    "{:?}",
    ricemath_solar::geometry::tracker_ideal_rotation(
        40.0_f64,
        100.0,
        0.0,
        180.0,
    )
);
```

The program prints:

```text
Ok(-39.568686955154966)
```

- **Method:** Projects the Sun direction into the tracker frame.

### tracker_rotation

- **In plain words:** Finds a panel turn within its movement limits. You can also reduce shade between rows.

- **Call:** `ricemath_solar::geometry::tracker_rotation`. `T` is `f32` or `f64`.

```rust
pub fn tracker_rotation<T: Float>(
    solar_zenith: T,
    solar_azimuth: T,
    axis_tilt: T,
    axis_azimuth: T,
    max_angle: T,
    gcr: T,
    backtrack: bool,
) -> Result<T, Error>
```

- **Inputs:**

- `solar_zenith`: type `f32` or `f64`; unit degrees from vertical; meaning Sun position; limits [0, 180].
- `solar_azimuth`: type `f32` or `f64`; unit degrees eastward from north; meaning Sun direction; limits [-360, 360].
- `axis_tilt`: type `f32` or `f64`; unit degrees; meaning axis slope above horizontal; limits [0, 90).
- `axis_azimuth`: type `f32` or `f64`; unit degrees eastward from north; meaning direction in which axis rises; limits [-360, 360].
- `max_angle`: type `f32` or `f64`; unit degrees; meaning maximum movement each way; limits (0, 90].
- `gcr`: type `f32` or `f64`; unit dimensionless; meaning row width divided by row spacing; limits (0, 1].
- `backtrack`: type `bool`; unit boolean, no unit; meaning true enables row shade control, false disables it; limits .

- **Result:** `Ok` holds `f32` or `f64`. Rotation in degrees, within ±max_angle.

- **Errors:** The function returns `Err(Error)` in two cases.
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limit in the Inputs table. `name` is the first input that fails. Give a finite value inside the limit.
  - `Error::NoValue { reason }`: the model gives no value. The cause, in the words of the model: an input breaks its stated rule, solar_zenith is at least 90 degrees, or a result is not finite. Change the inputs so that this does not happen.
- **Example:**

```rust
println!(
    "{:?}",
    ricemath_solar::geometry::tracker_rotation(
        40.0_f64,
        100.0,
        0.0,
        180.0,
        60.0,
        0.35,
        true,
    )
);
```

The program prints:

```text
Ok(-39.568686955154966)
```

- **Method:** Applies optional backtracking to the ideal turn, then limits the movement.

### tracker_surface

- **In plain words:** Tells you the slope and direction of a panel after a tracker turns it. Use these angles to calculate light on the panel.

- **Call:** `ricemath_solar::geometry::tracker_surface`. `T` is `f32` or `f64`.

```rust
pub fn tracker_surface<T: Float>(
    rotation: T,
    axis_tilt: T,
    axis_azimuth: T,
) -> Result<(T, T), Error>
```

- **Inputs:**

- `rotation`: type `f32` or `f64`; unit degrees; meaning tracker turn; limits [-180, 180].
- `axis_tilt`: type `f32` or `f64`; unit degrees; meaning axis slope above horizontal; limits [0, 90).
- `axis_azimuth`: type `f32` or `f64`; unit degrees eastward from north; meaning direction in which axis rises; limits [-360, 360].

- **Result:** `Ok` holds `(f32, f32)` or `(f64, f64)`. Pair (tilt, azimuth) in degrees; azimuth [0, 360).

- **Errors:** The function returns `Err(Error)` in two cases.
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limit in the Inputs table. `name` is the first input that fails. Give a finite value inside the limit.
  - `Error::NoValue { reason }`: a calculated result is not finite. Use inputs that are less extreme, so that the result stays finite.
- **Example:**

```rust
println!(
    "{:?}",
    ricemath_solar::geometry::tracker_surface(20.0_f64, 0.0, 180.0)
);
```

The program prints:

```text
Ok((20.0, 270.0))
```

- **Method:** Rotates the panel normal around the tracker axis.

### profile_angle

- **In plain words:** Finds the Sun height in a vertical slice across a panel row. Use it to calculate shade from the row in front.

- **Call:** `ricemath_solar::geometry::profile_angle`. `T` is `f32` or `f64`.

```rust
pub fn profile_angle<T: Float>(
    solar_zenith: T,
    solar_azimuth: T,
    surface_azimuth: T,
) -> Result<T, Error>
```

- **Inputs:**

- `solar_zenith`: type `f32` or `f64`; unit degrees from vertical; meaning Sun position; limits [0, 180].
- `solar_azimuth`: type `f32` or `f64`; unit degrees eastward from north; meaning Sun direction; limits [-360, 360].
- `surface_azimuth`: type `f32` or `f64`; unit degrees eastward from north; meaning surface direction; limits [-360, 360].

- **Result:** `Ok` holds `f32` or `f64`. Profile angle in degrees.

- **Errors:** The function returns `Err(Error)` in two cases.
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limit in the Inputs table. `name` is the first input that fails. Give a finite value inside the limit.
  - `Error::NoValue { reason }`: the model gives no value. The cause, in the words of the model: an input breaks its stated rule, zenith is greater than 90 degrees, or a result is not finite. Change the inputs so that this does not happen.
- **Example:**

```rust
println!(
    "{:?}",
    ricemath_solar::geometry::profile_angle(40.0_f64, 100.0, 180.0)
);
```

The program prints:

```text
Ok(81.70987984943734)
```

- **Method:** Projects the Sun direction onto the vertical plane across the row.

### masking_angle

- **In plain words:** Finds how high the next row blocks the sky from a point on a panel. Use it to estimate lost sky light.

- **Call:** `ricemath_solar::geometry::masking_angle`. `T` is `f32` or `f64`.

```rust
pub fn masking_angle<T: Float>(
    surface_tilt: T,
    gcr: T,
    slant_height: T,
) -> Result<T, Error>
```

- **Inputs:**

- `surface_tilt`: type `f32` or `f64`; unit degrees; meaning row slope; limits [0, 90].
- `gcr`: type `f32` or `f64`; unit dimensionless; meaning row width divided by row spacing; limits (0, 1].
- `slant_height`: type `f32` or `f64`; unit dimensionless; meaning point height along the panel, 0 at bottom and 1 at top; limits [0, 1].

- **Result:** `Ok` holds `f32` or `f64`. Masking angle in degrees.

- **Errors:** The function returns `Err(Error)` in two cases.
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limit in the Inputs table. `name` is the first input that fails. Give a finite value inside the limit.
  - `Error::NoValue { reason }`: a calculated result is not finite. Use inputs that are less extreme, so that the result stays finite.
- **Example:**

```rust
println!(
    "{:?}",
    ricemath_solar::geometry::masking_angle(20.0_f64, 0.4, 1.0)
);
```

The program prints:

```text
Ok(0.0)
```

- **Method:** Uses the line from the panel point to the neighbouring row edge.

### row_shaded_fraction

- **In plain words:** Estimates what part of a panel row is shaded by the row in front. Use it for long rows on flat ground.

- **Call:** `ricemath_solar::geometry::row_shaded_fraction`. `T` is `f32` or `f64`.

```rust
pub fn row_shaded_fraction<T: Float>(
    profile_angle: T,
    surface_tilt: T,
    gcr: T,
) -> Result<T, Error>
```

- **Inputs:**

- `profile_angle`: type `f32` or `f64`; unit degrees; meaning Sun height in the row slice; limits [0, 180].
- `surface_tilt`: type `f32` or `f64`; unit degrees; meaning row slope; limits [0, 90].
- `gcr`: type `f32` or `f64`; unit dimensionless; meaning row width divided by row spacing; limits (0, 1].

- **Result:** `Ok` holds `f32` or `f64`. Shaded fraction, dimensionless, [0, 1].

- **Errors:** The function returns `Err(Error)` in two cases.
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limit in the Inputs table. `name` is the first input that fails. Give a finite value inside the limit.
  - `Error::NoValue { reason }`: the model gives no value. The cause, in the words of the model: an input breaks its stated rule, profile_angle plus surface_tilt is zero or at least 180 degrees, or no front-side light exists. Change the inputs so that this does not happen.
- **Example:**

```rust
println!(
    "{:?}",
    ricemath_solar::geometry::row_shaded_fraction(30.0_f64, 20.0, 0.4)
);
```

The program prints:

```text
Ok(0.0)
```

- **Method:** Intersects the Sun ray with the next row in a vertical slice.

### masked_sky_view_factor

- **In plain words:** Estimates how much sky light remains after another row blocks part of the view. Use it to reduce sky light on a fixed row.

- **Call:** `ricemath_solar::geometry::masked_sky_view_factor`. `T` is `f32` or `f64`.

```rust
pub fn masked_sky_view_factor<T: Float>(
    surface_tilt: T,
    masking_angle: T,
) -> Result<T, Error>
```

- **Inputs:**

- `surface_tilt`: type `f32` or `f64`; unit degrees; meaning row slope; limits [0, 90].
- `masking_angle`: type `f32` or `f64`; unit degrees; meaning obstruction height; limits [0, 90].

- **Result:** `Ok` holds `f32` or `f64`. Sky view factor, dimensionless.

- **Errors:** The function returns `Err(Error)` in two cases.
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limit in the Inputs table. `name` is the first input that fails. Give a finite value inside the limit.
  - `Error::NoValue { reason }`: a calculated result is not finite. Use inputs that are less extreme, so that the result stays finite.
- **Example:**

```rust
println!(
    "{:?}",
    ricemath_solar::geometry::masked_sky_view_factor(20.0_f64, 10.0)
);
```

The program prints:

```text
Ok(0.9330127018922194)
```

- **Method:** Uses the cosine half-angle form for the visible sky.

### haurwitz_ghi

- **In plain words:** Estimates sunlight on level ground when the sky is clear. Use it when only the Sun height is available.

- **Call:** `ricemath_solar::haurwitz_ghi`. `T` is `f32` or `f64`.

```rust
pub fn haurwitz_ghi<T: Float>(zenith: T) -> Result<T, Error>
```

- **Inputs:**

- `zenith`: type `f32` or `f64`; unit degrees from vertical; meaning Sun position; limits [0, 180].

- **Result:** `Ok` holds `f32` or `f64`. GHI in W/m²; zero at zenith at least 90 degrees.

- **Errors:** The function returns `Err(Error)` in two cases.
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limit in the Inputs table. `name` is the first input that fails. Give a finite value inside the limit.
  - `Error::NoValue { reason }`: a calculated result is not finite. Use inputs that are less extreme, so that the result stays finite.
- **Example:**

```rust
println!("{:?}", ricemath_solar::haurwitz_ghi(40.0_f64));
```

The program prints:

```text
Ok(778.7666893443626)
```

- **Method:** Uses the Haurwitz clear-sky model.

### ineichen_perez

- **In plain words:** Estimates direct and scattered sunlight under a clear sky. Use it when you know the site height and air clarity.

- **Call:** `ricemath_solar::ineichen_perez`. `T` is `f32` or `f64`.

```rust
pub fn ineichen_perez<T: Float>(
    zenith: T,
    air_mass: T,
    linke_turbidity: T,
    altitude: T,
    dni_extra: T,
) -> Result<Components<T>, Error>
```

- **Inputs:**

- `zenith`: type `f32` or `f64`; unit degrees from vertical; meaning Sun position; limits [0, 180].
- `air_mass`: type `f32` or `f64`; unit dimensionless; meaning pressure-corrected air mass; limits greater than 0.
- `linke_turbidity`: type `f32` or `f64`; unit dimensionless; meaning air weakening factor; limits at least 1.
- `altitude`: type `f32` or `f64`; unit m above sea level; meaning site height; limits [-1000, 10000].
- `dni_extra`: type `f32` or `f64`; unit W/m²; meaning direct sunlight outside the atmosphere; limits greater than 0.

- **Result:** `Ok` holds `Components<f32>` or `Components<f64>`. `Components` with ghi, dni and dhi in W/m²; all zero at zenith at least 90 degrees.

  `Components<T>` holds three irradiances in W/m². GHI is global horizontal, DNI is direct normal, DHI is diffuse horizontal.

| Field | Unit |
|---|---|
| `ghi` | W/m² |
| `dni` | W/m² |
| `dhi` | W/m² |

- **Errors:** The function returns `Err(Error)` in two cases.
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limit in the Inputs table. `name` is the first input that fails. Give a finite value inside the limit.
  - `Error::NoValue { reason }`: a calculated result is not finite. Use inputs that are less extreme, so that the result stays finite.
- **Example:**

```rust
println!(
    "{:?}",
    ricemath_solar::ineichen_perez(40.0_f64, 1.3, 3.0, 0.0, 1361.0)
);
```

The program prints:

```text
Ok(Components { ghi: 778.1866046413165, dni: 890.7149177958268, dhi: 95.85939146064618 })
```

- **Method:** Uses Ineichen and Perez without the Perez enhancement factor.

### clearness_index

- **In plain words:** Compares sunlight on level ground with sunlight before it enters the air. Use it to estimate the share of scattered light.

- **Call:** `ricemath_solar::clearness_index`. `T` is `f32` or `f64`.

```rust
pub fn clearness_index<T: Float>(
    ghi: T,
    zenith: T,
    dni_extra: T,
) -> Result<T, Error>
```

- **Inputs:**

- `ghi`: type `f32` or `f64`; unit W/m²; meaning all sunlight on a horizontal surface; limits at least 0.
- `zenith`: type `f32` or `f64`; unit degrees from vertical; meaning Sun position; limits [0, 180].
- `dni_extra`: type `f32` or `f64`; unit W/m²; meaning direct sunlight outside the atmosphere; limits greater than 0.

- **Result:** `Ok` holds `f32` or `f64`. Clearness index, dimensionless, capped at 1.

- **Errors:** The function returns `Err(Error)` in two cases.
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limit in the Inputs table. `name` is the first input that fails. Give a finite value inside the limit.
  - `Error::NoValue { reason }`: a calculated result is not finite. Use inputs that are less extreme, so that the result stays finite.
- **Example:**

```rust
println!(
    "{:?}",
    ricemath_solar::clearness_index(600.0_f64, 40.0, 1361.0)
);
```

The program prints:

```text
Ok(0.5754918248342153)
```

- **Method:** Uses a zenith cosine floor of 0.065 and caps the ratio.

### erbs_diffuse_fraction

- **In plain words:** Estimates the share of sunlight that comes from the sky rather than straight from the Sun. Use it with an existing clearness index and the Erbs model.

- **Call:** `ricemath_solar::erbs_diffuse_fraction`. `T` is `f32` or `f64`.

```rust
pub fn erbs_diffuse_fraction<T: Float>(
    clearness_index: T,
) -> Result<T, Error>
```

- **Inputs:**

- `clearness_index`: type `f32` or `f64`; unit dimensionless; meaning sunlight fraction relative to outside the atmosphere; limits [0, 1].

- **Result:** `Ok` holds `f32` or `f64`. Diffuse fraction, dimensionless.

- **Errors:** The function returns `Err(Error)` in two cases.
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limit in the Inputs table. `name` is the first input that fails. Give a finite value inside the limit.
  - `Error::NoValue { reason }`: a calculated result is not finite. Use inputs that are less extreme, so that the result stays finite.
- **Example:**

```rust
println!("{:?}", ricemath_solar::erbs_diffuse_fraction(0.5_f64));
```

The program prints:

```text
Ok(0.6591499999999997)
```

- **Method:** Uses the Erbs diffuse-fraction fit.

### erbs

- **In plain words:** Splits measured sunlight on level ground into direct and scattered parts. Use it when you have total sunlight but need both parts with the Erbs model.

- **Call:** `ricemath_solar::erbs`. `T` is `f32` or `f64`.

```rust
pub fn erbs<T: Float>(
    ghi: T,
    zenith: T,
    dni_extra: T,
) -> Result<Components<T>, Error>
```

- **Inputs:**

- `ghi`: type `f32` or `f64`; unit W/m²; meaning all sunlight on a horizontal surface; limits at least 0.
- `zenith`: type `f32` or `f64`; unit degrees from vertical; meaning Sun position; limits [0, 180].
- `dni_extra`: type `f32` or `f64`; unit W/m²; meaning direct sunlight outside the atmosphere; limits greater than 0.

- **Result:** `Ok` holds `Components<f32>` or `Components<f64>`. `Components` with ghi, dni and dhi in the input irradiance unit; at zenith at least 87 degrees dni is zero and dhi equals ghi.

- **Errors:** The function returns `Err(Error)` in two cases.
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limit in the Inputs table. `name` is the first input that fails. Give a finite value inside the limit.
  - `Error::NoValue { reason }`: a calculated result is not finite. Use inputs that are less extreme, so that the result stays finite.
- **Example:**

```rust
println!("{:?}", ricemath_solar::erbs(600.0_f64, 40.0, 1361.0));
```

The program prints:

```text
Ok(Components { ghi: 600.0, dni: 396.32421462614025, dhi: 296.3980377121521 })
```

- **Method:** Applies the Erbs diffuse fraction and the 87-degree direct-light cutoff.

### boland_diffuse_fraction

- **In plain words:** Estimates the share of sunlight that comes from the sky rather than straight from the Sun. Use it with an existing clearness index and the Boland model.

- **Call:** `ricemath_solar::decomposition::boland_diffuse_fraction`. `T` is `f32` or `f64`.

```rust
pub fn boland_diffuse_fraction<T: Float>(
    clearness_index: T,
    a: T,
    b: T,
) -> Result<T, Error>
```

- **Inputs:**

- `clearness_index`: type `f32` or `f64`; unit dimensionless; meaning sunlight fraction relative to outside the atmosphere; limits [0, 1].
- `a`: type `f32` or `f64`; unit dimensionless; meaning model fit coefficient; limits any finite value.
- `b`: type `f32` or `f64`; unit dimensionless; meaning model fit coefficient; limits any finite value.

- **Result:** `Ok` holds `f32` or `f64`. Diffuse fraction, dimensionless.

- **Errors:** The function returns `Err(Error)` in two cases.
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limit in the Inputs table. `name` is the first input that fails. Give a finite value inside the limit.
  - `Error::NoValue { reason }`: a calculated result is not finite. Use inputs that are less extreme, so that the result stays finite.
- **Example:**

```rust
println!(
    "{:?}",
    ricemath_solar::decomposition::boland_diffuse_fraction(
        0.5_f64,
        8.6,
        0.6,
    )
);
```

The program prints:

```text
Ok(0.7026606543447315)
```

- **Method:** Uses the Boland diffuse-fraction fit.

### boland

- **In plain words:** Splits measured sunlight on level ground into direct and scattered parts. Use it when you have total sunlight but need both parts with the Boland model.

- **Call:** `ricemath_solar::decomposition::boland`. `T` is `f32` or `f64`.

```rust
pub fn boland<T: Float>(
    ghi: T,
    zenith: T,
    dni_extra: T,
    a: T,
    b: T,
) -> Result<Components<T>, Error>
```

- **Inputs:**

- `ghi`: type `f32` or `f64`; unit W/m²; meaning all sunlight on a horizontal surface; limits at least 0.
- `zenith`: type `f32` or `f64`; unit degrees from vertical; meaning Sun position; limits [0, 180].
- `dni_extra`: type `f32` or `f64`; unit W/m²; meaning direct sunlight outside the atmosphere; limits greater than 0.
- `a`: type `f32` or `f64`; unit dimensionless; meaning model fit coefficient; limits any finite value.
- `b`: type `f32` or `f64`; unit dimensionless; meaning model fit coefficient; limits any finite value.

- **Result:** `Ok` holds `Components<f32>` or `Components<f64>`. `Components` with ghi, dni and dhi in the input irradiance unit; at zenith at least 87 degrees dni is zero and dhi equals ghi.

- **Errors:** The function returns `Err(Error)` in two cases.
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limit in the Inputs table. `name` is the first input that fails. Give a finite value inside the limit.
  - `Error::NoValue { reason }`: a calculated result is not finite. Use inputs that are less extreme, so that the result stays finite.
- **Example:**

```rust
println!(
    "{:?}",
    ricemath_solar::decomposition::boland(
        600.0_f64,
        40.0,
        1361.0,
        8.6,
        0.6,
    )
);
```

The program prints:

```text
Ok(Components { ghi: 600.0, dni: 350.5031332096606, dhi: 331.4990225089486 })
```

- **Method:** Applies the Boland diffuse fraction and the 87-degree direct-light cutoff.

### orgill_hollands_diffuse_fraction

- **In plain words:** Estimates the share of sunlight that comes from the sky rather than straight from the Sun. Use it with an existing clearness index and the Orgill and Hollands model.

- **Call:** `ricemath_solar::decomposition::orgill_hollands_diffuse_fraction`. `T` is `f32` or `f64`.

```rust
pub fn orgill_hollands_diffuse_fraction<T: Float>(
    clearness_index: T,
) -> Result<T, Error>
```

- **Inputs:**

- `clearness_index`: type `f32` or `f64`; unit dimensionless; meaning sunlight fraction relative to outside the atmosphere; limits [0, 1].

- **Result:** `Ok` holds `f32` or `f64`. Diffuse fraction, dimensionless.

- **Errors:** The function returns `Err(Error)` in two cases.
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limit in the Inputs table. `name` is the first input that fails. Give a finite value inside the limit.
  - `Error::NoValue { reason }`: a calculated result is not finite. Use inputs that are less extreme, so that the result stays finite.
- **Example:**

```rust
println!(
    "{:?}",
    ricemath_solar::decomposition::orgill_hollands_diffuse_fraction(
        0.5_f64,
    )
);
```

The program prints:

```text
Ok(0.6369999999999999)
```

- **Method:** Uses the Orgill and Hollands diffuse-fraction fit.

### orgill_hollands

- **In plain words:** Splits measured sunlight on level ground into direct and scattered parts. Use it when you have total sunlight but need both parts with the Orgill and Hollands model.

- **Call:** `ricemath_solar::decomposition::orgill_hollands`. `T` is `f32` or `f64`.

```rust
pub fn orgill_hollands<T: Float>(
    ghi: T,
    zenith: T,
    dni_extra: T,
) -> Result<Components<T>, Error>
```

- **Inputs:**

- `ghi`: type `f32` or `f64`; unit W/m²; meaning all sunlight on a horizontal surface; limits at least 0.
- `zenith`: type `f32` or `f64`; unit degrees from vertical; meaning Sun position; limits [0, 180].
- `dni_extra`: type `f32` or `f64`; unit W/m²; meaning direct sunlight outside the atmosphere; limits greater than 0.

- **Result:** `Ok` holds `Components<f32>` or `Components<f64>`. `Components` with ghi, dni and dhi in the input irradiance unit; at zenith at least 87 degrees dni is zero and dhi equals ghi.

- **Errors:** The function returns `Err(Error)` in two cases.
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limit in the Inputs table. `name` is the first input that fails. Give a finite value inside the limit.
  - `Error::NoValue { reason }`: a calculated result is not finite. Use inputs that are less extreme, so that the result stays finite.
- **Example:**

```rust
println!(
    "{:?}",
    ricemath_solar::decomposition::orgill_hollands(
        600.0_f64,
        40.0,
        1361.0,
    )
);
```

The program prints:

```text
Ok(Components { ghi: 600.0, dni: 393.114234196203, dhi: 298.8570253830262 })
```

- **Method:** Applies the Orgill and Hollands diffuse fraction and the 87-degree direct-light cutoff.

### airmass_kasten1966

- **In plain words:** Estimates how much air the sunlight crosses compared with a Sun straight overhead. Use it as the air mass input of the DISC model.

- **Call:** `ricemath_solar::decomposition::airmass_kasten1966`. `T` is `f32` or `f64`.

```rust
pub fn airmass_kasten1966<T: Float>(zenith: T) -> Result<T, Error>
```

- **Inputs:**

- `zenith`: type `f32` or `f64`; unit degrees from vertical; meaning Sun position; limits [0, 90).

- **Result:** `Ok` holds `f32` or `f64`. Relative air mass, dimensionless, at least 1.

- **Errors:** The function returns `Err(Error)` in two cases.
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limit in the Inputs table. `name` is the first input that fails. Give a finite value inside the limit.
  - `Error::NoValue { reason }`: a calculated result is not finite. Use inputs that are less extreme, so that the result stays finite.
- **Example:**

```rust
println!(
    "{:?}",
    ricemath_solar::decomposition::airmass_kasten1966(0.0_f64)
);
```

The program prints:

```text
Ok(0.9994939325912029)
```

- **Method:** Computes 1 / (cos z + 0.15 (93.885 - z)^-1.253), z in degrees (Maxwell 1987).

### disc_kn

- **In plain words:** Gives the share of outside-air direct sunlight that reaches the ground in the DISC model. Use it when you already have the clearness index and the air mass.

- **Call:** `ricemath_solar::decomposition::disc_kn`. `T` is `f32` or `f64`.

```rust
pub fn disc_kn<T: Float>(kt: T, airmass: T) -> Result<T, Error>
```

- **Inputs:**

- `kt`: type `f32` or `f64`; unit dimensionless; meaning clearness index GHI / (I0n cos Z); limits [0, 1].
- `airmass`: type `f32` or `f64`; unit dimensionless; meaning absolute air mass; limits greater than 0 (values above 12 are set to 12).

- **Result:** `Ok` holds `f32` or `f64`. Direct beam transmittance `Kn`, dimensionless, at least 0.

- **Errors:** The function returns `Err(Error)` in two cases.
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limit in the Inputs table. `name` is the first input that fails. Give a finite value inside the limit.
  - `Error::NoValue { reason }`: a calculated result is not finite. Use inputs that are less extreme, so that the result stays finite.
- **Example:**

```rust
println!(
    "{:?}",
    ricemath_solar::decomposition::disc_kn(0.5_f64, 1.5)
);
```

The program prints:

```text
Ok(0.1604753327281676)
```

- **Method:** Kn = Knc - dKn, equations (3-3) and (3-8) to (3-17) of Maxwell 1987. The first constant of Knc is 0.866: the scanned report prints 0.886, struck out by hand and written as 0.866.

### disc

- **In plain words:** Splits measured sunlight on level ground into its direct beam part with the DISC model. Use it with hourly data when you want direct normal irradiance.

- **Call:** `ricemath_solar::decomposition::disc`. `T` is `f32` or `f64`.

```rust
pub fn disc<T: Float>(
    ghi: T,
    zenith: T,
    i0_normal: T,
    airmass_absolute: T,
) -> Result<T, Error>
```

- **Inputs:**

- `ghi`: type `f32` or `f64`; unit W/m²; meaning all sunlight on a horizontal surface; limits at least 0.
- `zenith`: type `f32` or `f64`; unit degrees from vertical; meaning Sun position; limits [0, 90).
- `i0_normal`: type `f32` or `f64`; unit W/m²; meaning direct sunlight outside the atmosphere on a surface facing the Sun; limits greater than 0.
- `airmass_absolute`: type `f32` or `f64`; unit dimensionless; meaning absolute air mass; limits greater than 0 (values above 12 are set to 12).

- **Result:** `Ok` holds `f32` or `f64`. Direct normal irradiance in W/m², at least 0; zero when `ghi` is zero.

- **Errors:** The function returns `Err(Error)` in two cases.
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limit in the Inputs table. `name` is the first input that fails. Give a finite value inside the limit.
  - `Error::NoValue { reason }`: a calculated result is not finite. Use inputs that are less extreme, so that the result stays finite.
- **Example:**

```rust
println!(
    "{:?}",
    ricemath_solar::decomposition::disc(
        600.0_f64,
        40.0,
        1361.0,
        1.3,
    )
);
```

The program prints:

```text
Ok(333.365122669632)
```

- **Method:** In = I0n Kn with Kt = GHI / (I0n cos Z) capped at 1.

### closure_dni

- **In plain words:** Finds direct sunlight when total and scattered sunlight are known. Use it to fill a missing measurement.

- **Call:** `ricemath_solar::decomposition::closure_dni`. `T` is `f32` or `f64`.

```rust
pub fn closure_dni<T: Float>(
    ghi: T,
    dhi: T,
    zenith: T,
) -> Result<T, Error>
```

- **Inputs:**

- `ghi`: type `f32` or `f64`; unit W/m²; meaning all sunlight on a horizontal surface; limits at least 0.
- `dhi`: type `f32` or `f64`; unit W/m²; meaning scattered horizontal sunlight; limits [0, ghi].
- `zenith`: type `f32` or `f64`; unit degrees from vertical; meaning Sun position; limits [0, 180].

- **Result:** `Ok` holds `f32` or `f64`. DNI in the input irradiance unit.

- **Errors:** The function returns `Err(Error)` in two cases.
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limit in the Inputs table. `name` is the first input that fails. Give a finite value inside the limit.
  - `Error::NoValue { reason }`: the model gives no value. The cause, in the words of the model: an input breaks its stated rule, zenith is at least 90 degrees, or the result is not finite. Change the inputs so that this does not happen.
- **Example:**

```rust
println!(
    "{:?}",
    ricemath_solar::decomposition::closure_dni(600.0_f64, 150.0, 40.0)
);
```

The program prints:

```text
Ok(587.4332801995254)
```

- **Method:** Solves the horizontal light balance for direct normal light.

### closure_ghi

- **In plain words:** Finds total sunlight on level ground from direct and scattered light. Use it to combine the two measured parts.

- **Call:** `ricemath_solar::decomposition::closure_ghi`. `T` is `f32` or `f64`.

```rust
pub fn closure_ghi<T: Float>(
    dni: T,
    dhi: T,
    zenith: T,
) -> Result<T, Error>
```

- **Inputs:**

- `dni`: type `f32` or `f64`; unit W/m²; meaning direct sunlight on a surface facing the Sun; limits at least 0.
- `dhi`: type `f32` or `f64`; unit W/m²; meaning scattered sunlight on a horizontal surface; limits at least 0.
- `zenith`: type `f32` or `f64`; unit degrees from vertical; meaning Sun position; limits [0, 180].

- **Result:** `Ok` holds `f32` or `f64`. GHI in the input irradiance unit.

- **Errors:** The function returns `Err(Error)` in two cases.
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limit in the Inputs table. `name` is the first input that fails. Give a finite value inside the limit.
  - `Error::NoValue { reason }`: a calculated result is not finite. Use inputs that are less extreme, so that the result stays finite.
- **Example:**

```rust
println!(
    "{:?}",
    ricemath_solar::decomposition::closure_ghi(500.0_f64, 150.0, 40.0)
);
```

The program prints:

```text
Ok(533.022221559489)
```

- **Method:** Adds scattered light to the nonnegative horizontal projection of direct light.

### closure_dhi

- **In plain words:** Finds scattered sunlight when total and direct sunlight are known. Use it to fill a missing measurement.

- **Call:** `ricemath_solar::decomposition::closure_dhi`. `T` is `f32` or `f64`.

```rust
pub fn closure_dhi<T: Float>(
    ghi: T,
    dni: T,
    zenith: T,
) -> Result<T, Error>
```

- **Inputs:**

- `ghi`: type `f32` or `f64`; unit W/m²; meaning all sunlight on a horizontal surface; limits at least 0.
- `dni`: type `f32` or `f64`; unit W/m²; meaning direct sunlight on a surface facing the Sun; limits at least 0.
- `zenith`: type `f32` or `f64`; unit degrees from vertical; meaning Sun position; limits [0, 180].

- **Result:** `Ok` holds `f32` or `f64`. DHI in the input irradiance unit.

- **Errors:** The function returns `Err(Error)` in two cases.
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limit in the Inputs table. `name` is the first input that fails. Give a finite value inside the limit.
  - `Error::NoValue { reason }`: the model gives no value. The cause, in the words of the model: an input breaks its stated rule, the calculated scattered light is negative, or the result is not finite. Change the inputs so that this does not happen.
- **Example:**

```rust
println!(
    "{:?}",
    ricemath_solar::decomposition::closure_dhi(600.0_f64, 500.0, 40.0)
);
```

The program prints:

```text
Ok(216.97777844051097)
```

- **Method:** Subtracts the nonnegative horizontal projection of direct light from total light.

### clearsky_index

- **In plain words:** Compares measured sunlight with a clear-sky estimate. Use it to see how much clouds reduce sunlight.

- **Call:** `ricemath_solar::decomposition::clearsky_index`. `T` is `f32` or `f64`.

```rust
pub fn clearsky_index<T: Float>(
    ghi: T,
    clearsky_ghi: T,
    max_index: T,
) -> Result<T, Error>
```

- **Inputs:**

- `ghi`: type `f32` or `f64`; unit W/m²; meaning all sunlight on a horizontal surface; limits at least 0.
- `clearsky_ghi`: type `f32` or `f64`; unit W/m²; meaning modelled clear-sky horizontal sunlight; limits at least 0.
- `max_index`: type `f32` or `f64`; unit dimensionless; meaning upper limit for the returned ratio; limits greater than 0.

- **Result:** `Ok` holds `f32` or `f64`. Dimensionless ratio capped at max_index; zero if clearsky_ghi is zero.

- **Errors:** The function returns `Err(Error)` in two cases.
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limit in the Inputs table. `name` is the first input that fails. Give a finite value inside the limit.
  - `Error::NoValue { reason }`: a calculated result is not finite. Use inputs that are less extreme, so that the result stays finite.
- **Example:**

```rust
println!(
    "{:?}",
    ricemath_solar::decomposition::clearsky_index(500.0_f64, 800.0, 2.0)
);
```

The program prints:

```text
Ok(0.625)
```

- **Method:** Divides measured GHI by clear-sky GHI and caps the ratio.

### isotropic_sky_diffuse

- **In plain words:** Estimates scattered sky light on a sloped panel. Use it when you assume the sky is equally bright in every direction.

- **Call:** `ricemath_solar::isotropic_sky_diffuse`. `T` is `f32` or `f64`.

```rust
pub fn isotropic_sky_diffuse<T: Float>(
    surface_tilt: T,
    dhi: T,
) -> Result<T, Error>
```

- **Inputs:**

- `surface_tilt`: type `f32` or `f64`; unit degrees; meaning surface slope; limits [0, 180].
- `dhi`: type `f32` or `f64`; unit W/m²; meaning scattered sunlight on a horizontal surface; limits at least 0.

- **Result:** `Ok` holds `f32` or `f64`. Sky diffuse irradiance on the panel, in the input irradiance unit.

- **Errors:** The function returns `Err(Error)` in two cases.
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limit in the Inputs table. `name` is the first input that fails. Give a finite value inside the limit.
  - `Error::NoValue { reason }`: a calculated result is not finite. Use inputs that are less extreme, so that the result stays finite.
- **Example:**

```rust
println!(
    "{:?}",
    ricemath_solar::isotropic_sky_diffuse(30.0_f64, 150.0)
);
```

The program prints:

```text
Ok(139.9519052838329)
```

- **Method:** Uses the visible-sky share of a uniformly bright sky.

### ground_diffuse

- **In plain words:** Estimates light that reflects from the ground onto a panel. Add it to the direct and sky light on the panel.

- **Call:** `ricemath_solar::ground_diffuse`. `T` is `f32` or `f64`.

```rust
pub fn ground_diffuse<T: Float>(
    surface_tilt: T,
    ghi: T,
    albedo: T,
) -> Result<T, Error>
```

- **Inputs:**

- `surface_tilt`: type `f32` or `f64`; unit degrees; meaning surface slope; limits [0, 180].
- `ghi`: type `f32` or `f64`; unit W/m²; meaning all sunlight on a horizontal surface; limits at least 0.
- `albedo`: type `f32` or `f64`; unit dimensionless; meaning fraction reflected by the ground; limits [0, 1].

- **Result:** `Ok` holds `f32` or `f64`. Ground-reflected irradiance on the panel, in the input irradiance unit.

- **Errors:** The function returns `Err(Error)` in two cases.
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limit in the Inputs table. `name` is the first input that fails. Give a finite value inside the limit.
  - `Error::NoValue { reason }`: a calculated result is not finite. Use inputs that are less extreme, so that the result stays finite.
- **Example:**

```rust
println!("{:?}", ricemath_solar::ground_diffuse(30.0_f64, 600.0, 0.2));
```

The program prints:

```text
Ok(8.03847577293368)
```

- **Method:** Uses ground reflection and the surface view of the ground.

### beam_component

- **In plain words:** Finds direct sunlight power on a panel with a given slope and direction. Use it to account for light that strikes at an angle.

- **Call:** `ricemath_solar::beam_component`. `T` is `f32` or `f64`.

```rust
pub fn beam_component<T: Float>(
    surface_tilt: T,
    surface_azimuth: T,
    solar_zenith: T,
    solar_azimuth: T,
    dni: T,
) -> Result<T, Error>
```

- **Inputs:**

- `surface_tilt`: type `f32` or `f64`; unit degrees; meaning surface slope; limits [0, 180].
- `surface_azimuth`: type `f32` or `f64`; unit degrees eastward from north; meaning surface direction; limits [-360, 360].
- `solar_zenith`: type `f32` or `f64`; unit degrees from vertical; meaning Sun position; limits [0, 180].
- `solar_azimuth`: type `f32` or `f64`; unit degrees eastward from north; meaning Sun direction; limits [-360, 360].
- `dni`: type `f32` or `f64`; unit W/m²; meaning direct sunlight on a surface facing the Sun; limits at least 0.

- **Result:** `Ok` holds `f32` or `f64`. Beam irradiance on the panel, in the input irradiance unit; zero for light from behind.

- **Errors:** The function returns `Err(Error)` in two cases.
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limit in the Inputs table. `name` is the first input that fails. Give a finite value inside the limit.
  - `Error::NoValue { reason }`: a calculated result is not finite. Use inputs that are less extreme, so that the result stays finite.
- **Example:**

```rust
println!(
    "{:?}",
    ricemath_solar::beam_component(30.0_f64, 180.0, 40.0, 170.0, 700.0)
);
```

The program prints:

```text
Ok(685.9475412640779)
```

- **Method:** Projects direct normal light onto the front of the panel.

### hay_davies_sky_diffuse

- **In plain words:** Estimates scattered sky light on a sloped panel with extra brightness around the Sun. Use it as the Hay and Davies alternative to a uniformly bright sky.

- **Call:** `ricemath_solar::hay_davies_sky_diffuse`. `T` is `f32` or `f64`.

```rust
pub fn hay_davies_sky_diffuse<T: Float>(
    surface_tilt: T,
    surface_azimuth: T,
    solar_zenith: T,
    solar_azimuth: T,
    dni: T,
    dhi: T,
    dni_extra: T,
) -> Result<T, Error>
```

- **Inputs:**

- `surface_tilt`: type `f32` or `f64`; unit degrees; meaning surface slope; limits [0, 180].
- `surface_azimuth`: type `f32` or `f64`; unit degrees eastward from north; meaning surface direction; limits [-360, 360].
- `solar_zenith`: type `f32` or `f64`; unit degrees from vertical; meaning Sun position; limits [0, 180].
- `solar_azimuth`: type `f32` or `f64`; unit degrees eastward from north; meaning Sun direction; limits [-360, 360].
- `dni`: type `f32` or `f64`; unit W/m²; meaning direct sunlight on a surface facing the Sun; limits at least 0.
- `dhi`: type `f32` or `f64`; unit W/m²; meaning scattered sunlight on a horizontal surface; limits at least 0.
- `dni_extra`: type `f32` or `f64`; unit W/m²; meaning direct sunlight outside the atmosphere; limits greater than 0.

- **Result:** `Ok` holds `f32` or `f64`. Sky diffuse irradiance on the panel, in the input irradiance unit.

- **Errors:** The function returns `Err(Error)` in two cases.
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limit in the Inputs table. `name` is the first input that fails. Give a finite value inside the limit.
  - `Error::NoValue { reason }`: a calculated result is not finite. Use inputs that are less extreme, so that the result stays finite.
- **Example:**

```rust
println!(
    "{:?}",
    ricemath_solar::hay_davies_sky_diffuse(
        30.0_f64,
        180.0,
        40.0,
        170.0,
        700.0,
        150.0,
        1361.0,
    )
);
```

The program prints:

```text
Ok(166.6600642633841)
```

- **Method:** Uses the Hay and Davies sky-light model.

### reindl_sky_diffuse

- **In plain words:** Estimates scattered sky light on a sloped panel with extra brightness near the Sun and horizon. Use it as the Reindl alternative to a uniformly bright sky.

- **Call:** `ricemath_solar::transposition::reindl_sky_diffuse`. `T` is `f32` or `f64`.

```rust
pub fn reindl_sky_diffuse<T: Float>(
    surface_tilt: T,
    surface_azimuth: T,
    solar_zenith: T,
    solar_azimuth: T,
    dni: T,
    ghi: T,
    dhi: T,
    dni_extra: T,
) -> Result<T, Error>
```

- **Inputs:**

- `surface_tilt`: type `f32` or `f64`; unit degrees; meaning surface slope; limits [0, 180].
- `surface_azimuth`: type `f32` or `f64`; unit degrees eastward from north; meaning surface direction; limits [-360, 360].
- `solar_zenith`: type `f32` or `f64`; unit degrees from vertical; meaning Sun position; limits [0, 180].
- `solar_azimuth`: type `f32` or `f64`; unit degrees eastward from north; meaning Sun direction; limits [-360, 360].
- `dni`: type `f32` or `f64`; unit W/m²; meaning direct sunlight on a surface facing the Sun; limits at least 0.
- `ghi`: type `f32` or `f64`; unit W/m²; meaning all sunlight on a horizontal surface; limits at least 0.
- `dhi`: type `f32` or `f64`; unit W/m²; meaning scattered sunlight on a horizontal surface; limits at least 0.
- `dni_extra`: type `f32` or `f64`; unit W/m²; meaning direct sunlight outside the atmosphere; limits greater than 0.

- **Result:** `Ok` holds `f32` or `f64`. Sky diffuse irradiance on the panel, in the input irradiance unit.

- **Errors:** The function returns `Err(Error)` in two cases.
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limit in the Inputs table. `name` is the first input that fails. Give a finite value inside the limit.
  - `Error::NoValue { reason }`: a calculated result is not finite. Use inputs that are less extreme, so that the result stays finite.
- **Example:**

```rust
println!(
    "{:?}",
    ricemath_solar::transposition::reindl_sky_diffuse(
        30.0_f64,
        180.0,
        40.0,
        170.0,
        700.0,
        600.0,
        150.0,
        1361.0,
    )
);
```

The program prints:

```text
Ok(167.774131030579)
```

- **Method:** Uses the Reindl sky-light model.

### perez_sky_diffuse

- **In plain words:** Estimates scattered sky light on a sloped panel with the Perez 1990 model. Use it when you want the model that most solar energy programs use as the standard.

- **Call:** `ricemath_solar::transposition::perez_sky_diffuse`. `T` is `f32` or `f64`.

```rust
pub fn perez_sky_diffuse<T: Float>(
    surface_tilt: T,
    surface_azimuth: T,
    solar_zenith: T,
    solar_azimuth: T,
    dni: T,
    dhi: T,
    dni_extra: T,
    airmass_absolute: T,
) -> Result<T, Error>
```

- **Inputs:**

- `surface_tilt`: type `f32` or `f64`; unit degrees; meaning surface slope; limits [0, 180].
- `surface_azimuth`: type `f32` or `f64`; unit degrees eastward from north; meaning surface direction; limits [-360, 360].
- `solar_zenith`: type `f32` or `f64`; unit degrees from vertical; meaning Sun position; limits [0, 180].
- `solar_azimuth`: type `f32` or `f64`; unit degrees eastward from north; meaning Sun direction; limits [-360, 360].
- `dni`: type `f32` or `f64`; unit W/m²; meaning direct sunlight on a surface facing the Sun; limits at least 0.
- `dhi`: type `f32` or `f64`; unit W/m²; meaning scattered sunlight on a horizontal surface; limits at least 0.
- `dni_extra`: type `f32` or `f64`; unit W/m²; meaning direct sunlight outside the atmosphere; limits greater than 0.
- `airmass_absolute`: type `f32` or `f64`; no unit; meaning air mass corrected for pressure; limits at least 0.

- **Result:** `Ok` holds `f32` or `f64`. Sky diffuse irradiance on the panel, in W/m². A sum below 0 gives 0, and a DHI of 0 gives 0. The result jumps where the sky clearness crosses a bin bound.

- **Errors:** The function returns `Err(Error)` in two cases.
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limit in the Inputs table. `name` is the first input that fails. Give a finite value inside the limit.
  - `Error::NoValue { reason }`: a calculated result is not finite. Use inputs that are less extreme, so that the result stays finite.
- **Example:**

```rust
println!(
    "{:?}",
    ricemath_solar::transposition::perez_sky_diffuse(
        30.0_f64,
        180.0,
        40.0,
        170.0,
        800.0,
        150.0,
        1361.0,
        1.3,
    )
);
```

The program prints:

```text
Ok(184.62559165116593)
```

- **Method:** Uses the Perez 1990 sky-light model (Sandia PV Performance Modeling Collaborative page "Perez Sky Diffuse Model").

### perez_components

- **In plain words:** Gives the three parts of the Perez sky light on a sloped panel: even, around the Sun and at the horizon.

- **Call:** `ricemath_solar::transposition::perez_components`. `T` is `f32` or `f64`.

```rust
pub fn perez_components<T: Float>(
    surface_tilt: T,
    surface_azimuth: T,
    solar_zenith: T,
    solar_azimuth: T,
    dni: T,
    dhi: T,
    dni_extra: T,
    airmass_absolute: T,
) -> Result<PerezComponents<T>, Error>
```

- **Inputs:**

- `surface_tilt`: type `f32` or `f64`; unit degrees; meaning surface slope; limits [0, 180].
- `surface_azimuth`: type `f32` or `f64`; unit degrees eastward from north; meaning surface direction; limits [-360, 360].
- `solar_zenith`: type `f32` or `f64`; unit degrees from vertical; meaning Sun position; limits [0, 180].
- `solar_azimuth`: type `f32` or `f64`; unit degrees eastward from north; meaning Sun direction; limits [-360, 360].
- `dni`: type `f32` or `f64`; unit W/m²; meaning direct sunlight on a surface facing the Sun; limits at least 0.
- `dhi`: type `f32` or `f64`; unit W/m²; meaning scattered sunlight on a horizontal surface; limits at least 0.
- `dni_extra`: type `f32` or `f64`; unit W/m²; meaning direct sunlight outside the atmosphere; limits greater than 0.
- `airmass_absolute`: type `f32` or `f64`; no unit; meaning air mass corrected for pressure; limits at least 0.

- **Result:** `Ok` holds a `PerezComponents` with the fields `isotropic`, `circumsolar` and `horizon`, in W/m². The parts are not clamped.

- **Errors:** The function returns `Err(Error)` in two cases.
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limit in the Inputs table. `name` is the first input that fails. Give a finite value inside the limit.
  - `Error::NoValue { reason }`: a calculated result is not finite. Use inputs that are less extreme, so that the result stays finite.
- **Example:**

```rust
println!(
    "{:?}",
    ricemath_solar::transposition::perez_components(
        30.0_f64,
        180.0,
        40.0,
        170.0,
        800.0,
        150.0,
        1361.0,
        1.3,
    )
);
```

The program prints:

```text
Ok(PerezComponents { isotropic: 58.7619541278988, circumsolar: 111.31498217424462, horizon: 14.548655349022505 })
```

- **Method:** Uses the Perez 1990 sky-light model.

### klucher_sky_diffuse

- **In plain words:** Estimates scattered sky light on a sloped panel with uneven sky brightness. Use it as the Klucher alternative to a uniformly bright sky.

- **Call:** `ricemath_solar::transposition::klucher_sky_diffuse`. `T` is `f32` or `f64`.

```rust
pub fn klucher_sky_diffuse<T: Float>(
    surface_tilt: T,
    surface_azimuth: T,
    solar_zenith: T,
    solar_azimuth: T,
    ghi: T,
    dhi: T,
) -> Result<T, Error>
```

- **Inputs:**

- `surface_tilt`: type `f32` or `f64`; unit degrees; meaning surface slope; limits [0, 180].
- `surface_azimuth`: type `f32` or `f64`; unit degrees eastward from north; meaning surface direction; limits [-360, 360].
- `solar_zenith`: type `f32` or `f64`; unit degrees from vertical; meaning Sun position; limits [0, 180].
- `solar_azimuth`: type `f32` or `f64`; unit degrees eastward from north; meaning Sun direction; limits [-360, 360].
- `ghi`: type `f32` or `f64`; unit W/m²; meaning all sunlight on a horizontal surface; limits at least 0.
- `dhi`: type `f32` or `f64`; unit W/m²; meaning scattered sunlight on a horizontal surface; limits at least 0.

- **Result:** `Ok` holds `f32` or `f64`. Sky diffuse irradiance on the panel, in the input irradiance unit.

- **Errors:** The function returns `Err(Error)` in two cases.
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limit in the Inputs table. `name` is the first input that fails. Give a finite value inside the limit.
  - `Error::NoValue { reason }`: a calculated result is not finite. Use inputs that are less extreme, so that the result stays finite.
- **Example:**

```rust
println!(
    "{:?}",
    ricemath_solar::transposition::klucher_sky_diffuse(
        30.0_f64,
        180.0,
        40.0,
        170.0,
        600.0,
        150.0,
    )
);
```

The program prints:

```text
Ok(176.2315092870248)
```

- **Method:** Uses the Klucher sky-light model.

### king_sky_diffuse

- **In plain words:** Estimates scattered sky light on a sloped panel with a correction based on Sun height. Use it as the King alternative to a uniformly bright sky.

- **Call:** `ricemath_solar::transposition::king_sky_diffuse`. `T` is `f32` or `f64`.

```rust
pub fn king_sky_diffuse<T: Float>(
    surface_tilt: T,
    solar_zenith: T,
    ghi: T,
    dhi: T,
) -> Result<T, Error>
```

- **Inputs:**

- `surface_tilt`: type `f32` or `f64`; unit degrees; meaning surface slope; limits [0, 180].
- `solar_zenith`: type `f32` or `f64`; unit degrees from vertical; meaning Sun position; limits [0, 180].
- `ghi`: type `f32` or `f64`; unit W/m²; meaning all sunlight on a horizontal surface; limits at least 0.
- `dhi`: type `f32` or `f64`; unit W/m²; meaning scattered sunlight on a horizontal surface; limits at least 0.

- **Result:** `Ok` holds `f32` or `f64`. Sky diffuse irradiance on the panel, in the input irradiance unit.

- **Errors:** The function returns `Err(Error)` in two cases.
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limit in the Inputs table. `name` is the first input that fails. Give a finite value inside the limit.
  - `Error::NoValue { reason }`: a calculated result is not finite. Use inputs that are less extreme, so that the result stays finite.
- **Example:**

```rust
println!(
    "{:?}",
    ricemath_solar::transposition::king_sky_diffuse(
        30.0_f64,
        40.0,
        600.0,
        150.0,
    )
);
```

The program prints:

```text
Ok(157.636551984287)
```

- **Method:** Uses the King sky-light model.

### ashrae_iam

- **In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the ASHRAE model to adjust direct light for this loss.

- **Call:** `ricemath_solar::ashrae_iam`. `T` is `f32` or `f64`.

```rust
pub fn ashrae_iam<T: Float>(
    aoi: T,
    b0: T,
) -> Result<T, Error>
```

- **Inputs:**

- `aoi`: type `f32` or `f64`; unit degrees from the surface normal; meaning light entry angle; limits [0, 180].
- `b0`: type `f32` or `f64`; unit dimensionless; meaning angle-loss coefficient; limits at least 0.

- **Result:** `Ok` holds `f32` or `f64`. IAM, dimensionless; zero at AOI at least 90 degrees.

- **Errors:** The function returns `Err(Error)` in two cases.
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limit in the Inputs table. `name` is the first input that fails. Give a finite value inside the limit.
  - `Error::NoValue { reason }`: a calculated result is not finite. Use inputs that are less extreme, so that the result stays finite.
- **Example:**

```rust
println!("{:?}", ricemath_solar::ashrae_iam(40.0_f64, 0.05));
```

The program prints:

```text
Ok(0.9847296355333861)
```

- **Method:** Uses the ASHRAE light-entry fit based on the incidence angle cosine.

### martin_ruiz_iam

- **In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the Martin and Ruiz model to adjust direct light for this loss.

- **Call:** `ricemath_solar::martin_ruiz_iam`. `T` is `f32` or `f64`.

```rust
pub fn martin_ruiz_iam<T: Float>(
    aoi: T,
    a_r: T,
) -> Result<T, Error>
```

- **Inputs:**

- `aoi`: type `f32` or `f64`; unit degrees from the surface normal; meaning light entry angle; limits [0, 180].
- `a_r`: type `f32` or `f64`; unit dimensionless; meaning angle-loss coefficient; limits greater than 0.

- **Result:** `Ok` holds `f32` or `f64`. IAM, dimensionless; zero at AOI at least 90 degrees.

- **Errors:** The function returns `Err(Error)` in two cases.
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limit in the Inputs table. `name` is the first input that fails. Give a finite value inside the limit.
  - `Error::NoValue { reason }`: a calculated result is not finite. Use inputs that are less extreme, so that the result stays finite.
- **Example:**

```rust
println!("{:?}", ricemath_solar::martin_ruiz_iam(40.0_f64, 0.16));
```

The program prints:

```text
Ok(0.9935871242554701)
```

- **Method:** Uses the Martin and Ruiz angle-loss model.

### physical_iam

- **In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the physical glass model to adjust direct light for this loss.

- **Call:** `ricemath_solar::physical_iam`. `T` is `f32` or `f64`.

```rust
pub fn physical_iam<T: Float>(
    aoi: T,
    n: T,
    extinction: T,
    thickness: T,
) -> Result<T, Error>
```

- **Inputs:**

- `aoi`: type `f32` or `f64`; unit degrees from the surface normal; meaning light entry angle; limits [0, 180].
- `n`: type `f32` or `f64`; unit dimensionless; meaning glass refractive index; limits at least 1.
- `extinction`: type `f32` or `f64`; unit 1/m; meaning glass light absorption rate; limits at least 0.
- `thickness`: type `f32` or `f64`; unit m; meaning glass thickness; limits at least 0.

- **Result:** `Ok` holds `f32` or `f64`. IAM, dimensionless; zero at AOI at least 90 degrees.

- **Errors:** The function returns `Err(Error)` in two cases.
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limit in the Inputs table. `name` is the first input that fails. Give a finite value inside the limit.
  - `Error::NoValue { reason }`: a calculated result is not finite. Use inputs that are less extreme, so that the result stays finite.
- **Example:**

```rust
println!(
    "{:?}",
    ricemath_solar::physical_iam(40.0_f64, 1.526, 4.0, 0.002)
);
```

The program prints:

```text
Ok(0.9930072428819005)
```

- **Method:** Combines Fresnel reflection at glass surfaces with Beer–Lambert absorption within the glass.

### schlick_iam

- **In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the Schlick model to adjust direct light for this loss.

- **Call:** `ricemath_solar::iam::schlick_iam`. `T` is `f32` or `f64`.

```rust
pub fn schlick_iam<T: Float>(aoi: T) -> Result<T, Error>
```

- **Inputs:**

- `aoi`: type `f32` or `f64`; unit degrees from the surface normal; meaning light entry angle; limits [0, 180].

- **Result:** `Ok` holds `f32` or `f64`. IAM, dimensionless; zero at AOI at least 90 degrees.

- **Errors:** The function returns `Err(Error)` in two cases.
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limit in the Inputs table. `name` is the first input that fails. Give a finite value inside the limit.
  - `Error::NoValue { reason }`: a calculated result is not finite. Use inputs that are less extreme, so that the result stays finite.
- **Example:**

```rust
println!("{:?}", ricemath_solar::iam::schlick_iam(40.0_f64));
```

The program prints:

```text
Ok(0.9992990826266825)
```

- **Method:** Uses the Schlick angle-loss model.

### sapm_iam

- **In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the Sandia polynomial model to adjust direct light for this loss.

- **Call:** `ricemath_solar::iam::sapm_iam`. `T` is `f32` or `f64`.

```rust
pub fn sapm_iam<T: Float>(
    aoi: T,
    b: &[T; 6],
) -> Result<T, Error>
```

- **Inputs:**

- `aoi`: type `f32` or `f64`; unit degrees from the surface normal; meaning light entry angle; limits [0, 180].
- `b`: type `&[f32; 6]` or `&[f64; 6]`; unit six coefficients, all finite; meaning coefficient i has units degrees raised to -i; limits .

- **Result:** `Ok` holds `f32` or `f64`. IAM, dimensionless; zero at AOI at least 90 degrees.

- **Errors:** The function returns `Err(Error)` in two cases.
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limit in the Inputs table. `name` is the first input that fails. Give a finite value inside the limit.
  - `Error::NoValue { reason }`: a calculated result is not finite. Use inputs that are less extreme, so that the result stays finite.
- **Example:**

```rust
println!(
    "{:?}",
    ricemath_solar::iam::sapm_iam(
        40.0_f64,
        &[
            1.0,
            -0.002438,
            0.0003103,
            -0.00001246,
            0.0000002112,
            -0.000000001359,
        ],
    )
);
```

The program prints:

```text
Ok(1.0030304)
```

- **Method:** Evaluates the six supplied Sandia coefficients as a polynomial in the incidence angle.

### table_iam

- **In plain words:** Finds an angle loss factor from your own measurements. Use it when you have a table for the panel instead of model coefficients.

- **Call:** `ricemath_solar::iam::table_iam`. `T` is `f32` or `f64`.

```rust
pub fn table_iam<T: Float>(
    aoi: T,
    angles: &[T],
    values: &[T],
) -> Result<T, Error>
```

- **Inputs:**

- `aoi`: type `f32` or `f64`; unit degrees from the surface normal; meaning light entry angle; limits [0, 180].
- `angles`: type `&[f32]` or `&[f64]`; unit degrees; meaning at least two strictly increasing table angles in [0, 90]; limits .
- `values`: type `&[f32]` or `&[f64]`; unit dimensionless; meaning one finite nonnegative loss factor per angle; limits .

- **Result:** `Ok` holds `f32` or `f64`. IAM, dimensionless; uses the first or last value outside the table angle span, including beyond 90 degrees.

- **Errors:** The function returns `Err(Error)` in two cases.
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limit in the Inputs table. `name` is the first input that fails. Give a finite value inside the limit.
  - `Error::NoValue { reason }`: a calculated result is not finite. Use inputs that are less extreme, so that the result stays finite.
- **Example:**

```rust
println!(
    "{:?}",
    ricemath_solar::iam::table_iam(
        40.0_f64,
        &[0.0, 30.0, 60.0, 90.0],
        &[1.0, 0.98, 0.9, 0.0],
    )
);
```

The program prints:

```text
Ok(0.9533333333333334)
```

- **Method:** Uses straight-line interpolation between adjacent table points.

### sandia_module_temperature

- **In plain words:** Estimates how hot the panel back will get in sunlight. Use it to account for sunlight heating and wind cooling.

- **Call:** `ricemath_solar::sandia_module_temperature`. `T` is `f32` or `f64`.

```rust
pub fn sandia_module_temperature<T: Float>(
    poa_global: T,
    temp_air: T,
    wind_speed: T,
    a: T,
    b: T,
) -> Result<T, Error>
```

- **Inputs:**

- `poa_global`: type `f32` or `f64`; unit W/m²; meaning all sunlight on the panel; limits at least 0.
- `temp_air`: type `f32` or `f64`; unit °C; meaning surrounding air temperature; limits any finite value.
- `wind_speed`: type `f32` or `f64`; unit m/s; meaning wind speed; limits at least 0.
- `a`: type `f32` or `f64`; unit logarithmic fit coefficient; meaning any finite value; limits a + b × wind_speed is dimensionless.
- `b`: type `f32` or `f64`; unit s/m; meaning wind fit coefficient; limits any finite value.

- **Result:** `Ok` holds `f32` or `f64`. Temperature in °C.

- **Errors:** The function returns `Err(Error)` in two cases.
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limit in the Inputs table. `name` is the first input that fails. Give a finite value inside the limit.
  - `Error::NoValue { reason }`: a calculated result is not finite. Use inputs that are less extreme, so that the result stays finite.
- **Example:**

```rust
println!(
    "{:?}",
    ricemath_solar::sandia_module_temperature(
        800.0_f64,
        25.0,
        3.0,
        -3.47,
        -0.0594,
    )
);
```

The program prints:

```text
Ok(45.83036395316837)
```

- **Method:** Uses the Sandia module model.

### sandia_cell_temperature

- **In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating and wind cooling.

- **Call:** `ricemath_solar::sandia_cell_temperature`. `T` is `f32` or `f64`.

```rust
pub fn sandia_cell_temperature<T: Float>(
    poa_global: T,
    temp_air: T,
    wind_speed: T,
    a: T,
    b: T,
    delta_t: T,
) -> Result<T, Error>
```

- **Inputs:**

- `poa_global`: type `f32` or `f64`; unit W/m²; meaning all sunlight on the panel; limits at least 0.
- `temp_air`: type `f32` or `f64`; unit °C; meaning surrounding air temperature; limits any finite value.
- `wind_speed`: type `f32` or `f64`; unit m/s; meaning wind speed; limits at least 0.
- `a`: type `f32` or `f64`; unit logarithmic fit coefficient; meaning any finite value; limits a + b × wind_speed is dimensionless.
- `b`: type `f32` or `f64`; unit s/m; meaning wind fit coefficient; limits any finite value.
- `delta_t`: type `f32` or `f64`; unit °C; meaning cell minus module temperature at 1000 W/m²; limits any finite value.

- **Result:** `Ok` holds `f32` or `f64`. Temperature in °C.

- **Errors:** The function returns `Err(Error)` in two cases.
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limit in the Inputs table. `name` is the first input that fails. Give a finite value inside the limit.
  - `Error::NoValue { reason }`: a calculated result is not finite. Use inputs that are less extreme, so that the result stays finite.
- **Example:**

```rust
println!(
    "{:?}",
    ricemath_solar::sandia_cell_temperature(
        800.0_f64,
        25.0,
        3.0,
        -3.47,
        -0.0594,
        3.0,
    )
);
```

The program prints:

```text
Ok(48.23036395316837)
```

- **Method:** Uses the Sandia module model with the cell temperature offset.

### faiman_temperature

- **In plain words:** Estimates how hot the panel will get in sunlight. Use it to account for sunlight heating and wind cooling.

- **Call:** `ricemath_solar::faiman_temperature`. `T` is `f32` or `f64`.

```rust
pub fn faiman_temperature<T: Float>(
    poa_global: T,
    temp_air: T,
    wind_speed: T,
    u0: T,
    u1: T,
) -> Result<T, Error>
```

- **Inputs:**

- `poa_global`: type `f32` or `f64`; unit W/m²; meaning all sunlight on the panel; limits at least 0.
- `temp_air`: type `f32` or `f64`; unit °C; meaning surrounding air temperature; limits any finite value.
- `wind_speed`: type `f32` or `f64`; unit m/s; meaning wind speed; limits at least 0.
- `u0`: type `f32` or `f64`; unit W/(m²·K); meaning heat loss without wind; limits greater than 0.
- `u1`: type `f32` or `f64`; unit W/(m²·K) per m/s; meaning added heat loss from wind; limits at least 0.

- **Result:** `Ok` holds `f32` or `f64`. Temperature in °C.

- **Errors:** The function returns `Err(Error)` in two cases.
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limit in the Inputs table. `name` is the first input that fails. Give a finite value inside the limit.
  - `Error::NoValue { reason }`: a calculated result is not finite. Use inputs that are less extreme, so that the result stays finite.
- **Example:**

```rust
println!(
    "{:?}",
    ricemath_solar::faiman_temperature(800.0_f64, 25.0, 3.0, 25.0, 6.84)
);
```

The program prints:

```text
Ok(42.57469244288225)
```

- **Method:** Uses the Faiman heat-loss model.

### pvsyst_temperature

- **In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating and wind cooling.

- **Call:** `ricemath_solar::pvsyst_temperature`. `T` is `f32` or `f64`.

```rust
pub fn pvsyst_temperature<T: Float>(
    poa_global: T,
    temp_air: T,
    wind_speed: T,
    u_c: T,
    u_v: T,
    module_efficiency: T,
    alpha_absorption: T,
) -> Result<T, Error>
```

- **Inputs:**

- `poa_global`: type `f32` or `f64`; unit W/m²; meaning all sunlight on the panel; limits at least 0.
- `temp_air`: type `f32` or `f64`; unit °C; meaning surrounding air temperature; limits any finite value.
- `wind_speed`: type `f32` or `f64`; unit m/s; meaning wind speed; limits at least 0.
- `u_c`: type `f32` or `f64`; unit W/(m²·K); meaning heat loss without wind; limits greater than 0.
- `u_v`: type `f32` or `f64`; unit W/(m²·K) per m/s; meaning added heat loss from wind; limits at least 0.
- `module_efficiency`: type `f32` or `f64`; unit dimensionless; meaning fraction converted to electricity; limits [0, 1).
- `alpha_absorption`: type `f32` or `f64`; unit dimensionless; meaning fraction of light absorbed; limits [0, 1].

- **Result:** `Ok` holds `f32` or `f64`. Temperature in °C.

- **Errors:** The function returns `Err(Error)` in two cases.
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limit in the Inputs table. `name` is the first input that fails. Give a finite value inside the limit.
  - `Error::NoValue { reason }`: a calculated result is not finite. Use inputs that are less extreme, so that the result stays finite.
- **Example:**

```rust
println!(
    "{:?}",
    ricemath_solar::pvsyst_temperature(
        800.0_f64,
        25.0,
        3.0,
        29.0,
        0.0,
        0.18,
        0.9,
    )
);
```

The program prints:

```text
Ok(45.358620689655176)
```

- **Method:** Uses the PVsyst heat balance.

### ross_temperature

- **In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating with a panel temperature rating.

- **Call:** `ricemath_solar::cell_temperature::ross_temperature`. `T` is `f32` or `f64`.

```rust
pub fn ross_temperature<T: Float>(
    poa_global: T,
    temp_air: T,
    noct: T,
) -> Result<T, Error>
```

- **Inputs:**

- `poa_global`: type `f32` or `f64`; unit W/m²; meaning all sunlight on the panel; limits at least 0.
- `temp_air`: type `f32` or `f64`; unit °C; meaning surrounding air temperature; limits any finite value.
- `noct`: type `f32` or `f64`; unit °C; meaning nominal operating cell temperature; limits greater than 20, with a finite difference from 20.

- **Result:** `Ok` holds `f32` or `f64`. Temperature in °C.

- **Errors:** The function returns `Err(Error)` in two cases.
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limit in the Inputs table. `name` is the first input that fails. Give a finite value inside the limit.
  - `Error::NoValue { reason }`: a calculated result is not finite. Use inputs that are less extreme, so that the result stays finite.
- **Example:**

```rust
println!(
    "{:?}",
    ricemath_solar::cell_temperature::ross_temperature(
        800.0_f64,
        25.0,
        45.0,
    )
);
```

The program prints:

```text
Ok(50.0)
```

- **Method:** Uses the Ross NOCT model.

### desoto_parameters

- **In plain words:** Calculates the five circuit values of a solar module at the sunlight and cell temperature you give.

- **Call:** `ricemath_solar::single_diode::desoto_parameters`. `T` is `f32` or `f64`.

```rust
pub fn desoto_parameters<T: Float>(
    s: T,
    t_cell: T,
    alpha_sc: T,
    a_ref: T,
    il_ref: T,
    i0_ref: T,
    rsh_ref: T,
    rs: T,
    eg_ref: T,
    deg_dt: T,
) -> Result<DesotoParameters<T>, Error>
```

- **Inputs:**

- `s`: type `f32` or `f64`; unit W/m²; meaning effective irradiance, with the air mass modifier; limits at least 0.
- `t_cell`: type `f32` or `f64`; unit °C; meaning cell temperature; limits above -273.15.
- `alpha_sc`: unit A/K; meaning short-circuit current temperature coefficient; limits finite.
- `a_ref`: unit V; meaning ideality factor at 25 °C; limits greater than 0.
- `il_ref`: unit A; meaning photocurrent at 1000 W/m² and 25 °C; limits at least 0.
- `i0_ref`: unit A; meaning saturation current at reference; limits greater than 0.
- `rsh_ref`: unit ohm; meaning shunt resistance at reference; limits greater than 0, infinity allowed.
- `rs`: unit ohm; meaning series resistance; limits at least 0.
- `eg_ref`: unit eV; meaning band gap at 25 °C (1.121 for silicon); limits greater than 0.
- `deg_dt`: unit 1/K; meaning band gap temperature coefficient (-0.0002677 for silicon); limits finite.

- **Result:** `Ok` holds a `DesotoParameters` record with `il`, `i0`, `a`, `rs` and `rsh`.

- **Errors:** The function returns `Err(Error)` in two cases.
  - `Error::InvalidInput { name, reason }`: an input is NaN or outside its limit in the Inputs list. `name` is the first input that fails. Give a finite value inside the limit.
  - `Error::NoValue { reason }`: a calculated result is not finite. Use inputs that are less extreme, so that the result stays finite.
- **Example:**

```rust
println!("{:?}", ricemath_solar::single_diode::desoto_parameters(800.0_f64, 50.0, 0.003, 1.8, 6.0, 1e-10, 300.0, 0.3, 1.121, -0.0002677));
```

The program prints:

```text
Ok(DesotoParameters { il: 4.86, i0: 4.873696868406619e-9, a: 1.950930739560624, rs: 0.3, rsh: 375.0 })
```

- **Method:** Uses the De Soto five-parameter equations.

### current_at_voltage

- **In plain words:** Calculates the current a solar module gives at a terminal voltage.

- **Call:** `ricemath_solar::single_diode::current_at_voltage`. `T` is `f32` or `f64`.

```rust
pub fn current_at_voltage<T: Float>(
    v: T,
    il: T,
    i0: T,
    a: T,
    rs: T,
    rsh: T,
) -> Result<T, Error>
```

- **Inputs:**

- `v`: type `f32` or `f64`; unit V; meaning terminal voltage; limits at least 0.
- `il`: type `f32` or `f64`; unit A; meaning photocurrent; limits at least 0.
- `i0`: type `f32` or `f64`; unit A; meaning diode saturation current; limits greater than 0.
- `a`: type `f32` or `f64`; unit V; meaning modified ideality factor; limits greater than 0.
- `rs`: type `f32` or `f64`; unit ohm; meaning series resistance; limits at least 0.
- `rsh`: type `f32` or `f64`; unit ohm; meaning shunt resistance; limits greater than 0, infinity allowed.

- **Result:** `Ok` holds the current in A.

- **Errors:** The function returns `Err(Error)` in two cases.
  - `Error::InvalidInput { name, reason }`: an input is NaN or outside its limit in the Inputs list. `name` is the first input that fails. Give a finite value inside the limit.
  - `Error::NoValue { reason }`: a calculated result is not finite. Use inputs that are less extreme, so that the result stays finite.
- **Example:**

```rust
println!("{:?}", ricemath_solar::single_diode::current_at_voltage(30.0_f64, 6.0, 1e-10, 1.8, 0.3, 300.0));
```

The program prints:

```text
Ok(5.889491625233302)
```

- **Method:** Solves the single-diode circuit equation by its diode voltage.

### voltage_at_current

- **In plain words:** Calculates the voltage a solar module gives at a current.

- **Call:** `ricemath_solar::single_diode::voltage_at_current`. `T` is `f32` or `f64`.

```rust
pub fn voltage_at_current<T: Float>(
    i: T,
    il: T,
    i0: T,
    a: T,
    rs: T,
    rsh: T,
) -> Result<T, Error>
```

- **Inputs:**

- `i`: type `f32` or `f64`; unit A; meaning current; limits from 0 to `il`.
- `il`: type `f32` or `f64`; unit A; meaning photocurrent; limits at least 0.
- `i0`: type `f32` or `f64`; unit A; meaning diode saturation current; limits greater than 0.
- `a`: type `f32` or `f64`; unit V; meaning modified ideality factor; limits greater than 0.
- `rs`: type `f32` or `f64`; unit ohm; meaning series resistance; limits at least 0.
- `rsh`: type `f32` or `f64`; unit ohm; meaning shunt resistance; limits greater than 0, infinity allowed.

- **Result:** `Ok` holds the voltage in V.

- **Errors:** The function returns `Err(Error)` in two cases.
  - `Error::InvalidInput { name, reason }`: an input is NaN or outside its limit in the Inputs list. `name` is the first input that fails. Give a finite value inside the limit.
  - `Error::NoValue { reason }`: a calculated result is not finite. Use inputs that are less extreme, so that the result stays finite.
- **Example:**

```rust
println!("{:?}", ricemath_solar::single_diode::voltage_at_current(3.0_f64, 6.0, 1e-10, 1.8, 0.3, 300.0));
```

The program prints:

```text
Ok(42.43520728268734)
```

- **Method:** Solves the single-diode circuit equation by its diode voltage.

### open_circuit_voltage

- **In plain words:** Calculates the voltage of a solar module with no current.

- **Call:** `ricemath_solar::single_diode::open_circuit_voltage`. `T` is `f32` or `f64`.

```rust
pub fn open_circuit_voltage<T: Float>(
    il: T,
    i0: T,
    a: T,
    rs: T,
    rsh: T,
) -> Result<T, Error>
```

- **Inputs:**

- `il`: type `f32` or `f64`; unit A; meaning photocurrent; limits at least 0.
- `i0`: type `f32` or `f64`; unit A; meaning diode saturation current; limits greater than 0.
- `a`: type `f32` or `f64`; unit V; meaning modified ideality factor; limits greater than 0.
- `rs`: type `f32` or `f64`; unit ohm; meaning series resistance; limits at least 0.
- `rsh`: type `f32` or `f64`; unit ohm; meaning shunt resistance; limits greater than 0, infinity allowed.

- **Result:** `Ok` holds the voltage in V.

- **Errors:** The function returns `Err(Error)` in two cases.
  - `Error::InvalidInput { name, reason }`: an input is NaN or outside its limit in the Inputs list. `name` is the first input that fails. Give a finite value inside the limit.
  - `Error::NoValue { reason }`: a calculated result is not finite. Use inputs that are less extreme, so that the result stays finite.
- **Example:**

```rust
println!("{:?}", ricemath_solar::single_diode::open_circuit_voltage(6.0_f64, 1e-10, 1.8, 0.3, 300.0));
```

The program prints:

```text
Ok(44.62650969039116)
```

- **Method:** Solves the zero-current case of the circuit equation.

### short_circuit_current

- **In plain words:** Calculates the current of a solar module with no voltage.

- **Call:** `ricemath_solar::single_diode::short_circuit_current`. `T` is `f32` or `f64`.

```rust
pub fn short_circuit_current<T: Float>(
    il: T,
    i0: T,
    a: T,
    rs: T,
    rsh: T,
) -> Result<T, Error>
```

- **Inputs:**

- `il`: type `f32` or `f64`; unit A; meaning photocurrent; limits at least 0.
- `i0`: type `f32` or `f64`; unit A; meaning diode saturation current; limits greater than 0.
- `a`: type `f32` or `f64`; unit V; meaning modified ideality factor; limits greater than 0.
- `rs`: type `f32` or `f64`; unit ohm; meaning series resistance; limits at least 0.
- `rsh`: type `f32` or `f64`; unit ohm; meaning shunt resistance; limits greater than 0, infinity allowed.

- **Result:** `Ok` holds the current in A.

- **Errors:** The function returns `Err(Error)` in two cases.
  - `Error::InvalidInput { name, reason }`: an input is NaN or outside its limit in the Inputs list. `name` is the first input that fails. Give a finite value inside the limit.
  - `Error::NoValue { reason }`: a calculated result is not finite. Use inputs that are less extreme, so that the result stays finite.
- **Example:**

```rust
println!("{:?}", ricemath_solar::single_diode::short_circuit_current(6.0_f64, 1e-10, 1.8, 0.3, 300.0));
```

The program prints:

```text
Ok(5.994005993834608)
```

- **Method:** Solves the zero-voltage case of the circuit equation.

### max_power_point

- **In plain words:** Finds the voltage and current where a solar module gives the most power.

- **Call:** `ricemath_solar::single_diode::max_power_point`. `T` is `f32` or `f64`.

```rust
pub fn max_power_point<T: Float>(
    il: T,
    i0: T,
    a: T,
    rs: T,
    rsh: T,
) -> Result<MaxPowerPoint<T>, Error>
```

- **Inputs:**

- `il`: type `f32` or `f64`; unit A; meaning photocurrent; limits at least 0.
- `i0`: type `f32` or `f64`; unit A; meaning diode saturation current; limits greater than 0.
- `a`: type `f32` or `f64`; unit V; meaning modified ideality factor; limits greater than 0.
- `rs`: type `f32` or `f64`; unit ohm; meaning series resistance; limits at least 0.
- `rsh`: type `f32` or `f64`; unit ohm; meaning shunt resistance; limits greater than 0, infinity allowed.

- **Result:** `Ok` holds a `MaxPowerPoint` record with `v_mp`, `i_mp`, `p_mp`, `i_sc`, `v_oc` and `fill_factor`.

- **Errors:** The function returns `Err(Error)` in two cases.
  - `Error::InvalidInput { name, reason }`: an input is NaN or outside its limit in the Inputs list. `name` is the first input that fails. Give a finite value inside the limit.
  - `Error::NoValue { reason }`: a calculated result is not finite. Use inputs that are less extreme, so that the result stays finite.
- **Example:**

```rust
println!("{:?}", ricemath_solar::single_diode::max_power_point(6.0_f64, 1e-10, 1.8, 0.3, 300.0));
```

The program prints:

```text
Ok(MaxPowerPoint { v_mp: 37.44784158265114, i_mp: 5.594074575024251, p_mp: 209.48601848704465, i_sc: 5.994005993834608, v_oc: 44.62650969039116, fill_factor: 0.7831499930062066 })
```

- **Method:** Finds the zero of the power slope between short circuit and open circuit.

### noct_simple_temperature

- **In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating with a panel temperature rating.

- **Call:** `ricemath_solar::cell_temperature::noct_simple_temperature`. `T` is `f32` or `f64`.

```rust
pub fn noct_simple_temperature<T: Float>(
    poa_global: T,
    temp_air: T,
    noct: T,
    module_efficiency: T,
    transmittance_absorptance: T,
) -> Result<T, Error>
```

- **Inputs:**

- `poa_global`: type `f32` or `f64`; unit W/m²; meaning all sunlight on the panel; limits at least 0.
- `temp_air`: type `f32` or `f64`; unit °C; meaning surrounding air temperature; limits any finite value.
- `noct`: type `f32` or `f64`; unit °C; meaning nominal operating cell temperature; limits greater than 20, with a finite difference from 20.
- `module_efficiency`: type `f32` or `f64`; unit dimensionless; meaning fraction converted to electricity; limits [0, 1).
- `transmittance_absorptance`: type `f32` or `f64`; unit dimensionless; meaning combined glass transmission and cell absorption; limits [T::MIN_POSITIVE, 1].

- **Result:** `Ok` holds `f32` or `f64`. Temperature in °C.

- **Errors:** The function returns `Err(Error)` in two cases.
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limit in the Inputs table. `name` is the first input that fails. Give a finite value inside the limit.
  - `Error::NoValue { reason }`: a calculated result is not finite. Use inputs that are less extreme, so that the result stays finite.
- **Example:**

```rust
println!(
    "{:?}",
    ricemath_solar::cell_temperature::noct_simple_temperature(
        800.0_f64,
        25.0,
        45.0,
        0.18,
        0.9,
    )
);
```

The program prints:

```text
Ok(45.0)
```

- **Method:** Uses the simple NOCT heat balance.

### generic_linear_temperature

- **In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating and wind cooling.

- **Call:** `ricemath_solar::cell_temperature::generic_linear_temperature`. `T` is `f32` or `f64`.

```rust
pub fn generic_linear_temperature<T: Float>(
    poa_global: T,
    temp_air: T,
    wind_speed: T,
    u_const: T,
    du_wind: T,
    module_efficiency: T,
    absorptance: T,
) -> Result<T, Error>
```

- **Inputs:**

- `poa_global`: type `f32` or `f64`; unit W/m²; meaning all sunlight on the panel; limits at least 0.
- `temp_air`: type `f32` or `f64`; unit °C; meaning surrounding air temperature; limits any finite value.
- `wind_speed`: type `f32` or `f64`; unit m/s; meaning wind speed; limits at least 0.
- `u_const`: type `f32` or `f64`; unit W/(m²·K); meaning heat loss without wind; limits greater than 0.
- `du_wind`: type `f32` or `f64`; unit W/(m²·K) per m/s; meaning added heat loss from wind; limits at least 0.
- `module_efficiency`: type `f32` or `f64`; unit dimensionless; meaning fraction converted to electricity; limits [0, 1).
- `absorptance`: type `f32` or `f64`; unit dimensionless; meaning fraction absorbed; limits [T::MIN_POSITIVE, 1].

- **Result:** `Ok` holds `f32` or `f64`. Temperature in °C.

- **Errors:** The function returns `Err(Error)` in two cases.
  - `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its limit in the Inputs table. `name` is the first input that fails. Give a finite value inside the limit.
  - `Error::NoValue { reason }`: a calculated result is not finite. Use inputs that are less extreme, so that the result stays finite.
- **Example:**

```rust
println!(
    "{:?}",
    ricemath_solar::cell_temperature::generic_linear_temperature(
        800.0_f64,
        25.0,
        3.0,
        29.0,
        0.0,
        0.18,
        0.9,
    )
);
```

The program prints:

```text
Ok(44.86206896551724)
```

- **Method:** Uses the linear absorbed-power heat balance.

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

## Numbers with an uncertainty

This section is optional. The calls above do not change. Use an uncertain call when your inputs have a known error. It takes one measured number (value, `std_dev`) for each input, in the same order, and its value equals the plain result.

- Plain: `faiman_temperature(800.0, 25.0, 2.0, 25.0, 6.0)` gives 46.6216.
- The measured type is shared by the ricemath libraries (`ricemath_core::measured::Measured`); read it with `value()` and `std_dev()`.
- Uncertain: `faiman_temperature_u(Measured::new(800.0, 5.0)?, Measured::exact(25.0), Measured::exact(2.0), Measured::exact(25.0), Measured::exact(6.0))` gives 46.6216 +/- 0.1351.

Near an input limit you get the result and a `near_limit` warning. At a jump, one output is unavailable, with the reason. Read the [guide on numbers with an uncertainty](https://github.com/ricemath/ricemath-solar/blob/main/docs/guide/numbers-with-an-uncertainty.md) for both calls side by side, correlated inputs and the limits of the method.

## Accuracy

This section says what was compared, and how large the largest error is.
The [validation report](https://github.com/ricemath/ricemath-solar/blob/main/docs/validation-report.json) covers 66 functions: every documented function that has reference rows.
It has 7496 `f64` rows (814 of them are error rows) and 6158 `f32` rows (688 of them are error rows).
A row is one set of inputs. An error row checks that the function returns the right error.
Struct fields count separately.

- Each result is compared with a second calculation with a very high number of digits (70 digits).
- Some results are also compared with an independent form of the same formula, or with another program.
- Some checks test properties and limits, for example that a result is zero at night.

The report gives each error as `worst`. This is the error divided by `eps × scale`, where `eps` is the
smallest step of the number type and `scale` is the size of the value. It is not in degrees, and it is not a
universal relative-error bound. The largest `worst` value in the report is 82.17, for `erbs` (f64).
The [specs](https://github.com/ricemath/ricemath-solar/blob/main/spec/) give the bounds of each function.

### call_batch

- **In plain words:** Runs one function of the bulk table on many rows of numbers (f64) with one call. Use it when you have a large table and do not want one call for each row.

Read the [guide to bulk data](https://github.com/ricemath/ricemath-solar/blob/main/docs/guide/bulk-data.md) for examples, status codes and threads.

- **Call:** `ricemath_solar::bulk::call_batch`.

```rust
pub fn call_batch(function: u32, inputs: &[&[f64]], outputs: &mut [&mut [f64]], row_status: &mut [i32]) -> Result<(), BulkError>
```

- **Inputs:** the number of the function, one array for each input of the function (an array of length 1 is used for every row), the result array and the status array. The number of rows is the length of the status array.

- **Result:** `Ok(())`, with the results and one status code for each row (0 is a good row; the codes are in the module doc of `bulk`).

- **Errors:** `Err(BulkError)` for an unknown function or arrays with wrong lengths; nothing is written then.
- **Example:**

```rust
println!("{:?}", ricemath_solar::bulk::function_by_name("ross_temperature").map(|f| f.id));
```

The program prints:

```text
Some(5)
```

- **Method:** Each row uses the plain function of the same name. Sources: a bulk call has no formula of its own; each row is the plain function, so the sources are those of that function (see its own entry and spec/bulk.yaml).

### call_batch_f32

- **In plain words:** Runs one function of the bulk table on many rows of numbers (f32) with one call. Use it when your table is in single precision.

- **Call:** `ricemath_solar::bulk::call_batch_f32`.

```rust
pub fn call_batch_f32(function: u32, inputs: &[&[f32]], outputs: &mut [&mut [f32]], row_status: &mut [i32]) -> Result<(), BulkError>
```

- **Inputs:** the number of the function, one array for each input of the function (an array of length 1 is used for every row), the result array and the status array. The number of rows is the length of the status array.

- **Result:** `Ok(())`, with the results and one status code for each row (0 is a good row; the codes are in the module doc of `bulk`).

- **Errors:** `Err(BulkError)` for an unknown function or arrays with wrong lengths; nothing is written then.
- **Example:**

```rust
println!("{:?}", ricemath_solar::bulk::function_by_name("ross_temperature").map(|f| f.inputs.len()));
```

The program prints:

```text
Some(3)
```

- **Method:** Each row uses the plain function of the same name. Sources: a bulk call has no formula of its own; each row is the plain function, so the sources are those of that function (see its own entry and spec/bulk.yaml).

### call_batch_stats

- **In plain words:** Runs one function of the bulk table on many rows (f64) and, in the same pass, makes statistics of the results: count, failed rows, mean, standard deviation, smallest and largest with their row, rows below and above limits, a histogram, and a summary for each group. The result column can be left out, so a very large table needs no storage for it.

- **Call:** `ricemath_solar::bulk::call_batch_stats`.

```rust
pub fn call_batch_stats(function: u32, inputs: &[&[f64]], result: Option<&mut [f64]>, row_status: &mut [i32], first_row: u64, stats: &mut BulkStatistics<'_, '_>) -> Result<(), StatsCallError>
```

- **Inputs:** the number of the function, one array for each input, an optional result array (`None` stores no column), the status array, the number of the first row in the whole table, and the statistics to fill.

- **Result:** `Ok(())`, with one status code for each row, the results if an array is given, and the filled statistics. The statistics describe the results of the formula, not the uncertainty of the inputs; a failed row is counted and left out; a percentile from a histogram is a range between two bin edges.

- **Errors:** `Err(StatsCallError)` for an unknown function, arrays with wrong lengths or a group number out of range; nothing is written then.
- **Example:**

```rust
println!("{:?}", ricemath_solar::bulk::function_by_name("ross_temperature").map(|f| f.outputs.len()));
```

The program prints:

```text
Some(1)
```

- **Method:** The mean and the sum of squares use a one-value update and a pairwise merge that this repository derives (docs/methods/bulk.md). Sources: Welford 1962 (not read); Chan 1983 (not read).

### call_batch_stats_f32

- **In plain words:** The single precision form of [call_batch_stats](#call_batch_stats). Use it when your table is in f32.

- **Call:** `ricemath_solar::bulk::call_batch_stats_f32`.

```rust
pub fn call_batch_stats_f32(function: u32, inputs: &[&[f32]], result: Option<&mut [f32]>, row_status: &mut [i32], first_row: u64, stats: &mut BulkStatistics<'_, '_>) -> Result<(), StatsCallError>
```

- **Inputs:** the number of the function, one array for each input, an optional result array (`None` stores no column), the status array, the number of the first row in the whole table, and the statistics to fill.

- **Result:** `Ok(())`, with one status code for each row, the results if an array is given, and the filled statistics. The statistics describe the results of the formula, not the uncertainty of the inputs; a failed row is counted and left out; a percentile from a histogram is a range between two bin edges.

- **Errors:** `Err(StatsCallError)` for an unknown function, arrays with wrong lengths or a group number out of range; nothing is written then.
- **Example:**

```rust
println!("{:?}", ricemath_solar::bulk::function_by_name("ross_temperature").map(|f| f.inputs.len()));
```

The program prints:

```text
Some(3)
```

- **Method:** Same as `call_batch_stats`.

### function_by_id

- **In plain words:** Finds a function of the bulk table by its number. Use it to read the input names of a function.

- **Call:** `ricemath_solar::bulk::function_by_id`.

```rust
pub fn function_by_id(id: u32) -> Option<&'static Function>
```

- **Inputs:** the number of the function, one array for each input of the function (an array of length 1 is used for every row), the result array and the status array. The number of rows is the length of the status array.

- **Result:** `Ok(())`, with the results and one status code for each row (0 is a good row; the codes are in the module doc of `bulk`).

- **Errors:** `Err(BulkError)` for an unknown function or arrays with wrong lengths; nothing is written then.
- **Example:**

```rust
println!("{:?}", ricemath_solar::bulk::function_by_id(1).map(|f| f.id));
```

The program prints:

```text
Some(1)
```

- **Method:** Each row uses the plain function of the same name. Sources: a bulk call has no formula of its own; each row is the plain function, so the sources are those of that function (see its own entry and spec/bulk.yaml).

### function_by_name

- **In plain words:** Finds a function of the bulk table by its name. Use it to get the number that a bulk call needs.

- **Call:** `ricemath_solar::bulk::function_by_name`.

```rust
pub fn function_by_name(name: &str) -> Option<&'static Function>
```

- **Inputs:** the number of the function, one array for each input of the function (an array of length 1 is used for every row), the result array and the status array. The number of rows is the length of the status array.

- **Result:** `Ok(())`, with the results and one status code for each row (0 is a good row; the codes are in the module doc of `bulk`).

- **Errors:** `Err(BulkError)` for an unknown function or arrays with wrong lengths; nothing is written then.
- **Example:**

```rust
println!("{:?}", ricemath_solar::bulk::function_by_name("nothing").map(|f| f.id));
```

The program prints:

```text
None
```

- **Method:** Each row uses the plain function of the same name. Sources: a bulk call has no formula of its own; each row is the plain function, so the sources are those of that function (see its own entry and spec/bulk.yaml).

### panel_energy_day

- **In plain words:** Gives the clear-sky energy that one panel receives in one day, in one record. Use it when you want the answer for a whole task and not the small functions one by one.

- **Call:** `ricemath_solar::whole_task::panel_energy_day` (in Rust now; the other languages follow).

```rust
pub fn panel_energy_day(year: i32, month: u32, day: u32, utc_offset_hours: f64, site: &Site, panel: &Panel, sky: &ClearSky, steps: u32) -> Result<PanelEnergyDay, Error>
```

- **Inputs:** the date, the offset from UTC in hours, the site, the panel (tilt, azimuth, area in m2, efficiency), the sky (Linke turbidity, albedo, solar constant in W/m2, delta_t in s) and the number of steps (24 to 86400).

- **Result:** `beam`, `sky_diffuse`, `ground_reflected`, `plane_energy`, `horizontal_energy` (Wh/m2), `peak_irradiance` (W/m2), `peak_hour`, `sun_hours` and `output_kwh`.

- **Errors:** `Err(Error::InvalidInput)` that names the argument. A polar night is not an error: the energies are 0 and `peak_hour` is None.

## Sources

The methods are published models. The code is new: no code of another program was ported.

- Sun position: the solar position algorithm of Reda and Andreas (2004).
- Air mass: Kasten and Young. Extraterrestrial irradiance: Spencer.
- Clear sky: Haurwitz, and Ineichen and Perez.
- Splitting sunlight: Erbs, Klein and Duffie; Boland; Orgill and Hollands.
- Sloped panels: Hay and Davies; Reindl; Perez; Klucher; King.
- Light entry losses: ASHRAE; Martin and Ruiz; Fresnel and Beer–Lambert; Schlick; Sandia.
- Temperature: Sandia (King, Boyson and Kratochvil), Faiman, PVsyst, Ross and NOCT.

[PROVENANCE.md](https://github.com/ricemath/ricemath-solar/blob/main/PROVENANCE.md) gives the sources in detail, with the list of papers and the state of
each one (the "Read" column). The papers were not read for the first release, so this page gives no equation
number or page number. The [release checklist](https://github.com/ricemath/ricemath-solar/blob/main/docs/release-checklist-0.1.md) gives the release checks and the remaining limits.

Licence: MIT OR Apache-2.0, as declared in [Cargo.toml](https://github.com/ricemath/ricemath-solar/blob/main/Cargo.toml).

## Release notes

The newest release is first. [The full release notes](https://github.com/ricemath/ricemath-solar/blob/main/CHANGELOG.md) list the other languages.

### Rust 0.1.2 — 2026-12-14

- More Rust functions are available through their module paths. These calculate sunrise and sunset,
  simple Sun directions, daily sunlight energy, tracker movement and shade between panel rows.
- More models split sunlight into direct and scattered parts. New helpers combine measured sunlight
  parts or calculate a missing part.
- More models estimate scattered light on sloped panels, light entry losses and cell temperature.

### Rust 0.1.1 — 2026-12-08

- Available on crates.io as `ricemath-solar` 0.1.1.
- Provides the Sun position, sunlight and temperature functions that this page describes.

### Rust 0.1.0 — 2026-12-08

The first Rust release provides 25 functions at the crate root:

- Convert dates and Unix time with `julian_day` and `unix_to_julian_day`.
- Find the Sun position with `spa_geocentric`, `spa_topocentric` and `solar_position`.
- Calculate panel alignment, air path and sunlight outside the atmosphere with
  `cos_angle_of_incidence`, `relative_air_mass`, `absolute_air_mass`
  and `extraterrestrial_irradiance`.
- Estimate clear-sky sunlight with `haurwitz_ghi` and `ineichen_perez`.
- Split sunlight into direct and scattered light with `clearness_index`,
  `erbs_diffuse_fraction` and `erbs`.
- Calculate sunlight on a sloped panel with `isotropic_sky_diffuse`, `ground_diffuse`,
  `beam_component` and `hay_davies_sky_diffuse`.
- Estimate light entry losses with `ashrae_iam`, `martin_ruiz_iam` and `physical_iam`.
- Estimate panel and cell temperature with `sandia_module_temperature`,
  `sandia_cell_temperature`, `faiman_temperature` and `pvsyst_temperature`.

Sun position and time use `f64`. The other functions accept `f32` or `f64`.
Errors identify invalid inputs or a result that has no finite value.
The library can run without the Rust standard library. It allocates no memory.

## Help

Report a problem or ask a question on [the issues page](https://github.com/ricemath/ricemath-solar/issues).

### Bulk call in other languages

R, MATLAB, Go, JavaScript (WebAssembly), Java, C# and Fortran also have a bulk call for a whole column, with the same table, status codes and rule for an input of length 1. Statistics of the results in the same call are done in Rust, C, Python, R, MATLAB, Go, JavaScript, Java, C# and Fortran; Ada, Perl, COBOL and Excel list them as missing. Read the [guide to bulk data](https://github.com/ricemath/ricemath-solar/blob/main/docs/guide/bulk-data.md) for each language.

The [bibliography](https://github.com/ricemath/ricemath-solar/blob/main/docs/pages/bibliography.md) names the source of each function.

The remaining independent-input uncertainty forms are in `uncertain_rest`:

| Function | Output units |
|---|---|
| `disc_kn_u` | Same as `disc_kn` |
| `disc_u` | Same as `disc` |
| `current_at_voltage_u` | Same as `current_at_voltage` |
| `voltage_at_current_u` | Same as `voltage_at_current` |
| `open_circuit_voltage_u` | Same as `open_circuit_voltage` |
| `short_circuit_current_u` | Same as `short_circuit_current` |
| `julian_day_u` | Same as `julian_day` |
| `sapm_iam_u` | Same as `sapm_iam` |
| `desoto_parameters_u` | Same as `desoto_parameters` |
| `max_power_point_u` | Same as `max_power_point` |
| `panel_energy_day_u` | Same as `panel_energy_day` |

See [the propagation method](docs/methods/uncertain-rest.md) and the rustdoc examples.


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-solar/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-solar/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
