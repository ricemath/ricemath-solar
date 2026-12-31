# ricemath-solar, for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-solar/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-solar/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-solar/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-solar/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-solar/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-solar/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-solar/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-solar/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-solar/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-solar/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-solar/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-solar/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-solar/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-solar/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-solar/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-solar/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-solar/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-solar/blob/main/vb/README.md)

This library helps you estimate sunlight on a solar panel.
It tells you where the Sun will be for a place and time.
It estimates how much sunlight reaches the panel.
It also estimates how hot the panel will get.
Engineers and programmers can use these results to plan a solar energy system.
For example, you can compare a flat panel with one that slopes toward the south.

The COBOL package is a set of copybooks. They let a GnuCOBOL program call the C library of this project.
Each function returns a status number and gives its result in an argument you pass `BY REFERENCE`.

## Install

You need GnuCOBOL 3 or later (`cobc`) and the C library `libricemath_solar_capi.a`.
Get the source from the [source folder](https://github.com/ricemath/ricemath-solar/tree/main/cobol).
Build the C library with `cargo build --release -p ricemath-solar-capi`.
Copy the folder `cobol/copy` next to your program and compile with `-static`.
The C names are longer than 31 characters, so `-static` is needed.

```sh
cobc -x -free -static -I cobol/copy -o example cobol/examples/example.cob \
  target/release/libricemath_solar_capi.a -ldl -lpthread -lm
```

The functions that work on `COMP-1` (32-bit) numbers need one more file.
Add `cobol/src/rmsolar_f32.c` and `-I capi/include` to the command.
GnuCOBOL passes a `COMP-1` value `BY VALUE` as a 64-bit number, which the C library cannot read.
The file `rmsolar_f32.c` gives each such function a twin that reads its inputs through a pointer.
The twin has the name `rmcob_` and the function name, for example `rmcob_haurwitz_ghi_f32`.

## Quick start

This program finds the Delta-T value for the year 2000 and the clear-sky irradiance for a Sun 30 degrees from overhead.
Then it makes a call that fails.

```cobol
*> Example: delta_t and haurwitz_ghi through the C library. The status is the return value.
*> Build: cobc -x -free -static -I cobol/copy -o ex cobol/examples/example.cob libricemath_solar_capi.a -ldl -lpthread -lm
IDENTIFICATION DIVISION.
PROGRAM-ID. EXAMPLE.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY RMSOLAR-STRUCTS.
01 W-YEAR COMP-2.
01 W-ZENITH COMP-2.
01 W-OUT COMP-2.
01 W-STATUS PIC S9(9) COMP-5.
01 W-SHOW PIC -9(6).9(4).
PROCEDURE DIVISION.
MAIN-LOGIC.
    MOVE 2000.0 TO W-YEAR
    CALL "rm_solar_delta_t" USING BY VALUE W-YEAR BY REFERENCE W-OUT
        BY REFERENCE RM-ERROR-DETAIL RETURNING W-STATUS
    END-CALL
    MOVE W-OUT TO W-SHOW
    DISPLAY "delta_t status " W-STATUS " seconds " W-SHOW
    MOVE 30.0 TO W-ZENITH
    CALL "rm_solar_haurwitz_ghi" USING BY VALUE W-ZENITH BY REFERENCE W-OUT
        BY REFERENCE RM-ERROR-DETAIL RETURNING W-STATUS
    END-CALL
    MOVE W-OUT TO W-SHOW
    DISPLAY "haurwitz_ghi status " W-STATUS " ghi " W-SHOW
    *> A year outside its range is an error that names the input.
    MOVE 9000.0 TO W-YEAR
    CALL "rm_solar_delta_t" USING BY VALUE W-YEAR BY REFERENCE W-OUT
        BY REFERENCE RM-ERROR-DETAIL RETURNING W-STATUS
    END-CALL
    INSPECT RM-ERROR-DETAIL-FIELD REPLACING ALL LOW-VALUE BY SPACE
    DISPLAY "delta_t status " W-STATUS " field " FUNCTION TRIM(RM-ERROR-DETAIL-FIELD)
    STOP RUN.
```

Output:

```text
delta_t status +0000000000 seconds  000063.8599
haurwitz_ghi status +0000000000 ghi  000888.2713
delta_t status +0000000257 field year
```

## Functions

Each function returns a status in `RETURNING`. The inputs are `COMP-2` (64-bit) numbers unless a table says otherwise.
Angles are in degrees. Pass an input `BY VALUE` and a result `BY REFERENCE`.
The last argument is the error record `RM-ERROR-DETAIL` from the copybook `RMSOLAR-STRUCTS`.

### julian_day

COBOL name: `rm_solar_julian_day`. The result is the last argument before the error record; the status is the return value.

**In plain words:** Turns a calendar date into a continuous day count. Use it to supply a time to a Sun position calculation.

**Inputs:**

- `year`: year number; calendar year; integer [-2000, 6000].
- `month`: month number; January is 1; integer [1, 12].
- `day`: days; day of month with a fraction for time; [1, 32).

**Result:** Julian day in days. Year 0 means 1 BCE. Days after the end of a month roll into the next month.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### unix_to_julian_day

COBOL name: `rm_solar_unix_to_julian_day`. The result is the last argument before the error record; the status is the return value.

**In plain words:** Turns a computer time stamp into a continuous day count. Use it when your time is in seconds since 1970.

**Inputs:**

- `seconds`: seconds since 1970-01-01 00:00 UTC; any finite value; leap seconds are not counted.

**Result:** Julian day in days.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### delta_t

COBOL name: `rm_solar_delta_t`. The `_f32` version takes and gives `COMP-1`. The result is the last argument before the error record; the status is the return value.

**In plain words:** Gives the difference between terrestrial time and universal time, in seconds, for a decimal year. Pass the result as `delta_t` to the Sun position functions.

**Inputs:**

- `year`: decimal year, for example 2024.5 for mid-year (year + (month - 0.5) / 12); finite; [-2000, 6000].

**Result:** seconds, TT minus UT. Values for years after the present are predictions, not measurements.

**It fails when:** `year` is not finite or is outside its range, or the result is not finite.

### spa_geocentric

COBOL name: `rm_solar_spa_geocentric`. The result is the last argument before the error record; the status is the return value.

**In plain words:** Finds the Sun position as seen from the centre of Earth. Calculate it once when several sites need the position at the same time.

**Inputs:**

- `jd`: UT days; Julian day; [990557.5, 3912880.5].
- `delta_t`: seconds; TT minus UT; [-8000, 8000].

**Result:** `Geocentric`: heliocentric_longitude, heliocentric_latitude, nutation_longitude, nutation_obliquity, true_obliquity, apparent_longitude, apparent_sidereal_time, right_ascension and declination in degrees; radius_vector in AU; equation_of_time in minutes.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### spa_topocentric

COBOL name: `rm_solar_spa_topocentric`. The result is the last argument before the error record; the status is the return value.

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

COBOL name: `rm_solar_solar_position`. The result is the last argument before the error record; the status is the return value.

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

### sun_rise_transit_set

COBOL name: `rm_solar_sun_rise_transit_set`. The result is the last argument before the error record; the status is the return value.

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

COBOL name: `rm_solar_hour_angle`. The `_f32` version takes and gives `COMP-1`. The result is the last argument before the error record; the status is the return value.

**In plain words:** Tells you how far the Sun is from local solar noon. Use it before a simple Sun direction calculation.

**Inputs:**

- `hours_ut`: UT hours since midnight; [0, 24].
- `longitude`: degrees east; site longitude; [-180, 180].
- `equation_of_time`: minutes; apparent minus mean solar time; [-30, 30].

**Result:** Hour angle in degrees, [-180, 180).

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### analytic_sun_position

COBOL name: `rm_solar_analytic_sun_position`. The `_f32` version takes and gives `COMP-1`. The result is the last argument before the error record; the status is the return value.

**In plain words:** Finds a simple Sun direction from its seasonal position and time of day. Use it when you do not need air bending or observer-distance corrections.

**Inputs:**

- `latitude`: degrees north; site latitude; [-90, 90].
- `declination`: degrees; Sun angle north of the equator; [-24, 24].
- `hour_angle`: degrees; Sun angle relative to local noon; [-180, 180].

**Result:** Pair (zenith, azimuth) in degrees; azimuth [0, 360), using the SPA direction convention at straight up or straight down.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### sunset_hour_angle

COBOL name: `rm_solar_sunset_hour_angle`. The `_f32` version takes and gives `COMP-1`. The result is the last argument before the error record; the status is the return value.

**In plain words:** Finds how far after solar noon sunset occurs. Use it to estimate day length without air bending.

**Inputs:**

- `latitude`: degrees north; site latitude; [-90, 90].
- `declination`: degrees; Sun angle north of the equator; [-24, 24].

**Result:** Sunset hour angle in degrees; 180 for polar day and 0 for polar night.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### daily_extraterrestrial_horizontal

COBOL name: `rm_solar_daily_extraterrestrial_horizontal`. The `_f32` version takes and gives `COMP-1`. The result is the last argument before the error record; the status is the return value.

**In plain words:** Estimates the sunlight energy for a whole day before air weakens it. Use it as a reference for daily sunlight on level ground.

**Inputs:**

- `latitude`: degrees north; site latitude; [-90, 90].
- `declination`: degrees; Sun angle north of the equator; [-24, 24].
- `dni_extra`: W/m²; sunlight outside the atmosphere, held constant for the day; at least 0.

**Result:** Daily horizontal irradiation in Wh/m².

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### cos_angle_of_incidence

COBOL name: `rm_solar_cos_angle_of_incidence`. The `_f32` version takes and gives `COMP-1`. The result is the last argument before the error record; the status is the return value.

**In plain words:** Tells you how directly sunlight strikes a surface. Use it to compare panel directions.

**Inputs:**

- `surface_tilt`: degrees; surface slope; [0, 180].
- `surface_azimuth`: degrees eastward from north; surface direction; [-360, 360].
- `solar_zenith`: degrees from vertical; Sun position; [0, 180].
- `solar_azimuth`: degrees eastward from north; Sun direction; [-360, 360].

**Result:** Dimensionless cosine in [-1, 1]; negative means the Sun is behind the surface.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### relative_air_mass

COBOL name: `rm_solar_relative_air_mass`. The `_f32` version takes and gives `COMP-1`. The result is the last argument before the error record; the status is the return value.

**In plain words:** Estimates how much air sunlight passes through. Use it to estimate how strongly the air weakens sunlight.

**Inputs:**

- `zenith`: degrees from vertical; Sun position; [0, 180].

**Result:** Relative air mass, dimensionless.

**It fails when:** Zenith is not finite or outside [0, 180], or the Sun is below the horizon (zenith greater than 90 degrees).

### absolute_air_mass

COBOL name: `rm_solar_absolute_air_mass`. The `_f32` version takes and gives `COMP-1`. The result is the last argument before the error record; the status is the return value.

**In plain words:** Adjusts the sunlight path through air for local pressure. Use it at a site above or below sea level.

**Inputs:**

- `relative_air_mass`: dimensionless; uncorrected air mass; greater than 0.
- `pressure`: Pa; local air pressure; greater than 0.

**Result:** Pressure-corrected air mass, dimensionless.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### extraterrestrial_irradiance

COBOL name: `rm_solar_extraterrestrial_irradiance`. The `_f32` version takes and gives `COMP-1`. The result is the last argument before the error record; the status is the return value.

**In plain words:** Estimates sunlight power outside the air around Earth for a day of the year. Use it as the starting light level for a sunlight model.

**Inputs:**

- `day_of_year`: days; January 1 at midnight is 1; [1, 367).
- `solar_constant`: W/m²; reference sunlight power; greater than 0.

**Result:** Direct normal irradiance in W/m².

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### tracker_ideal_rotation

COBOL name: `rm_solar_tracker_ideal_rotation`. The `_f32` version takes and gives `COMP-1`. The result is the last argument before the error record; the status is the return value.

**In plain words:** Finds the turn that points a panel toward the Sun around one axis. Use it before you apply movement limits or row shade control.

**Inputs:**

- `solar_zenith`: degrees from vertical; Sun position; [0, 180].
- `solar_azimuth`: degrees eastward from north; Sun direction; [-360, 360].
- `axis_tilt`: degrees; axis slope above horizontal; [0, 90).
- `axis_azimuth`: degrees eastward from north; direction in which axis rises; [-360, 360].

**Result:** Rotation in degrees; positive is clockwise when looking along the axis azimuth.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### tracker_rotation

COBOL name: `rm_solar_tracker_rotation`. The `_f32` version takes and gives `COMP-1`. The result is the last argument before the error record; the status is the return value.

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

COBOL name: `rm_solar_tracker_surface`. The `_f32` version takes and gives `COMP-1`. The result is the last argument before the error record; the status is the return value.

**In plain words:** Tells you the slope and direction of a panel after a tracker turns it. Use these angles to calculate light on the panel.

**Inputs:**

- `rotation`: degrees; tracker turn; [-180, 180].
- `axis_tilt`: degrees; axis slope above horizontal; [0, 90).
- `axis_azimuth`: degrees eastward from north; direction in which axis rises; [-360, 360].

**Result:** Pair (tilt, azimuth) in degrees; azimuth [0, 360).

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### profile_angle

COBOL name: `rm_solar_profile_angle`. The `_f32` version takes and gives `COMP-1`. The result is the last argument before the error record; the status is the return value.

**In plain words:** Finds the Sun height in a vertical slice across a panel row. Use it to calculate shade from the row in front.

**Inputs:**

- `solar_zenith`: degrees from vertical; Sun position; [0, 180].
- `solar_azimuth`: degrees eastward from north; Sun direction; [-360, 360].
- `surface_azimuth`: degrees eastward from north; surface direction; [-360, 360].

**Result:** Profile angle in degrees.

**It fails when:** An input breaks its stated rule, zenith is greater than 90 degrees, or a result is not finite.

### masking_angle

COBOL name: `rm_solar_masking_angle`. The `_f32` version takes and gives `COMP-1`. The result is the last argument before the error record; the status is the return value.

**In plain words:** Finds how high the next row blocks the sky from a point on a panel. Use it to estimate lost sky light.

**Inputs:**

- `surface_tilt`: degrees; row slope; [0, 90].
- `gcr`: dimensionless; row width divided by row spacing; (0, 1].
- `slant_height`: dimensionless; point height along the panel, 0 at bottom and 1 at top; [0, 1].

**Result:** Masking angle in degrees.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### row_shaded_fraction

COBOL name: `rm_solar_row_shaded_fraction`. The `_f32` version takes and gives `COMP-1`. The result is the last argument before the error record; the status is the return value.

**In plain words:** Estimates what part of a panel row is shaded by the row in front. Use it for long rows on flat ground.

**Inputs:**

- `profile_angle`: degrees; Sun height in the row slice; [0, 180].
- `surface_tilt`: degrees; row slope; [0, 90].
- `gcr`: dimensionless; row width divided by row spacing; (0, 1].

**Result:** Shaded fraction, dimensionless, [0, 1].

**It fails when:** An input breaks its stated rule, profile_angle plus surface_tilt is zero or at least 180 degrees, or no front-side light exists.

### masked_sky_view_factor

COBOL name: `rm_solar_masked_sky_view_factor`. The `_f32` version takes and gives `COMP-1`. The result is the last argument before the error record; the status is the return value.

**In plain words:** Estimates how much sky light remains after another row blocks part of the view. Use it to reduce sky light on a fixed row.

**Inputs:**

- `surface_tilt`: degrees; row slope; [0, 90].
- `masking_angle`: degrees; obstruction height; [0, 90].

**Result:** Sky view factor, dimensionless.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### haurwitz_ghi

COBOL name: `rm_solar_haurwitz_ghi`. The `_f32` version takes and gives `COMP-1`. The result is the last argument before the error record; the status is the return value.

**In plain words:** Estimates sunlight on level ground when the sky is clear. Use it when only the Sun height is available.

**Inputs:**

- `zenith`: degrees from vertical; Sun position; [0, 180].

**Result:** GHI in W/m²; zero at zenith at least 90 degrees.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### ineichen_perez

COBOL name: `rm_solar_ineichen_perez`. The `_f32` version takes and gives `COMP-1`. The result is the last argument before the error record; the status is the return value.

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

COBOL name: `rm_solar_clearness_index`. The `_f32` version takes and gives `COMP-1`. The result is the last argument before the error record; the status is the return value.

**In plain words:** Compares sunlight on level ground with sunlight before it enters the air. Use it to estimate the share of scattered light.

**Inputs:**

- `ghi`: W/m²; all sunlight on a horizontal surface; at least 0.
- `zenith`: degrees from vertical; Sun position; [0, 180].
- `dni_extra`: W/m²; direct sunlight outside the atmosphere; greater than 0.

**Result:** Clearness index, dimensionless, capped at 1.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### erbs_diffuse_fraction

COBOL name: `rm_solar_erbs_diffuse_fraction`. The `_f32` version takes and gives `COMP-1`. The result is the last argument before the error record; the status is the return value.

**In plain words:** Estimates the share of sunlight that comes from the sky rather than straight from the Sun. Use it with an existing clearness index and the Erbs model.

**Inputs:**

- `clearness_index`: dimensionless; sunlight fraction relative to outside the atmosphere; [0, 1].

**Result:** Diffuse fraction, dimensionless.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### erbs

COBOL name: `rm_solar_erbs`. The `_f32` version takes and gives `COMP-1`. The result is the last argument before the error record; the status is the return value.

**In plain words:** Splits measured sunlight on level ground into direct and scattered parts. Use it when you have total sunlight but need both parts with the Erbs model.

**Inputs:**

- `ghi`: W/m²; all sunlight on a horizontal surface; at least 0.
- `zenith`: degrees from vertical; Sun position; [0, 180].
- `dni_extra`: W/m²; direct sunlight outside the atmosphere; greater than 0.

**Result:** `Components` with ghi, dni and dhi in the input irradiance unit; at zenith at least 87 degrees dni is zero and dhi equals ghi.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### boland_diffuse_fraction

COBOL name: `rm_solar_boland_diffuse_fraction`. The `_f32` version takes and gives `COMP-1`. The result is the last argument before the error record; the status is the return value.

**In plain words:** Estimates the share of sunlight that comes from the sky rather than straight from the Sun. Use it with an existing clearness index and the Boland model.

**Inputs:**

- `clearness_index`: dimensionless; sunlight fraction relative to outside the atmosphere; [0, 1].
- `a`: dimensionless; model fit coefficient; any finite value.
- `b`: dimensionless; model fit coefficient; any finite value.

**Result:** Diffuse fraction, dimensionless.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### boland

COBOL name: `rm_solar_boland`. The `_f32` version takes and gives `COMP-1`. The result is the last argument before the error record; the status is the return value.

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

COBOL name: `rm_solar_orgill_hollands_diffuse_fraction`. The `_f32` version takes and gives `COMP-1`. The result is the last argument before the error record; the status is the return value.

**In plain words:** Estimates the share of sunlight that comes from the sky rather than straight from the Sun. Use it with an existing clearness index and the Orgill and Hollands model.

**Inputs:**

- `clearness_index`: dimensionless; sunlight fraction relative to outside the atmosphere; [0, 1].

**Result:** Diffuse fraction, dimensionless.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### orgill_hollands

COBOL name: `rm_solar_orgill_hollands`. The `_f32` version takes and gives `COMP-1`. The result is the last argument before the error record; the status is the return value.

**In plain words:** Splits measured sunlight on level ground into direct and scattered parts. Use it when you have total sunlight but need both parts with the Orgill and Hollands model.

**Inputs:**

- `ghi`: W/m²; all sunlight on a horizontal surface; at least 0.
- `zenith`: degrees from vertical; Sun position; [0, 180].
- `dni_extra`: W/m²; direct sunlight outside the atmosphere; greater than 0.

**Result:** `Components` with ghi, dni and dhi in the input irradiance unit; at zenith at least 87 degrees dni is zero and dhi equals ghi.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### closure_dni

COBOL name: `rm_solar_closure_dni`. The `_f32` version takes and gives `COMP-1`. The result is the last argument before the error record; the status is the return value.

**In plain words:** Finds direct sunlight when total and scattered sunlight are known. Use it to fill a missing measurement.

**Inputs:**

- `ghi`: W/m²; all sunlight on a horizontal surface; at least 0.
- `dhi`: W/m²; scattered horizontal sunlight; [0, ghi].
- `zenith`: degrees from vertical; Sun position; [0, 180].

**Result:** DNI in the input irradiance unit.

**It fails when:** An input breaks its stated rule, zenith is at least 90 degrees, or the result is not finite.

### closure_ghi

COBOL name: `rm_solar_closure_ghi`. The `_f32` version takes and gives `COMP-1`. The result is the last argument before the error record; the status is the return value.

**In plain words:** Finds total sunlight on level ground from direct and scattered light. Use it to combine the two measured parts.

**Inputs:**

- `dni`: W/m²; direct sunlight on a surface facing the Sun; at least 0.
- `dhi`: W/m²; scattered sunlight on a horizontal surface; at least 0.
- `zenith`: degrees from vertical; Sun position; [0, 180].

**Result:** GHI in the input irradiance unit.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### closure_dhi

COBOL name: `rm_solar_closure_dhi`. The `_f32` version takes and gives `COMP-1`. The result is the last argument before the error record; the status is the return value.

**In plain words:** Finds scattered sunlight when total and direct sunlight are known. Use it to fill a missing measurement.

**Inputs:**

- `ghi`: W/m²; all sunlight on a horizontal surface; at least 0.
- `dni`: W/m²; direct sunlight on a surface facing the Sun; at least 0.
- `zenith`: degrees from vertical; Sun position; [0, 180].

**Result:** DHI in the input irradiance unit.

**It fails when:** An input breaks its stated rule, the calculated scattered light is negative, or the result is not finite.

### clearsky_index

COBOL name: `rm_solar_clearsky_index`. The `_f32` version takes and gives `COMP-1`. The result is the last argument before the error record; the status is the return value.

**In plain words:** Compares measured sunlight with a clear-sky estimate. Use it to see how much clouds reduce sunlight.

**Inputs:**

- `ghi`: W/m²; all sunlight on a horizontal surface; at least 0.
- `clearsky_ghi`: W/m²; modelled clear-sky horizontal sunlight; at least 0.
- `max_index`: dimensionless; upper limit for the returned ratio; greater than 0.

**Result:** Dimensionless ratio capped at max_index; zero if clearsky_ghi is zero.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### airmass_kasten1966

COBOL name: `rm_solar_airmass_kasten1966`. The `_f32` version takes and gives `COMP-1`; call it as `rmcob_<name>_f32`. The result is the last argument before the error record; the status is the return value.

**In plain words:** Estimates how much air the sunlight crosses compared with a Sun straight overhead. Use it as the air mass input of the DISC model.

**Inputs:**

- `zenith`: degrees; angle of the Sun from vertical; [0, 90).

**Result:** Relative air mass, dimensionless, at least 1.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite. The status is not 0 and the program goes on.

**Example:**

```cobol
CALL "rm_solar_airmass_kasten1966" USING BY VALUE W-ARG-1 BY REFERENCE W-OUT BY REFERENCE RM-ERROR-DETAIL RETURNING W-STATUS
END-CALL
DISPLAY W-OUT
```

Set each `W-ARG-n` (`COMP-2`) first: 60.0_c_double.

Output: `1.992764`. The test `cobol/tests/disc.cob` replays `tests/data/disc.tsv` and `tests/data/disc_f32.tsv` and tests one invalid input. It skips the rows with a NaN or infinite input, because `NUMVAL-F` cannot read them.

### disc_kn

COBOL name: `rm_solar_disc_kn`. The `_f32` version takes and gives `COMP-1`; call it as `rmcob_<name>_f32`. The result is the last argument before the error record; the status is the return value.

**In plain words:** Gives the share of outside-air direct sunlight that reaches the ground in the DISC model. Use it when you already have the clearness index and the air mass.

**Inputs:**

- `kt`: dimensionless; clearness index of the DISC model; [0, 1].
- `airmass`: dimensionless; absolute air mass, above 12 is set to 12; greater than 0.

**Result:** Direct beam transmittance, dimensionless, at least 0.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite. The status is not 0 and the program goes on.

**Example:**

```cobol
CALL "rm_solar_disc_kn" USING BY VALUE W-ARG-1 BY VALUE W-ARG-2 BY REFERENCE W-OUT BY REFERENCE RM-ERROR-DETAIL RETURNING W-STATUS
END-CALL
DISPLAY W-OUT
```

Set each `W-ARG-n` (`COMP-2`) first: 0.5_c_double, 1.5_c_double.

Output: `0.160475`. The test `cobol/tests/disc.cob` replays `tests/data/disc.tsv` and `tests/data/disc_f32.tsv` and tests one invalid input. It skips the rows with a NaN or infinite input, because `NUMVAL-F` cannot read them.

### disc

COBOL name: `rm_solar_disc`. The `_f32` version takes and gives `COMP-1`; call it as `rmcob_<name>_f32`. The result is the last argument before the error record; the status is the return value.

**In plain words:** Splits measured sunlight on level ground into its direct beam part with the DISC model. Use it with hourly data when you want direct normal irradiance.

**Inputs:**

- `ghi`: W/m²; all sunlight on a horizontal surface; at least 0.
- `zenith`: degrees; angle of the Sun from vertical; [0, 90).
- `i0_normal`: W/m²; direct sunlight outside the atmosphere; greater than 0.
- `airmass_absolute`: dimensionless; absolute air mass, above 12 is set to 12; greater than 0.

**Result:** Direct normal irradiance in W/m², at least 0.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite. The status is not 0 and the program goes on.

**Example:**

```cobol
CALL "rm_solar_disc" USING BY VALUE W-ARG-1 BY VALUE W-ARG-2 BY VALUE W-ARG-3 BY VALUE W-ARG-4 BY REFERENCE W-OUT BY REFERENCE RM-ERROR-DETAIL RETURNING W-STATUS
END-CALL
DISPLAY W-OUT
```

Set each `W-ARG-n` (`COMP-2`) first: 600.0_c_double, 40.0_c_double, 1361.0_c_double, 1.3_c_double.

Output: `333.365123`. The test `cobol/tests/disc.cob` replays `tests/data/disc.tsv` and `tests/data/disc_f32.tsv` and tests one invalid input. It skips the rows with a NaN or infinite input, because `NUMVAL-F` cannot read them.

### isotropic_sky_diffuse

COBOL name: `rm_solar_isotropic_sky_diffuse`. The `_f32` version takes and gives `COMP-1`. The result is the last argument before the error record; the status is the return value.

**In plain words:** Estimates scattered sky light on a sloped panel. Use it when you assume the sky is equally bright in every direction.

**Inputs:**

- `surface_tilt`: degrees; surface slope; [0, 180].
- `dhi`: W/m²; scattered sunlight on a horizontal surface; at least 0.

**Result:** Sky diffuse irradiance on the panel, in the input irradiance unit.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### ground_diffuse

COBOL name: `rm_solar_ground_diffuse`. The `_f32` version takes and gives `COMP-1`. The result is the last argument before the error record; the status is the return value.

**In plain words:** Estimates light that reflects from the ground onto a panel. Add it to the direct and sky light on the panel.

**Inputs:**

- `surface_tilt`: degrees; surface slope; [0, 180].
- `ghi`: W/m²; all sunlight on a horizontal surface; at least 0.
- `albedo`: dimensionless; fraction reflected by the ground; [0, 1].

**Result:** Ground-reflected irradiance on the panel, in the input irradiance unit.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### beam_component

COBOL name: `rm_solar_beam_component`. The `_f32` version takes and gives `COMP-1`. The result is the last argument before the error record; the status is the return value.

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

COBOL name: `rm_solar_hay_davies_sky_diffuse`. The `_f32` version takes and gives `COMP-1`. The result is the last argument before the error record; the status is the return value.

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

COBOL name: `rm_solar_reindl_sky_diffuse`. The `_f32` version takes and gives `COMP-1`. The result is the last argument before the error record; the status is the return value.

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

COBOL name: `rm_solar_perez_sky_diffuse`. The `_f32` version takes and gives `COMP-1`. The result is the last argument before the error record; the status is the return value.

**In plain words:** Estimates scattered sky light on a sloped panel with the Perez 1990 model. Use it when you want the model that most solar energy programs use as the standard.

**Inputs:**

- `surface_tilt`: degrees; surface slope; [0, 180].
- `surface_azimuth`: degrees eastward from north; surface direction; [-360, 360].
- `solar_zenith`: degrees from vertical; Sun position; [0, 180].
- `solar_azimuth`: degrees eastward from north; Sun direction; [-360, 360].
- `dni`: W/m²; direct sunlight on a surface facing the Sun; at least 0.
- `dhi`: W/m²; scattered sunlight on a horizontal surface; at least 0.
- `dni_extra`: W/m²; direct sunlight outside the atmosphere; greater than 0.
- `airmass_absolute`: no unit; air mass corrected for pressure; at least 0.

**Result:** Sky diffuse irradiance on the panel, in W/m².

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Not offered:** `perez_components` is not on this page. It returns a record of three numbers, and the COBOL replay table has no row for it. Call `rm_solar_perez_components` from the C library with a record of three `COMP-2` fields if you need it.

### klucher_sky_diffuse

COBOL name: `rm_solar_klucher_sky_diffuse`. The `_f32` version takes and gives `COMP-1`. The result is the last argument before the error record; the status is the return value.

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

COBOL name: `rm_solar_king_sky_diffuse`. The `_f32` version takes and gives `COMP-1`. The result is the last argument before the error record; the status is the return value.

**In plain words:** Estimates scattered sky light on a sloped panel with a correction based on Sun height. Use it as the King alternative to a uniformly bright sky.

**Inputs:**

- `surface_tilt`: degrees; surface slope; [0, 180].
- `solar_zenith`: degrees from vertical; Sun position; [0, 180].
- `ghi`: W/m²; all sunlight on a horizontal surface; at least 0.
- `dhi`: W/m²; scattered sunlight on a horizontal surface; at least 0.

**Result:** Sky diffuse irradiance on the panel, in the input irradiance unit.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### ashrae_iam

COBOL name: `rm_solar_ashrae_iam`. The `_f32` version takes and gives `COMP-1`. The result is the last argument before the error record; the status is the return value.

**In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the ASHRAE model to adjust direct light for this loss.

**Inputs:**

- `aoi`: degrees from the surface normal; light entry angle; [0, 180].
- `b0`: dimensionless; angle-loss coefficient; at least 0.

**Result:** IAM, dimensionless; zero at AOI at least 90 degrees.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### martin_ruiz_iam

COBOL name: `rm_solar_martin_ruiz_iam`. The `_f32` version takes and gives `COMP-1`. The result is the last argument before the error record; the status is the return value.

**In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the Martin and Ruiz model to adjust direct light for this loss.

**Inputs:**

- `aoi`: degrees from the surface normal; light entry angle; [0, 180].
- `a_r`: dimensionless; angle-loss coefficient; greater than 0.

**Result:** IAM, dimensionless; zero at AOI at least 90 degrees.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### physical_iam

COBOL name: `rm_solar_physical_iam`. The `_f32` version takes and gives `COMP-1`. The result is the last argument before the error record; the status is the return value.

**In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the physical glass model to adjust direct light for this loss.

**Inputs:**

- `aoi`: degrees from the surface normal; light entry angle; [0, 180].
- `n`: dimensionless; glass refractive index; at least 1.
- `extinction`: 1/m; glass light absorption rate; at least 0.
- `thickness`: m; glass thickness; at least 0.

**Result:** IAM, dimensionless; zero at AOI at least 90 degrees.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### schlick_iam

COBOL name: `rm_solar_schlick_iam`. The `_f32` version takes and gives `COMP-1`. The result is the last argument before the error record; the status is the return value.

**In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the Schlick model to adjust direct light for this loss.

**Inputs:**

- `aoi`: degrees from the surface normal; light entry angle; [0, 180].

**Result:** IAM, dimensionless; zero at AOI at least 90 degrees.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### sapm_iam

COBOL name: `rm_solar_sapm_iam`. The `_f32` version takes and gives `COMP-1`. The result is the last argument before the error record; the status is the return value.

**In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the Sandia polynomial model to adjust direct light for this loss.

**Inputs:**

- `aoi`: degrees from the surface normal; light entry angle; [0, 180].
- `b`: six coefficients, all finite; coefficient i has units degrees raised to -i.

**Result:** IAM, dimensionless; zero at AOI at least 90 degrees.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### table_iam

COBOL name: `rm_solar_table_iam`. The `_f32` version takes and gives `COMP-1`. The result is the last argument before the error record; the status is the return value.

**In plain words:** Finds an angle loss factor from your own measurements. Use it when you have a table for the panel instead of model coefficients.

**Inputs:**

- `aoi`: degrees from the surface normal; light entry angle; [0, 180].
- `angles`: degrees; at least two strictly increasing table angles in [0, 90].
- `values`: dimensionless; one finite nonnegative loss factor per angle.

**Result:** IAM, dimensionless; uses the first or last value outside the table angle span, including beyond 90 degrees.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### sandia_module_temperature

COBOL name: `rm_solar_sandia_module_temperature`. The `_f32` version takes and gives `COMP-1`. The result is the last argument before the error record; the status is the return value.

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

COBOL name: `rm_solar_sandia_cell_temperature`. The `_f32` version takes and gives `COMP-1`. The result is the last argument before the error record; the status is the return value.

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

COBOL name: `rm_solar_faiman_temperature`. The `_f32` version takes and gives `COMP-1`. The result is the last argument before the error record; the status is the return value.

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

COBOL name: `rm_solar_pvsyst_temperature`. The `_f32` version takes and gives `COMP-1`. The result is the last argument before the error record; the status is the return value.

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

COBOL name: `rm_solar_ross_temperature`. The `_f32` version takes and gives `COMP-1`. The result is the last argument before the error record; the status is the return value.

**In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating with a panel temperature rating.

**Inputs:**

- `poa_global`: W/m²; all sunlight on the panel; at least 0.
- `temp_air`: °C; surrounding air temperature; any finite value.
- `noct`: °C; nominal operating cell temperature; greater than 20, with a finite difference from 20.

**Result:** Temperature in °C.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

### noct_simple_temperature

COBOL name: `rm_solar_noct_simple_temperature`. The `_f32` version takes and gives `COMP-1`. The result is the last argument before the error record; the status is the return value.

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

COBOL name: `rm_solar_generic_linear_temperature`. The `_f32` version takes and gives `COMP-1`. The result is the last argument before the error record; the status is the return value.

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

COBOL name: `rm_solar_desoto_parameters`. The `_f32` version takes and gives `COMP-1`. The result is the record `RM-DESOTO` from `RMSOLAR-STRUCTS.cpy`, with fields il, i0, a, rs, rsh, and it is the last argument before the error record; the status is the return value.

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

COBOL name: `rm_solar_current_at_voltage`. The `_f32` version takes and gives `COMP-1`. The result is the last argument before the error record; the status is the return value.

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

COBOL name: `rm_solar_voltage_at_current`. The `_f32` version takes and gives `COMP-1`. The result is the last argument before the error record; the status is the return value.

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

COBOL name: `rm_solar_open_circuit_voltage`. The `_f32` version takes and gives `COMP-1`. The result is the last argument before the error record; the status is the return value.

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

COBOL name: `rm_solar_short_circuit_current`. The `_f32` version takes and gives `COMP-1`. The result is the last argument before the error record; the status is the return value.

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

COBOL name: `rm_solar_max_power_point`. The `_f32` version takes and gives `COMP-1`. The result is the record `RM-MAX-POWER` from `RMSOLAR-STRUCTS.cpy`, with fields v_mp, i_mp, p_mp, i_sc, v_oc, fill_factor, and it is the last argument before the error record; the status is the return value.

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

A status of 0 means the call worked. Any other value means it failed, and your program goes on.
The status is a kind plus 256 times the place of the bad input (the first input is place 1).
For example, 257 is kind 1 at the first input, and 769 is kind 1 at the third input.
A status with no place is just the kind.

| Kind | Meaning |
| --- | --- |
| 1 | An input breaks its rule |
| 2 | A result is not finite |
| 3 | A required pointer was missing |
| 4 | The library stopped a fault inside a call |
| 5 | Any other fault |

The field `RM-ERROR-DETAIL-FIELD` has the name of the bad input.
The library pads it with NUL bytes. Run `INSPECT RM-ERROR-DETAIL-FIELD REPLACING ALL LOW-VALUE BY SPACE` before you compare or show it.
Read the limits in the entry of that function. A failed call does not write its result.

## Numbers with an uncertainty


The plain calls above do not change. This section is for a caller who knows how exact each input is.
Copy `RMSOLAR-UNCERTAIN` and compile `cobol/src/rmsolar_u.cob` with your program. Each C `_propagate`
function has an entry with the plain name in capitals and the ending `-U`, for example
`RM-HAURWITZ-GHI-U`. Three names are shortened to fit 31 characters: `EXTRATERR` for `EXTRATERRESTRIAL` and
`DIFF-FRAC` for `DIFFUSE-FRACTION`.

Here the plain call and the `-U` call, side by side. Both give the same nominal value. The arguments are
`value`, `std-dev`, `corr` (`BY VALUE 0` is the identity), `out-value`, `out-std-dev`, `out-note`, `grad`
(`BY VALUE 0` skips it), the status and the name of the failing field. A `0` standard deviation means an exact input.

```cobol
    CALL "rm_solar_haurwitz_ghi" USING BY VALUE W-ZENITH BY REFERENCE W-GHI
        BY REFERENCE RM-ERROR-DETAIL RETURNING W-STATUS
    MOVE 45 TO RM-U-VALUE-ITEM(1)
    MOVE 0.5 TO RM-U-STD-DEV-ITEM(1)
    CALL "RM-HAURWITZ-GHI-U" USING RM-U-VALUE RM-U-STD-DEV BY VALUE 0
        BY REFERENCE RM-U-OUT-VALUE RM-U-OUT-STD-DEV RM-U-OUT-NOTE BY VALUE 0
        BY REFERENCE RM-U-STATUS RM-U-FIELD
```

`RM-U-OUT-VALUE-ITEM(1)` has the same bits as the plain result. The standard deviation is the full sum of the
gradient terms `g(i) g(j) u(i) u(j) r(i,j)`. A negative, infinite or NaN `std_dev` gives an error and
`RM-U-FIELD` is `std_dev`.

### The note

After a call with status 0, read `RM-U-OUT-NOTE-ITEM(k)` for each output `k`. Note 0 is nothing to report.
Note 1 is `near_limit` (the result is complete, with a warning). Note 2 is unavailable (a jump; value and
standard deviation are NaN). Get the text with `CALL "RM-NOTE-TEXT-U" USING RM-U-NOTE RM-U-TEXT`.
The program `cobol/examples/uncertain_example.cob` shows the note text and the status;
its output is in `cobol/examples/uncertain_example.expected`.

### Bulk calls and statistics

`COPY RMSOLAR-BULK` declares the 64-bit C statistics record. Initialize it, set `RM-BULK-SIZE` to `LENGTH OF RM-BULK` (296 on this ABI), and set `RM-BULK-PARTS` to the desired bits: 1 summary, 2 limits, 4 histogram, 8 groups. Pointer fields must reference live caller-owned arrays for each selected part. A zero-filled summary is empty.

Find a function number with a zero-terminated name:

```cobol
CALL "rm_solar_bulk_function_id" USING
    BY REFERENCE function-name w-function-id RM-ERROR-DETAIL
    RETURNING w-status
END-CALL
CALL "rm_solar_bulk_call_stats" USING
    BY VALUE w-function-id BY VALUE rows
    BY REFERENCE input-pointers BY VALUE 0
    BY REFERENCE output-pointers row-codes RM-BULK RM-ERROR-DETAIL
    RETURNING w-status
END-CALL
CALL "rm_solar_bulk_stats_merge" USING
    BY REFERENCE RM-BULK source-stats RM-ERROR-DETAIL
    RETURNING w-status
END-CALL
```

`rows` is an unsigned BINARY-LONG-LONG. `input-pointers` contains one pointer per argument; `output-pointers` contains one result pointer. A null lengths pointer uses `rows` elements per input; otherwise each length is `rows` or 1 for broadcast. Row codes are 0 success, 1 invalid input, 2 no value, 3 other. Failed rows produce NaN and are excluded from statistics. Set `RM-BULK-FIRST-ROW` for each chunk. Merge requires identical parts, limits, histogram edges and group counts; an incompatible merge fails without changing the destination. Function lookup rejects unknown names. The statistics describe formula results, not input uncertainty. See `cobol/tests/bulk.cob` for a complete call example.

## Release notes

The first COBOL page. All calls of the C library are tested against the shared reference results:
11304 rows, no differences. See [CHANGELOG.md](../CHANGELOG.md).

## Help

The licence is MIT OR Apache-2.0.
Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-solar/issues).
Read the [source folder](https://github.com/ricemath/ricemath-solar/tree/main/cobol).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-solar/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-solar/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
