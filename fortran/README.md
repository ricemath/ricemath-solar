# ricemath-solar, for Fortran

**Languages:** [Rust](https://github.com/ricemath/ricemath-solar/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-solar/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-solar/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-solar/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-solar/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-solar/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-solar/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-solar/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-solar/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-solar/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-solar/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-solar/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-solar/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-solar/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-solar/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-solar/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-solar/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-solar/blob/main/vb/README.md)

This library helps you estimate sunlight on a solar panel.
It tells you where the Sun will be for a place and time.
It estimates how much sunlight reaches the panel.
It also estimates how hot the panel will get.
Engineers and programmers can use these results to plan a solar energy system.
For example, you can compare a flat panel with one that slopes toward the south.

The Fortran package is a module named `ricemath_solar`. It uses `iso_c_binding` to call the C library of this project. Each function returns a status number and gives its result in the last argument before the optional `detail`.

## Install

You need a Fortran 2018 compiler such as gfortran, the Fortran package manager `fpm`, and the C library `libricemath_solar_capi.a`.
Get the source from the [source folder](https://github.com/ricemath/ricemath-solar/tree/main/fortran).
Build the C library with `cargo build --release -p ricemath-solar-capi`.
Then run this command in the `fortran` folder:

```sh
fpm build --link-flag "../target/release/libricemath_solar_capi.a -ldl -lpthread -lm"
```

To use the module in your own project, add the folder to the `[dependencies]` of your `fpm.toml`:

```toml
[dependencies]
ricemath-solar = { path = "ricemath-solar/fortran" }
```

## Quick start

This program calculates module temperature, then makes a call that fails:

```fortran
program example
  use, intrinsic :: iso_c_binding
  use ricemath_solar
  implicit none
  integer(c_int32_t) :: status
  real(c_double) :: t, jd

  status = rm_solar_sandia_module_temperature(0.0_c_double, -20.0_c_double, 0.0_c_double, &
                                              -3.47_c_double, -0.0594_c_double, t)
  if (status == RM_SOLAR_OK) print '(a,f0.1)', 'module temperature: ', t

  status = rm_solar_julian_day(2026_c_int32_t, 13_c_int32_t, 1.0_c_double, jd)
  if (status /= RM_SOLAR_OK) print '(a,a)', 'error: ', rm_solar_error_name(status)
end program example
```

Output:

```text
module temperature: -20.0
error: invalid_input
```

## Functions

Each function returns an `integer(c_int32_t)` status. Read the status as shown in Errors. The inputs are `real(c_double)` unless a table says otherwise. Angles are in degrees.

### julian_day

Fortran name: `rm_solar_julian_day`. The `_f32` version takes and gives `real(c_float)`.

**In plain words:** Turns a calendar date into a continuous day count. Use it to supply a time to a Sun position calculation.

**Inputs:**

- `year`: year number; calendar year; integer [-2000, 6000].
- `month`: month number; January is 1; integer [1, 12].
- `day`: days; day of month with a fraction for time; [1, 32).

**Result:** Julian day in days. Year 0 means 1 BCE. Days after the end of a month roll into the next month.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### unix_to_julian_day

Fortran name: `rm_solar_unix_to_julian_day`. The `_f32` version takes and gives `real(c_float)`.

**In plain words:** Turns a computer time stamp into a continuous day count. Use it when your time is in seconds since 1970.

**Inputs:**

- `seconds`: seconds since 1970-01-01 00:00 UTC; any finite value; leap seconds are not counted.

**Result:** Julian day in days.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### spa_geocentric

Fortran name: `rm_solar_spa_geocentric`. The `_f32` version takes and gives `real(c_float)`.

**In plain words:** Finds the Sun position as seen from the centre of Earth. Calculate it once when several sites need the position at the same time.

**Inputs:**

- `jd`: UT days; Julian day; [990557.5, 3912880.5].
- `delta_t`: seconds; TT minus UT; [-8000, 8000].

**Result:** `Geocentric`: heliocentric_longitude, heliocentric_latitude, nutation_longitude, nutation_obliquity, true_obliquity, apparent_longitude, apparent_sidereal_time, right_ascension and declination in degrees; radius_vector in AU; equation_of_time in minutes.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### spa_topocentric

Fortran name: `rm_solar_spa_topocentric`. The `_f32` version takes and gives `real(c_float)`.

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

Fortran name: `rm_solar_solar_position`. The `_f32` version takes and gives `real(c_float)`.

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

### panel_energy_day

Fortran name: `rm_solar_panel_energy_day`. It has no `_f32` version.

**In plain words:** Gives the clear-sky energy that a tilted panel receives in one local day, in one record.

**Inputs:** `year`, `month` and `day` (a real calendar date); `utc_offset_hours` in [-14, 14]; `site` (`rm_solar_site`); `panel` (`rm_solar_panel`: tilt and azimuth in degrees, `area_m2`, `efficiency`); `sky` (`rm_solar_clear_sky`: `linke_turbidity` at least 1, `albedo`, `solar_constant`, `delta_t`); `steps` in [24, 86400].

**Result:** `rm_solar_panel_energy_day_record`: beam, sky_diffuse, ground_reflected, plane_energy and horizontal_energy in Wh/m^2, peak_irradiance in W/m^2, peak_hour, sun_hours, output_kwh in kWh and has_peak_hour (0 when the day has no peak hour).

**It fails when:** An input breaks its stated rule, or a calculated result is not finite. The test is `fortran/test/panel_energy_day.f90`.

### sun_rise_transit_set

Fortran name: `rm_solar_sun_rise_transit_set`. The `_f32` version takes and gives `real(c_float)`.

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

### hour_angle

Fortran name: `rm_solar_hour_angle`. The `_f32` version takes and gives `real(c_float)`.

**In plain words:** Tells you how far the Sun is from local solar noon. Use it before a simple Sun direction calculation.

**Inputs:**

- `hours_ut`: UT hours since midnight; [0, 24].
- `longitude`: degrees east; site longitude; [-180, 180].
- `equation_of_time`: minutes; apparent minus mean solar time; [-30, 30].

**Result:** Hour angle in degrees, [-180, 180).

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### analytic_sun_position

Fortran name: `rm_solar_analytic_sun_position`. The `_f32` version takes and gives `real(c_float)`.

**In plain words:** Finds a simple Sun direction from its seasonal position and time of day. Use it when you do not need air bending or observer-distance corrections.

**Inputs:**

- `latitude`: degrees north; site latitude; [-90, 90].
- `declination`: degrees; Sun angle north of the equator; [-24, 24].
- `hour_angle`: degrees; Sun angle relative to local noon; [-180, 180].

**Result:** Pair (zenith, azimuth) in degrees; azimuth [0, 360), using the SPA direction convention at straight up or straight down.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### sunset_hour_angle

Fortran name: `rm_solar_sunset_hour_angle`. The `_f32` version takes and gives `real(c_float)`.

**In plain words:** Finds how far after solar noon sunset occurs. Use it to estimate day length without air bending.

**Inputs:**

- `latitude`: degrees north; site latitude; [-90, 90].
- `declination`: degrees; Sun angle north of the equator; [-24, 24].

**Result:** Sunset hour angle in degrees; 180 for polar day and 0 for polar night.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### delta_t

Fortran name: `rm_solar_delta_t`. The `_f32` version takes and gives `real(c_float)`.

**In plain words:** Finds the difference between Terrestrial Time and Universal Time, in seconds, for a decimal year. Use it as the `delta_t` input of the Sun position functions.

**Inputs:**

- `year`: decimal year; for example 2000.5 is mid 2000; finite.

**Result:** Delta-T in seconds.

**It fails when:** The year is not finite.

**Example:** `status = rm_solar_delta_t(2000.0_c_double, out)` gives `out` = 63.86 (seconds, to 1e-9).

### daily_extraterrestrial_horizontal

Fortran name: `rm_solar_daily_extraterrestrial_horizontal`. The `_f32` version takes and gives `real(c_float)`.

**In plain words:** Estimates the sunlight energy for a whole day before air weakens it. Use it as a reference for daily sunlight on level ground.

**Inputs:**

- `latitude`: degrees north; site latitude; [-90, 90].
- `declination`: degrees; Sun angle north of the equator; [-24, 24].
- `dni_extra`: W/m²; sunlight outside the atmosphere, held constant for the day; at least 0.

**Result:** Daily horizontal irradiation in Wh/m².

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### cos_angle_of_incidence

Fortran name: `rm_solar_cos_angle_of_incidence`. The `_f32` version takes and gives `real(c_float)`.

**In plain words:** Tells you how directly sunlight strikes a surface. Use it to compare panel directions.

**Inputs:**

- `surface_tilt`: degrees; surface slope; [0, 180].
- `surface_azimuth`: degrees eastward from north; surface direction; [-360, 360].
- `solar_zenith`: degrees from vertical; Sun position; [0, 180].
- `solar_azimuth`: degrees eastward from north; Sun direction; [-360, 360].

**Result:** Dimensionless cosine in [-1, 1]; negative means the Sun is behind the surface.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### relative_air_mass

Fortran name: `rm_solar_relative_air_mass`. The `_f32` version takes and gives `real(c_float)`.

**In plain words:** Estimates how much air sunlight passes through. Use it to estimate how strongly the air weakens sunlight.

**Inputs:**

- `zenith`: degrees from vertical; Sun position; [0, 180].

**Result:** Relative air mass, dimensionless.

**It fails when:** Zenith is not finite or outside [0, 180], or the Sun is below the horizon (zenith greater than 90 degrees).

### absolute_air_mass

Fortran name: `rm_solar_absolute_air_mass`. The `_f32` version takes and gives `real(c_float)`.

**In plain words:** Adjusts the sunlight path through air for local pressure. Use it at a site above or below sea level.

**Inputs:**

- `relative_air_mass`: dimensionless; uncorrected air mass; greater than 0.
- `pressure`: Pa; local air pressure; greater than 0.

**Result:** Pressure-corrected air mass, dimensionless.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### extraterrestrial_irradiance

Fortran name: `rm_solar_extraterrestrial_irradiance`. The `_f32` version takes and gives `real(c_float)`.

**In plain words:** Estimates sunlight power outside the air around Earth for a day of the year. Use it as the starting light level for a sunlight model.

**Inputs:**

- `day_of_year`: days; January 1 at midnight is 1; [1, 367).
- `solar_constant`: W/m²; reference sunlight power; greater than 0.

**Result:** Direct normal irradiance in W/m².

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### tracker_ideal_rotation

Fortran name: `rm_solar_tracker_ideal_rotation`. The `_f32` version takes and gives `real(c_float)`.

**In plain words:** Finds the turn that points a panel toward the Sun around one axis. Use it before you apply movement limits or row shade control.

**Inputs:**

- `solar_zenith`: degrees from vertical; Sun position; [0, 180].
- `solar_azimuth`: degrees eastward from north; Sun direction; [-360, 360].
- `axis_tilt`: degrees; axis slope above horizontal; [0, 90).
- `axis_azimuth`: degrees eastward from north; direction in which axis rises; [-360, 360].

**Result:** Rotation in degrees; positive is clockwise when looking along the axis azimuth.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### tracker_rotation

Fortran name: `rm_solar_tracker_rotation`. The `_f32` version takes and gives `real(c_float)`.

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

Fortran name: `rm_solar_tracker_surface`. The `_f32` version takes and gives `real(c_float)`.

**In plain words:** Tells you the slope and direction of a panel after a tracker turns it. Use these angles to calculate light on the panel.

**Inputs:**

- `rotation`: degrees; tracker turn; [-180, 180].
- `axis_tilt`: degrees; axis slope above horizontal; [0, 90).
- `axis_azimuth`: degrees eastward from north; direction in which axis rises; [-360, 360].

**Result:** Pair (tilt, azimuth) in degrees; azimuth [0, 360).

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### profile_angle

Fortran name: `rm_solar_profile_angle`. The `_f32` version takes and gives `real(c_float)`.

**In plain words:** Finds the Sun height in a vertical slice across a panel row. Use it to calculate shade from the row in front.

**Inputs:**

- `solar_zenith`: degrees from vertical; Sun position; [0, 180].
- `solar_azimuth`: degrees eastward from north; Sun direction; [-360, 360].
- `surface_azimuth`: degrees eastward from north; surface direction; [-360, 360].

**Result:** Profile angle in degrees.

**It fails when:** An input breaks its stated rule, zenith is greater than 90 degrees, or a result is not finite.

### masking_angle

Fortran name: `rm_solar_masking_angle`. The `_f32` version takes and gives `real(c_float)`.

**In plain words:** Finds how high the next row blocks the sky from a point on a panel. Use it to estimate lost sky light.

**Inputs:**

- `surface_tilt`: degrees; row slope; [0, 90].
- `gcr`: dimensionless; row width divided by row spacing; (0, 1].
- `slant_height`: dimensionless; point height along the panel, 0 at bottom and 1 at top; [0, 1].

**Result:** Masking angle in degrees.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### row_shaded_fraction

Fortran name: `rm_solar_row_shaded_fraction`. The `_f32` version takes and gives `real(c_float)`.

**In plain words:** Estimates what part of a panel row is shaded by the row in front. Use it for long rows on flat ground.

**Inputs:**

- `profile_angle`: degrees; Sun height in the row slice; [0, 180].
- `surface_tilt`: degrees; row slope; [0, 90].
- `gcr`: dimensionless; row width divided by row spacing; (0, 1].

**Result:** Shaded fraction, dimensionless, [0, 1].

**It fails when:** An input breaks its stated rule, profile_angle plus surface_tilt is zero or at least 180 degrees, or no front-side light exists.

### masked_sky_view_factor

Fortran name: `rm_solar_masked_sky_view_factor`. The `_f32` version takes and gives `real(c_float)`.

**In plain words:** Estimates how much sky light remains after another row blocks part of the view. Use it to reduce sky light on a fixed row.

**Inputs:**

- `surface_tilt`: degrees; row slope; [0, 90].
- `masking_angle`: degrees; obstruction height; [0, 90].

**Result:** Sky view factor, dimensionless.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### haurwitz_ghi

Fortran name: `rm_solar_haurwitz_ghi`. The `_f32` version takes and gives `real(c_float)`.

**In plain words:** Estimates sunlight on level ground when the sky is clear. Use it when only the Sun height is available.

**Inputs:**

- `zenith`: degrees from vertical; Sun position; [0, 180].

**Result:** GHI in W/m²; zero at zenith at least 90 degrees.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### ineichen_perez

Fortran name: `rm_solar_ineichen_perez`. The `_f32` version takes and gives `real(c_float)`.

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

Fortran name: `rm_solar_clearness_index`. The `_f32` version takes and gives `real(c_float)`.

**In plain words:** Compares sunlight on level ground with sunlight before it enters the air. Use it to estimate the share of scattered light.

**Inputs:**

- `ghi`: W/m²; all sunlight on a horizontal surface; at least 0.
- `zenith`: degrees from vertical; Sun position; [0, 180].
- `dni_extra`: W/m²; direct sunlight outside the atmosphere; greater than 0.

**Result:** Clearness index, dimensionless, capped at 1.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### erbs_diffuse_fraction

Fortran name: `rm_solar_erbs_diffuse_fraction`. The `_f32` version takes and gives `real(c_float)`.

**In plain words:** Estimates the share of sunlight that comes from the sky rather than straight from the Sun. Use it with an existing clearness index and the Erbs model.

**Inputs:**

- `clearness_index`: dimensionless; sunlight fraction relative to outside the atmosphere; [0, 1].

**Result:** Diffuse fraction, dimensionless.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### erbs

Fortran name: `rm_solar_erbs`. The `_f32` version takes and gives `real(c_float)`.

**In plain words:** Splits measured sunlight on level ground into direct and scattered parts. Use it when you have total sunlight but need both parts with the Erbs model.

**Inputs:**

- `ghi`: W/m²; all sunlight on a horizontal surface; at least 0.
- `zenith`: degrees from vertical; Sun position; [0, 180].
- `dni_extra`: W/m²; direct sunlight outside the atmosphere; greater than 0.

**Result:** `Components` with ghi, dni and dhi in the input irradiance unit; at zenith at least 87 degrees dni is zero and dhi equals ghi.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### boland_diffuse_fraction

Fortran name: `rm_solar_boland_diffuse_fraction`. The `_f32` version takes and gives `real(c_float)`.

**In plain words:** Estimates the share of sunlight that comes from the sky rather than straight from the Sun. Use it with an existing clearness index and the Boland model.

**Inputs:**

- `clearness_index`: dimensionless; sunlight fraction relative to outside the atmosphere; [0, 1].
- `a`: dimensionless; model fit coefficient; any finite value.
- `b`: dimensionless; model fit coefficient; any finite value.

**Result:** Diffuse fraction, dimensionless.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### boland

Fortran name: `rm_solar_boland`. The `_f32` version takes and gives `real(c_float)`.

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

Fortran name: `rm_solar_orgill_hollands_diffuse_fraction`. The `_f32` version takes and gives `real(c_float)`.

**In plain words:** Estimates the share of sunlight that comes from the sky rather than straight from the Sun. Use it with an existing clearness index and the Orgill and Hollands model.

**Inputs:**

- `clearness_index`: dimensionless; sunlight fraction relative to outside the atmosphere; [0, 1].

**Result:** Diffuse fraction, dimensionless.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### orgill_hollands

Fortran name: `rm_solar_orgill_hollands`. The `_f32` version takes and gives `real(c_float)`.

**In plain words:** Splits measured sunlight on level ground into direct and scattered parts. Use it when you have total sunlight but need both parts with the Orgill and Hollands model.

**Inputs:**

- `ghi`: W/m²; all sunlight on a horizontal surface; at least 0.
- `zenith`: degrees from vertical; Sun position; [0, 180].
- `dni_extra`: W/m²; direct sunlight outside the atmosphere; greater than 0.

**Result:** `Components` with ghi, dni and dhi in the input irradiance unit; at zenith at least 87 degrees dni is zero and dhi equals ghi.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### closure_dni

Fortran name: `rm_solar_closure_dni`. The `_f32` version takes and gives `real(c_float)`.

**In plain words:** Finds direct sunlight when total and scattered sunlight are known. Use it to fill a missing measurement.

**Inputs:**

- `ghi`: W/m²; all sunlight on a horizontal surface; at least 0.
- `dhi`: W/m²; scattered horizontal sunlight; [0, ghi].
- `zenith`: degrees from vertical; Sun position; [0, 180].

**Result:** DNI in the input irradiance unit.

**It fails when:** An input breaks its stated rule, zenith is at least 90 degrees, or the result is not finite.

### closure_ghi

Fortran name: `rm_solar_closure_ghi`. The `_f32` version takes and gives `real(c_float)`.

**In plain words:** Finds total sunlight on level ground from direct and scattered light. Use it to combine the two measured parts.

**Inputs:**

- `dni`: W/m²; direct sunlight on a surface facing the Sun; at least 0.
- `dhi`: W/m²; scattered sunlight on a horizontal surface; at least 0.
- `zenith`: degrees from vertical; Sun position; [0, 180].

**Result:** GHI in the input irradiance unit.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### closure_dhi

Fortran name: `rm_solar_closure_dhi`. The `_f32` version takes and gives `real(c_float)`.

**In plain words:** Finds scattered sunlight when total and direct sunlight are known. Use it to fill a missing measurement.

**Inputs:**

- `ghi`: W/m²; all sunlight on a horizontal surface; at least 0.
- `dni`: W/m²; direct sunlight on a surface facing the Sun; at least 0.
- `zenith`: degrees from vertical; Sun position; [0, 180].

**Result:** DHI in the input irradiance unit.

**It fails when:** An input breaks its stated rule, the calculated scattered light is negative, or the result is not finite.

### clearsky_index

Fortran name: `rm_solar_clearsky_index`. The `_f32` version takes and gives `real(c_float)`.

**In plain words:** Compares measured sunlight with a clear-sky estimate. Use it to see how much clouds reduce sunlight.

**Inputs:**

- `ghi`: W/m²; all sunlight on a horizontal surface; at least 0.
- `clearsky_ghi`: W/m²; modelled clear-sky horizontal sunlight; at least 0.
- `max_index`: dimensionless; upper limit for the returned ratio; greater than 0.

**Result:** Dimensionless ratio capped at max_index; zero if clearsky_ghi is zero.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### airmass_kasten1966

Fortran name: `rm_solar_airmass_kasten1966`. The `_f32` version takes and gives `real(c_float)`.

**In plain words:** Estimates how much air the sunlight crosses compared with a Sun straight overhead, with the Kasten 1966 fit. Use it as the air mass input of the DISC model.

**Inputs:**

- `zenith`: degrees; angle of the Sun from vertical; [0, 90).

**Result:** Relative air mass, dimensionless, at least 1.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite. The status is not 0 and the process goes on.

**Example:**

```fortran
status = rm_solar_airmass_kasten1966(60.0_c_double, out, detail)
print '(f0.6)', out
```

Output: `1.992764`. The test `fortran/test/disc.f90` replays `tests/data/disc.tsv` and `tests/data/disc_f32.tsv` and tests one invalid input.

### disc_kn

Fortran name: `rm_solar_disc_kn`. The `_f32` version takes and gives `real(c_float)`.

**In plain words:** Gives the share of outside-air direct sunlight that reaches the ground in the DISC model. Use it when you already have the clearness index and the air mass.

**Inputs:**

- `kt`: dimensionless; clearness index of the DISC model; [0, 1].
- `airmass`: dimensionless; absolute air mass, above 12 is set to 12; greater than 0.

**Result:** Direct beam transmittance, dimensionless, at least 0.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite. The status is not 0 and the process goes on.

**Example:**

```fortran
status = rm_solar_disc_kn(0.5_c_double, 1.5_c_double, out, detail)
print '(f0.6)', out
```

Output: `0.160475`. The test `fortran/test/disc.f90` replays `tests/data/disc.tsv` and `tests/data/disc_f32.tsv` and tests one invalid input.

### disc

Fortran name: `rm_solar_disc`. The `_f32` version takes and gives `real(c_float)`.

**In plain words:** Splits measured sunlight on level ground into its direct beam part with the DISC model. Use it with hourly data when you want direct normal irradiance.

**Inputs:**

- `ghi`: W/m²; all sunlight on a horizontal surface; at least 0.
- `zenith`: degrees; angle of the Sun from vertical; [0, 90).
- `i0_normal`: W/m²; direct sunlight outside the atmosphere; greater than 0.
- `airmass_absolute`: dimensionless; absolute air mass, above 12 is set to 12; greater than 0.

**Result:** Direct normal irradiance in W/m², at least 0.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite. The status is not 0 and the process goes on.

**Example:**

```fortran
status = rm_solar_disc(600.0_c_double, 40.0_c_double, 1361.0_c_double, 1.3_c_double, out, detail)
print '(f0.6)', out
```

Output: `333.365123`. The test `fortran/test/disc.f90` replays `tests/data/disc.tsv` and `tests/data/disc_f32.tsv` and tests one invalid input.

### isotropic_sky_diffuse

Fortran name: `rm_solar_isotropic_sky_diffuse`. The `_f32` version takes and gives `real(c_float)`.

**In plain words:** Estimates scattered sky light on a sloped panel. Use it when you assume the sky is equally bright in every direction.

**Inputs:**

- `surface_tilt`: degrees; surface slope; [0, 180].
- `dhi`: W/m²; scattered sunlight on a horizontal surface; at least 0.

**Result:** Sky diffuse irradiance on the panel, in the input irradiance unit.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### ground_diffuse

Fortran name: `rm_solar_ground_diffuse`. The `_f32` version takes and gives `real(c_float)`.

**In plain words:** Estimates light that reflects from the ground onto a panel. Add it to the direct and sky light on the panel.

**Inputs:**

- `surface_tilt`: degrees; surface slope; [0, 180].
- `ghi`: W/m²; all sunlight on a horizontal surface; at least 0.
- `albedo`: dimensionless; fraction reflected by the ground; [0, 1].

**Result:** Ground-reflected irradiance on the panel, in the input irradiance unit.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### beam_component

Fortran name: `rm_solar_beam_component`. The `_f32` version takes and gives `real(c_float)`.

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

Fortran name: `rm_solar_hay_davies_sky_diffuse`. The `_f32` version takes and gives `real(c_float)`.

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

### reindl_sky_diffuse

Fortran name: `rm_solar_reindl_sky_diffuse`. The `_f32` version takes and gives `real(c_float)`.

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

### klucher_sky_diffuse

Fortran name: `rm_solar_klucher_sky_diffuse`. The `_f32` version takes and gives `real(c_float)`.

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

Fortran name: `rm_solar_king_sky_diffuse`. The `_f32` version takes and gives `real(c_float)`.

**In plain words:** Estimates scattered sky light on a sloped panel with a correction based on Sun height. Use it as the King alternative to a uniformly bright sky.

**Inputs:**

- `surface_tilt`: degrees; surface slope; [0, 180].
- `solar_zenith`: degrees from vertical; Sun position; [0, 180].
- `ghi`: W/m²; all sunlight on a horizontal surface; at least 0.
- `dhi`: W/m²; scattered sunlight on a horizontal surface; at least 0.

**Result:** Sky diffuse irradiance on the panel, in the input irradiance unit.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### ashrae_iam

Fortran name: `rm_solar_ashrae_iam`. The `_f32` version takes and gives `real(c_float)`.

**In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the ASHRAE model to adjust direct light for this loss.

**Inputs:**

- `aoi`: degrees from the surface normal; light entry angle; [0, 180].
- `b0`: dimensionless; angle-loss coefficient; at least 0.

**Result:** IAM, dimensionless; zero at AOI at least 90 degrees.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### martin_ruiz_iam

Fortran name: `rm_solar_martin_ruiz_iam`. The `_f32` version takes and gives `real(c_float)`.

**In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the Martin and Ruiz model to adjust direct light for this loss.

**Inputs:**

- `aoi`: degrees from the surface normal; light entry angle; [0, 180].
- `a_r`: dimensionless; angle-loss coefficient; greater than 0.

**Result:** IAM, dimensionless; zero at AOI at least 90 degrees.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### physical_iam

Fortran name: `rm_solar_physical_iam`. The `_f32` version takes and gives `real(c_float)`.

**In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the physical glass model to adjust direct light for this loss.

**Inputs:**

- `aoi`: degrees from the surface normal; light entry angle; [0, 180].
- `n`: dimensionless; glass refractive index; at least 1.
- `extinction`: 1/m; glass light absorption rate; at least 0.
- `thickness`: m; glass thickness; at least 0.

**Result:** IAM, dimensionless; zero at AOI at least 90 degrees.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### schlick_iam

Fortran name: `rm_solar_schlick_iam`. The `_f32` version takes and gives `real(c_float)`.

**In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the Schlick model to adjust direct light for this loss.

**Inputs:**

- `aoi`: degrees from the surface normal; light entry angle; [0, 180].

**Result:** IAM, dimensionless; zero at AOI at least 90 degrees.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### sapm_iam

Fortran name: `rm_solar_sapm_iam`. The `_f32` version takes and gives `real(c_float)`.

**In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the Sandia polynomial model to adjust direct light for this loss.

**Inputs:**

- `aoi`: degrees from the surface normal; light entry angle; [0, 180].
- `b`: six coefficients, all finite; coefficient i has units degrees raised to -i.

**Result:** IAM, dimensionless; zero at AOI at least 90 degrees.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### table_iam

Fortran name: `rm_solar_table_iam`. The `_f32` version takes and gives `real(c_float)`.

**In plain words:** Finds an angle loss factor from your own measurements. Use it when you have a table for the panel instead of model coefficients.

**Inputs:**

- `aoi`: degrees from the surface normal; light entry angle; [0, 180].
- `angles`: degrees; at least two strictly increasing table angles in [0, 90].
- `values`: dimensionless; one finite nonnegative loss factor per angle.

**Result:** IAM, dimensionless; uses the first or last value outside the table angle span, including beyond 90 degrees.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### sandia_module_temperature

Fortran name: `rm_solar_sandia_module_temperature`. The `_f32` version takes and gives `real(c_float)`.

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

Fortran name: `rm_solar_sandia_cell_temperature`. The `_f32` version takes and gives `real(c_float)`.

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

Fortran name: `rm_solar_faiman_temperature`. The `_f32` version takes and gives `real(c_float)`.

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

Fortran name: `rm_solar_pvsyst_temperature`. The `_f32` version takes and gives `real(c_float)`.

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

Fortran name: `rm_solar_ross_temperature`. The `_f32` version takes and gives `real(c_float)`.

**In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating with a panel temperature rating.

**Inputs:**

- `poa_global`: W/m²; all sunlight on the panel; at least 0.
- `temp_air`: °C; surrounding air temperature; any finite value.
- `noct`: °C; nominal operating cell temperature; greater than 20, with a finite difference from 20.

**Result:** Temperature in °C.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### noct_simple_temperature

Fortran name: `rm_solar_noct_simple_temperature`. The `_f32` version takes and gives `real(c_float)`.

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

Fortran name: `rm_solar_generic_linear_temperature`. The `_f32` version takes and gives `real(c_float)`.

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

Not in this language: faiman_temperature_batch, pvsyst_temperature_batch, ross_temperature_batch, from_f64, to_f64, abs, min, max, floor, sqrt, powf, exp, exp_m1, ln, ln_1p, sin, cos, tan, asin, acos, atan, atan2, radians, degrees, is_nan, is_finite

### desoto_parameters

Fortran name: `rm_solar_desoto_parameters`. The `_f32` version takes and gives `real(c_float)`. The result is the type `rm_solar_desoto` with the fields il, i0, a, rs, rsh; the `_f32` version uses `..._f32`.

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

### current_at_voltage

Fortran name: `rm_solar_current_at_voltage`. The `_f32` version takes and gives `real(c_float)`. The result is the argument `out`; the status is the return value.

**In plain words:** Calculates the current a solar module gives at a terminal voltage.

**Inputs:**

- `v`: V; terminal voltage; at least 0.
- `il`: A; photocurrent; at least 0.
- `i0`: A; diode saturation current; greater than 0.
- `a`: V; modified ideality factor; greater than 0.
- `rs`: ohm; series resistance; at least 0.
- `rsh`: ohm; shunt resistance; greater than 0, infinite allowed.

**Result:** Current in A.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### voltage_at_current

Fortran name: `rm_solar_voltage_at_current`. The `_f32` version takes and gives `real(c_float)`. The result is the argument `out`; the status is the return value.

**In plain words:** Calculates the voltage a solar module gives at a current.

**Inputs:**

- `i`: A; current; from 0 to `il`.
- `il`: A; photocurrent; at least 0.
- `i0`: A; diode saturation current; greater than 0.
- `a`: V; modified ideality factor; greater than 0.
- `rs`: ohm; series resistance; at least 0.
- `rsh`: ohm; shunt resistance; greater than 0, infinite allowed.

**Result:** Voltage in V.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite. `i` above `il` is an error.

### open_circuit_voltage

Fortran name: `rm_solar_open_circuit_voltage`. The `_f32` version takes and gives `real(c_float)`. The result is the argument `out`; the status is the return value.

**In plain words:** Calculates the voltage of a solar module with no current.

**Inputs:**

- `il`: A; photocurrent; at least 0.
- `i0`: A; diode saturation current; greater than 0.
- `a`: V; modified ideality factor; greater than 0.
- `rs`: ohm; series resistance; at least 0.
- `rsh`: ohm; shunt resistance; greater than 0, infinite allowed.

**Result:** Voltage in V.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### short_circuit_current

Fortran name: `rm_solar_short_circuit_current`. The `_f32` version takes and gives `real(c_float)`. The result is the argument `out`; the status is the return value.

**In plain words:** Calculates the current of a solar module with no voltage.

**Inputs:**

- `il`: A; photocurrent; at least 0.
- `i0`: A; diode saturation current; greater than 0.
- `a`: V; modified ideality factor; greater than 0.
- `rs`: ohm; series resistance; at least 0.
- `rsh`: ohm; shunt resistance; greater than 0, infinite allowed.

**Result:** Current in A.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### max_power_point

Fortran name: `rm_solar_max_power_point`. The `_f32` version takes and gives `real(c_float)`. The result is the type `rm_solar_max_power` with the fields v_mp, i_mp, p_mp, i_sc, v_oc, fill_factor; the `_f32` version uses `..._f32`.

**In plain words:** Finds the voltage and current where a solar module gives the most power.

**Inputs:**

- `il`: A; photocurrent; at least 0.
- `i0`: A; diode saturation current; greater than 0.
- `a`: V; modified ideality factor; greater than 0.
- `rs`: ohm; series resistance; at least 0.
- `rsh`: ohm; shunt resistance; greater than 0, infinite allowed.

**Result:** A record with `v_mp` (V), `i_mp` (A), `p_mp` (W), `i_sc` (A), `v_oc` (V) and `fill_factor` (`p_mp / (i_sc v_oc)`, 0 if that product is 0).

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

## Errors

Every function returns a status. `RM_SOLAR_OK` (0) means the call worked.
Any other value means it failed, and your program goes on.

| Status | Name | Meaning |
| --- | --- | --- |
| 1 | `RM_SOLAR_INVALID_INPUT` | An input breaks its rule |
| 2 | `RM_SOLAR_NO_VALUE` | A result is not finite |
| 3 | `RM_SOLAR_NULL_POINTER` | A required pointer was missing |
| 4 | `RM_SOLAR_PANIC` | The library stopped a fault inside a call |
| 5 | `RM_SOLAR_UNKNOWN_ERROR` | Any other fault |

Call `rm_solar_error_name(status)` to get the short name of a status.
To learn which input is wrong, pass a `type(rm_solar_error_detail)` variable as the last argument.
Then call `rm_solar_field_string(detail)` to get the name of that input.
Read the limits in the entry of that function.

## Numbers with an uncertainty

The plain calls above do not change. This section is for a caller who knows how exact each input is.
Use the module `ricemath_solar_uncertain`. It re-exports `ricemath_solar`, so one `use` statement gives both styles.
Each function that has an uncertain form gets a generic interface with the same name as the plain function.
The plain procedure stays one of the specific procedures of that generic.

A measured number is `type(rm_measured)`: a `value` and a standard deviation `std_dev`. A measured result is
`type(rm_measured_out)`: it also has an integer `note`. A function that returns a record gives a record of measured results,
for example `rm_solar_components_measured_out`. Give the inputs in plain order, then `out`, then the optional arguments
`detail`, `corr` (the correlation matrix, `n` by `n`; leave it out for independent inputs) and `grad`
(the gradient, outputs by inputs).

The plain call and the measured call, side by side:

```fortran
program example_measured
  use, intrinsic :: iso_c_binding
  use ricemath_solar_uncertain
  implicit none
  integer(c_int32_t) :: status
  real(c_double) :: plain
  type(rm_measured_out) :: out

  ! Plain: a number in, a number out.
  status = rm_solar_haurwitz_ghi(45.0_c_double, plain)
  ! Measured: a number with a standard deviation in, a number with a standard deviation and a note out.
  status = rm_solar_haurwitz_ghi(rm_measured(45.0_c_double, 0.5_c_double), out)
  if (status == RM_SOLAR_OK) then
    print '(a,f0.2,a,f0.2)', 'value ', out%value, ' std_dev ', out%std_dev
    if (out%note /= 0) print '(a)', rm_solar_note_text(out%note)
  end if
end program example_measured
```

`out%value` has the same bits as the plain result. The standard deviation is the full sum of the gradient terms
`g(i) g(j) u(i) u(j) r(i,j)`; an input with `std_dev` 0 adds nothing. A negative, infinite or NaN `std_dev` is an error
and `rm_solar_field_string(detail)` is `std_dev`. A nominal value out of range gives the same error as the plain call.

### The note component

Read `note` after every call that returns `RM_SOLAR_OK`. Note 0 means nothing to report.
`rm_solar_note_kind(note)` is `RM_SOLAR_NOTE_NEAR_LIMIT` (1: the result is complete but an input is within two standard
deviations of a limit or a seam) or `RM_SOLAR_NOTE_UNAVAILABLE` (2: the output jumps at a seam; `value` and `std_dev` are NaN).
`rm_solar_note_input(note)` is the position of the input that the note names (1 is the first), or 0.
`rm_solar_note_text(note)` gives the text of a note. A call with a note still returns `RM_SOLAR_OK`;
a call with no available output returns an error.

The generic interfaces are made by `tools/gen_fortran_uncertain.py` from the C header; do not edit
`fortran/src/ricemath_solar_uncertain.f90` by hand.

## Bulk calls

Use `rm_solar_bulk_column(name, inputs, output, row_status, status)` from the module `ricemath_solar_bulk` for a table with many rows: one call of the C library runs the function on every row. `inputs` is an array of `rm_solar_input`; the component `v` of each holds one column, or one value that is used for every row. `output` and `row_status` have one element for each row. A bad row has NaN and its code in `row_status`; the other rows are computed. `status` is 0, or 1 for an unknown name or a bad length (nothing is written), or 3 for a missing input.

```fortran
use ricemath_solar_bulk
type(rm_solar_input) :: cols(3)
real(c_double) :: out(3)
integer(c_int32_t) :: codes(3), status
cols(1)%v = [800.0_c_double, -1.0_c_double, 400.0_c_double]
cols(2)%v = [20.0_c_double]
cols(3)%v = [45.0_c_double]
call rm_solar_bulk_column('ross_temperature', cols, out, codes, status)
```

The optional argument `stats` (a `rm_solar_statistics`) asks for statistics of the results; the C library calculates them in the same pass. Call `rm_solar_stats_setup(stats, summary=.true., limits=lim, low=lo, high=hi, bins=8, first_row=0_c_int64_t)` first (every argument but `stats` is optional). After the call, `stats%summary` has `count`, `failed`, `mean`, `std_dev`, `min`, `min_row`, `max` and `max_row`; `stats%limits(k)` has `below` and `at_or_above`; `stats%hist_counts`, `stats%hist_below` and `stats%hist_above` are the histogram. `rm_solar_stats_merge(dst, src, status)` adds the statistics of a second part to the first; the result equals the statistics of the joined rows. A call without `stats` is as before.

Each row is the plain function of the same name, so its sources are those of that function. An input of length 1 is used for every row. A function has at most 8 inputs. The status codes are 0 ok, 1 invalid input, 2 no value. The [guide to bulk data](https://github.com/ricemath/ricemath-solar/blob/main/docs/guide/bulk-data.md) has the rules for every language.

## Release notes

The version of the library is given by `rm_solar_version_string()`.
This is the first Fortran module. It has one function for each function of the C library.

## Help

The licence is MIT OR Apache-2.0.
Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-solar/issues).
Read the [source folder](https://github.com/ricemath/ricemath-solar/tree/main/fortran).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-solar/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-solar/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
