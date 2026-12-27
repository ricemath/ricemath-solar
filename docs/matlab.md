# ricemath.solar, for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-solar/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-solar/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-solar/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-solar/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-solar/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-solar/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-solar/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-solar/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-solar/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-solar/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-solar/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-solar/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-solar/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-solar/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-solar/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-solar/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-solar/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-solar/blob/main/docs/pages/under-construction.md#vb)

This library helps you estimate sunlight on a solar panel.
It tells you where the Sun will be for a place and time.
It estimates how much sunlight reaches the panel.
It also estimates how hot the panel will get.
Engineers and programmers can use these results to plan a solar energy system.
For example, you can compare a flat panel with one that slopes toward the south.

The MATLAB and Octave package is `ricemath.solar`. Octave also names its binary package `ricemath-solar`. It is version 0.1.2. The calls run the same Rust core as the other languages.

## Install

This package is in this repository only. No package registry has it. Build it from a checkout.

- Octave 8 or newer on Linux. The gate builds and tests it there.
- MATLAB: build the MEX file with your own C compiler. The gate has no MATLAB licence and does not run MATLAB.
- You need Rust and Cargo, a C compiler, Python 3 and tar.

Import line: in Octave, run `pkg load ricemath-solar` after you install the archive. In a checkout, run `addpath` for the folders as shown below. In MATLAB and Octave, call each function as `ricemath.solar.<name>(...)`.

### delta_t

**Call:** `ricemath.solar.delta_t(year)`. Pass `single(year)` for single precision.
With two outputs, `[result, err] = ricemath.solar.delta_t(year)` returns error details.

**In plain words:** Gives the difference between terrestrial time and universal time, in seconds, for a decimal year. Pass the result as `delta_t` to the Sun position functions.

**Inputs:** `year` is a decimal year, finite and in `[-2000, 6000]`. Arrays keep their shape.

**Result:** TT minus UT in seconds. Future values are predictions.

**It fails when:** The year is not finite or outside the range. A plain call raises
`ricemath:solar:invalid_input`; with two outputs, `err.field` is `year` and its status
is 257. A nonfinite result reports `no_value`.

**Method:** Uses the polynomial expressions by year range of Espenak and Meeus.

```matlab
fprintf("%.2f\n", ricemath.solar.delta_t(2000.0));
```

```text
63.86
```

### panel_energy_day

**Call:** `ricemath.solar.panel_energy_day(year, month, day, utc_offset_hours, site, panel, sky, steps)`.
With two outputs, `[result, err]` returns error details. This function uses double precision.

**In plain words:** Gives the clear-sky energy that one panel receives in one day, in one record. Use it when you want the answer for a whole task and not the small functions one by one.

**Inputs:** `year`, `month` and `day` specify a valid calendar date, with `year` in `[-2000, 6000]`.
`utc_offset_hours` is local time minus UTC in hours, in `[-14, 14]`.
`site` is `[latitude, longitude, elevation, pressure, temperature, atmospheric_refraction]`:
angles in degrees, elevation in metres, pressure in hPa and temperature in degrees Celsius.
`panel` is `[tilt, azimuth, area_m2, efficiency]`: tilt in `[0, 180]` degrees, azimuth eastward
from north in `[0, 360]` degrees, positive area in square metres, and efficiency in `(0, 1]`.
`sky` is `[linke_turbidity, albedo, solar_constant, delta_t]`: turbidity at least 1, albedo
in `[0, 1]`, positive solar constant in W/m², and TT minus UT1 in seconds.
`steps` is an integer in `[24, 86400]` that sets the number of equal intervals during the day.
All inputs must be finite and the site must satisfy the Sun position input limits.

**Result:** A struct with `beam`, `sky_diffuse`, `ground_reflected`, `plane_energy` and
`horizontal_energy` in Wh/m²; `peak_irradiance` in W/m²; `peak_hour` in local hours;
`sun_hours` in hours; and `output_kwh` in kWh. `has_peak_hour` is 1 when a peak exists.
During polar night it is 0 and `peak_hour` is NaN. The three panel components sum to
`plane_energy`. Electricity is `plane_energy * area_m2 * efficiency / 1000`.

**It fails when:** A date is invalid, an input is outside its range, or an input is NaN or
infinite. A plain call raises `ricemath:solar:invalid_input`; with two outputs the result
is empty and `err.field` names the argument, for example `utc_offset_hours`.

**Method:** Samples the Sun position at each interval midpoint, combines Ineichen-Perez clear
sky with Hay-Davies transposition, and sums power times interval duration. Night samples
contribute zero. It assumes constant efficiency and clear sky; it does not predict clouds,
shade, temperature losses or inverter losses. There is no measured form. To see the effect
of the least known input, call twice with `linke_turbidity` plus and minus its standard
deviation, keeping both values at least 1.

```matlab
site = [48, 11, 500, 954.6, 12, 0.5667];
panel = [30, 180, 10, 0.2];
sky = [3, 0.2, 1361, 69.2];
energy = ricemath.solar.panel_energy_day(2026, 6, 21, 1, site, panel, sky, 1440);
fprintf('plane_energy %.1f Wh/m2; output %.2f kWh\n', energy.plane_energy, energy.output_kwh);
```

```text
plane_energy 8262.2 Wh/m2; output 16.52 kWh
```

### Build with Octave

Use Octave 8 or newer, its development tools (`mkoctfile`), a C compiler, Rust/Cargo, Python 3 and tar. From the repository root on Linux, build as the gate
does:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-solar-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_solar_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_solar_mex.mex
```

In Octave, from the repository root:

```matlab
root = pwd;
addpath(fullfile(root, 'matlab/src'), fullfile(root, 'matlab/generated'), ...
        fullfile(root, 'target/matlab'), fullfile(root, 'matlab/pkg'));
archive = build_pkg(tempname(), fullfile(root, 'target/matlab/ricemath_solar_mex.mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-solar');
ricemath.solar.relative_air_mass(40)
```

For direct use, `addpath` is sufficient; a fresh installed session needs only `pkg load ricemath-solar`. `build_pkg` returns `ricemath-solar-<version>.tar.gz`
outside the checkout. It stages the wrappers, helper, MEX, generated INDEX and both licences there, then removes staging. No compilation or downloads occur. The
binary archive requires the same Octave ABI, architecture and operating system.

### Build with MATLAB

First build the same C static library. On Linux, run this from the repository root in MATLAB with a configured C compiler:

```matlab
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'CFLAGS=$CFLAGS -std=c99', 'matlab/src/mex_core.c', ...
    'target/release/libricemath_solar_capi.a', '-ldl', '-lpthread', '-lm', ...
    '-outdir', 'target/matlab', '-output', 'ricemath_solar_mex');
addpath(fullfile(pwd, 'matlab/src'), fullfile(pwd, 'matlab/generated'), ...
        fullfile(pwd, 'target/matlab'));
```

Adapt library names for other platforms. The gate has no MATLAB licence and does not run MATLAB; compilation and `checkcode` remain an owner step (D54). The
Octave package builder is not a MATLAB installer.

### Differences between MATLAB and Octave

- Octave builds an installable package archive with `build_pkg`. MATLAB uses `addpath` only.
- Octave builds the MEX file with `mkoctfile --mex`. MATLAB builds it with `mex`.
- The gate runs every test in Octave. The gate does not run MATLAB.
- Error structs and error identifiers are the same in both.

## Quick start

The first program gets results. Run it from the repository root after the `addpath` setup.

```matlab
jd = ricemath.solar.julian_day(2024, 6, 21.5);
fprintf('julian_day %.12g\n', jd);
ghi = ricemath.solar.haurwitz_ghi(40);
fprintf('haurwitz_ghi %.12g\n', ghi);
```

```text
julian_day 2460483
haurwitz_ghi 778.766689344
```

The second program is [example.m](https://github.com/ricemath/ricemath-solar/blob/main/matlab/examples/example.m). It shows one recoverable error at the end. Run it with `eval(fileread('matlab/examples/example.m'))`.

```matlab
% Solar calculations through the C library, with one recoverable error.
% Copyright (c) 2026 Kevin J. Rice
jd = ricemath.solar.julian_day(2024, 6, 21.5);
fprintf('julian_day %.12g\n', jd);
ghi = ricemath.solar.haurwitz_ghi(40);
fprintf('haurwitz_ghi %.12g\n', ghi);
parts = ricemath.solar.erbs(single(500), single(40), single(1361));
fprintf('erbs single ghi %.12g dni %.12g dhi %.12g\n', parts.ghi, parts.dni, parts.dhi);
poa = ricemath.solar.isotropic_sky_diffuse(30, 100);
fprintf('isotropic_sky_diffuse %.12g\n', poa);
temperature = ricemath.solar.faiman_temperature(800, 20, 1, 25, 6.84);
fprintf('faiman_temperature %.12g\n', temperature);
[result, err] = ricemath.solar.relative_air_mass(91);
fprintf('relative_air_mass status %.12g %s: %s\n', err.status, err.kind_name, err.reason);
```

```text
julian_day 2460483
haurwitz_ghi 778.766689344
erbs single ghi 500 dni 195.313552856 dhi 350.381134033
isotropic_sky_diffuse 93.3012701892
faiman_temperature 45.1256281407
relative_air_mass status 2 no_value: the zenith angle is above 90 degrees
```

To catch an error with `try`, use one output:

```matlab
try
    ricemath.solar.relative_air_mass(91);
catch e
    disp(e.identifier);
end
```

```text
ricemath:solar:no_value
```

## Functions

Click a name to go to its section. All numeric inputs are `double` or `single` arrays unless the section says otherwise.

| Function | What it does |
|---|---|
| [`absolute_air_mass`](#absolute_air_mass) | Adjusts the sunlight path through air for local pressure. |
| [`airmass_kasten1966`](#airmass_kasten1966) | Estimates how much air the sunlight crosses compared with a Sun straight overhead. |
| [`disc_kn`](#disc_kn) | Gives the share of outside-air direct sunlight that reaches the ground in the DISC model. |
| [`disc`](#disc) | Splits measured sunlight on level ground into its direct beam part with the DISC model. |
| [`analytic_sun_position`](#analytic_sun_position) | Finds a simple Sun direction from its seasonal position and time of day. |
| [`ashrae_iam`](#ashrae_iam) | Estimates how much light enters a panel when sunlight strikes at an angle. |
| [`beam_component`](#beam_component) | Finds direct sunlight power on a panel with a given slope and direction. |
| [`boland`](#boland) | Splits measured sunlight on level ground into direct and scattered parts. |
| [`boland_diffuse_fraction`](#boland_diffuse_fraction) | Estimates the share of sunlight that comes from the sky rather than straight from the Sun. |
| [`clearness_index`](#clearness_index) | Compares sunlight on level ground with sunlight before it enters the air. |
| [`clearsky_index`](#clearsky_index) | Compares measured sunlight with a clear-sky estimate. |
| [`closure_dhi`](#closure_dhi) | Finds scattered sunlight when total and direct sunlight are known. |
| [`closure_dni`](#closure_dni) | Finds direct sunlight when total and scattered sunlight are known. |
| [`closure_ghi`](#closure_ghi) | Finds total sunlight on level ground from direct and scattered light. |
| [`cos_angle_of_incidence`](#cos_angle_of_incidence) | Tells you how directly sunlight strikes a surface. |
| [`daily_extraterrestrial_horizontal`](#daily_extraterrestrial_horizontal) | Estimates the sunlight energy for a whole day before air weakens it. |
| [`erbs`](#erbs) | Splits measured sunlight on level ground into direct and scattered parts. |
| [`erbs_diffuse_fraction`](#erbs_diffuse_fraction) | Estimates the share of sunlight that comes from the sky rather than straight from the Sun. |
| [`extraterrestrial_irradiance`](#extraterrestrial_irradiance) | Estimates sunlight power outside the air around Earth for a day of the year. |
| [`faiman_temperature`](#faiman_temperature) | Estimates how hot the panel will get in sunlight. |
| [`generic_linear_temperature`](#generic_linear_temperature) | Estimates how hot the cells inside a panel will get in sunlight. |
| [`ground_diffuse`](#ground_diffuse) | Estimates light that reflects from the ground onto a panel. |
| [`haurwitz_ghi`](#haurwitz_ghi) | Estimates sunlight on level ground when the sky is clear. |
| [`hay_davies_sky_diffuse`](#hay_davies_sky_diffuse) | Estimates scattered sky light on a sloped panel with extra brightness around the Sun. |
| [`hour_angle`](#hour_angle) | Tells you how far the Sun is from local solar noon. |
| [`ineichen_perez`](#ineichen_perez) | Estimates direct and scattered sunlight under a clear sky. |
| [`isotropic_sky_diffuse`](#isotropic_sky_diffuse) | Estimates scattered sky light on a sloped panel. |
| [`julian_day`](#julian_day) | Turns a calendar date into a continuous day count. |
| [`king_sky_diffuse`](#king_sky_diffuse) | Estimates scattered sky light on a sloped panel with a correction based on Sun height. |
| [`klucher_sky_diffuse`](#klucher_sky_diffuse) | Estimates scattered sky light on a sloped panel with uneven sky brightness. |
| [`martin_ruiz_iam`](#martin_ruiz_iam) | Estimates how much light enters a panel when sunlight strikes at an angle. |
| [`perez_components`](#perez_components) | Gives the three parts of the Perez sky light on a sloped panel. |
| [`perez_sky_diffuse`](#perez_sky_diffuse) | Estimates scattered sky light on a sloped panel with the Perez 1990 model. |
| [`masked_sky_view_factor`](#masked_sky_view_factor) | Estimates how much sky light remains after another row blocks part of the view. |
| [`masking_angle`](#masking_angle) | Finds how high the next row blocks the sky from a point on a panel. |
| [`noct_simple_temperature`](#noct_simple_temperature) | Estimates how hot the cells inside a panel will get in sunlight. |
| [`orgill_hollands`](#orgill_hollands) | Splits measured sunlight on level ground into direct and scattered parts. |
| [`orgill_hollands_diffuse_fraction`](#orgill_hollands_diffuse_fraction) | Estimates the share of sunlight that comes from the sky rather than straight from the Sun. |
| [`physical_iam`](#physical_iam) | Estimates how much light enters a panel when sunlight strikes at an angle. |
| [`profile_angle`](#profile_angle) | Finds the Sun height in a vertical slice across a panel row. |
| [`pvsyst_temperature`](#pvsyst_temperature) | Estimates how hot the cells inside a panel will get in sunlight. |
| [`reindl_sky_diffuse`](#reindl_sky_diffuse) | Estimates scattered sky light on a sloped panel with extra brightness near the Sun and horizon. |
| [`relative_air_mass`](#relative_air_mass) | Estimates how much air sunlight passes through. |
| [`ross_temperature`](#ross_temperature) | Estimates how hot the cells inside a panel will get in sunlight. |
| [`row_shaded_fraction`](#row_shaded_fraction) | Estimates what part of a panel row is shaded by the row in front. |
| [`sandia_cell_temperature`](#sandia_cell_temperature) | Estimates how hot the cells inside a panel will get in sunlight. |
| [`sandia_module_temperature`](#sandia_module_temperature) | Estimates how hot the panel back will get in sunlight. |
| [`sapm_iam`](#sapm_iam) | Estimates how much light enters a panel when sunlight strikes at an angle. |
| [`desoto_parameters`](#desoto_parameters) | Calculates the five circuit values of a solar module. |
| [`current_at_voltage`](#current_at_voltage) | Finds the module current at a given voltage. |
| [`voltage_at_current`](#voltage_at_current) | Finds the module voltage at a given current. |
| [`open_circuit_voltage`](#open_circuit_voltage) | Finds the module voltage at zero current. |
| [`short_circuit_current`](#short_circuit_current) | Finds the module current at zero voltage. |
| [`max_power_point`](#max_power_point) | Finds the point of maximum power. |
| [`schlick_iam`](#schlick_iam) | Estimates how much light enters a panel when sunlight strikes at an angle. |
| [`solar_position`](#solar_position) | Finds where the Sun appears in the sky at a place and time. |
| [`spa_geocentric`](#spa_geocentric) | Finds the Sun position as seen from the centre of Earth. |
| [`spa_topocentric`](#spa_topocentric) | Finds where the Sun appears in the sky at your site. |
| [`sun_rise_transit_set`](#sun_rise_transit_set) | Estimates sunrise, local solar noon and sunset for one day. |
| [`sunset_hour_angle`](#sunset_hour_angle) | Finds how far after solar noon sunset occurs. |
| [`table_iam`](#table_iam) | Finds an angle loss factor from your own measurements. |
| [`tracker_ideal_rotation`](#tracker_ideal_rotation) | Finds the turn that points a panel toward the Sun around one axis. |
| [`tracker_rotation`](#tracker_rotation) | Finds a panel turn within its movement limits. |
| [`tracker_surface`](#tracker_surface) | Tells you the slope and direction of a panel after a tracker turns it. |
| [`unix_to_julian_day`](#unix_to_julian_day) | Turns a computer time stamp into a continuous day count. |
| [`version`](#version) | Returns the version of the library. |

The batch functions are in the Rust library only.

Not in this language: abs, acos, asin, atan, atan2, cos, degrees, exp, exp_m1, floor, from_f64, is_finite, is_nan, ln, ln_1p, max, min, powf, radians, sin, sqrt, tan, to_f64, faiman_temperature_batch, pvsyst_temperature_batch, ross_temperature_batch

### `absolute_air_mass`

- **In plain words:** Adjusts the sunlight path through air for local pressure. Use it at a site above or below sea level.

- **Call:** `r = ricemath.solar.absolute_air_mass(relative_air_mass, pressure)`. Use `[r, err] = ricemath.solar.absolute_air_mass(...)` to get the error as a value.
- **Inputs:** Each cell is a class, then the unit, the meaning and the limits.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `relative_air_mass` | `double` or `single` array | dimensionless | uncorrected air mass | greater than 0 |
| `pressure` | `double` or `single` array | Pa | local air pressure | greater than 0 |

- **Result:** A numeric array of the input shape. Pressure-corrected air mass, dimensionless.
- **Errors:**
  - `ricemath:solar:invalid_input`: An input breaks its stated rule, or a calculated result is not finite. Correct the input so that it is inside the limits of the table.
  - `ricemath:solar:no_value`: the model has no result for these inputs. Change the inputs.
  - `ricemath:solar:type`, `size` and `nargin`: wrong array class, shape or argument count. See [Errors](#errors).

- **Example:**

```matlab
r = ricemath.solar.absolute_air_mass(1.3, 83500);
fprintf('%.12g\n', r);
```

```text
1.07130520602
```

  With `single` input, the function calls the single-precision core function and returns `single`.

- **Method:** Scales relative air mass by pressure relative to 101325 Pa.

### `airmass_kasten1966`

- **In plain words:** Estimates how much air the sunlight crosses compared with a Sun straight overhead. Use it as the air mass input of the DISC model.

- **Call:** `r = ricemath.solar.airmass_kasten1966(zenith)`. Use `[r, err] = ricemath.solar.airmass_kasten1966(...)` to get the error as a value.
- **Inputs:** Each cell is a class, then the unit, the meaning and the limits.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `zenith` | `double` or `single` array | degrees | angle of the Sun from vertical | [0, 90) |

- **Result:** A numeric array of the input shape. Relative air mass, dimensionless, at least 1.
- **Errors:**
  - `ricemath:solar:invalid_input`: An input breaks its stated rule, or a calculated result is not finite. Correct the input so that it is inside the limits of the table.
  - `ricemath:solar:no_value`: the model has no result for these inputs. Change the inputs.
  - `ricemath:solar:type`, `size` and `nargin`: wrong array class, shape or argument count. See [Errors](#errors).

- **Example:**

```matlab
r = ricemath.solar.airmass_kasten1966(60);
fprintf('%.12g\n', r);
```

```text
1.99276434562
```

  With `single` input, the function calls the single-precision core function and returns `single`.

- **Method:** Computes 1 / (cos z + 0.15 (93.885 - z)^-1.253) (Maxwell 1987).

### `disc_kn`

- **In plain words:** Gives the share of outside-air direct sunlight that reaches the ground in the DISC model. Use it when you already have the clearness index and the air mass.

- **Call:** `r = ricemath.solar.disc_kn(kt, airmass)`. Use `[r, err] = ricemath.solar.disc_kn(...)` to get the error as a value.
- **Inputs:** Each cell is a class, then the unit, the meaning and the limits.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `kt` | `double` or `single` array | dimensionless | clearness index of the DISC model | [0, 1] |
| `airmass` | `double` or `single` array | dimensionless | absolute air mass; above 12 is set to 12 | greater than 0 |

- **Result:** A numeric array of the input shape. Direct beam transmittance, dimensionless, at least 0.
- **Errors:**
  - `ricemath:solar:invalid_input`: An input breaks its stated rule, or a calculated result is not finite. Correct the input so that it is inside the limits of the table.
  - `ricemath:solar:no_value`: the model has no result for these inputs. Change the inputs.
  - `ricemath:solar:type`, `size` and `nargin`: wrong array class, shape or argument count. See [Errors](#errors).

- **Example:**

```matlab
r = ricemath.solar.disc_kn(0.5, 1.5);
fprintf('%.12g\n', r);
```

```text
0.160475332728
```

  With `single` input, the function calls the single-precision core function and returns `single`.

- **Method:** Kn = Knc - dKn from the DISC fit (Maxwell 1987).

### `disc`

- **In plain words:** Splits measured sunlight on level ground into its direct beam part with the DISC model. Use it with hourly data when you want direct normal irradiance.

- **Call:** `r = ricemath.solar.disc(ghi, zenith, i0_normal, airmass_absolute)`. Use `[r, err] = ricemath.solar.disc(...)` to get the error as a value.
- **Inputs:** Each cell is a class, then the unit, the meaning and the limits.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ghi` | `double` or `single` array | W/m² | all sunlight on a horizontal surface | at least 0 |
| `zenith` | `double` or `single` array | degrees | angle of the Sun from vertical | [0, 90) |
| `i0_normal` | `double` or `single` array | W/m² | direct sunlight outside the atmosphere | greater than 0 |
| `airmass_absolute` | `double` or `single` array | dimensionless | absolute air mass; above 12 is set to 12 | greater than 0 |

- **Result:** A numeric array of the input shape. Direct normal irradiance in W/m², at least 0.
- **Errors:**
  - `ricemath:solar:invalid_input`: An input breaks its stated rule, or a calculated result is not finite. Correct the input so that it is inside the limits of the table.
  - `ricemath:solar:no_value`: the model has no result for these inputs. Change the inputs.
  - `ricemath:solar:type`, `size` and `nargin`: wrong array class, shape or argument count. See [Errors](#errors).

- **Example:**

```matlab
r = ricemath.solar.disc(600, 40, 1361, 1.3);
fprintf('%.12g\n', r);
```

```text
333.36512267
```

  With `single` input, the function calls the single-precision core function and returns `single`.

- **Method:** In = I0n Kn with Kt = GHI / (I0n cos Z) capped at 1.

### `analytic_sun_position`

- **In plain words:** Finds a simple Sun direction from its seasonal position and time of day. Use it when you do not need air bending or observer-distance corrections.

- **Call:** `r = ricemath.solar.analytic_sun_position(latitude, declination, hour_angle)`. Use `[r, err] = ricemath.solar.analytic_sun_position(...)` to get the error as a value.
- **Inputs:** Each cell is a class, then the unit, the meaning and the limits.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `latitude` | `double` or `single` array | degrees north | site latitude | [-90, 90] |
| `declination` | `double` or `single` array | degrees | Sun angle north of the equator | [-24, 24] |
| `hour_angle` | `double` or `single` array | degrees | Sun angle relative to local noon | [-180, 180] |

- **Result:** A struct. Each field is a numeric array of the input shape. Fields, in order: zenith, azimuth. Pair (zenith, azimuth) in degrees; azimuth [0, 360), using the SPA direction convention at straight up or straight down.
- **Errors:**
  - `ricemath:solar:invalid_input`: An input breaks its stated rule, or a calculated result is not finite. Correct the input so that it is inside the limits of the table.
  - `ricemath:solar:no_value`: the model has no result for these inputs. Change the inputs.
  - `ricemath:solar:type`, `size` and `nargin`: wrong array class, shape or argument count. See [Errors](#errors).

- **Example:**

```matlab
r = ricemath.solar.analytic_sun_position(40, 23.4, -30);
fprintf('zenith %.12g\n', r.zenith);
fprintf('azimuth %.12g\n', r.azimuth);
```

```text
zenith 30.2161520563
azimuth 114.244264085
```

  With `single` input, the function calls the single-precision core function and returns `single`.

- **Method:** Rotates equatorial coordinates into the local sky.

### `ashrae_iam`

- **In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the ASHRAE model to adjust direct light for this loss.

- **Call:** `r = ricemath.solar.ashrae_iam(aoi, b0)`. Use `[r, err] = ricemath.solar.ashrae_iam(...)` to get the error as a value.
- **Inputs:** Each cell is a class, then the unit, the meaning and the limits.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `aoi` | `double` or `single` array | degrees from the surface normal | light entry angle | [0, 180] |
| `b0` | `double` or `single` array | dimensionless | angle-loss coefficient | at least 0 |

- **Result:** A numeric array of the input shape. IAM, dimensionless; zero at AOI at least 90 degrees.
- **Errors:**
  - `ricemath:solar:invalid_input`: An input breaks its stated rule, or a calculated result is not finite. Correct the input so that it is inside the limits of the table.
  - `ricemath:solar:no_value`: the model has no result for these inputs. Change the inputs.
  - `ricemath:solar:type`, `size` and `nargin`: wrong array class, shape or argument count. See [Errors](#errors).

- **Example:**

```matlab
r = ricemath.solar.ashrae_iam(40, 0.05);
fprintf('%.12g\n', r);
```

```text
0.984729635533
```

  With `single` input, the function calls the single-precision core function and returns `single`.

- **Method:** Uses the ASHRAE light-entry fit based on the incidence angle cosine.

### `beam_component`

- **In plain words:** Finds direct sunlight power on a panel with a given slope and direction. Use it to account for light that strikes at an angle.

- **Call:** `r = ricemath.solar.beam_component(surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni)`. Use `[r, err] = ricemath.solar.beam_component(...)` to get the error as a value.
- **Inputs:** Each cell is a class, then the unit, the meaning and the limits.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `surface_tilt` | `double` or `single` array | degrees | surface slope | [0, 180] |
| `surface_azimuth` | `double` or `single` array | degrees eastward from north | surface direction | [-360, 360] |
| `solar_zenith` | `double` or `single` array | degrees from vertical | Sun position | [0, 180] |
| `solar_azimuth` | `double` or `single` array | degrees eastward from north | Sun direction | [-360, 360] |
| `dni` | `double` or `single` array | W/m² | direct sunlight on a surface facing the Sun | at least 0 |

- **Result:** A numeric array of the input shape. Beam irradiance on the panel, in the input irradiance unit; zero for light from behind.
- **Errors:**
  - `ricemath:solar:invalid_input`: An input breaks its stated rule, or a calculated result is not finite. Correct the input so that it is inside the limits of the table.
  - `ricemath:solar:no_value`: the model has no result for these inputs. Change the inputs.
  - `ricemath:solar:type`, `size` and `nargin`: wrong array class, shape or argument count. See [Errors](#errors).

- **Example:**

```matlab
r = ricemath.solar.beam_component(30, 180, 40, 170, 700);
fprintf('%.12g\n', r);
```

```text
685.947541264
```

  With `single` input, the function calls the single-precision core function and returns `single`.

- **Method:** Projects direct normal light onto the front of the panel.

### `boland`

- **In plain words:** Splits measured sunlight on level ground into direct and scattered parts. Use it when you have total sunlight but need both parts with the Boland model.

- **Call:** `r = ricemath.solar.boland(ghi, zenith, dni_extra, a, b)`. Use `[r, err] = ricemath.solar.boland(...)` to get the error as a value.
- **Inputs:** Each cell is a class, then the unit, the meaning and the limits.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ghi` | `double` or `single` array | W/m² | all sunlight on a horizontal surface | at least 0 |
| `zenith` | `double` or `single` array | degrees from vertical | Sun position | [0, 180] |
| `dni_extra` | `double` or `single` array | W/m² | direct sunlight outside the atmosphere | greater than 0 |
| `a` | `double` or `single` array | dimensionless | model fit coefficient | any finite value |
| `b` | `double` or `single` array | dimensionless | model fit coefficient | any finite value |

- **Result:** A struct. Each field is a numeric array of the input shape. Fields, in order: ghi, dni, dhi. `Components` with ghi, dni and dhi in the input irradiance unit; at zenith at least 87 degrees dni is zero and dhi equals ghi.
- **Errors:**
  - `ricemath:solar:invalid_input`: An input breaks its stated rule, or a calculated result is not finite. Correct the input so that it is inside the limits of the table.
  - `ricemath:solar:no_value`: the model has no result for these inputs. Change the inputs.
  - `ricemath:solar:type`, `size` and `nargin`: wrong array class, shape or argument count. See [Errors](#errors).

- **Example:**

```matlab
r = ricemath.solar.boland(600, 40, 1361, 8.6, 0.0);
fprintf('ghi %.12g\n', r.ghi);
fprintf('dni %.12g\n', r.dni);
fprintf('dhi %.12g\n', r.dhi);
```

```text
ghi 600
dni 777.73114065
dhi 4.22338146464
```

  With `single` input, the function calls the single-precision core function and returns `single`.

- **Method:** Applies the Boland diffuse fraction and the 87-degree direct-light cutoff.

### `boland_diffuse_fraction`

- **In plain words:** Estimates the share of sunlight that comes from the sky rather than straight from the Sun. Use it with an existing clearness index and the Boland model.

- **Call:** `r = ricemath.solar.boland_diffuse_fraction(clearness_index, a, b)`. Use `[r, err] = ricemath.solar.boland_diffuse_fraction(...)` to get the error as a value.
- **Inputs:** Each cell is a class, then the unit, the meaning and the limits.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `clearness_index` | `double` or `single` array | dimensionless | sunlight fraction relative to outside the atmosphere | [0, 1] |
| `a` | `double` or `single` array | dimensionless | model fit coefficient | any finite value |
| `b` | `double` or `single` array | dimensionless | model fit coefficient | any finite value |

- **Result:** A numeric array of the input shape. Diffuse fraction, dimensionless.
- **Errors:**
  - `ricemath:solar:invalid_input`: An input breaks its stated rule, or a calculated result is not finite. Correct the input so that it is inside the limits of the table.
  - `ricemath:solar:no_value`: the model has no result for these inputs. Change the inputs.
  - `ricemath:solar:type`, `size` and `nargin`: wrong array class, shape or argument count. See [Errors](#errors).

- **Example:**

```matlab
r = ricemath.solar.boland_diffuse_fraction(0.5, 8.6, 0.0);
fprintf('%.12g\n', r);
```

```text
0.0133869178277
```

  With `single` input, the function calls the single-precision core function and returns `single`.

- **Method:** Uses the Boland diffuse-fraction fit.

### `clearness_index`

- **In plain words:** Compares sunlight on level ground with sunlight before it enters the air. Use it to estimate the share of scattered light.

- **Call:** `r = ricemath.solar.clearness_index(ghi, zenith, dni_extra)`. Use `[r, err] = ricemath.solar.clearness_index(...)` to get the error as a value.
- **Inputs:** Each cell is a class, then the unit, the meaning and the limits.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ghi` | `double` or `single` array | W/m² | all sunlight on a horizontal surface | at least 0 |
| `zenith` | `double` or `single` array | degrees from vertical | Sun position | [0, 180] |
| `dni_extra` | `double` or `single` array | W/m² | direct sunlight outside the atmosphere | greater than 0 |

- **Result:** A numeric array of the input shape. Clearness index, dimensionless, capped at 1.
- **Errors:**
  - `ricemath:solar:invalid_input`: An input breaks its stated rule, or a calculated result is not finite. Correct the input so that it is inside the limits of the table.
  - `ricemath:solar:no_value`: the model has no result for these inputs. Change the inputs.
  - `ricemath:solar:type`, `size` and `nargin`: wrong array class, shape or argument count. See [Errors](#errors).

- **Example:**

```matlab
r = ricemath.solar.clearness_index(600, 40, 1361);
fprintf('%.12g\n', r);
```

```text
0.575491824834
```

  With `single` input, the function calls the single-precision core function and returns `single`.

- **Method:** Uses a zenith cosine floor of 0.065 and caps the ratio.

### `clearsky_index`

- **In plain words:** Compares measured sunlight with a clear-sky estimate. Use it to see how much clouds reduce sunlight.

- **Call:** `r = ricemath.solar.clearsky_index(ghi, clearsky_ghi, max_index)`. Use `[r, err] = ricemath.solar.clearsky_index(...)` to get the error as a value.
- **Inputs:** Each cell is a class, then the unit, the meaning and the limits.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ghi` | `double` or `single` array | W/m² | all sunlight on a horizontal surface | at least 0 |
| `clearsky_ghi` | `double` or `single` array | W/m² | modelled clear-sky horizontal sunlight | at least 0 |
| `max_index` | `double` or `single` array | dimensionless | upper limit for the returned ratio | greater than 0 |

- **Result:** A numeric array of the input shape. Dimensionless ratio capped at max_index; zero if clearsky_ghi is zero.
- **Errors:**
  - `ricemath:solar:invalid_input`: An input breaks its stated rule, or a calculated result is not finite. Correct the input so that it is inside the limits of the table.
  - `ricemath:solar:no_value`: the model has no result for these inputs. Change the inputs.
  - `ricemath:solar:type`, `size` and `nargin`: wrong array class, shape or argument count. See [Errors](#errors).

- **Example:**

```matlab
r = ricemath.solar.clearsky_index(600, 800, 2);
fprintf('%.12g\n', r);
```

```text
0.75
```

  With `single` input, the function calls the single-precision core function and returns `single`.

- **Method:** Divides measured GHI by clear-sky GHI and caps the ratio.

### `closure_dhi`

- **In plain words:** Finds scattered sunlight when total and direct sunlight are known. Use it to fill a missing measurement.

- **Call:** `r = ricemath.solar.closure_dhi(ghi, dni, zenith)`. Use `[r, err] = ricemath.solar.closure_dhi(...)` to get the error as a value.
- **Inputs:** Each cell is a class, then the unit, the meaning and the limits.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ghi` | `double` or `single` array | W/m² | all sunlight on a horizontal surface | at least 0 |
| `dni` | `double` or `single` array | W/m² | direct sunlight on a surface facing the Sun | at least 0 |
| `zenith` | `double` or `single` array | degrees from vertical | Sun position | [0, 180] |

- **Result:** A numeric array of the input shape. DHI in the input irradiance unit.
- **Errors:**
  - `ricemath:solar:invalid_input`: An input breaks its stated rule, the calculated scattered light is negative, or the result is not finite. Correct the input so that it is inside the limits of the table.
  - `ricemath:solar:no_value`: the model has no result for these inputs. Change the inputs.
  - `ricemath:solar:type`, `size` and `nargin`: wrong array class, shape or argument count. See [Errors](#errors).

- **Example:**

```matlab
r = ricemath.solar.closure_dhi(600, 700, 40);
fprintf('%.12g\n', r);
```

```text
63.7688898167
```

  With `single` input, the function calls the single-precision core function and returns `single`.

- **Method:** Subtracts the nonnegative horizontal projection of direct light from total light.

### `closure_dni`

- **In plain words:** Finds direct sunlight when total and scattered sunlight are known. Use it to fill a missing measurement.

- **Call:** `r = ricemath.solar.closure_dni(ghi, dhi, zenith)`. Use `[r, err] = ricemath.solar.closure_dni(...)` to get the error as a value.
- **Inputs:** Each cell is a class, then the unit, the meaning and the limits.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ghi` | `double` or `single` array | W/m² | all sunlight on a horizontal surface | at least 0 |
| `dhi` | `double` or `single` array | W/m² | scattered horizontal sunlight | [0, ghi] |
| `zenith` | `double` or `single` array | degrees from vertical | Sun position | [0, 180] |

- **Result:** A numeric array of the input shape. DNI in the input irradiance unit.
- **Errors:**
  - `ricemath:solar:invalid_input`: An input breaks its stated rule, zenith is at least 90 degrees, or the result is not finite. Correct the input so that it is inside the limits of the table.
  - `ricemath:solar:no_value`: the model has no result for these inputs. Change the inputs.
  - `ricemath:solar:type`, `size` and `nargin`: wrong array class, shape or argument count. See [Errors](#errors).

- **Example:**

```matlab
r = ricemath.solar.closure_dni(600, 100, 40);
fprintf('%.12g\n', r);
```

```text
652.703644666
```

  With `single` input, the function calls the single-precision core function and returns `single`.

- **Method:** Solves the horizontal light balance for direct normal light.

### `closure_ghi`

- **In plain words:** Finds total sunlight on level ground from direct and scattered light. Use it to combine the two measured parts.

- **Call:** `r = ricemath.solar.closure_ghi(dni, dhi, zenith)`. Use `[r, err] = ricemath.solar.closure_ghi(...)` to get the error as a value.
- **Inputs:** Each cell is a class, then the unit, the meaning and the limits.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `dni` | `double` or `single` array | W/m² | direct sunlight on a surface facing the Sun | at least 0 |
| `dhi` | `double` or `single` array | W/m² | scattered sunlight on a horizontal surface | at least 0 |
| `zenith` | `double` or `single` array | degrees from vertical | Sun position | [0, 180] |

- **Result:** A numeric array of the input shape. GHI in the input irradiance unit.
- **Errors:**
  - `ricemath:solar:invalid_input`: An input breaks its stated rule, or a calculated result is not finite. Correct the input so that it is inside the limits of the table.
  - `ricemath:solar:no_value`: the model has no result for these inputs. Change the inputs.
  - `ricemath:solar:type`, `size` and `nargin`: wrong array class, shape or argument count. See [Errors](#errors).

- **Example:**

```matlab
r = ricemath.solar.closure_ghi(700, 100, 40);
fprintf('%.12g\n', r);
```

```text
636.231110183
```

  With `single` input, the function calls the single-precision core function and returns `single`.

- **Method:** Adds scattered light to the nonnegative horizontal projection of direct light.

### `cos_angle_of_incidence`

- **In plain words:** Tells you how directly sunlight strikes a surface. Use it to compare panel directions.

- **Call:** `r = ricemath.solar.cos_angle_of_incidence(surface_tilt, surface_azimuth, solar_zenith, solar_azimuth)`. Use `[r, err] = ricemath.solar.cos_angle_of_incidence(...)` to get the error as a value.
- **Inputs:** Each cell is a class, then the unit, the meaning and the limits.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `surface_tilt` | `double` or `single` array | degrees | surface slope | [0, 180] |
| `surface_azimuth` | `double` or `single` array | degrees eastward from north | surface direction | [-360, 360] |
| `solar_zenith` | `double` or `single` array | degrees from vertical | Sun position | [0, 180] |
| `solar_azimuth` | `double` or `single` array | degrees eastward from north | Sun direction | [-360, 360] |

- **Result:** A numeric array of the input shape. Dimensionless cosine in [-1, 1]; negative means the Sun is behind the surface.
- **Errors:**
  - `ricemath:solar:invalid_input`: An input breaks its stated rule, or a calculated result is not finite. Correct the input so that it is inside the limits of the table.
  - `ricemath:solar:no_value`: the model has no result for these inputs. Change the inputs.
  - `ricemath:solar:type`, `size` and `nargin`: wrong array class, shape or argument count. See [Errors](#errors).

- **Example:**

```matlab
r = ricemath.solar.cos_angle_of_incidence(30, 180, 40, 170);
fprintf('%.12g\n', r);
```

```text
0.979925058949
```

  With `single` input, the function calls the single-precision core function and returns `single`.

- **Method:** Takes the dot product of the Sun direction and the surface normal.

### `daily_extraterrestrial_horizontal`

- **In plain words:** Estimates the sunlight energy for a whole day before air weakens it. Use it as a reference for daily sunlight on level ground.

- **Call:** `r = ricemath.solar.daily_extraterrestrial_horizontal(latitude, declination, dni_extra)`. Use `[r, err] = ricemath.solar.daily_extraterrestrial_horizontal(...)` to get the error as a value.
- **Inputs:** Each cell is a class, then the unit, the meaning and the limits.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `latitude` | `double` or `single` array | degrees north | site latitude | [-90, 90] |
| `declination` | `double` or `single` array | degrees | Sun angle north of the equator | [-24, 24] |
| `dni_extra` | `double` or `single` array | W/m² | sunlight outside the atmosphere, held constant for the day | at least 0 |

- **Result:** A numeric array of the input shape. Daily horizontal irradiation in Wh/m².
- **Errors:**
  - `ricemath:solar:invalid_input`: An input breaks its stated rule, or a calculated result is not finite. Correct the input so that it is inside the limits of the table.
  - `ricemath:solar:no_value`: the model has no result for these inputs. Change the inputs.
  - `ricemath:solar:type`, `size` and `nargin`: wrong array class, shape or argument count. See [Errors](#errors).

- **Example:**

```matlab
r = ricemath.solar.daily_extraterrestrial_horizontal(40, 23.4, 1361);
fprintf('%.12g\n', r);
```

```text
11966.3777587
```

  With `single` input, the function calls the single-precision core function and returns `single`.

- **Method:** Integrates geometric sunlight from sunrise to sunset.

### `erbs`

- **In plain words:** Splits measured sunlight on level ground into direct and scattered parts. Use it when you have total sunlight but need both parts with the Erbs model.

- **Call:** `r = ricemath.solar.erbs(ghi, zenith, dni_extra)`. Use `[r, err] = ricemath.solar.erbs(...)` to get the error as a value.
- **Inputs:** Each cell is a class, then the unit, the meaning and the limits.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ghi` | `double` or `single` array | W/m² | all sunlight on a horizontal surface | at least 0 |
| `zenith` | `double` or `single` array | degrees from vertical | Sun position | [0, 180] |
| `dni_extra` | `double` or `single` array | W/m² | direct sunlight outside the atmosphere | greater than 0 |

- **Result:** A struct. Each field is a numeric array of the input shape. Fields, in order: ghi, dni, dhi. `Components` with ghi, dni and dhi in the input irradiance unit; at zenith at least 87 degrees dni is zero and dhi equals ghi.
- **Errors:**
  - `ricemath:solar:invalid_input`: An input breaks its stated rule, or a calculated result is not finite. Correct the input so that it is inside the limits of the table.
  - `ricemath:solar:no_value`: the model has no result for these inputs. Change the inputs.
  - `ricemath:solar:type`, `size` and `nargin`: wrong array class, shape or argument count. See [Errors](#errors).

- **Example:**

```matlab
r = ricemath.solar.erbs(600, 40, 1361);
fprintf('ghi %.12g\n', r.ghi);
fprintf('dni %.12g\n', r.dni);
fprintf('dhi %.12g\n', r.dhi);
```

```text
ghi 600
dni 396.324214626
dhi 296.398037712
```

  With `single` input, the function calls the single-precision core function and returns `single`.

- **Method:** Applies the Erbs diffuse fraction and the 87-degree direct-light cutoff.

### `erbs_diffuse_fraction`

- **In plain words:** Estimates the share of sunlight that comes from the sky rather than straight from the Sun. Use it with an existing clearness index and the Erbs model.

- **Call:** `r = ricemath.solar.erbs_diffuse_fraction(clearness_index)`. Use `[r, err] = ricemath.solar.erbs_diffuse_fraction(...)` to get the error as a value.
- **Inputs:** Each cell is a class, then the unit, the meaning and the limits.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `clearness_index` | `double` or `single` array | dimensionless | sunlight fraction relative to outside the atmosphere | [0, 1] |

- **Result:** A numeric array of the input shape. Diffuse fraction, dimensionless.
- **Errors:**
  - `ricemath:solar:invalid_input`: An input breaks its stated rule, or a calculated result is not finite. Correct the input so that it is inside the limits of the table.
  - `ricemath:solar:no_value`: the model has no result for these inputs. Change the inputs.
  - `ricemath:solar:type`, `size` and `nargin`: wrong array class, shape or argument count. See [Errors](#errors).

- **Example:**

```matlab
r = ricemath.solar.erbs_diffuse_fraction(0.5);
fprintf('%.12g\n', r);
```

```text
0.65915
```

  With `single` input, the function calls the single-precision core function and returns `single`.

- **Method:** Uses the Erbs diffuse-fraction fit.

### `extraterrestrial_irradiance`

- **In plain words:** Estimates sunlight power outside the air around Earth for a day of the year. Use it as the starting light level for a sunlight model.

- **Call:** `r = ricemath.solar.extraterrestrial_irradiance(day_of_year, solar_constant)`. Use `[r, err] = ricemath.solar.extraterrestrial_irradiance(...)` to get the error as a value.
- **Inputs:** Each cell is a class, then the unit, the meaning and the limits.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `day_of_year` | `double` or `single` array | days | January 1 at midnight is 1 | [1, 367) |
| `solar_constant` | `double` or `single` array | W/m² | reference sunlight power | greater than 0 |

- **Result:** A numeric array of the input shape. Direct normal irradiance in W/m².
- **Errors:**
  - `ricemath:solar:invalid_input`: An input breaks its stated rule, or a calculated result is not finite. Correct the input so that it is inside the limits of the table.
  - `ricemath:solar:no_value`: the model has no result for these inputs. Change the inputs.
  - `ricemath:solar:type`, `size` and `nargin`: wrong array class, shape or argument count. See [Errors](#errors).

- **Example:**

```matlab
r = ricemath.solar.extraterrestrial_irradiance(172, 1361);
fprintf('%.12g\n', r);
```

```text
1316.68963435
```

  With `single` input, the function calls the single-precision core function and returns `single`.

- **Method:** Uses the Spencer seasonal series.

### `faiman_temperature`

- **In plain words:** Estimates how hot the panel will get in sunlight. Use it to account for sunlight heating and wind cooling.

- **Call:** `r = ricemath.solar.faiman_temperature(poa_global, temp_air, wind_speed, u0, u1)`. Use `[r, err] = ricemath.solar.faiman_temperature(...)` to get the error as a value.
- **Inputs:** Each cell is a class, then the unit, the meaning and the limits.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `poa_global` | `double` or `single` array | W/m² | all sunlight on the panel | at least 0 |
| `temp_air` | `double` or `single` array | °C | surrounding air temperature | any finite value |
| `wind_speed` | `double` or `single` array | m/s | wind speed | at least 0 |
| `u0` | `double` or `single` array | W/(m²·K) | heat loss without wind | greater than 0 |
| `u1` | `double` or `single` array | W/(m²·K) per m/s | added heat loss from wind | at least 0 |

- **Result:** A numeric array of the input shape. Temperature in °C.
- **Errors:**
  - `ricemath:solar:invalid_input`: An input breaks its stated rule, or a calculated result is not finite. Correct the input so that it is inside the limits of the table.
  - `ricemath:solar:no_value`: the model has no result for these inputs. Change the inputs.
  - `ricemath:solar:type`, `size` and `nargin`: wrong array class, shape or argument count. See [Errors](#errors).

- **Example:**

```matlab
r = ricemath.solar.faiman_temperature(800, 20, 1, 25, 6.84);
fprintf('%.12g\n', r);
```

```text
45.1256281407
```

  With `single` input, the function calls the single-precision core function and returns `single`.

- **Method:** Uses the Faiman heat-loss model.

### `generic_linear_temperature`

- **In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating and wind cooling.

- **Call:** `r = ricemath.solar.generic_linear_temperature(poa_global, temp_air, wind_speed, u_const, du_wind, module_efficiency, absorptance)`. Use `[r, err] = ricemath.solar.generic_linear_temperature(...)` to get the error as a value.
- **Inputs:** Each cell is a class, then the unit, the meaning and the limits.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `poa_global` | `double` or `single` array | W/m² | all sunlight on the panel | at least 0 |
| `temp_air` | `double` or `single` array | °C | surrounding air temperature | any finite value |
| `wind_speed` | `double` or `single` array | m/s | wind speed | at least 0 |
| `u_const` | `double` or `single` array | W/(m²·K) | heat loss without wind | greater than 0 |
| `du_wind` | `double` or `single` array | W/(m²·K) per m/s | added heat loss from wind | at least 0 |
| `module_efficiency` | `double` or `single` array | dimensionless | fraction converted to electricity | [0, 1) |
| `absorptance` | `double` or `single` array | dimensionless | fraction absorbed | [T::MIN_POSITIVE, 1] |

- **Result:** A numeric array of the input shape. Temperature in °C.
- **Errors:**
  - `ricemath:solar:invalid_input`: An input breaks its stated rule, or a calculated result is not finite. Correct the input so that it is inside the limits of the table.
  - `ricemath:solar:no_value`: the model has no result for these inputs. Change the inputs.
  - `ricemath:solar:type`, `size` and `nargin`: wrong array class, shape or argument count. See [Errors](#errors).

- **Example:**

```matlab
r = ricemath.solar.generic_linear_temperature(800, 20, 1, 25, 6.84, 0.15, 0.9);
fprintf('%.12g\n', r);
```

```text
38.8442211055
```

  With `single` input, the function calls the single-precision core function and returns `single`.

- **Method:** Uses the linear absorbed-power heat balance.

### `ground_diffuse`

- **In plain words:** Estimates light that reflects from the ground onto a panel. Add it to the direct and sky light on the panel.

- **Call:** `r = ricemath.solar.ground_diffuse(surface_tilt, ghi, albedo)`. Use `[r, err] = ricemath.solar.ground_diffuse(...)` to get the error as a value.
- **Inputs:** Each cell is a class, then the unit, the meaning and the limits.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `surface_tilt` | `double` or `single` array | degrees | surface slope | [0, 180] |
| `ghi` | `double` or `single` array | W/m² | all sunlight on a horizontal surface | at least 0 |
| `albedo` | `double` or `single` array | dimensionless | fraction reflected by the ground | [0, 1] |

- **Result:** A numeric array of the input shape. Ground-reflected irradiance on the panel, in the input irradiance unit.
- **Errors:**
  - `ricemath:solar:invalid_input`: An input breaks its stated rule, or a calculated result is not finite. Correct the input so that it is inside the limits of the table.
  - `ricemath:solar:no_value`: the model has no result for these inputs. Change the inputs.
  - `ricemath:solar:type`, `size` and `nargin`: wrong array class, shape or argument count. See [Errors](#errors).

- **Example:**

```matlab
r = ricemath.solar.ground_diffuse(30, 600, 0.25);
fprintf('%.12g\n', r);
```

```text
10.0480947162
```

  With `single` input, the function calls the single-precision core function and returns `single`.

- **Method:** Uses ground reflection and the surface view of the ground.

### `haurwitz_ghi`

- **In plain words:** Estimates sunlight on level ground when the sky is clear. Use it when only the Sun height is available.

- **Call:** `r = ricemath.solar.haurwitz_ghi(zenith)`. Use `[r, err] = ricemath.solar.haurwitz_ghi(...)` to get the error as a value.
- **Inputs:** Each cell is a class, then the unit, the meaning and the limits.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `zenith` | `double` or `single` array | degrees from vertical | Sun position | [0, 180] |

- **Result:** A numeric array of the input shape. GHI in W/m²; zero at zenith at least 90 degrees.
- **Errors:**
  - `ricemath:solar:invalid_input`: An input breaks its stated rule, or a calculated result is not finite. Correct the input so that it is inside the limits of the table.
  - `ricemath:solar:no_value`: the model has no result for these inputs. Change the inputs.
  - `ricemath:solar:type`, `size` and `nargin`: wrong array class, shape or argument count. See [Errors](#errors).

- **Example:**

```matlab
r = ricemath.solar.haurwitz_ghi(40);
fprintf('%.12g\n', r);
```

```text
778.766689344
```

  With `single` input, the function calls the single-precision core function and returns `single`.

- **Method:** Uses the Haurwitz clear-sky model.

### `hay_davies_sky_diffuse`

- **In plain words:** Estimates scattered sky light on a sloped panel with extra brightness around the Sun. Use it as the Hay and Davies alternative to a uniformly bright sky.

- **Call:** `r = ricemath.solar.hay_davies_sky_diffuse(surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni, dhi, dni_extra)`. Use `[r, err] = ricemath.solar.hay_davies_sky_diffuse(...)` to get the error as a value.
- **Inputs:** Each cell is a class, then the unit, the meaning and the limits.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `surface_tilt` | `double` or `single` array | degrees | surface slope | [0, 180] |
| `surface_azimuth` | `double` or `single` array | degrees eastward from north | surface direction | [-360, 360] |
| `solar_zenith` | `double` or `single` array | degrees from vertical | Sun position | [0, 180] |
| `solar_azimuth` | `double` or `single` array | degrees eastward from north | Sun direction | [-360, 360] |
| `dni` | `double` or `single` array | W/m² | direct sunlight on a surface facing the Sun | at least 0 |
| `dhi` | `double` or `single` array | W/m² | scattered sunlight on a horizontal surface | at least 0 |
| `dni_extra` | `double` or `single` array | W/m² | direct sunlight outside the atmosphere | greater than 0 |

- **Result:** A numeric array of the input shape. Sky diffuse irradiance on the panel, in the input irradiance unit.
- **Errors:**
  - `ricemath:solar:invalid_input`: An input breaks its stated rule, or a calculated result is not finite. Correct the input so that it is inside the limits of the table.
  - `ricemath:solar:no_value`: the model has no result for these inputs. Change the inputs.
  - `ricemath:solar:type`, `size` and `nargin`: wrong array class, shape or argument count. See [Errors](#errors).

- **Example:**

```matlab
r = ricemath.solar.hay_davies_sky_diffuse(30, 180, 40, 170, 700, 100, 1361);
fprintf('%.12g\n', r);
```

```text
111.106709509
```

  With `single` input, the function calls the single-precision core function and returns `single`.

- **Method:** Uses the Hay and Davies sky-light model.

### `hour_angle`

- **In plain words:** Tells you how far the Sun is from local solar noon. Use it before a simple Sun direction calculation.

- **Call:** `r = ricemath.solar.hour_angle(hours_ut, longitude, equation_of_time)`. Use `[r, err] = ricemath.solar.hour_angle(...)` to get the error as a value.
- **Inputs:** Each cell is a class, then the unit, the meaning and the limits.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `hours_ut` | `double` or `single` array | UT hours since midnight | [0, 24] | any finite value |
| `longitude` | `double` or `single` array | degrees east | site longitude | [-180, 180] |
| `equation_of_time` | `double` or `single` array | minutes | apparent minus mean solar time | [-30, 30] |

- **Result:** A numeric array of the input shape. Hour angle in degrees, [-180, 180).
- **Errors:**
  - `ricemath:solar:invalid_input`: An input breaks its stated rule, or a calculated result is not finite. Correct the input so that it is inside the limits of the table.
  - `ricemath:solar:no_value`: the model has no result for these inputs. Change the inputs.
  - `ricemath:solar:type`, `size` and `nargin`: wrong array class, shape or argument count. See [Errors](#errors).

- **Example:**

```matlab
r = ricemath.solar.hour_angle(10.5, -105, 1.5);
fprintf('%.12g\n', r);
```

```text
-127.125
```

  With `single` input, the function calls the single-precision core function and returns `single`.

- **Method:** Adjusts UT for longitude and the equation of time.

### `ineichen_perez`

- **In plain words:** Estimates direct and scattered sunlight under a clear sky. Use it when you know the site height and air clarity.

- **Call:** `r = ricemath.solar.ineichen_perez(zenith, air_mass, linke_turbidity, altitude, dni_extra)`. Use `[r, err] = ricemath.solar.ineichen_perez(...)` to get the error as a value.
- **Inputs:** Each cell is a class, then the unit, the meaning and the limits.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `zenith` | `double` or `single` array | degrees from vertical | Sun position | [0, 180] |
| `air_mass` | `double` or `single` array | dimensionless | pressure-corrected air mass | greater than 0 |
| `linke_turbidity` | `double` or `single` array | dimensionless | air weakening factor | at least 1 |
| `altitude` | `double` or `single` array | m above sea level | site height | [-1000, 10000] |
| `dni_extra` | `double` or `single` array | W/m² | direct sunlight outside the atmosphere | greater than 0 |

- **Result:** A struct. Each field is a numeric array of the input shape. Fields, in order: ghi, dni, dhi. `Components` with ghi, dni and dhi in W/m²; all zero at zenith at least 90 degrees.
- **Errors:**
  - `ricemath:solar:invalid_input`: An input breaks its stated rule, or a calculated result is not finite. Correct the input so that it is inside the limits of the table.
  - `ricemath:solar:no_value`: the model has no result for these inputs. Change the inputs.
  - `ricemath:solar:type`, `size` and `nargin`: wrong array class, shape or argument count. See [Errors](#errors).

- **Example:**

```matlab
r = ricemath.solar.ineichen_perez(40, 1.3, 3, 1655, 1361);
fprintf('ghi %.12g\n', r.ghi);
fprintf('dni %.12g\n', r.dni);
fprintf('dhi %.12g\n', r.dhi);
```

```text
ghi 828.306861405
dni 931.06322639
dhi 115.071050637
```

  With `single` input, the function calls the single-precision core function and returns `single`.

- **Method:** Uses Ineichen and Perez without the Perez enhancement factor.

### `isotropic_sky_diffuse`

- **In plain words:** Estimates scattered sky light on a sloped panel. Use it when you assume the sky is equally bright in every direction.

- **Call:** `r = ricemath.solar.isotropic_sky_diffuse(surface_tilt, dhi)`. Use `[r, err] = ricemath.solar.isotropic_sky_diffuse(...)` to get the error as a value.
- **Inputs:** Each cell is a class, then the unit, the meaning and the limits.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `surface_tilt` | `double` or `single` array | degrees | surface slope | [0, 180] |
| `dhi` | `double` or `single` array | W/m² | scattered sunlight on a horizontal surface | at least 0 |

- **Result:** A numeric array of the input shape. Sky diffuse irradiance on the panel, in the input irradiance unit.
- **Errors:**
  - `ricemath:solar:invalid_input`: An input breaks its stated rule, or a calculated result is not finite. Correct the input so that it is inside the limits of the table.
  - `ricemath:solar:no_value`: the model has no result for these inputs. Change the inputs.
  - `ricemath:solar:type`, `size` and `nargin`: wrong array class, shape or argument count. See [Errors](#errors).

- **Example:**

```matlab
r = ricemath.solar.isotropic_sky_diffuse(30, 100);
fprintf('%.12g\n', r);
```

```text
93.3012701892
```

  With `single` input, the function calls the single-precision core function and returns `single`.

- **Method:** Uses the visible-sky share of a uniformly bright sky.

### `julian_day`

- **In plain words:** Turns a calendar date into a continuous day count. Use it to supply a time to a Sun position calculation.

- **Call:** `r = ricemath.solar.julian_day(year, month, day)`. Use `[r, err] = ricemath.solar.julian_day(...)` to get the error as a value.
- **Inputs:** Each cell is a class, then the unit, the meaning and the limits.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `year` | `double` array | year number | calendar year | integer [-2000, 6000] |
| `month` | `double` array | month number | January is 1 | integer [1, 12] |
| `day` | `double` array | days | day of month with a fraction for time | [1, 32) |

- **Result:** A numeric array of the input shape. Julian day in days. Year 0 means 1 BCE. Days after the end of a month roll into the next month.
- **Errors:**
  - `ricemath:solar:invalid_input`: An input breaks its stated rule, or a calculated result is not finite. Correct the input so that it is inside the limits of the table.
  - `ricemath:solar:no_value`: the model has no result for these inputs. Change the inputs.
  - `ricemath:solar:type`, `size` and `nargin`: wrong array class, shape or argument count. See [Errors](#errors).

- **Example:**

```matlab
r = ricemath.solar.julian_day(2024, 6, 21.5);
fprintf('%.12g\n', r);
```

```text
2460483
```

  This function always uses `double`.

- **Method:** Uses the Julian calendar before 1582-10-15 and the Gregorian calendar from that date.

### `king_sky_diffuse`

- **In plain words:** Estimates scattered sky light on a sloped panel with a correction based on Sun height. Use it as the King alternative to a uniformly bright sky.

- **Call:** `r = ricemath.solar.king_sky_diffuse(surface_tilt, solar_zenith, ghi, dhi)`. Use `[r, err] = ricemath.solar.king_sky_diffuse(...)` to get the error as a value.
- **Inputs:** Each cell is a class, then the unit, the meaning and the limits.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `surface_tilt` | `double` or `single` array | degrees | surface slope | [0, 180] |
| `solar_zenith` | `double` or `single` array | degrees from vertical | Sun position | [0, 180] |
| `ghi` | `double` or `single` array | W/m² | all sunlight on a horizontal surface | at least 0 |
| `dhi` | `double` or `single` array | W/m² | scattered sunlight on a horizontal surface | at least 0 |

- **Result:** A numeric array of the input shape. Sky diffuse irradiance on the panel, in the input irradiance unit.
- **Errors:**
  - `ricemath:solar:invalid_input`: An input breaks its stated rule, or a calculated result is not finite. Correct the input so that it is inside the limits of the table.
  - `ricemath:solar:no_value`: the model has no result for these inputs. Change the inputs.
  - `ricemath:solar:type`, `size` and `nargin`: wrong array class, shape or argument count. See [Errors](#errors).

- **Example:**

```matlab
r = ricemath.solar.king_sky_diffuse(30, 40, 600, 100);
fprintf('%.12g\n', r);
```

```text
110.98591689
```

  With `single` input, the function calls the single-precision core function and returns `single`.

- **Method:** Uses the King sky-light model.

### `perez_sky_diffuse`

- **In plain words:** Estimates scattered sky light on a sloped panel with the Perez 1990 model. Use it when you want the model that most solar energy programs use as the standard.

- **Call:** `r = ricemath.solar.perez_sky_diffuse(surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni, dhi, dni_extra, airmass_absolute)`. Use `[r, err] = ricemath.solar.perez_sky_diffuse(...)` to get the error as a value.
- **Inputs:** Each cell is a class, then the unit, the meaning and the limits.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `surface_tilt` | `double` or `single` array | degrees | surface slope | [0, 180] |
| `surface_azimuth` | `double` or `single` array | degrees eastward from north | surface direction | [-360, 360] |
| `solar_zenith` | `double` or `single` array | degrees from vertical | Sun position | [0, 180] |
| `solar_azimuth` | `double` or `single` array | degrees eastward from north | Sun direction | [-360, 360] |
| `dni` | `double` or `single` array | W/m² | direct sunlight on a surface facing the Sun | at least 0 |
| `dhi` | `double` or `single` array | W/m² | scattered sunlight on a horizontal surface | at least 0 |
| `dni_extra` | `double` or `single` array | W/m² | direct sunlight outside the atmosphere | greater than 0 |
| `airmass_absolute` | `double` or `single` array | none | absolute air mass | at least 0 |

- **Result:** A numeric array of the input shape. Sky diffuse irradiance on the panel, in W/m². A sum below 0 gives 0.
- **Errors:**
  - `ricemath:solar:invalid_input`: An input breaks its stated rule, or a calculated result is not finite. Correct the input so that it is inside the limits of the table.
  - `ricemath:solar:no_value`: the model has no result for these inputs. Change the inputs.
  - `ricemath:solar:type`, `size` and `nargin`: wrong array class, shape or argument count. See [Errors](#errors).

- **Example:**

```matlab
r = ricemath.solar.perez_sky_diffuse(20, 180, 30, 170, 700, 100, 1367, 1.5);
fprintf('%.12g\n', r);
```

```text
110.047182596
```

  With `single` input, the function calls the single-precision core function and returns `single`.

- **Method:** Uses the Perez 1990 sky-light model.

### `perez_components`

- **In plain words:** Gives the three parts of the Perez sky light on a sloped panel: even, around the Sun and at the horizon.

- **Call:** `r = ricemath.solar.perez_components(surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni, dhi, dni_extra, airmass_absolute)`. Use `[r, err] = ricemath.solar.perez_components(...)` to get the error as a value.
- **Inputs:** Each cell is a class, then the unit, the meaning and the limits.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `surface_tilt` | `double` or `single` array | degrees | surface slope | [0, 180] |
| `surface_azimuth` | `double` or `single` array | degrees eastward from north | surface direction | [-360, 360] |
| `solar_zenith` | `double` or `single` array | degrees from vertical | Sun position | [0, 180] |
| `solar_azimuth` | `double` or `single` array | degrees eastward from north | Sun direction | [-360, 360] |
| `dni` | `double` or `single` array | W/m² | direct sunlight on a surface facing the Sun | at least 0 |
| `dhi` | `double` or `single` array | W/m² | scattered sunlight on a horizontal surface | at least 0 |
| `dni_extra` | `double` or `single` array | W/m² | direct sunlight outside the atmosphere | greater than 0 |
| `airmass_absolute` | `double` or `single` array | none | absolute air mass | at least 0 |

- **Result:** A struct with the fields `isotropic`, `circumsolar` and `horizon`, each an array of the input shape, in W/m².
- **Errors:**
  - `ricemath:solar:invalid_input`: An input breaks its stated rule, or a calculated result is not finite. Correct the input so that it is inside the limits of the table.
  - `ricemath:solar:no_value`: the model has no result for these inputs. Change the inputs.
  - `ricemath:solar:type`, `size` and `nargin`: wrong array class, shape or argument count. See [Errors](#errors).

- **Example:**

```matlab
p = ricemath.solar.perez_components(20, 180, 30, 170, 700, 100, 1367, 1.5);
fprintf('%.12g %.12g %.12g\n', p.isotropic, p.circumsolar, p.horizon);
```

```text
47.4042630044 57.9802958085 4.66262378306
```

  With `single` input, the function calls the single-precision core function and returns `single`.

- **Method:** Uses the Perez 1990 sky-light model.

### `klucher_sky_diffuse`

- **In plain words:** Estimates scattered sky light on a sloped panel with uneven sky brightness. Use it as the Klucher alternative to a uniformly bright sky.

- **Call:** `r = ricemath.solar.klucher_sky_diffuse(surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, ghi, dhi)`. Use `[r, err] = ricemath.solar.klucher_sky_diffuse(...)` to get the error as a value.
- **Inputs:** Each cell is a class, then the unit, the meaning and the limits.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `surface_tilt` | `double` or `single` array | degrees | surface slope | [0, 180] |
| `surface_azimuth` | `double` or `single` array | degrees eastward from north | surface direction | [-360, 360] |
| `solar_zenith` | `double` or `single` array | degrees from vertical | Sun position | [0, 180] |
| `solar_azimuth` | `double` or `single` array | degrees eastward from north | Sun direction | [-360, 360] |
| `ghi` | `double` or `single` array | W/m² | all sunlight on a horizontal surface | at least 0 |
| `dhi` | `double` or `single` array | W/m² | scattered sunlight on a horizontal surface | at least 0 |

- **Result:** A numeric array of the input shape. Sky diffuse irradiance on the panel, in the input irradiance unit.
- **Errors:**
  - `ricemath:solar:invalid_input`: An input breaks its stated rule, or a calculated result is not finite. Correct the input so that it is inside the limits of the table.
  - `ricemath:solar:no_value`: the model has no result for these inputs. Change the inputs.
  - `ricemath:solar:type`, `size` and `nargin`: wrong array class, shape or argument count. See [Errors](#errors).

- **Example:**

```matlab
r = ricemath.solar.klucher_sky_diffuse(30, 180, 40, 170, 600, 100);
fprintf('%.12g\n', r);
```

```text
118.397391906
```

  With `single` input, the function calls the single-precision core function and returns `single`.

- **Method:** Uses the Klucher sky-light model.

### `martin_ruiz_iam`

- **In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the Martin and Ruiz model to adjust direct light for this loss.

- **Call:** `r = ricemath.solar.martin_ruiz_iam(aoi, a_r)`. Use `[r, err] = ricemath.solar.martin_ruiz_iam(...)` to get the error as a value.
- **Inputs:** Each cell is a class, then the unit, the meaning and the limits.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `aoi` | `double` or `single` array | degrees from the surface normal | light entry angle | [0, 180] |
| `a_r` | `double` or `single` array | dimensionless | angle-loss coefficient | greater than 0 |

- **Result:** A numeric array of the input shape. IAM, dimensionless; zero at AOI at least 90 degrees.
- **Errors:**
  - `ricemath:solar:invalid_input`: An input breaks its stated rule, or a calculated result is not finite. Correct the input so that it is inside the limits of the table.
  - `ricemath:solar:no_value`: the model has no result for these inputs. Change the inputs.
  - `ricemath:solar:type`, `size` and `nargin`: wrong array class, shape or argument count. See [Errors](#errors).

- **Example:**

```matlab
r = ricemath.solar.martin_ruiz_iam(40, 0.16);
fprintf('%.12g\n', r);
```

```text
0.993587124255
```

  With `single` input, the function calls the single-precision core function and returns `single`.

- **Method:** Uses the Martin and Ruiz angle-loss model.

### `masked_sky_view_factor`

- **In plain words:** Estimates how much sky light remains after another row blocks part of the view. Use it to reduce sky light on a fixed row.

- **Call:** `r = ricemath.solar.masked_sky_view_factor(surface_tilt, masking_angle)`. Use `[r, err] = ricemath.solar.masked_sky_view_factor(...)` to get the error as a value.
- **Inputs:** Each cell is a class, then the unit, the meaning and the limits.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `surface_tilt` | `double` or `single` array | degrees | row slope | [0, 90] |
| `masking_angle` | `double` or `single` array | degrees | obstruction height | [0, 90] |

- **Result:** A numeric array of the input shape. Sky view factor, dimensionless.
- **Errors:**
  - `ricemath:solar:invalid_input`: An input breaks its stated rule, or a calculated result is not finite. Correct the input so that it is inside the limits of the table.
  - `ricemath:solar:no_value`: the model has no result for these inputs. Change the inputs.
  - `ricemath:solar:type`, `size` and `nargin`: wrong array class, shape or argument count. See [Errors](#errors).

- **Example:**

```matlab
r = ricemath.solar.masked_sky_view_factor(30, 20);
fprintf('%.12g\n', r);
```

```text
0.821393804843
```

  With `single` input, the function calls the single-precision core function and returns `single`.

- **Method:** Uses the cosine half-angle form for the visible sky.

### `masking_angle`

- **In plain words:** Finds how high the next row blocks the sky from a point on a panel. Use it to estimate lost sky light.

- **Call:** `r = ricemath.solar.masking_angle(surface_tilt, gcr, slant_height)`. Use `[r, err] = ricemath.solar.masking_angle(...)` to get the error as a value.
- **Inputs:** Each cell is a class, then the unit, the meaning and the limits.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `surface_tilt` | `double` or `single` array | degrees | row slope | [0, 90] |
| `gcr` | `double` or `single` array | dimensionless | row width divided by row spacing | (0, 1] |
| `slant_height` | `double` or `single` array | dimensionless | point height along the panel, 0 at bottom and 1 at top | [0, 1] |

- **Result:** A numeric array of the input shape. Masking angle in degrees.
- **Errors:**
  - `ricemath:solar:invalid_input`: An input breaks its stated rule, or a calculated result is not finite. Correct the input so that it is inside the limits of the table.
  - `ricemath:solar:no_value`: the model has no result for these inputs. Change the inputs.
  - `ricemath:solar:type`, `size` and `nargin`: wrong array class, shape or argument count. See [Errors](#errors).

- **Example:**

```matlab
r = ricemath.solar.masking_angle(30, 0.4, 0.5);
fprintf('%.12g\n', r);
```

```text
6.89636793223
```

  With `single` input, the function calls the single-precision core function and returns `single`.

- **Method:** Uses the line from the panel point to the neighbouring row edge.

### `noct_simple_temperature`

- **In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating with a panel temperature rating.

- **Call:** `r = ricemath.solar.noct_simple_temperature(poa_global, temp_air, noct, module_efficiency, transmittance_absorptance)`. Use `[r, err] = ricemath.solar.noct_simple_temperature(...)` to get the error as a value.
- **Inputs:** Each cell is a class, then the unit, the meaning and the limits.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `poa_global` | `double` or `single` array | W/m² | all sunlight on the panel | at least 0 |
| `temp_air` | `double` or `single` array | °C | surrounding air temperature | any finite value |
| `noct` | `double` or `single` array | °C | nominal operating cell temperature | greater than 20, with a finite difference from 20 |
| `module_efficiency` | `double` or `single` array | dimensionless | fraction converted to electricity | [0, 1) |
| `transmittance_absorptance` | `double` or `single` array | dimensionless | combined glass transmission and cell absorption | [T::MIN_POSITIVE, 1] |

- **Result:** A numeric array of the input shape. Temperature in °C.
- **Errors:**
  - `ricemath:solar:invalid_input`: An input breaks its stated rule, or a calculated result is not finite. Correct the input so that it is inside the limits of the table.
  - `ricemath:solar:no_value`: the model has no result for these inputs. Change the inputs.
  - `ricemath:solar:type`, `size` and `nargin`: wrong array class, shape or argument count. See [Errors](#errors).

- **Example:**

```matlab
r = ricemath.solar.noct_simple_temperature(800, 20, 45, 0.15, 0.9);
fprintf('%.12g\n', r);
```

```text
40.8333333333
```

  With `single` input, the function calls the single-precision core function and returns `single`.

- **Method:** Uses the simple NOCT heat balance.

### `orgill_hollands`

- **In plain words:** Splits measured sunlight on level ground into direct and scattered parts. Use it when you have total sunlight but need both parts with the Orgill and Hollands model.

- **Call:** `r = ricemath.solar.orgill_hollands(ghi, zenith, dni_extra)`. Use `[r, err] = ricemath.solar.orgill_hollands(...)` to get the error as a value.
- **Inputs:** Each cell is a class, then the unit, the meaning and the limits.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ghi` | `double` or `single` array | W/m² | all sunlight on a horizontal surface | at least 0 |
| `zenith` | `double` or `single` array | degrees from vertical | Sun position | [0, 180] |
| `dni_extra` | `double` or `single` array | W/m² | direct sunlight outside the atmosphere | greater than 0 |

- **Result:** A struct. Each field is a numeric array of the input shape. Fields, in order: ghi, dni, dhi. `Components` with ghi, dni and dhi in the input irradiance unit; at zenith at least 87 degrees dni is zero and dhi equals ghi.
- **Errors:**
  - `ricemath:solar:invalid_input`: An input breaks its stated rule, or a calculated result is not finite. Correct the input so that it is inside the limits of the table.
  - `ricemath:solar:no_value`: the model has no result for these inputs. Change the inputs.
  - `ricemath:solar:type`, `size` and `nargin`: wrong array class, shape or argument count. See [Errors](#errors).

- **Example:**

```matlab
r = ricemath.solar.orgill_hollands(600, 40, 1361);
fprintf('ghi %.12g\n', r.ghi);
fprintf('dni %.12g\n', r.dni);
fprintf('dhi %.12g\n', r.dhi);
```

```text
ghi 600
dni 393.114234196
dhi 298.857025383
```

  With `single` input, the function calls the single-precision core function and returns `single`.

- **Method:** Applies the Orgill and Hollands diffuse fraction and the 87-degree direct-light cutoff.

### `orgill_hollands_diffuse_fraction`

- **In plain words:** Estimates the share of sunlight that comes from the sky rather than straight from the Sun. Use it with an existing clearness index and the Orgill and Hollands model.

- **Call:** `r = ricemath.solar.orgill_hollands_diffuse_fraction(clearness_index)`. Use `[r, err] = ricemath.solar.orgill_hollands_diffuse_fraction(...)` to get the error as a value.
- **Inputs:** Each cell is a class, then the unit, the meaning and the limits.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `clearness_index` | `double` or `single` array | dimensionless | sunlight fraction relative to outside the atmosphere | [0, 1] |

- **Result:** A numeric array of the input shape. Diffuse fraction, dimensionless.
- **Errors:**
  - `ricemath:solar:invalid_input`: An input breaks its stated rule, or a calculated result is not finite. Correct the input so that it is inside the limits of the table.
  - `ricemath:solar:no_value`: the model has no result for these inputs. Change the inputs.
  - `ricemath:solar:type`, `size` and `nargin`: wrong array class, shape or argument count. See [Errors](#errors).

- **Example:**

```matlab
r = ricemath.solar.orgill_hollands_diffuse_fraction(0.5);
fprintf('%.12g\n', r);
```

```text
0.637
```

  With `single` input, the function calls the single-precision core function and returns `single`.

- **Method:** Uses the Orgill and Hollands diffuse-fraction fit.

### `physical_iam`

- **In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the physical glass model to adjust direct light for this loss.

- **Call:** `r = ricemath.solar.physical_iam(aoi, n, extinction, thickness)`. Use `[r, err] = ricemath.solar.physical_iam(...)` to get the error as a value.
- **Inputs:** Each cell is a class, then the unit, the meaning and the limits.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `aoi` | `double` or `single` array | degrees from the surface normal | light entry angle | [0, 180] |
| `n` | `double` or `single` array | dimensionless | glass refractive index | at least 1 |
| `extinction` | `double` or `single` array | 1/m | glass light absorption rate | at least 0 |
| `thickness` | `double` or `single` array | m | glass thickness | at least 0 |

- **Result:** A numeric array of the input shape. IAM, dimensionless; zero at AOI at least 90 degrees.
- **Errors:**
  - `ricemath:solar:invalid_input`: An input breaks its stated rule, or a calculated result is not finite. Correct the input so that it is inside the limits of the table.
  - `ricemath:solar:no_value`: the model has no result for these inputs. Change the inputs.
  - `ricemath:solar:type`, `size` and `nargin`: wrong array class, shape or argument count. See [Errors](#errors).

- **Example:**

```matlab
r = ricemath.solar.physical_iam(40, 1.526, 4, 0.002);
fprintf('%.12g\n', r);
```

```text
0.993007242882
```

  With `single` input, the function calls the single-precision core function and returns `single`.

- **Method:** Combines Fresnel reflection at glass surfaces with Beer–Lambert absorption within the glass.

### `profile_angle`

- **In plain words:** Finds the Sun height in a vertical slice across a panel row. Use it to calculate shade from the row in front.

- **Call:** `r = ricemath.solar.profile_angle(solar_zenith, solar_azimuth, surface_azimuth)`. Use `[r, err] = ricemath.solar.profile_angle(...)` to get the error as a value.
- **Inputs:** Each cell is a class, then the unit, the meaning and the limits.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `solar_zenith` | `double` or `single` array | degrees from vertical | Sun position | [0, 180] |
| `solar_azimuth` | `double` or `single` array | degrees eastward from north | Sun direction | [-360, 360] |
| `surface_azimuth` | `double` or `single` array | degrees eastward from north | surface direction | [-360, 360] |

- **Result:** A numeric array of the input shape. Profile angle in degrees.
- **Errors:**
  - `ricemath:solar:invalid_input`: An input breaks its stated rule, zenith is greater than 90 degrees, or a result is not finite. Correct the input so that it is inside the limits of the table.
  - `ricemath:solar:no_value`: the model has no result for these inputs. Change the inputs.
  - `ricemath:solar:type`, `size` and `nargin`: wrong array class, shape or argument count. See [Errors](#errors).

- **Example:**

```matlab
r = ricemath.solar.profile_angle(50, 120, 180);
fprintf('%.12g\n', r);
```

```text
59.2102669712
```

  With `single` input, the function calls the single-precision core function and returns `single`.

- **Method:** Projects the Sun direction onto the vertical plane across the row.

### `pvsyst_temperature`

- **In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating and wind cooling.

- **Call:** `r = ricemath.solar.pvsyst_temperature(poa_global, temp_air, wind_speed, u_c, u_v, module_efficiency, alpha_absorption)`. Use `[r, err] = ricemath.solar.pvsyst_temperature(...)` to get the error as a value.
- **Inputs:** Each cell is a class, then the unit, the meaning and the limits.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `poa_global` | `double` or `single` array | W/m² | all sunlight on the panel | at least 0 |
| `temp_air` | `double` or `single` array | °C | surrounding air temperature | any finite value |
| `wind_speed` | `double` or `single` array | m/s | wind speed | at least 0 |
| `u_c` | `double` or `single` array | W/(m²·K) | heat loss without wind | greater than 0 |
| `u_v` | `double` or `single` array | W/(m²·K) per m/s | added heat loss from wind | at least 0 |
| `module_efficiency` | `double` or `single` array | dimensionless | fraction converted to electricity | [0, 1) |
| `alpha_absorption` | `double` or `single` array | dimensionless | fraction of light absorbed | [0, 1] |

- **Result:** A numeric array of the input shape. Temperature in °C.
- **Errors:**
  - `ricemath:solar:invalid_input`: An input breaks its stated rule, or a calculated result is not finite. Correct the input so that it is inside the limits of the table.
  - `ricemath:solar:no_value`: the model has no result for these inputs. Change the inputs.
  - `ricemath:solar:type`, `size` and `nargin`: wrong array class, shape or argument count. See [Errors](#errors).

- **Example:**

```matlab
r = ricemath.solar.pvsyst_temperature(800, 20, 1, 29, 0, 0.1, 0.9);
fprintf('%.12g\n', r);
```

```text
42.3448275862
```

  With `single` input, the function calls the single-precision core function and returns `single`.

- **Method:** Uses the PVsyst heat balance.

### `reindl_sky_diffuse`

- **In plain words:** Estimates scattered sky light on a sloped panel with extra brightness near the Sun and horizon. Use it as the Reindl alternative to a uniformly bright sky.

- **Call:** `r = ricemath.solar.reindl_sky_diffuse(surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni, ghi, dhi, dni_extra)`. Use `[r, err] = ricemath.solar.reindl_sky_diffuse(...)` to get the error as a value.
- **Inputs:** Each cell is a class, then the unit, the meaning and the limits.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `surface_tilt` | `double` or `single` array | degrees | surface slope | [0, 180] |
| `surface_azimuth` | `double` or `single` array | degrees eastward from north | surface direction | [-360, 360] |
| `solar_zenith` | `double` or `single` array | degrees from vertical | Sun position | [0, 180] |
| `solar_azimuth` | `double` or `single` array | degrees eastward from north | Sun direction | [-360, 360] |
| `dni` | `double` or `single` array | W/m² | direct sunlight on a surface facing the Sun | at least 0 |
| `ghi` | `double` or `single` array | W/m² | all sunlight on a horizontal surface | at least 0 |
| `dhi` | `double` or `single` array | W/m² | scattered sunlight on a horizontal surface | at least 0 |
| `dni_extra` | `double` or `single` array | W/m² | direct sunlight outside the atmosphere | greater than 0 |

- **Result:** A numeric array of the input shape. Sky diffuse irradiance on the panel, in the input irradiance unit.
- **Errors:**
  - `ricemath:solar:invalid_input`: An input breaks its stated rule, or a calculated result is not finite. Correct the input so that it is inside the limits of the table.
  - `ricemath:solar:no_value`: the model has no result for these inputs. Change the inputs.
  - `ricemath:solar:type`, `size` and `nargin`: wrong array class, shape or argument count. See [Errors](#errors).

- **Example:**

```matlab
r = ricemath.solar.reindl_sky_diffuse(30, 180, 40, 170, 700, 600, 100, 1361);
fprintf('%.12g\n', r);
```

```text
111.849420687
```

  With `single` input, the function calls the single-precision core function and returns `single`.

- **Method:** Uses the Reindl sky-light model.

### `relative_air_mass`

- **In plain words:** Estimates how much air sunlight passes through. Use it to estimate how strongly the air weakens sunlight.

- **Call:** `r = ricemath.solar.relative_air_mass(zenith)`. Use `[r, err] = ricemath.solar.relative_air_mass(...)` to get the error as a value.
- **Inputs:** Each cell is a class, then the unit, the meaning and the limits.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `zenith` | `double` or `single` array | degrees from vertical | Sun position | [0, 180] |

- **Result:** A numeric array of the input shape. Relative air mass, dimensionless.
- **Errors:**
  - `ricemath:solar:invalid_input`: Zenith is not finite or outside [0, 180], or the Sun is below the horizon (zenith greater than 90 degrees). Correct the input so that it is inside the limits of the table.
  - `ricemath:solar:no_value`: the model has no result for these inputs. Change the inputs.
  - `ricemath:solar:type`, `size` and `nargin`: wrong array class, shape or argument count. See [Errors](#errors).

- **Example:**

```matlab
r = ricemath.solar.relative_air_mass(40);
fprintf('%.12g\n', r);
```

```text
1.30422354091
```

  With `single` input, the function calls the single-precision core function and returns `single`.

- **Method:** Uses the Kasten and Young model.

### `ross_temperature`

- **In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating with a panel temperature rating.

- **Call:** `r = ricemath.solar.ross_temperature(poa_global, temp_air, noct)`. Use `[r, err] = ricemath.solar.ross_temperature(...)` to get the error as a value.
- **Inputs:** Each cell is a class, then the unit, the meaning and the limits.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `poa_global` | `double` or `single` array | W/m² | all sunlight on the panel | at least 0 |
| `temp_air` | `double` or `single` array | °C | surrounding air temperature | any finite value |
| `noct` | `double` or `single` array | °C | nominal operating cell temperature | greater than 20, with a finite difference from 20 |

- **Result:** A numeric array of the input shape. Temperature in °C.
- **Errors:**
  - `ricemath:solar:invalid_input`: An input breaks its stated rule, or a calculated result is not finite. Correct the input so that it is inside the limits of the table.
  - `ricemath:solar:no_value`: the model has no result for these inputs. Change the inputs.
  - `ricemath:solar:type`, `size` and `nargin`: wrong array class, shape or argument count. See [Errors](#errors).

- **Example:**

```matlab
r = ricemath.solar.ross_temperature(800, 20, 45);
fprintf('%.12g\n', r);
```

```text
45
```

  With `single` input, the function calls the single-precision core function and returns `single`.

- **Method:** Uses the Ross NOCT model.

### `row_shaded_fraction`

- **In plain words:** Estimates what part of a panel row is shaded by the row in front. Use it for long rows on flat ground.

- **Call:** `r = ricemath.solar.row_shaded_fraction(profile_angle, surface_tilt, gcr)`. Use `[r, err] = ricemath.solar.row_shaded_fraction(...)` to get the error as a value.
- **Inputs:** Each cell is a class, then the unit, the meaning and the limits.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `profile_angle` | `double` or `single` array | degrees | Sun height in the row slice | [0, 180] |
| `surface_tilt` | `double` or `single` array | degrees | row slope | [0, 90] |
| `gcr` | `double` or `single` array | dimensionless | row width divided by row spacing | (0, 1] |

- **Result:** A numeric array of the input shape. Shaded fraction, dimensionless, [0, 1].
- **Errors:**
  - `ricemath:solar:invalid_input`: An input breaks its stated rule, profile_angle plus surface_tilt is zero or at least 180 degrees, or no front-side light exists. Correct the input so that it is inside the limits of the table.
  - `ricemath:solar:no_value`: the model has no result for these inputs. Change the inputs.
  - `ricemath:solar:type`, `size` and `nargin`: wrong array class, shape or argument count. See [Errors](#errors).

- **Example:**

```matlab
r = ricemath.solar.row_shaded_fraction(40, 30, 0.4);
fprintf('%.12g\n', r);
```

```text
0
```

  With `single` input, the function calls the single-precision core function and returns `single`.

- **Method:** Intersects the Sun ray with the next row in a vertical slice.

### `sandia_cell_temperature`

- **In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating and wind cooling.

- **Call:** `r = ricemath.solar.sandia_cell_temperature(poa_global, temp_air, wind_speed, a, b, delta_t)`. Use `[r, err] = ricemath.solar.sandia_cell_temperature(...)` to get the error as a value.
- **Inputs:** Each cell is a class, then the unit, the meaning and the limits.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `poa_global` | `double` or `single` array | W/m² | all sunlight on the panel | at least 0 |
| `temp_air` | `double` or `single` array | °C | surrounding air temperature | any finite value |
| `wind_speed` | `double` or `single` array | m/s | wind speed | at least 0 |
| `a` | `double` or `single` array | logarithmic fit coefficient | any finite value | a + b × wind_speed is dimensionless |
| `b` | `double` or `single` array | s/m | wind fit coefficient | any finite value |
| `delta_t` | `double` or `single` array | °C | cell minus module temperature at 1000 W/m² | any finite value |

- **Result:** A numeric array of the input shape. Temperature in °C.
- **Errors:**
  - `ricemath:solar:invalid_input`: An input breaks its stated rule, or a calculated result is not finite. Correct the input so that it is inside the limits of the table.
  - `ricemath:solar:no_value`: the model has no result for these inputs. Change the inputs.
  - `ricemath:solar:type`, `size` and `nargin`: wrong array class, shape or argument count. See [Errors](#errors).

- **Example:**

```matlab
r = ricemath.solar.sandia_cell_temperature(800, 20, 1, -3.47, -0.0594, 3);
fprintf('%.12g\n', r);
```

```text
45.858003274
```

  With `single` input, the function calls the single-precision core function and returns `single`.

- **Method:** Uses the Sandia module model with the cell temperature offset.

### `sandia_module_temperature`

- **In plain words:** Estimates how hot the panel back will get in sunlight. Use it to account for sunlight heating and wind cooling.

- **Call:** `r = ricemath.solar.sandia_module_temperature(poa_global, temp_air, wind_speed, a, b)`. Use `[r, err] = ricemath.solar.sandia_module_temperature(...)` to get the error as a value.
- **Inputs:** Each cell is a class, then the unit, the meaning and the limits.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `poa_global` | `double` or `single` array | W/m² | all sunlight on the panel | at least 0 |
| `temp_air` | `double` or `single` array | °C | surrounding air temperature | any finite value |
| `wind_speed` | `double` or `single` array | m/s | wind speed | at least 0 |
| `a` | `double` or `single` array | logarithmic fit coefficient | any finite value | a + b × wind_speed is dimensionless |
| `b` | `double` or `single` array | s/m | wind fit coefficient | any finite value |

- **Result:** A numeric array of the input shape. Temperature in °C.
- **Errors:**
  - `ricemath:solar:invalid_input`: An input breaks its stated rule, or a calculated result is not finite. Correct the input so that it is inside the limits of the table.
  - `ricemath:solar:no_value`: the model has no result for these inputs. Change the inputs.
  - `ricemath:solar:type`, `size` and `nargin`: wrong array class, shape or argument count. See [Errors](#errors).

- **Example:**

```matlab
r = ricemath.solar.sandia_module_temperature(800, 20, 1, -3.47, -0.0594);
fprintf('%.12g\n', r);
```

```text
43.458003274
```

  With `single` input, the function calls the single-precision core function and returns `single`.

- **Method:** Uses the Sandia module model.

### `sapm_iam`

- **In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the Sandia polynomial model to adjust direct light for this loss.

- **Call:** `r = ricemath.solar.sapm_iam(aoi, b)`. Use `[r, err] = ricemath.solar.sapm_iam(...)` to get the error as a value.
- **Inputs:** Each cell is a class, then the unit, the meaning and the limits.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `aoi` | `double` or `single` array | degrees from the surface normal | light entry angle | [0, 180] |
| `b` | vector of 6 `double` | six coefficients, all finite | coefficient i has units degrees raised to -i | any finite value |

- **Result:** A numeric array of the input shape. IAM, dimensionless; zero at AOI at least 90 degrees.
- **Errors:**
  - `ricemath:solar:invalid_input`: An input breaks its stated rule, or a calculated result is not finite. Correct the input so that it is inside the limits of the table.
  - `ricemath:solar:no_value`: the model has no result for these inputs. Change the inputs.
  - `ricemath:solar:type`, `size` and `nargin`: wrong array class, shape or argument count. See [Errors](#errors).

- **Example:**

```matlab
r = ricemath.solar.sapm_iam(40, [1, -0.002438, 0.0003103, -1.246e-05, 2.112e-07, -1.359e-09]);
fprintf('%.12g\n', r);
```

```text
1.0030304
```

  With `single` input, the function calls the single-precision core function and returns `single`.

- **Method:** Evaluates the six supplied Sandia coefficients as a polynomial in the incidence angle.

### `schlick_iam`

- **In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the Schlick model to adjust direct light for this loss.

- **Call:** `r = ricemath.solar.schlick_iam(aoi)`. Use `[r, err] = ricemath.solar.schlick_iam(...)` to get the error as a value.
- **Inputs:** Each cell is a class, then the unit, the meaning and the limits.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `aoi` | `double` or `single` array | degrees from the surface normal | light entry angle | [0, 180] |

- **Result:** A numeric array of the input shape. IAM, dimensionless; zero at AOI at least 90 degrees.
- **Errors:**
  - `ricemath:solar:invalid_input`: An input breaks its stated rule, or a calculated result is not finite. Correct the input so that it is inside the limits of the table.
  - `ricemath:solar:no_value`: the model has no result for these inputs. Change the inputs.
  - `ricemath:solar:type`, `size` and `nargin`: wrong array class, shape or argument count. See [Errors](#errors).

- **Example:**

```matlab
r = ricemath.solar.schlick_iam(40);
fprintf('%.12g\n', r);
```

```text
0.999299082627
```

  With `single` input, the function calls the single-precision core function and returns `single`.

- **Method:** Uses the Schlick angle-loss model.

### `solar_position`

- **In plain words:** Finds where the Sun appears in the sky at a place and time. Use it to choose the direction of a panel.

- **Call:** `r = ricemath.solar.solar_position(jd, delta_t, site)`. Use `[r, err] = ricemath.solar.solar_position(...)` to get the error as a value.
- **Inputs:** Each cell is a class, then the unit, the meaning and the limits.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd` | `double` array | UT days | Julian day | [990557.5, 3912880.5] |
| `delta_t` | `double` array | seconds | TT minus UT | [-8000, 8000] |
| `site` | vector of 6 `double` | see list | `Site`, the observer location and air conditions: | see list |

  Elements of `site`, in order:

  - `latitude`: degrees north; site latitude; [-90, 90].
  - `longitude`: degrees east; site longitude; [-180, 180].
  - `elevation`: m above sea level; site height; at least -6500000.
  - `pressure`: millibar (hPa); local air pressure; (0, 5000].
  - `temperature`: °C; local air temperature; [-273, 6000].
  - `atmospheric_refraction`: degrees; air bending at sunrise and sunset; [-5, 5].

- **Result:** A struct. Each field is a numeric array of the input shape. Fields, in order: hour_angle, right_ascension, declination, elevation_uncorrected, elevation, zenith, azimuth. `Topocentric`: hour_angle, right_ascension, declination, elevation_uncorrected, elevation, zenith and azimuth in degrees.
- **Errors:**
  - `ricemath:solar:invalid_input`: An input breaks its stated rule, or a calculated result is not finite. Correct the input so that it is inside the limits of the table.
  - `ricemath:solar:no_value`: the model has no result for these inputs. Change the inputs.
  - `ricemath:solar:type`, `size` and `nargin`: wrong array class, shape or argument count. See [Errors](#errors).

- **Example:**

```matlab
site = [40, -105, 1655, 835, 15, 0.5667];
r = ricemath.solar.solar_position(2460483, 69, site);
fprintf('hour_angle %.12g\n', r.hour_angle);
fprintf('right_ascension %.12g\n', r.right_ascension);
fprintf('declination %.12g\n', r.declination);
fprintf('elevation_uncorrected %.12g\n', r.elevation_uncorrected);
fprintf('elevation %.12g\n', r.elevation);
fprintf('zenith %.12g\n', r.zenith);
fprintf('azimuth %.12g\n', r.azimuth);
```

```text
hour_angle 254.517603604
right_ascension 90.658309888
declination 23.4352395513
elevation_uncorrected 3.90045276728
elevation 4.05693636063
zenith 85.9430636394
azimuth 62.4080765747
```

  This function always uses `double`.

- **Method:** Runs both parts of the Reda and Andreas solar position algorithm.

### `spa_geocentric`

- **In plain words:** Finds the Sun position as seen from the centre of Earth. Calculate it once when several sites need the position at the same time.

- **Call:** `r = ricemath.solar.spa_geocentric(jd, delta_t)`. Use `[r, err] = ricemath.solar.spa_geocentric(...)` to get the error as a value.
- **Inputs:** Each cell is a class, then the unit, the meaning and the limits.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd` | `double` array | UT days | Julian day | [990557.5, 3912880.5] |
| `delta_t` | `double` array | seconds | TT minus UT | [-8000, 8000] |

- **Result:** A struct. Each field is a numeric array of the input shape. Fields, in order: heliocentric_longitude, heliocentric_latitude, radius_vector, nutation_longitude, nutation_obliquity, true_obliquity, apparent_longitude, apparent_sidereal_time, right_ascension, declination, equation_of_time. `Geocentric`: heliocentric_longitude, heliocentric_latitude, nutation_longitude, nutation_obliquity, true_obliquity, apparent_longitude, apparent_sidereal_time, right_ascension and declination in degrees; radius_vector in AU; equation_of_time in minutes.
- **Errors:**
  - `ricemath:solar:invalid_input`: An input breaks its stated rule, or a calculated result is not finite. Correct the input so that it is inside the limits of the table.
  - `ricemath:solar:no_value`: the model has no result for these inputs. Change the inputs.
  - `ricemath:solar:type`, `size` and `nargin`: wrong array class, shape or argument count. See [Errors](#errors).

- **Example:**

```matlab
r = ricemath.solar.spa_geocentric(2460483, 69);
fprintf('heliocentric_longitude %.12g\n', r.heliocentric_longitude);
fprintf('heliocentric_latitude %.12g\n', r.heliocentric_latitude);
fprintf('radius_vector %.12g\n', r.radius_vector);
fprintf('nutation_longitude %.12g\n', r.nutation_longitude);
fprintf('nutation_obliquity %.12g\n', r.nutation_obliquity);
fprintf('true_obliquity %.12g\n', r.true_obliquity);
fprintf('apparent_longitude %.12g\n', r.apparent_longitude);
fprintf('apparent_sidereal_time %.12g\n', r.apparent_sidereal_time);
fprintf('right_ascension %.12g\n', r.right_ascension);
fprintf('declination %.12g\n', r.declination);
fprintf('equation_of_time %.12g\n', r.equation_of_time);
```

```text
heliocentric_longitude 270.608787674
heliocentric_latitude 0.000182328294942
radius_vector 1.01623536995
nutation_longitude -0.000967868469781
nutation_obliquity 0.00229095256734
true_obliquity 23.4384002184
apparent_longitude 90.6022191233
apparent_sidereal_time 90.175913492
right_ascension 90.6563725764
declination 23.4368458293
equation_of_time -1.91844908521
```

  This function always uses `double`.

- **Method:** Uses the geocentric part of the Reda and Andreas solar position algorithm.

### `spa_topocentric`

- **In plain words:** Finds where the Sun appears in the sky at your site. Use it after you calculate the position from the centre of Earth.

- **Call:** `r = ricemath.solar.spa_topocentric(geocentric, site)`. Use `[r, err] = ricemath.solar.spa_topocentric(...)` to get the error as a value.
- **Inputs:** Each cell is a class, then the unit, the meaning and the limits.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `geocentric` | vector of 11 `double` | see list | `Geocentric` | see list |
| `site` | vector of 6 `double` | see list | `Site`, the observer location and air conditions: | see list |

  Elements of `site`, in order:

  - `latitude`: degrees north; site latitude; [-90, 90].
  - `longitude`: degrees east; site longitude; [-180, 180].
  - `elevation`: m above sea level; site height; at least -6500000.
  - `pressure`: millibar (hPa); local air pressure; (0, 5000].
  - `temperature`: °C; local air temperature; [-273, 6000].
  - `atmospheric_refraction`: degrees; air bending at sunrise and sunset; [-5, 5].

- **Result:** A struct. Each field is a numeric array of the input shape. Fields, in order: hour_angle, right_ascension, declination, elevation_uncorrected, elevation, zenith, azimuth. `Topocentric`: hour_angle, right_ascension, declination, elevation_uncorrected, elevation, zenith and azimuth in degrees; azimuth runs eastward from north.
- **Errors:**
  - `ricemath:solar:invalid_input`: An input breaks its stated rule, or a calculated result is not finite. Correct the input so that it is inside the limits of the table.
  - `ricemath:solar:no_value`: the model has no result for these inputs. Change the inputs.
  - `ricemath:solar:type`, `size` and `nargin`: wrong array class, shape or argument count. See [Errors](#errors).

- **Example:**

```matlab
site = [40, -105, 1655, 835, 15, 0.5667];
g = ricemath.solar.spa_geocentric(2460483, 69);
geo = cell2mat(struct2cell(g))';
r = ricemath.solar.spa_topocentric(geo, site);
fprintf('hour_angle %.12g\n', r.hour_angle);
fprintf('right_ascension %.12g\n', r.right_ascension);
fprintf('declination %.12g\n', r.declination);
fprintf('elevation_uncorrected %.12g\n', r.elevation_uncorrected);
fprintf('elevation %.12g\n', r.elevation);
fprintf('zenith %.12g\n', r.zenith);
fprintf('azimuth %.12g\n', r.azimuth);
```

```text
hour_angle 254.517603604
right_ascension 90.658309888
declination 23.4352395513
elevation_uncorrected 3.90045276728
elevation 4.05693636063
zenith 85.9430636394
azimuth 62.4080765747
```

  This function always uses `double`.

- **Method:** Applies SPA parallax and air refraction corrections.

### `sun_rise_transit_set`

- **In plain words:** Estimates sunrise, local solar noon and sunset for one day. Use it to find the hours with daylight.

- **Call:** `r = ricemath.solar.sun_rise_transit_set(jd_0h_ut, delta_t, site)`. Use `[r, err] = ricemath.solar.sun_rise_transit_set(...)` to get the error as a value.
- **Inputs:** Each cell is a class, then the unit, the meaning and the limits.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd_0h_ut` | `double` array | UT days | Julian day at midnight, ending in .5 | [990557.5, 3912880.5], with both neighbouring days in that range |
| `delta_t` | `double` array | seconds | TT minus UT | [-8000, 8000] |
| `site` | vector of 6 `double` | see list | `Site`, the observer location and air conditions: | see list |

  Elements of `site`, in order:

  - `latitude`: degrees north; site latitude; [-90, 90].
  - `longitude`: degrees east; site longitude; [-180, 180].
  - `elevation`: m above sea level; site height; at least -6500000.
  - `pressure`: millibar (hPa); local air pressure; (0, 5000].
  - `temperature`: °C; local air temperature; [-273, 6000].
  - `atmospheric_refraction`: degrees; air bending at sunrise and sunset; [-5, 5].

- **Result:** A struct. Each field is a numeric array of the input shape. Fields, in order: transit, sunrise, sunset. `SunTimes`: sunrise, transit and sunset as UT day fractions relative to the supplied midnight; corrections may move events outside [0, 1), and events can cross midnight.
- **Errors:**
  - `ricemath:solar:invalid_input`: An input breaks its stated rule, a neighbouring day is outside the SPA range, no sunrise or sunset crossing exists (including polar day, polar night or tangency), or a result is not finite. Correct the input so that it is inside the limits of the table.
  - `ricemath:solar:no_value`: the model has no result for these inputs. Change the inputs.
  - `ricemath:solar:type`, `size` and `nargin`: wrong array class, shape or argument count. See [Errors](#errors).

- **Example:**

```matlab
site = [40, -105, 1655, 835, 15, 0.5667];
r = ricemath.solar.sun_rise_transit_set(2460482.5, 69, site);
fprintf('transit %.12g\n', r.transit);
fprintf('sunrise %.12g\n', r.sunrise);
fprintf('sunset %.12g\n', r.sunset);
```

```text
transit 0.793045241727
sunrise 0.48019473113
sunset 0.105749094061
```

  This function always uses `double`.

- **Method:** Interpolates three SPA days and applies one event correction at a fixed -0.8333 degree horizon.

### `sunset_hour_angle`

- **In plain words:** Finds how far after solar noon sunset occurs. Use it to estimate day length without air bending.

- **Call:** `r = ricemath.solar.sunset_hour_angle(latitude, declination)`. Use `[r, err] = ricemath.solar.sunset_hour_angle(...)` to get the error as a value.
- **Inputs:** Each cell is a class, then the unit, the meaning and the limits.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `latitude` | `double` or `single` array | degrees north | site latitude | [-90, 90] |
| `declination` | `double` or `single` array | degrees | Sun angle north of the equator | [-24, 24] |

- **Result:** A numeric array of the input shape. Sunset hour angle in degrees; 180 for polar day and 0 for polar night.
- **Errors:**
  - `ricemath:solar:invalid_input`: An input breaks its stated rule, or a calculated result is not finite. Correct the input so that it is inside the limits of the table.
  - `ricemath:solar:no_value`: the model has no result for these inputs. Change the inputs.
  - `ricemath:solar:type`, `size` and `nargin`: wrong array class, shape or argument count. See [Errors](#errors).

- **Example:**

```matlab
r = ricemath.solar.sunset_hour_angle(40, 23.4);
fprintf('%.12g\n', r);
```

```text
111.291366425
```

  With `single` input, the function calls the single-precision core function and returns `single`.

- **Method:** Uses the geometric horizon with polar limits.

### `table_iam`

- **In plain words:** Finds an angle loss factor from your own measurements. Use it when you have a table for the panel instead of model coefficients.

- **Call:** `r = ricemath.solar.table_iam(aoi, angles, values)`. Use `[r, err] = ricemath.solar.table_iam(...)` to get the error as a value.
- **Inputs:** Each cell is a class, then the unit, the meaning and the limits.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `aoi` | `double` or `single` array | degrees from the surface normal | light entry angle | [0, 180] |
| `angles` | vector, 2 elements or more, same length as `angles` | degrees | at least two strictly increasing table angles in [0, 90] | any finite value |
| `values` | vector, 2 elements or more, same length as `angles` | dimensionless | one finite nonnegative loss factor per angle | any finite value |

- **Result:** A numeric array of the input shape. IAM, dimensionless; uses the first or last value outside the table angle span, including beyond 90 degrees.
- **Errors:**
  - `ricemath:solar:invalid_input`: An input breaks its stated rule, or a calculated result is not finite. Correct the input so that it is inside the limits of the table.
  - `ricemath:solar:no_value`: the model has no result for these inputs. Change the inputs.
  - `ricemath:solar:type`, `size` and `nargin`: wrong array class, shape or argument count. See [Errors](#errors).

- **Example:**

```matlab
r = ricemath.solar.table_iam(40, [0, 30, 60, 90], [1, 0.99, 0.9, 0]);
fprintf('%.12g\n', r);
```

```text
0.96
```

  With `single` input, the function calls the single-precision core function and returns `single`.

- **Method:** Uses straight-line interpolation between adjacent table points.

### `desoto_parameters`

- **In plain words:** Calculates the five circuit values of a solar module at the sunlight and cell temperature you give.

- **Call:** `r = ricemath.solar.desoto_parameters(s, t_cell, alpha_sc, a_ref, il_ref, i0_ref, rsh_ref, rs, eg_ref, deg_dt)`. Use `[r, err] = ricemath.solar.desoto_parameters(...)` to get the error as a value.
- **Inputs:** Ten numbers: irradiance (W/m²), cell temperature (°C), short-circuit current coefficient (A/K), ideality factor (V), photocurrent (A), saturation current (A), shunt resistance (ohm), series resistance (ohm), band gap (eV) and band gap coefficient (1/K).
- **Result:** A struct with `il` (A), `i0` (A), `a` (V), `rs` (ohm) and `rsh` (ohm).
- **Errors:**
  - `ricemath:solar:invalid_input`: An input breaks its stated rule. Correct the input named by `err.field`.
  - `ricemath:solar:no_value`: the model has no result for these inputs. Change the inputs.
  - `ricemath:solar:type`, `size` and `nargin`: wrong array class, shape or argument count. See [Errors](#errors).

- **Example:**

```matlab
r = ricemath.solar.desoto_parameters(1000, 25, 0.003, 1.8, 6, 1e-10, 300, 0.3, 1.121, -0.0002677);
fprintf('il %.12g\n', r.il);
fprintf('rsh %.12g\n', r.rsh);
```

```text
il 6
rsh 300
```

### `current_at_voltage`

- **In plain words:** Calculates the current a solar module gives at a terminal voltage.

- **Call:** `r = ricemath.solar.current_at_voltage(v, il, i0, a, rs, rsh)`. Use `[r, err] = ricemath.solar.current_at_voltage(...)` to get the error as a value.
- **Inputs:** Six numbers: voltage (V), photocurrent (A), saturation current (A), ideality factor (V), series resistance (ohm) and shunt resistance (ohm).
- **Result:** The current in A.
- **Errors:** The same codes as `desoto_parameters`.

- **Example:**

```matlab
r = ricemath.solar.current_at_voltage(0, 6, 1e-10, 1.8, 0.3, 300);
fprintf('%.12g\n', r);
```

```text
5.99400599383
```

### `voltage_at_current`

- **In plain words:** Calculates the voltage a solar module gives at a current.

- **Call:** `r = ricemath.solar.voltage_at_current(i, il, i0, a, rs, rsh)`. Use `[r, err] = ricemath.solar.voltage_at_current(...)` to get the error as a value.
- **Inputs:** Six numbers: current (A), photocurrent (A), saturation current (A), ideality factor (V), series resistance (ohm) and shunt resistance (ohm).
- **Result:** The voltage in V.
- **Errors:** The same codes as `desoto_parameters`.

- **Example:**

```matlab
r = ricemath.solar.voltage_at_current(0, 6, 1e-10, 1.8, 0.3, 300);
fprintf('%.12g\n', r);
```

```text
44.6265096904
```

### `open_circuit_voltage`

- **In plain words:** Calculates the voltage of a solar module with no current.

- **Call:** `r = ricemath.solar.open_circuit_voltage(il, i0, a, rs, rsh)`. Use `[r, err] = ricemath.solar.open_circuit_voltage(...)` to get the error as a value.
- **Inputs:** Five numbers: photocurrent (A), saturation current (A), ideality factor (V), series resistance (ohm) and shunt resistance (ohm).
- **Result:** The voltage in V.
- **Errors:** The same codes as `desoto_parameters`.

- **Example:**

```matlab
r = ricemath.solar.open_circuit_voltage(6, 1e-10, 1.8, 0.3, 300);
fprintf('%.12g\n', r);
```

```text
44.6265096904
```

### `short_circuit_current`

- **In plain words:** Calculates the current of a solar module with no voltage.

- **Call:** `r = ricemath.solar.short_circuit_current(il, i0, a, rs, rsh)`. Use `[r, err] = ricemath.solar.short_circuit_current(...)` to get the error as a value.
- **Inputs:** Five numbers: photocurrent (A), saturation current (A), ideality factor (V), series resistance (ohm) and shunt resistance (ohm).
- **Result:** The current in A.
- **Errors:** The same codes as `desoto_parameters`.

- **Example:**

```matlab
r = ricemath.solar.short_circuit_current(6, 1e-10, 1.8, 0.3, 300);
fprintf('%.12g\n', r);
```

```text
5.99400599383
```

### `max_power_point`

- **In plain words:** Finds the voltage and current where a solar module gives the most power.

- **Call:** `r = ricemath.solar.max_power_point(il, i0, a, rs, rsh)`. Use `[r, err] = ricemath.solar.max_power_point(...)` to get the error as a value.
- **Inputs:** Five numbers: photocurrent (A), saturation current (A), ideality factor (V), series resistance (ohm) and shunt resistance (ohm).
- **Result:** A struct with `v_mp`, `i_mp`, `p_mp`, `i_sc`, `v_oc` and `fill_factor`.
- **Errors:** The same codes as `desoto_parameters`.

- **Example:**

```matlab
r = ricemath.solar.max_power_point(6, 1e-10, 1.8, 0.3, 300);
fprintf('p_mp %.6g\n', r.p_mp);
```

```text
p_mp 209.486
```

### `tracker_ideal_rotation`

- **In plain words:** Finds the turn that points a panel toward the Sun around one axis. Use it before you apply movement limits or row shade control.

- **Call:** `r = ricemath.solar.tracker_ideal_rotation(solar_zenith, solar_azimuth, axis_tilt, axis_azimuth)`. Use `[r, err] = ricemath.solar.tracker_ideal_rotation(...)` to get the error as a value.
- **Inputs:** Each cell is a class, then the unit, the meaning and the limits.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `solar_zenith` | `double` or `single` array | degrees from vertical | Sun position | [0, 180] |
| `solar_azimuth` | `double` or `single` array | degrees eastward from north | Sun direction | [-360, 360] |
| `axis_tilt` | `double` or `single` array | degrees | axis slope above horizontal | [0, 90) |
| `axis_azimuth` | `double` or `single` array | degrees eastward from north | direction in which axis rises | [-360, 360] |

- **Result:** A numeric array of the input shape. Rotation in degrees; positive is clockwise when looking along the axis azimuth.
- **Errors:**
  - `ricemath:solar:invalid_input`: An input breaks its stated rule, or a calculated result is not finite. Correct the input so that it is inside the limits of the table.
  - `ricemath:solar:no_value`: the model has no result for these inputs. Change the inputs.
  - `ricemath:solar:type`, `size` and `nargin`: wrong array class, shape or argument count. See [Errors](#errors).

- **Example:**

```matlab
r = ricemath.solar.tracker_ideal_rotation(50, 120, 0, 180);
fprintf('%.12g\n', r);
```

```text
-45.9046872733
```

  With `single` input, the function calls the single-precision core function and returns `single`.

- **Method:** Projects the Sun direction into the tracker frame.

### `tracker_rotation`

- **In plain words:** Finds a panel turn within its movement limits. You can also reduce shade between rows.

- **Call:** `r = ricemath.solar.tracker_rotation(solar_zenith, solar_azimuth, axis_tilt, axis_azimuth, max_angle, gcr, backtrack)`. Use `[r, err] = ricemath.solar.tracker_rotation(...)` to get the error as a value.
- **Inputs:** Each cell is a class, then the unit, the meaning and the limits.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `solar_zenith` | `double` or `single` array | degrees from vertical | Sun position | [0, 180] |
| `solar_azimuth` | `double` or `single` array | degrees eastward from north | Sun direction | [-360, 360] |
| `axis_tilt` | `double` or `single` array | degrees | axis slope above horizontal | [0, 90) |
| `axis_azimuth` | `double` or `single` array | degrees eastward from north | direction in which axis rises | [-360, 360] |
| `max_angle` | `double` or `single` array | degrees | maximum movement each way | (0, 90] |
| `gcr` | `double` or `single` array | dimensionless | row width divided by row spacing | (0, 1] |
| `backtrack` | logical or numeric array (0 is false) | boolean, no unit | true enables row shade control, false disables it | any finite value |

- **Result:** A numeric array of the input shape. Rotation in degrees, within ±max_angle.
- **Errors:**
  - `ricemath:solar:invalid_input`: An input breaks its stated rule, solar_zenith is at least 90 degrees, or a result is not finite. Correct the input so that it is inside the limits of the table.
  - `ricemath:solar:no_value`: the model has no result for these inputs. Change the inputs.
  - `ricemath:solar:type`, `size` and `nargin`: wrong array class, shape or argument count. See [Errors](#errors).

- **Example:**

```matlab
r = ricemath.solar.tracker_rotation(50, 120, 0, 180, 60, 0.4, 1);
fprintf('%.12g\n', r);
```

```text
-45.9046872733
```

  With `single` input, the function calls the single-precision core function and returns `single`.

- **Method:** Applies optional backtracking to the ideal turn, then limits the movement.

### `tracker_surface`

- **In plain words:** Tells you the slope and direction of a panel after a tracker turns it. Use these angles to calculate light on the panel.

- **Call:** `r = ricemath.solar.tracker_surface(rotation, axis_tilt, axis_azimuth)`. Use `[r, err] = ricemath.solar.tracker_surface(...)` to get the error as a value.
- **Inputs:** Each cell is a class, then the unit, the meaning and the limits.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rotation` | `double` or `single` array | degrees | tracker turn | [-180, 180] |
| `axis_tilt` | `double` or `single` array | degrees | axis slope above horizontal | [0, 90) |
| `axis_azimuth` | `double` or `single` array | degrees eastward from north | direction in which axis rises | [-360, 360] |

- **Result:** A struct. Each field is a numeric array of the input shape. Fields, in order: surface_tilt, surface_azimuth. Pair (tilt, azimuth) in degrees; azimuth [0, 360).
- **Errors:**
  - `ricemath:solar:invalid_input`: An input breaks its stated rule, or a calculated result is not finite. Correct the input so that it is inside the limits of the table.
  - `ricemath:solar:no_value`: the model has no result for these inputs. Change the inputs.
  - `ricemath:solar:type`, `size` and `nargin`: wrong array class, shape or argument count. See [Errors](#errors).

- **Example:**

```matlab
r = ricemath.solar.tracker_surface(25, 0, 180);
fprintf('surface_tilt %.12g\n', r.surface_tilt);
fprintf('surface_azimuth %.12g\n', r.surface_azimuth);
```

```text
surface_tilt 25
surface_azimuth 270
```

  With `single` input, the function calls the single-precision core function and returns `single`.

- **Method:** Rotates the panel normal around the tracker axis.

### `unix_to_julian_day`

- **In plain words:** Turns a computer time stamp into a continuous day count. Use it when your time is in seconds since 1970.

- **Call:** `r = ricemath.solar.unix_to_julian_day(seconds)`. Use `[r, err] = ricemath.solar.unix_to_julian_day(...)` to get the error as a value.
- **Inputs:** Each cell is a class, then the unit, the meaning and the limits.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `seconds` | `double` array | seconds since 1970-01-01 00:00 UTC | any finite value | leap seconds are not counted |

- **Result:** A numeric array of the input shape. Julian day in days.
- **Errors:**
  - `ricemath:solar:invalid_input`: An input breaks its stated rule, or a calculated result is not finite. Correct the input so that it is inside the limits of the table.
  - `ricemath:solar:no_value`: the model has no result for these inputs. Change the inputs.
  - `ricemath:solar:type`, `size` and `nargin`: wrong array class, shape or argument count. See [Errors](#errors).

- **Example:**

```matlab
r = ricemath.solar.unix_to_julian_day(1718928000);
fprintf('%.12g\n', r);
```

```text
2460482.5
```

  This function always uses `double`.

- **Method:** Converts Unix seconds to days and adds the epoch offset.

### `version`

- **In plain words:** Returns the version of the library as text.

- **Call:** `v = ricemath.solar.version()`
- **Inputs:** none.
- **Result:** A character vector.
- **Errors:** `ricemath:solar:nargin` if you give an argument.
- **Example:**

```matlab
disp(ricemath.solar.version());
```

```text
0.1.2
```

- **Method:** Returns the version text of the C library.

## Measured inputs

Plain calls do not change. Every example above still works as it is. This section is for inputs that you know only with an error bar.

Use the same function name. Pass a scalar struct with the fields `value` and `std_dev` for a measured input and a plain number for an exact input, in the original argument order. The call returns a struct with `value`, `std_dev` and `gradient` (one slope per input, also for an exact input). A function with several results returns one such struct for each result name.

The inputs are independent. A plain number, or a struct with `std_dev` 0, is exact. A temperature `std_dev` is a difference in degrees. The nominal `value` is the same as the plain call. An array of structs is rejected.

Here are the two calls side by side:

```matlab
% Plain call: one number.
plain = ricemath.solar.sandia_module_temperature(800, 25, 2, -3.56, -0.075);

% Measured call: same name and order. The result is a struct.
measured = ricemath.solar.sandia_module_temperature( ...
    struct('value', 800, 'std_dev', 8), struct('value', 25, 'std_dev', 0.5), 2, -3.56, -0.075);
fprintf('%.12g +/- %.12g\n', measured.value, measured.std_dev);
fprintf('slope for poa_global: %.12g\n', measured.gradient(1));
```

A `std_dev` that is negative, infinite or NaN fails and the error names `std_dev`. Near a limit of an input or near a corner the call returns the full result and emits a warning with the identifier `ricemath:solar:near_limit`. Where a jump makes an output unavailable, that output is NaN and the struct `unavailable` holds the reason for it.

A RiceMath Uncertain handle that you keep in a plain double cannot be recognized: MATLAB passes only the number, so the call sees an exact input and the correlations are lost. Pass a struct with `value` and `std_dev` instead.

If two inputs are correlated, the independent result is not right. Use the `gradient` with your own covariance: the variance is the sum of `g(i) * g(j) * cov(i, j)` over all pairs.

```matlab
result = ricemath.solar.sandia_module_temperature( ...
    struct('value', 800, 'std_dev', 8), struct('value', 25, 'std_dev', 0.5), 2, -3.56, -0.075);
g = result.gradient(1:2);
cov = [64 1.2; 1.2 0.25];    % poa_global and temp_air only
variance = g * cov * g';
fprintf('correlated std_dev: %.12g\n', sqrt(variance));
```

## Errors

With one output, a core failure throws `ricemath:solar:<kind_name>`: `invalid_input`, `no_value`, `null_pointer`, `panic`, or `unknown_error`. With two outputs,
success returns `r` and `err = []`; failure returns `r = []` and an error struct. It contains `status`, `kind_name`, `field`, `reason`, `set` and `message`;
`position` is present only for a C argument error and is zero based. Numeric detail fields `expected`, `found`, `index`, `expected_value`, `found_value` are
present only when their corresponding bit in `set` is set. The code encodes `kind + 256 * (position + 1)` or only `kind` when there is no argument. An array
call stops at the first failure and discards all results.

Gateway checks throw even in the two-output form: `ricemath:solar:type` for unsupported arrays, `ricemath:solar:size` for incompatible shapes or fixed-vector
lengths, `ricemath:solar:nargin` for argument count. The gateway uses `ricemath:solar:nargout` for too many outputs and `ricemath:solar:unknown` for an unknown
dispatch function.

- To catch an error, put the call in `try ... catch e` and read `e.identifier`.
- With two outputs, test `isempty(err)`. An empty `err` means success.

## Number types

Inputs must be full, real `double` or `single` arrays. Scalars broadcast. Arrays must share one shape. The output keeps that shape, including empty arrays. A `single` input selects the single-precision core function and a `single` result when it exists. Mixed inputs convert to `single`. Time and Sun position functions always use `double`. Sparse, complex and integer arrays give `ricemath:solar:type`.

Units: angles in degrees (azimuth eastward from north, zenith from vertical), irradiance in W/m², temperature in °C, wind in m/s. Pressure is in Pa for `absolute_air_mass` and in mbar for the Sun position functions. Julian days use UT. `delta_t` is TT minus UT in seconds. Daily horizontal irradiation is in Wh/m².

## Accuracy

The library was compared with independent calculations at high precision, with textbook forms and with property checks. The validation report ([validation-report.json](https://github.com/ricemath/ricemath-solar/blob/main/docs/validation-report.json)) gives the error of each function. The largest value in it is 82.17. That value is the error divided by the rounding step of the result and its scale. It is not in degrees. The MATLAB and Octave calls return the same bits as the Rust core. The tests replay stored results and compare each bit.

## Release notes

Newest first. This list shows only what a MATLAB or Octave user can see. The [full CHANGELOG.md](https://github.com/ricemath/ricemath-solar/blob/main/CHANGELOG.md) has all releases.

### Unreleased

- You can build the MATLAB and Octave functions from a checkout. They have no release in a package registry.
- More models are available: sunrise and sunset, simple Sun directions, daily sunlight energy, tracker movement, shade between rows, sunlight splitting, scattered light on sloped panels, light entry losses and cell temperature.

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-solar/issues).

## Bulk calls

Use `ricemath_solar_bulk(name, a1, a2, ...)` for a table with many rows: one call of the C library runs the function on every element. It returns `[value, status]`. `value` has the size of the arrays and NaN for a bad row. `status` is an `int32` array with the code of each row. The inputs are real double arrays of one size, or single numbers.

```matlab
[v, s] = ricemath_solar_bulk('ross_temperature', [800; -1; 400], 20, 45);
% s is int32([0; 1; 0]) and v(2) is NaN
```

Statistics of the results are optional name-value arguments after the inputs; the C library calculates them in the same pass. `'Summary', true` gives count, failed, mean, std_dev and the smallest and largest value with their row. `'Limits', [25 40]` counts the rows below and at or above each limit (at most 64). `'Histogram', [low high bins]` gives the bin counts and the rows below and above (at most 4096 bins). `'FirstRow'` is the number of the first row of the call in the whole table (rows count from 0), and `'Values', false` returns an empty `value`. The third output `st` is a struct with the fields `summary`, `limits` and `histogram`. `ricemath_solar_bulk_merge(a, b)` joins the statistics of two parts; the result equals the statistics of the joined rows. A call with no statistics is as before.

```matlab
[v, s, st] = ricemath_solar_bulk('ross_temperature', [800; -1; 400], 20, 45, 'Summary', true);
% st.summary.count is 2 and st.summary.failed is 1
```

Each row is the plain function of the same name, so its sources are those of that function. An input of length 1 is used for every row. A function has at most 8 inputs. The status codes are 0 ok, 1 invalid input, 2 no value. The [guide to bulk data](guide/bulk-data.md) has the rules for every language.

## Technical notes

The `ricemath.solar` functions call the Rust core through one MEX gateway and the C library. Each function is a generated wrapper in `matlab/generated/`. Do not edit those files by hand.

### Bits

The gateway copies C ABI values, preserving Rust f64/f32 bits without recomputation. Core transcendental functions use libm. Native Rust fixture replay checks
result bits, status codes and detail fields. Example `%.12g` output complements these checks and the oracle's per-row accuracy bounds.


### Lint and tests
Run `tools/gate.sh`; success ends with `GATE GREEN`. MATLAB steps check generated files (`python3 -I tools/matlab/gen_mex.py --check`), run installed MISS_HIT
tools (`mh_style`, `mh_lint`, `mh_metric --ci`), and lint the gateway with available GCC, clang-tidy and cppcheck. Generated wrappers must never be edited
manually. Exceptions use `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>`. MATLAB `checkcode` remains the owner step
above. The gate builds the MEX and runs every `test_*.m` via `matlab/tests/run_tests.m`. Fixture replay uses native Rust results from `RICEMATH_SOLAR_RESULTS`.
`test_docs.m` checks both example blocks, reports changed output line numbers, and checks every `--list` function. `test_pkg.m` builds, installs, loads, calls
and uninstalls the archive in an isolated Octave process with temporary prefixes and list files. It removes checkout binding paths before calling the installed
MEX; `onCleanup` removes temporary folders on failure. User package state is untouched. The focused tests finish within one minute.

The C helpers `rm_solar_error_kind` and `rm_solar_error_kind_name` serve the gateway's error conversion. They have no public MATLAB wrapper.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-solar/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-solar/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
