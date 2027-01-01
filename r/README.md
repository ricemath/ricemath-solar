# ricemathsolar, for R
**Languages:** [Rust](https://github.com/ricemath/ricemath-solar/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-solar/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-solar/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-solar/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-solar/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-solar/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-solar/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-solar/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-solar/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-solar/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-solar/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-solar/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-solar/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-solar/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-solar/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-solar/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-solar/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-solar/blob/main/vb/README.md)

This library helps you estimate sunlight on a solar panel.
It tells you where the Sun will be for a place and time.
It estimates how much sunlight reaches the panel.
It also estimates how hot the panel will get.
Engineers and programmers can use these results to plan a solar energy system.
For example, you can compare a flat panel with one that slopes toward the south.

`ricemathsolar` gives these calculations to R. A C library does the work. The R package calls it.

## Install

You need R 4.0 or later, a C compiler, and the C library `libricemath_solar_capi`. The package links its static file, `libricemath_solar_capi.a`.

1. Get the C library from [GitHub Releases](https://github.com/ricemath/ricemath-solar/releases), or build it from a checkout of the source with `cargo build --release -p ricemath-solar-capi`.
2. Install the package from the source folder `r`. In a checkout of the source, run these commands from the root folder. Build the C library first, then install. No variable is needed here:

```sh
cargo build --release -p ricemath-solar-capi
R CMD INSTALL r
```

For a C library in another folder, set `RICEMATH_SOLAR_INCLUDE` to the folder with `ricemath_solar.h` and `RICEMATH_SOLAR_LIB_DIR` to the folder with the library file. Use full paths, because R compiles in the folder `r/src`:

```sh
RICEMATH_SOLAR_INCLUDE="$PWD/capi/include" RICEMATH_SOLAR_LIB_DIR="$PWD/target/release" R CMD INSTALL r
```

3. Load the package:

```r
library(ricemathsolar)
```

## Quick start

This program gets three results:

```r
library(ricemathsolar)

cat(sprintf("Clear-sky GHI: %.6f W/m^2\n", haurwitz_ghi(30)))
split <- erbs(800, 30, 1367)
cat(sprintf("Erbs GHI/DNI/DHI: %.6f %.6f %.6f W/m^2\n", split[["ghi"]], split[["dni"]], split[["dhi"]]))
cat(sprintf("Julian day: %.6f\n", julian_day(2024, 6, 21.5)))
```

```text
Clear-sky GHI: 888.271335 W/m^2
Erbs GHI/DNI/DHI: 800.000000 660.797501 227.732578 W/m^2
Julian day: 2460483.000000
```

## Read an error

A bad input stops the call with an ordinary R error. R keeps running. Catch it with `tryCatch`.
The message starts with `ricemathsolar` and the kind of error: `invalid_input` or `no_value`.
Then it names the input that broke its rule. A zenith of -1 degrees is not valid:

```r
result <- tryCatch(relative_air_mass(-1), error = function(e) conditionMessage(e))
startsWith(result, "ricemathsolar invalid_input: zenith")
```

```text
[1] TRUE
```

## Functions

Every function takes numbers by position. Each number is one value, not a vector. Angles are in degrees. Irradiance is in W/m². Temperatures are in °C. Wind speed is in m/s. Heights are in metres. Pressure is in Pa for `absolute_air_mass` and in millibar for a site.
A function that returns several values returns a named numeric vector. Read one value with `result[["name"]]`.
A site is a numeric vector of six numbers in this order: latitude, longitude, elevation, pressure, temperature, atmospheric refraction.
The result of `spa_geocentric` is a numeric vector of 11 numbers. Pass it unchanged to `spa_topocentric`.
`ricemath_version()` returns the version of the C library.

Not in this language: faiman_temperature_batch, pvsyst_temperature_batch, ross_temperature_batch, from_f64, to_f64, abs, min, max, floor, sqrt, powf, exp, exp_m1, ln, ln_1p, sin, cos, tan, asin, acos, atan, atan2, radians, degrees, is_nan, is_finite

The R package has no call for the number operations above, and no `_f32` calls and no batch calls. Use R for those.

### julian_day

**In plain words:** Turns a calendar date into a continuous day count. Use it to supply a time to a Sun position calculation.

**Inputs:**

- `year`: year number; calendar year; integer [-2000, 6000].
- `month`: month number; January is 1; integer [1, 12].
- `day`: days; day of month with a fraction for time; [1, 32).

**Result:** Julian day in days. Year 0 means 1 BCE. Days after the end of a month roll into the next month.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### unix_to_julian_day

**In plain words:** Turns a computer time stamp into a continuous day count. Use it when your time is in seconds since 1970.

**Inputs:**

- `seconds`: seconds since 1970-01-01 00:00 UTC; any finite value; leap seconds are not counted.

**Result:** Julian day in days.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### spa_geocentric

**In plain words:** Finds the Sun position as seen from the centre of Earth. Calculate it once when several sites need the position at the same time.

**Inputs:**

- `jd`: UT days; Julian day; [990557.5, 3912880.5].
- `delta_t`: seconds; TT minus UT; [-8000, 8000].

**Result:** `Geocentric`: heliocentric_longitude, heliocentric_latitude, nutation_longitude, nutation_obliquity, true_obliquity, apparent_longitude, apparent_sidereal_time, right_ascension and declination in degrees; radius_vector in AU; equation_of_time in minutes.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### spa_topocentric

**In plain words:** Finds where the Sun appears in the sky at your site. Use it after you calculate the position from the centre of Earth.

**Inputs:**

- `geocentric`: `Geocentric`; right_ascension and apparent_sidereal_time: any finite degrees; declination: [-90, 90] degrees; radius_vector: greater than 0 AU; other fields are unused.
- `site`: `Site`, the observer location and air conditions:
  - `latitude`: degrees north; site latitude; [-90, 90].
  - `longitude`: degrees east; site longitude; [-180, 180].
  - `elevation`: m above sea level; site height; at least -6500000.
  - `pressure`: millibar (hPa); local air pressure; (0, 5000].
  - `temperature`: °C; local air temperature; [-273, 6000].
  - `atmospheric_refraction`: degrees; air bending at sunrise and sunset; [-5, 5].

**Result:** `Topocentric`: hour_angle, right_ascension, declination, elevation_uncorrected, elevation, zenith and azimuth in degrees; azimuth runs eastward from north.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### solar_position

**In plain words:** Finds where the Sun appears in the sky at a place and time. Use it to choose the direction of a panel.

**Inputs:**

- `jd`: UT days; Julian day; [990557.5, 3912880.5].
- `delta_t`: seconds; TT minus UT; [-8000, 8000].
- `site`: `Site`, the observer location and air conditions:
  - `latitude`: degrees north; site latitude; [-90, 90].
  - `longitude`: degrees east; site longitude; [-180, 180].
  - `elevation`: m above sea level; site height; at least -6500000.
  - `pressure`: millibar (hPa); local air pressure; (0, 5000].
  - `temperature`: °C; local air temperature; [-273, 6000].
  - `atmospheric_refraction`: degrees; air bending at sunrise and sunset; [-5, 5].

**Result:** `Topocentric`: hour_angle, right_ascension, declination, elevation_uncorrected, elevation, zenith and azimuth in degrees.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### cos_angle_of_incidence

**In plain words:** Tells you how directly sunlight strikes a surface. Use it to compare panel directions.

**Inputs:**

- `surface_tilt`: degrees; surface slope; [0, 180].
- `surface_azimuth`: degrees eastward from north; surface direction; [-360, 360].
- `solar_zenith`: degrees from vertical; Sun position; [0, 180].
- `solar_azimuth`: degrees eastward from north; Sun direction; [-360, 360].

**Result:** Dimensionless cosine in [-1, 1]; negative means the Sun is behind the surface.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### relative_air_mass

**In plain words:** Estimates how much air sunlight passes through. Use it to estimate how strongly the air weakens sunlight.

**Inputs:**

- `zenith`: degrees from vertical; Sun position; [0, 180].

**Result:** Relative air mass, dimensionless.

**It fails when:** Zenith is not finite or outside [0, 180], or the Sun is below the horizon (zenith greater than 90 degrees).

### absolute_air_mass

**In plain words:** Adjusts the sunlight path through air for local pressure. Use it at a site above or below sea level.

**Inputs:**

- `relative_air_mass`: dimensionless; uncorrected air mass; greater than 0.
- `pressure`: Pa; local air pressure; greater than 0.

**Result:** Pressure-corrected air mass, dimensionless.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### extraterrestrial_irradiance

**In plain words:** Estimates sunlight power outside the air around Earth for a day of the year. Use it as the starting light level for a sunlight model.

**Inputs:**

- `day_of_year`: days; January 1 at midnight is 1; [1, 367).
- `solar_constant`: W/m²; reference sunlight power; greater than 0.

**Result:** Direct normal irradiance in W/m².

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### haurwitz_ghi

**In plain words:** Estimates sunlight on level ground when the sky is clear. Use it when only the Sun height is available.

**Inputs:**

- `zenith`: degrees from vertical; Sun position; [0, 180].

**Result:** GHI in W/m²; zero at zenith at least 90 degrees.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### ineichen_perez

**In plain words:** Estimates direct and scattered sunlight under a clear sky. Use it when you know the site height and air clarity.

**Inputs:**

- `zenith`: degrees from vertical; Sun position; [0, 180].
- `air_mass`: dimensionless; pressure-corrected air mass; greater than 0.
- `linke_turbidity`: dimensionless; air weakening factor; at least 1.
- `altitude`: m above sea level; site height; [-1000, 10000].
- `dni_extra`: W/m²; direct sunlight outside the atmosphere; greater than 0.

**Result:** `Components` with ghi, dni and dhi in W/m²; all zero at zenith at least 90 degrees.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### clearness_index

**In plain words:** Compares sunlight on level ground with sunlight before it enters the air. Use it to estimate the share of scattered light.

**Inputs:**

- `ghi`: W/m²; all sunlight on a horizontal surface; at least 0.
- `zenith`: degrees from vertical; Sun position; [0, 180].
- `dni_extra`: W/m²; direct sunlight outside the atmosphere; greater than 0.

**Result:** Clearness index, dimensionless, capped at 1.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### erbs_diffuse_fraction

**In plain words:** Estimates the share of sunlight that comes from the sky rather than straight from the Sun. Use it with an existing clearness index and the Erbs model.

**Inputs:**

- `clearness_index`: dimensionless; sunlight fraction relative to outside the atmosphere; [0, 1].

**Result:** Diffuse fraction, dimensionless.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### erbs

**In plain words:** Splits measured sunlight on level ground into direct and scattered parts. Use it when you have total sunlight but need both parts with the Erbs model.

**Inputs:**

- `ghi`: W/m²; all sunlight on a horizontal surface; at least 0.
- `zenith`: degrees from vertical; Sun position; [0, 180].
- `dni_extra`: W/m²; direct sunlight outside the atmosphere; greater than 0.

**Result:** `Components` with ghi, dni and dhi in the input irradiance unit; at zenith at least 87 degrees dni is zero and dhi equals ghi.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### isotropic_sky_diffuse

**In plain words:** Estimates scattered sky light on a sloped panel. Use it when you assume the sky is equally bright in every direction.

**Inputs:**

- `surface_tilt`: degrees; surface slope; [0, 180].
- `dhi`: W/m²; scattered sunlight on a horizontal surface; at least 0.

**Result:** Sky diffuse irradiance on the panel, in the input irradiance unit.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### ground_diffuse

**In plain words:** Estimates light that reflects from the ground onto a panel. Add it to the direct and sky light on the panel.

**Inputs:**

- `surface_tilt`: degrees; surface slope; [0, 180].
- `ghi`: W/m²; all sunlight on a horizontal surface; at least 0.
- `albedo`: dimensionless; fraction reflected by the ground; [0, 1].

**Result:** Ground-reflected irradiance on the panel, in the input irradiance unit.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### beam_component

**In plain words:** Finds direct sunlight power on a panel with a given slope and direction. Use it to account for light that strikes at an angle.

**Inputs:**

- `surface_tilt`: degrees; surface slope; [0, 180].
- `surface_azimuth`: degrees eastward from north; surface direction; [-360, 360].
- `solar_zenith`: degrees from vertical; Sun position; [0, 180].
- `solar_azimuth`: degrees eastward from north; Sun direction; [-360, 360].
- `dni`: W/m²; direct sunlight on a surface facing the Sun; at least 0.

**Result:** Beam irradiance on the panel, in the input irradiance unit; zero for light from behind.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### hay_davies_sky_diffuse

**In plain words:** Estimates scattered sky light on a sloped panel with extra brightness around the Sun. Use it as the Hay and Davies alternative to a uniformly bright sky.

**Inputs:**

- `surface_tilt`: degrees; surface slope; [0, 180].
- `surface_azimuth`: degrees eastward from north; surface direction; [-360, 360].
- `solar_zenith`: degrees from vertical; Sun position; [0, 180].
- `solar_azimuth`: degrees eastward from north; Sun direction; [-360, 360].
- `dni`: W/m²; direct sunlight on a surface facing the Sun; at least 0.
- `dhi`: W/m²; scattered sunlight on a horizontal surface; at least 0.
- `dni_extra`: W/m²; direct sunlight outside the atmosphere; greater than 0.

**Result:** Sky diffuse irradiance on the panel, in the input irradiance unit.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### ashrae_iam

**In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the ASHRAE model to adjust direct light for this loss.

**Inputs:**

- `aoi`: degrees from the surface normal; light entry angle; [0, 180].
- `b0`: dimensionless; angle-loss coefficient; at least 0.

**Result:** IAM, dimensionless; zero at AOI at least 90 degrees.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### martin_ruiz_iam

**In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the Martin and Ruiz model to adjust direct light for this loss.

**Inputs:**

- `aoi`: degrees from the surface normal; light entry angle; [0, 180].
- `a_r`: dimensionless; angle-loss coefficient; greater than 0.

**Result:** IAM, dimensionless; zero at AOI at least 90 degrees.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### physical_iam

**In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the physical glass model to adjust direct light for this loss.

**Inputs:**

- `aoi`: degrees from the surface normal; light entry angle; [0, 180].
- `n`: dimensionless; glass refractive index; at least 1.
- `extinction`: 1/m; glass light absorption rate; at least 0.
- `thickness`: m; glass thickness; at least 0.

**Result:** IAM, dimensionless; zero at AOI at least 90 degrees.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### sandia_module_temperature

**In plain words:** Estimates how hot the panel back will get in sunlight. Use it to account for sunlight heating and wind cooling.

**Inputs:**

- `poa_global`: W/m²; all sunlight on the panel; at least 0.
- `temp_air`: °C; surrounding air temperature; any finite value.
- `wind_speed`: m/s; wind speed; at least 0.
- `a`: logarithmic fit coefficient; any finite value; a + b × wind_speed is dimensionless.
- `b`: s/m; wind fit coefficient; any finite value.

**Result:** Temperature in °C.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### sandia_cell_temperature

**In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating and wind cooling.

**Inputs:**

- `poa_global`: W/m²; all sunlight on the panel; at least 0.
- `temp_air`: °C; surrounding air temperature; any finite value.
- `wind_speed`: m/s; wind speed; at least 0.
- `a`: logarithmic fit coefficient; any finite value; a + b × wind_speed is dimensionless.
- `b`: s/m; wind fit coefficient; any finite value.
- `delta_t`: °C; cell minus module temperature at 1000 W/m²; any finite value.

**Result:** Temperature in °C.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### faiman_temperature

**In plain words:** Estimates how hot the panel will get in sunlight. Use it to account for sunlight heating and wind cooling.

**Inputs:**

- `poa_global`: W/m²; all sunlight on the panel; at least 0.
- `temp_air`: °C; surrounding air temperature; any finite value.
- `wind_speed`: m/s; wind speed; at least 0.
- `u0`: W/(m²·K); heat loss without wind; greater than 0.
- `u1`: W/(m²·K) per m/s; added heat loss from wind; at least 0.

**Result:** Temperature in °C.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### pvsyst_temperature

**In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating and wind cooling.

**Inputs:**

- `poa_global`: W/m²; all sunlight on the panel; at least 0.
- `temp_air`: °C; surrounding air temperature; any finite value.
- `wind_speed`: m/s; wind speed; at least 0.
- `u_c`: W/(m²·K); heat loss without wind; greater than 0.
- `u_v`: W/(m²·K) per m/s; added heat loss from wind; at least 0.
- `module_efficiency`: dimensionless; fraction converted to electricity; [0, 1).
- `alpha_absorption`: dimensionless; fraction of light absorbed; [0, 1].

**Result:** Temperature in °C.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### ross_temperature

**In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating with a panel temperature rating.

**Inputs:**

- `poa_global`: W/m²; all sunlight on the panel; at least 0.
- `temp_air`: °C; surrounding air temperature; any finite value.
- `noct`: °C; nominal operating cell temperature; greater than 20, with a finite difference from 20.

**Result:** Temperature in °C.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### noct_simple_temperature

**In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating with a panel temperature rating.

**Inputs:**

- `poa_global`: W/m²; all sunlight on the panel; at least 0.
- `temp_air`: °C; surrounding air temperature; any finite value.
- `noct`: °C; nominal operating cell temperature; greater than 20, with a finite difference from 20.
- `module_efficiency`: dimensionless; fraction converted to electricity; [0, 1).
- `transmittance_absorptance`: dimensionless; combined glass transmission and cell absorption; [T::MIN_POSITIVE, 1].

**Result:** Temperature in °C.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### generic_linear_temperature

**In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating and wind cooling.

**Inputs:**

- `poa_global`: W/m²; all sunlight on the panel; at least 0.
- `temp_air`: °C; surrounding air temperature; any finite value.
- `wind_speed`: m/s; wind speed; at least 0.
- `u_const`: W/(m²·K); heat loss without wind; greater than 0.
- `du_wind`: W/(m²·K) per m/s; added heat loss from wind; at least 0.
- `module_efficiency`: dimensionless; fraction converted to electricity; [0, 1).
- `absorptance`: dimensionless; fraction absorbed; [T::MIN_POSITIVE, 1].

**Result:** Temperature in °C.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### boland_diffuse_fraction

**In plain words:** Estimates the share of sunlight that comes from the sky rather than straight from the Sun. Use it with an existing clearness index and the Boland model.

**Inputs:**

- `clearness_index`: dimensionless; sunlight fraction relative to outside the atmosphere; [0, 1].
- `a`: dimensionless; model fit coefficient; any finite value.
- `b`: dimensionless; model fit coefficient; any finite value.

**Result:** Diffuse fraction, dimensionless.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### boland

**In plain words:** Splits measured sunlight on level ground into direct and scattered parts. Use it when you have total sunlight but need both parts with the Boland model.

**Inputs:**

- `ghi`: W/m²; all sunlight on a horizontal surface; at least 0.
- `zenith`: degrees from vertical; Sun position; [0, 180].
- `dni_extra`: W/m²; direct sunlight outside the atmosphere; greater than 0.
- `a`: dimensionless; model fit coefficient; any finite value.
- `b`: dimensionless; model fit coefficient; any finite value.

**Result:** `Components` with ghi, dni and dhi in the input irradiance unit; at zenith at least 87 degrees dni is zero and dhi equals ghi.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### orgill_hollands_diffuse_fraction

**In plain words:** Estimates the share of sunlight that comes from the sky rather than straight from the Sun. Use it with an existing clearness index and the Orgill and Hollands model.

**Inputs:**

- `clearness_index`: dimensionless; sunlight fraction relative to outside the atmosphere; [0, 1].

**Result:** Diffuse fraction, dimensionless.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### orgill_hollands

**In plain words:** Splits measured sunlight on level ground into direct and scattered parts. Use it when you have total sunlight but need both parts with the Orgill and Hollands model.

**Inputs:**

- `ghi`: W/m²; all sunlight on a horizontal surface; at least 0.
- `zenith`: degrees from vertical; Sun position; [0, 180].
- `dni_extra`: W/m²; direct sunlight outside the atmosphere; greater than 0.

**Result:** `Components` with ghi, dni and dhi in the input irradiance unit; at zenith at least 87 degrees dni is zero and dhi equals ghi.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### closure_dni

**In plain words:** Finds direct sunlight when total and scattered sunlight are known. Use it to fill a missing measurement.

**Inputs:**

- `ghi`: W/m²; all sunlight on a horizontal surface; at least 0.
- `dhi`: W/m²; scattered horizontal sunlight; [0, ghi].
- `zenith`: degrees from vertical; Sun position; [0, 180].

**Result:** DNI in the input irradiance unit.

**It fails when:** An input breaks its stated rule, zenith is at least 90 degrees, or the result is not finite.

### closure_ghi

**In plain words:** Finds total sunlight on level ground from direct and scattered light. Use it to combine the two measured parts.

**Inputs:**

- `dni`: W/m²; direct sunlight on a surface facing the Sun; at least 0.
- `dhi`: W/m²; scattered sunlight on a horizontal surface; at least 0.
- `zenith`: degrees from vertical; Sun position; [0, 180].

**Result:** GHI in the input irradiance unit.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### closure_dhi

**In plain words:** Finds scattered sunlight when total and direct sunlight are known. Use it to fill a missing measurement.

**Inputs:**

- `ghi`: W/m²; all sunlight on a horizontal surface; at least 0.
- `dni`: W/m²; direct sunlight on a surface facing the Sun; at least 0.
- `zenith`: degrees from vertical; Sun position; [0, 180].

**Result:** DHI in the input irradiance unit.

**It fails when:** An input breaks its stated rule, the calculated scattered light is negative, or the result is not finite.

### clearsky_index

**In plain words:** Compares measured sunlight with a clear-sky estimate. Use it to see how much clouds reduce sunlight.

**Inputs:**

- `ghi`: W/m²; all sunlight on a horizontal surface; at least 0.
- `clearsky_ghi`: W/m²; modelled clear-sky horizontal sunlight; at least 0.
- `max_index`: dimensionless; upper limit for the returned ratio; greater than 0.

**Result:** Dimensionless ratio capped at max_index; zero if clearsky_ghi is zero.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### airmass_kasten1966

**In plain words:** Estimates how much air the sunlight crosses compared with a Sun straight overhead. Use it as the air mass input of the DISC model.

**Inputs:**

- `zenith`: degrees; angle of the Sun from vertical; [0, 90).

**Result:** Relative air mass, dimensionless, at least 1.

**It fails when:** An input breaks its stated rule (R stops with an error that names the input), or a calculated result is not finite.

**Example:**

```r
library(ricemathsolar)
cat(sprintf("%.6f\n", airmass_kasten1966(60)))
```

Output:

```text
1.992764
```

The R package has no 32-bit form of this function: the R numeric type is 64-bit, so a `_f32` result would not differ in type.

### disc_kn

**In plain words:** Gives the share of outside-air direct sunlight that reaches the ground in the DISC model. Use it when you already have the clearness index and the air mass.

**Inputs:**

- `kt`: dimensionless; clearness index of the DISC model; [0, 1].
- `airmass`: dimensionless; absolute air mass, above 12 is set to 12; greater than 0.

**Result:** Direct beam transmittance, dimensionless, at least 0.

**It fails when:** An input breaks its stated rule (R stops with an error that names the input), or a calculated result is not finite.

**Example:**

```r
library(ricemathsolar)
cat(sprintf("%.6f\n", disc_kn(0.5, 1.5)))
```

Output:

```text
0.160475
```

The R package has no 32-bit form of this function: the R numeric type is 64-bit, so a `_f32` result would not differ in type.

### disc

**In plain words:** Splits measured sunlight on level ground into its direct beam part with the DISC model. Use it with hourly data when you want direct normal irradiance.

**Inputs:**

- `ghi`: W/m²; all sunlight on a horizontal surface; at least 0.
- `zenith`: degrees; angle of the Sun from vertical; [0, 90).
- `i0_normal`: W/m²; direct sunlight outside the atmosphere; greater than 0.
- `airmass_absolute`: dimensionless; absolute air mass, above 12 is set to 12; greater than 0.

**Result:** Direct normal irradiance in W/m², at least 0.

**It fails when:** An input breaks its stated rule (R stops with an error that names the input), or a calculated result is not finite.

**Example:**

```r
library(ricemathsolar)
cat(sprintf("%.6f\n", disc(600, 40, 1361, 1.3)))
```

Output:

```text
333.365123
```

The R package has no 32-bit form of this function: the R numeric type is 64-bit, so a `_f32` result would not differ in type.

### tracker_ideal_rotation

**In plain words:** Finds the turn that points a panel toward the Sun around one axis. Use it before you apply movement limits or row shade control.

**Inputs:**

- `solar_zenith`: degrees from vertical; Sun position; [0, 180].
- `solar_azimuth`: degrees eastward from north; Sun direction; [-360, 360].
- `axis_tilt`: degrees; axis slope above horizontal; [0, 90).
- `axis_azimuth`: degrees eastward from north; direction in which axis rises; [-360, 360].

**Result:** Rotation in degrees; positive is clockwise when looking along the axis azimuth.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### profile_angle

**In plain words:** Finds the Sun height in a vertical slice across a panel row. Use it to calculate shade from the row in front.

**Inputs:**

- `solar_zenith`: degrees from vertical; Sun position; [0, 180].
- `solar_azimuth`: degrees eastward from north; Sun direction; [-360, 360].
- `surface_azimuth`: degrees eastward from north; surface direction; [-360, 360].

**Result:** Profile angle in degrees.

**It fails when:** An input breaks its stated rule, zenith is greater than 90 degrees, or a result is not finite.

### masking_angle

**In plain words:** Finds how high the next row blocks the sky from a point on a panel. Use it to estimate lost sky light.

**Inputs:**

- `surface_tilt`: degrees; row slope; [0, 90].
- `gcr`: dimensionless; row width divided by row spacing; (0, 1].
- `slant_height`: dimensionless; point height along the panel, 0 at bottom and 1 at top; [0, 1].

**Result:** Masking angle in degrees.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### row_shaded_fraction

**In plain words:** Estimates what part of a panel row is shaded by the row in front. Use it for long rows on flat ground.

**Inputs:**

- `profile_angle`: degrees; Sun height in the row slice; [0, 180].
- `surface_tilt`: degrees; row slope; [0, 90].
- `gcr`: dimensionless; row width divided by row spacing; (0, 1].

**Result:** Shaded fraction, dimensionless, [0, 1].

**It fails when:** An input breaks its stated rule, profile_angle plus surface_tilt is zero or at least 180 degrees, or no front-side light exists.

### masked_sky_view_factor

**In plain words:** Estimates how much sky light remains after another row blocks part of the view. Use it to reduce sky light on a fixed row.

**Inputs:**

- `surface_tilt`: degrees; row slope; [0, 90].
- `masking_angle`: degrees; obstruction height; [0, 90].

**Result:** Sky view factor, dimensionless.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### tracker_rotation

**In plain words:** Finds a panel turn within its movement limits. You can also reduce shade between rows.

**Inputs:**

- `solar_zenith`: degrees from vertical; Sun position; [0, 180].
- `solar_azimuth`: degrees eastward from north; Sun direction; [-360, 360].
- `axis_tilt`: degrees; axis slope above horizontal; [0, 90).
- `axis_azimuth`: degrees eastward from north; direction in which axis rises; [-360, 360].
- `max_angle`: degrees; maximum movement each way; (0, 90].
- `gcr`: dimensionless; row width divided by row spacing; (0, 1].
- `backtrack`: boolean, no unit; true enables row shade control, false disables it.

**Result:** Rotation in degrees, within ±max_angle.

**It fails when:** An input breaks its stated rule, solar_zenith is at least 90 degrees, or a result is not finite.

### tracker_surface

**In plain words:** Tells you the slope and direction of a panel after a tracker turns it. Use these angles to calculate light on the panel.

**Inputs:**

- `rotation`: degrees; tracker turn; [-180, 180].
- `axis_tilt`: degrees; axis slope above horizontal; [0, 90).
- `axis_azimuth`: degrees eastward from north; direction in which axis rises; [-360, 360].

**Result:** Pair (tilt, azimuth) in degrees; azimuth [0, 360).

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### schlick_iam

**In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the Schlick model to adjust direct light for this loss.

**Inputs:**

- `aoi`: degrees from the surface normal; light entry angle; [0, 180].

**Result:** IAM, dimensionless; zero at AOI at least 90 degrees.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### hour_angle

**In plain words:** Tells you how far the Sun is from local solar noon. Use it before a simple Sun direction calculation.

**Inputs:**

- `hours_ut`: UT hours since midnight; [0, 24].
- `longitude`: degrees east; site longitude; [-180, 180].
- `equation_of_time`: minutes; apparent minus mean solar time; [-30, 30].

**Result:** Hour angle in degrees, [-180, 180).

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### sunset_hour_angle

**In plain words:** Finds how far after solar noon sunset occurs. Use it to estimate day length without air bending.

**Inputs:**

- `latitude`: degrees north; site latitude; [-90, 90].
- `declination`: degrees; Sun angle north of the equator; [-24, 24].

**Result:** Sunset hour angle in degrees; 180 for polar day and 0 for polar night.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### daily_extraterrestrial_horizontal

**In plain words:** Estimates the sunlight energy for a whole day before air weakens it. Use it as a reference for daily sunlight on level ground.

**Inputs:**

- `latitude`: degrees north; site latitude; [-90, 90].
- `declination`: degrees; Sun angle north of the equator; [-24, 24].
- `dni_extra`: W/m²; sunlight outside the atmosphere, held constant for the day; at least 0.

**Result:** Daily horizontal irradiation in Wh/m².

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### reindl_sky_diffuse

**In plain words:** Estimates scattered sky light on a sloped panel with extra brightness near the Sun and horizon. Use it as the Reindl alternative to a uniformly bright sky.

**Inputs:**

- `surface_tilt`: degrees; surface slope; [0, 180].
- `surface_azimuth`: degrees eastward from north; surface direction; [-360, 360].
- `solar_zenith`: degrees from vertical; Sun position; [0, 180].
- `solar_azimuth`: degrees eastward from north; Sun direction; [-360, 360].
- `dni`: W/m²; direct sunlight on a surface facing the Sun; at least 0.
- `ghi`: W/m²; all sunlight on a horizontal surface; at least 0.
- `dhi`: W/m²; scattered sunlight on a horizontal surface; at least 0.
- `dni_extra`: W/m²; direct sunlight outside the atmosphere; greater than 0.

**Result:** Sky diffuse irradiance on the panel, in the input irradiance unit.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### perez_sky_diffuse

**In plain words:** Estimates scattered sky light on a sloped panel with the Perez 1990 model. Use it when you want the model that most solar energy programs use as the standard.

**Call:** `perez_sky_diffuse(surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni, dhi, dni_extra, airmass_absolute)`. R has double precision only, so there is no `_f32` form.

**Inputs:**

- `surface_tilt`: degrees; surface slope; [0, 180].
- `surface_azimuth`: degrees eastward from north; surface direction; [-360, 360].
- `solar_zenith`: degrees from vertical; Sun position; [0, 180].
- `solar_azimuth`: degrees eastward from north; Sun direction; [-360, 360].
- `dni`: W/m²; direct sunlight on a surface facing the Sun; at least 0.
- `dhi`: W/m²; scattered sunlight on a horizontal surface; at least 0.
- `dni_extra`: W/m²; direct sunlight outside the atmosphere; greater than 0.
- `airmass_absolute`: none; absolute air mass; at least 0.

**Result:** Sky diffuse irradiance on the panel, in W/m². A sum below 0 gives 0.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite. R stops with an error that names the input.

### perez_components

**In plain words:** Gives the three parts of the Perez sky light on a sloped panel: even, around the Sun and at the horizon.

**Call:** `perez_components(surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni, dhi, dni_extra, airmass_absolute)`. The inputs are those of `perez_sky_diffuse`. R has double precision only.

**Result:** A named numeric vector with `isotropic`, `circumsolar` and `horizon`, in W/m².

**It fails when:** An input breaks its stated rule, or a calculated result is not finite. R stops with an error that names the input.

### klucher_sky_diffuse

**In plain words:** Estimates scattered sky light on a sloped panel with uneven sky brightness. Use it as the Klucher alternative to a uniformly bright sky.

**Inputs:**

- `surface_tilt`: degrees; surface slope; [0, 180].
- `surface_azimuth`: degrees eastward from north; surface direction; [-360, 360].
- `solar_zenith`: degrees from vertical; Sun position; [0, 180].
- `solar_azimuth`: degrees eastward from north; Sun direction; [-360, 360].
- `ghi`: W/m²; all sunlight on a horizontal surface; at least 0.
- `dhi`: W/m²; scattered sunlight on a horizontal surface; at least 0.

**Result:** Sky diffuse irradiance on the panel, in the input irradiance unit.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### king_sky_diffuse

**In plain words:** Estimates scattered sky light on a sloped panel with a correction based on Sun height. Use it as the King alternative to a uniformly bright sky.

**Inputs:**

- `surface_tilt`: degrees; surface slope; [0, 180].
- `solar_zenith`: degrees from vertical; Sun position; [0, 180].
- `ghi`: W/m²; all sunlight on a horizontal surface; at least 0.
- `dhi`: W/m²; scattered sunlight on a horizontal surface; at least 0.

**Result:** Sky diffuse irradiance on the panel, in the input irradiance unit.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### panel_energy_day

**In plain words:** Gives the clear-sky energy that one panel receives in one day, in one record. Use it when you want the answer for a whole task and not the small functions one by one.

Call `panel_energy_day(year, month, day, utc_offset_hours, site, panel, sky, steps)`. `site` is the six numbers of a site, `panel` is `c(tilt, azimuth, area_m2, efficiency)` and `sky` is `c(linke_turbidity, albedo, solar_constant, delta_t)`. `steps` is in [24, 86400].

**Result:** a named vector: beam, sky_diffuse, ground_reflected, plane_energy and horizontal_energy in Wh/m^2, peak_irradiance in W/m^2, peak_hour (`NA` when the day has no peak hour), sun_hours, output_kwh in kWh and has_peak_hour.

**It fails when:** An input breaks its stated rule. The test is in `r/tests/testthat/test-calls.R`.

### sun_rise_transit_set

**In plain words:** Estimates sunrise, local solar noon and sunset for one day. Use it to find the hours with daylight.

**Inputs:**

- `jd_0h_ut`: UT days; Julian day at midnight, ending in .5; [990557.5, 3912880.5], with both neighbouring days in that range.
- `delta_t`: seconds; TT minus UT; [-8000, 8000].
- `site`: `Site`, the observer location and air conditions:
  - `latitude`: degrees north; site latitude; [-90, 90].
  - `longitude`: degrees east; site longitude; [-180, 180].
  - `elevation`: m above sea level; site height; at least -6500000.
  - `pressure`: millibar (hPa); local air pressure; (0, 5000].
  - `temperature`: °C; local air temperature; [-273, 6000].
  - `atmospheric_refraction`: degrees; air bending at sunrise and sunset; [-5, 5].

**Result:** `SunTimes`: sunrise, transit and sunset as UT day fractions relative to the supplied midnight; corrections may move events outside [0, 1), and events can cross midnight.

**It fails when:** An input breaks its stated rule, a neighbouring day is outside the SPA range, no sunrise or sunset crossing exists (including polar day, polar night or tangency), or a result is not finite.

### analytic_sun_position

**In plain words:** Finds a simple Sun direction from its seasonal position and time of day. Use it when you do not need air bending or observer-distance corrections.

**Inputs:**

- `latitude`: degrees north; site latitude; [-90, 90].
- `declination`: degrees; Sun angle north of the equator; [-24, 24].
- `hour_angle`: degrees; Sun angle relative to local noon; [-180, 180].

**Result:** Pair (zenith, azimuth) in degrees; azimuth [0, 360), using the SPA direction convention at straight up or straight down.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### sapm_iam

**In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the Sandia polynomial model to adjust direct light for this loss.

**Inputs:**

- `aoi`: degrees from the surface normal; light entry angle; [0, 180].
- `b`: six coefficients, all finite; coefficient i has units degrees raised to -i.

**Result:** IAM, dimensionless; zero at AOI at least 90 degrees.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### table_iam

**In plain words:** Finds an angle loss factor from your own measurements. Use it when you have a table for the panel instead of model coefficients.

**Inputs:**

- `aoi`: degrees from the surface normal; light entry angle; [0, 180].
- `angles`: degrees; at least two strictly increasing table angles in [0, 90].
- `values`: dimensionless; one finite nonnegative loss factor per angle.

**Result:** IAM, dimensionless; uses the first or last value outside the table angle span, including beyond 90 degrees.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### desoto_parameters

**Call:** `desoto_parameters(s, t_cell, alpha_sc, a_ref, il_ref, i0_ref, rsh_ref, rs, eg_ref, deg_dt)`. R has double precision only, so there is no `_f32` form.

**In plain words:** Calculates the five circuit values of a solar module at the sunlight and cell temperature you give.

**Inputs:**

- `s`: W/m²; effective irradiance, with the air mass modifier; at least 0.
- `t_cell`: °C; cell temperature; above -273.15.
- `alpha_sc`: A/K; short-circuit current temperature coefficient.
- `a_ref`: V; ideality factor at 25 °C; greater than 0.
- `il_ref`: A; photocurrent at 1000 W/m² and 25 °C; at least 0.
- `i0_ref`: A; saturation current at reference; greater than 0.
- `rsh_ref`: ohm; shunt resistance at reference; greater than 0, infinite allowed.
- `rs`: ohm; series resistance; at least 0.
- `eg_ref`: eV; band gap at 25 °C; greater than 0.
- `deg_dt`: 1/K; band gap temperature coefficient.

**Result:** A record with `il` (A), `i0` (A), `a` (V), `rs` (ohm) and `rsh` (ohm; infinite at zero irradiance).

**It fails when:** An input breaks its stated rule, or a calculated result is not finite. The photocurrent must not fall below 0.

**Record result:** A named numeric vector with `il`, `i0`, `a`, `rs`, `rsh`. R stops with an error that names the input.

**Example:**

```r
library(ricemathsolar)
r <- desoto_parameters(1000, 25, 0.003, 1.8, 6, 1e-10, 300, 0.3, 1.121, -0.0002677)
cat("il", sprintf("%.6f", r[["il"]]), "\n")
cat("rsh", sprintf("%.6f", r[["rsh"]]), "\n")
```

```text
il 6.000000
rsh 300.000000
```

### current_at_voltage

**Call:** `current_at_voltage(v, il, i0, a, rs, rsh)`. R has double precision only, so there is no `_f32` form.

**In plain words:** Calculates the current a solar module gives at a terminal voltage.

**Inputs:**

- `v`: V; terminal voltage; at least 0.
- `il`: A; photocurrent; at least 0.
- `i0`: A; diode saturation current; greater than 0.
- `a`: V; modified ideality factor; greater than 0.
- `rs`: ohm; series resistance; at least 0.
- `rsh`: ohm; shunt resistance; greater than 0, infinite allowed.

**Result:** Current in A.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite. R stops with an error that names the input.

**Example:**

```r
library(ricemathsolar)
r <- current_at_voltage(30, 6, 1e-10, 1.8, 0.3, 300)
cat(sprintf("%.6f", r), "\n")
```

```text
5.889492
```

### voltage_at_current

**Call:** `voltage_at_current(i, il, i0, a, rs, rsh)`. R has double precision only, so there is no `_f32` form.

**In plain words:** Calculates the voltage a solar module gives at a current.

**Inputs:**

- `i`: A; current; from 0 to `il`.
- `il`: A; photocurrent; at least 0.
- `i0`: A; diode saturation current; greater than 0.
- `a`: V; modified ideality factor; greater than 0.
- `rs`: ohm; series resistance; at least 0.
- `rsh`: ohm; shunt resistance; greater than 0, infinite allowed.

**Result:** Voltage in V.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite. `i` above `il` is an error. R stops with an error that names the input.

**Example:**

```r
library(ricemathsolar)
r <- voltage_at_current(3, 6, 1e-10, 1.8, 0.3, 300)
cat(sprintf("%.6f", r), "\n")
```

```text
42.435207
```

### open_circuit_voltage

**Call:** `open_circuit_voltage(il, i0, a, rs, rsh)`. R has double precision only, so there is no `_f32` form.

**In plain words:** Calculates the voltage of a solar module with no current.

**Inputs:**

- `il`: A; photocurrent; at least 0.
- `i0`: A; diode saturation current; greater than 0.
- `a`: V; modified ideality factor; greater than 0.
- `rs`: ohm; series resistance; at least 0.
- `rsh`: ohm; shunt resistance; greater than 0, infinite allowed.

**Result:** Voltage in V.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite. R stops with an error that names the input.

**Example:**

```r
library(ricemathsolar)
r <- open_circuit_voltage(6, 1e-10, 1.8, 0.3, 300)
cat(sprintf("%.6f", r), "\n")
```

```text
44.626510
```

### short_circuit_current

**Call:** `short_circuit_current(il, i0, a, rs, rsh)`. R has double precision only, so there is no `_f32` form.

**In plain words:** Calculates the current of a solar module with no voltage.

**Inputs:**

- `il`: A; photocurrent; at least 0.
- `i0`: A; diode saturation current; greater than 0.
- `a`: V; modified ideality factor; greater than 0.
- `rs`: ohm; series resistance; at least 0.
- `rsh`: ohm; shunt resistance; greater than 0, infinite allowed.

**Result:** Current in A.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite. R stops with an error that names the input.

**Example:**

```r
library(ricemathsolar)
r <- short_circuit_current(6, 1e-10, 1.8, 0.3, 300)
cat(sprintf("%.6f", r), "\n")
```

```text
5.994006
```

### max_power_point

**Call:** `max_power_point(il, i0, a, rs, rsh)`. R has double precision only, so there is no `_f32` form.

**In plain words:** Finds the voltage and current where a solar module gives the most power.

**Inputs:**

- `il`: A; photocurrent; at least 0.
- `i0`: A; diode saturation current; greater than 0.
- `a`: V; modified ideality factor; greater than 0.
- `rs`: ohm; series resistance; at least 0.
- `rsh`: ohm; shunt resistance; greater than 0, infinite allowed.

**Result:** A record with `v_mp` (V), `i_mp` (A), `p_mp` (W), `i_sc` (A), `v_oc` (V) and `fill_factor` (`p_mp / (i_sc v_oc)`, 0 if that product is 0).

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Record result:** A named numeric vector with `v_mp`, `i_mp`, `p_mp`, `i_sc`, `v_oc`, `fill_factor`. R stops with an error that names the input.

**Example:**

```r
library(ricemathsolar)
r <- max_power_point(6, 1e-10, 1.8, 0.3, 300)
cat("v_mp", sprintf("%.6f", r[["v_mp"]]), "\n")
cat("i_mp", sprintf("%.6f", r[["i_mp"]]), "\n")
cat("p_mp", sprintf("%.6f", r[["p_mp"]]), "\n")
cat("fill_factor", sprintf("%.6f", r[["fill_factor"]]), "\n")
```

```text
v_mp 37.447842
i_mp 5.594075
p_mp 209.486018
fill_factor 0.783150
```

## Uncertain numbers

For the plain and the uncertain call side by side, see the [guide on numbers with an uncertainty](https://github.com/ricemath/ricemath-solar/blob/main/docs/guide/numbers-with-an-uncertainty.md).

Plain calls do not change. A call with plain numbers gives the same result, the same type and the same errors as before.

You can pass a value that has an uncertainty to a function that has an uncertain form. The value must have the S3 class `uncertain`. You give the package two accessor functions, `nominal()` and `std_dev()`, and the operators `+`, `-` and `*` for your class. The package does not need any other package. If you define `covariance(x, y)`, the package uses it for linked inputs.

The same call with a plain number and with an uncertain number:

```r
library(ricemathsolar)

# A small class: a nominal value and an independent standard deviation.
uncertain <- function(nominal, std_dev) structure(list(nominal = nominal, std_dev = std_dev), class = "uncertain")
nominal <- function(x) if (inherits(x, "uncertain")) x$nominal else x
std_dev <- function(x) if (inherits(x, "uncertain")) x$std_dev else 0
Ops.uncertain <- function(e1, e2) {
  value <- get(.Generic)(nominal(e1), nominal(e2))
  spread <- if (.Generic == "*") abs(if (inherits(e1, "uncertain")) nominal(e2) else nominal(e1)) * max(std_dev(e1), std_dev(e2))
            else sqrt(std_dev(e1)^2 + std_dev(e2)^2)
  uncertain(value, spread)
}

plain <- faiman_temperature(800, 25, 2, 25, 6)
measured <- faiman_temperature(uncertain(800, 5), 25, 2, 25, 6)
cat(sprintf("plain:     %.4f\n", plain))
cat(sprintf("uncertain: %.4f +/- %.4f\n", nominal(measured), std_dev(measured)))
```

```text
plain:     46.6216
uncertain: 46.6216 +/- 0.1351
```

The result is `value + sum(g * (x - nominal(x)))`, made with your operators. So the links that your class keeps between values survive the call. A result near a limit gives a warning of class `near_limit`; its field `inputs` names the input. A function with several results (for example `erbs`) returns an object of class `uncertain_record`: a field that has no value is `NA`, and `print` shows the reason. A list of uncertain values in an array argument gives an error of class `ricemathsolar_type_error`. A bad `std_dev` gives an error that names `std_dev`.

## Bulk calls

Use `bulk_call(name, inputs)` for a table with many rows: one call of the C library runs the function on every row. `inputs` is a list, or a data frame, of numeric columns in the order of the plain function. It returns a list with `value` and `status`. A bad row is `NA` in `value` and its code is in `status`; the other rows are computed.

```r
r <- bulk_call("ross_temperature", list(c(800, -1, 400), 20, 45))
r$value   # the second value is NA
r$status  # 0 1 0
```

Statistics of the results are optional named arguments; the C library calculates them in the same pass, not R. `summary = TRUE` gives count, failed, mean, std_dev and the smallest and largest value with their row. `limits = c(25, 40)` counts the rows below and at or above each limit. `histogram = c(low, high, bins)` gives the bin counts and the rows below and above. `first_row` is the number of the first row of the call in the whole table (rows count from 0), and `values = FALSE` returns no `value` vector. The result then has a field `stats`. `bulk_stats_merge(a$stats, b$stats)` joins the statistics of two parts; the result equals the statistics of the joined rows. A call with no statistics argument is as before.

```r
r <- bulk_call("ross_temperature", list(c(800, -1, 400), 20, 45), summary = TRUE)
r$stats$summary$count   # 2
r$stats$summary$failed  # 1
```

Each row is the plain function of the same name, so its sources are those of that function. An input of length 1 is used for every row. A function has at most 8 inputs. The status codes are 0 ok, 1 invalid input, 2 no value. The [guide to bulk data](https://github.com/ricemath/ricemath-solar/blob/main/docs/guide/bulk-data.md) has the rules for every language.

## Release notes

Newest first. These notes list only what an R user can see.

- **Unreleased:** R users can install `ricemathsolar` from the source folder. It has no package-registry release. It gives the Sun position, sunrise and sunset, clear-sky, split and combine, sloped panel, light entry loss and panel temperature functions that this page lists.

The full list of changes is in the [CHANGELOG](https://github.com/ricemath/ricemath-solar/blob/main/CHANGELOG.md).

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-solar/issues).
The source is in the folder [r](https://github.com/ricemath/ricemath-solar/tree/main/r).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-solar/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-solar/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
