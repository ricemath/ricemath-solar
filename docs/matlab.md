# MATLAB and Octave

## Status

The `ricemath.solar` functions are not published. They call the Rust core through one MEX gateway and the C library. The local Octave binary package is
`ricemath-solar`, version 0.1.0, licensed MIT OR Apache-2.0.

## Build with Octave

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

## Build with MATLAB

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

## API

Numeric calls return `r`, or `[r, err]` in the two-output form. `version()` returns only a character vector. Inputs must be full, real `double` or `single`
arrays. Scalars broadcast; nonscalars must share a shape. Outputs retain that shape, including empty arrays; struct results contain arrays in each field. A
`single` input selects `_f32` and single output when available, converting mixed inputs to single. Time and SPA always use double. `[_f32]` below denotes both C
exports; MATLAB names omit the suffix. The gateway supplies pointers and lengths.

`site` is `[latitude, longitude, elevation, pressure, temperature, atmospheric_refraction]`. `geocentric` follows the eleven fields of `spa_geocentric` below.
Both are vectors. Shared coefficient/table vectors may be rows or columns: `b` has six elements; `angles` and `values` have equal lengths, at least two. Numeric
`backtrack` uses zero for false, nonzero for true. Angles use degrees, azimuth eastward from north, zenith from vertical. Irradiance uses W/m², temperature °C,
wind m/s; pressure uses Pa for `absolute_air_mass`, mbar for SPA. Julian days and sun-time day fractions use UT; `delta_t` is TT−UT seconds. Daily horizontal
irradiation uses Wh/m². Parameter domains and coefficient units: [C API](c-api.md), [specs](../spec/).

| C export | MATLAB call | Arguments in order | Result fields or value |
|---|---|---|---|
| `rm_solar_absolute_air_mass[_f32]` | `ricemath.solar.absolute_air_mass(...)` | `relative_air_mass, pressure` | numeric array |
| `rm_solar_analytic_sun_position[_f32]` | `ricemath.solar.analytic_sun_position(...)` | `latitude, declination, hour_angle` | zenith, azimuth |
| `rm_solar_ashrae_iam[_f32]` | `ricemath.solar.ashrae_iam(...)` | `aoi, b0` | numeric array |
| `rm_solar_beam_component[_f32]` | `ricemath.solar.beam_component(...)` | `surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni` | numeric array |
| `rm_solar_boland[_f32]` | `ricemath.solar.boland(...)` | `ghi, zenith, dni_extra, a, b` | ghi, dni, dhi |
| `rm_solar_boland_diffuse_fraction[_f32]` | `ricemath.solar.boland_diffuse_fraction(...)` | `clearness_index, a, b` | numeric array |
| `rm_solar_clearness_index[_f32]` | `ricemath.solar.clearness_index(...)` | `ghi, zenith, dni_extra` | numeric array |
| `rm_solar_clearsky_index[_f32]` | `ricemath.solar.clearsky_index(...)` | `ghi, clearsky_ghi, max_index` | numeric array |
| `rm_solar_closure_dhi[_f32]` | `ricemath.solar.closure_dhi(...)` | `ghi, dni, zenith` | numeric array |
| `rm_solar_closure_dni[_f32]` | `ricemath.solar.closure_dni(...)` | `ghi, dhi, zenith` | numeric array |
| `rm_solar_closure_ghi[_f32]` | `ricemath.solar.closure_ghi(...)` | `dni, dhi, zenith` | numeric array |
| `rm_solar_cos_angle_of_incidence[_f32]` | `ricemath.solar.cos_angle_of_incidence(...)` | `surface_tilt, surface_azimuth, solar_zenith, solar_azimuth` | numeric array |
| `rm_solar_daily_extraterrestrial_horizontal[_f32]` | `ricemath.solar.daily_extraterrestrial_horizontal(...)` | `latitude, declination, dni_extra` | numeric array |
| `rm_solar_erbs[_f32]` | `ricemath.solar.erbs(...)` | `ghi, zenith, dni_extra` | ghi, dni, dhi |
| `rm_solar_erbs_diffuse_fraction[_f32]` | `ricemath.solar.erbs_diffuse_fraction(...)` | `clearness_index` | numeric array |
| `rm_solar_extraterrestrial_irradiance[_f32]` | `ricemath.solar.extraterrestrial_irradiance(...)` | `day_of_year, solar_constant` | numeric array |
| `rm_solar_faiman_temperature[_f32]` | `ricemath.solar.faiman_temperature(...)` | `poa_global, temp_air, wind_speed, u0, u1` | numeric array |
| `rm_solar_generic_linear_temperature[_f32]` | `ricemath.solar.generic_linear_temperature(...)` | `poa_global, temp_air, wind_speed, u_const, du_wind, module_efficiency, absorptance` | numeric array |
| `rm_solar_ground_diffuse[_f32]` | `ricemath.solar.ground_diffuse(...)` | `surface_tilt, ghi, albedo` | numeric array |
| `rm_solar_haurwitz_ghi[_f32]` | `ricemath.solar.haurwitz_ghi(...)` | `zenith` | numeric array |
| `rm_solar_hay_davies_sky_diffuse[_f32]` | `ricemath.solar.hay_davies_sky_diffuse(...)` | `surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni, dhi, dni_extra` | numeric array |
| `rm_solar_hour_angle[_f32]` | `ricemath.solar.hour_angle(...)` | `hours_ut, longitude, equation_of_time` | numeric array |
| `rm_solar_ineichen_perez[_f32]` | `ricemath.solar.ineichen_perez(...)` | `zenith, air_mass, linke_turbidity, altitude, dni_extra` | ghi, dni, dhi |
| `rm_solar_isotropic_sky_diffuse[_f32]` | `ricemath.solar.isotropic_sky_diffuse(...)` | `surface_tilt, dhi` | numeric array |
| `rm_solar_julian_day` | `ricemath.solar.julian_day(...)` | `year, month, day` | numeric array |
| `rm_solar_king_sky_diffuse[_f32]` | `ricemath.solar.king_sky_diffuse(...)` | `surface_tilt, solar_zenith, ghi, dhi` | numeric array |
| `rm_solar_klucher_sky_diffuse[_f32]` | `ricemath.solar.klucher_sky_diffuse(...)` | `surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, ghi, dhi` | numeric array |
| `rm_solar_martin_ruiz_iam[_f32]` | `ricemath.solar.martin_ruiz_iam(...)` | `aoi, a_r` | numeric array |
| `rm_solar_masked_sky_view_factor[_f32]` | `ricemath.solar.masked_sky_view_factor(...)` | `surface_tilt, masking_angle` | numeric array |
| `rm_solar_masking_angle[_f32]` | `ricemath.solar.masking_angle(...)` | `surface_tilt, gcr, slant_height` | numeric array |
| `rm_solar_noct_simple_temperature[_f32]` | `ricemath.solar.noct_simple_temperature(...)` | `poa_global, temp_air, noct, module_efficiency, transmittance_absorptance` | numeric array |
| `rm_solar_orgill_hollands[_f32]` | `ricemath.solar.orgill_hollands(...)` | `ghi, zenith, dni_extra` | ghi, dni, dhi |
| `rm_solar_orgill_hollands_diffuse_fraction[_f32]` | `ricemath.solar.orgill_hollands_diffuse_fraction(...)` | `clearness_index` | numeric array |
| `rm_solar_physical_iam[_f32]` | `ricemath.solar.physical_iam(...)` | `aoi, n, extinction, thickness` | numeric array |
| `rm_solar_profile_angle[_f32]` | `ricemath.solar.profile_angle(...)` | `solar_zenith, solar_azimuth, surface_azimuth` | numeric array |
| `rm_solar_pvsyst_temperature[_f32]` | `ricemath.solar.pvsyst_temperature(...)` | `poa_global, temp_air, wind_speed, u_c, u_v, module_efficiency, alpha_absorption` | numeric array |
| `rm_solar_reindl_sky_diffuse[_f32]` | `ricemath.solar.reindl_sky_diffuse(...)` | `surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni, ghi, dhi, dni_extra` | numeric array |
| `rm_solar_relative_air_mass[_f32]` | `ricemath.solar.relative_air_mass(...)` | `zenith` | numeric array |
| `rm_solar_ross_temperature[_f32]` | `ricemath.solar.ross_temperature(...)` | `poa_global, temp_air, noct` | numeric array |
| `rm_solar_row_shaded_fraction[_f32]` | `ricemath.solar.row_shaded_fraction(...)` | `profile_angle, surface_tilt, gcr` | numeric array |
| `rm_solar_sandia_cell_temperature[_f32]` | `ricemath.solar.sandia_cell_temperature(...)` | `poa_global, temp_air, wind_speed, a, b, delta_t` | numeric array |
| `rm_solar_sandia_module_temperature[_f32]` | `ricemath.solar.sandia_module_temperature(...)` | `poa_global, temp_air, wind_speed, a, b` | numeric array |
| `rm_solar_sapm_iam[_f32]` | `ricemath.solar.sapm_iam(...)` | `aoi, b` | numeric array |
| `rm_solar_schlick_iam[_f32]` | `ricemath.solar.schlick_iam(...)` | `aoi` | numeric array |
| `rm_solar_solar_position` | `ricemath.solar.solar_position(...)` | `jd, delta_t, site` | hour_angle, right_ascension, declination, elevation_uncorrected, elevation, zenith, azimuth |
| `rm_solar_spa_geocentric` | `ricemath.solar.spa_geocentric(...)` | `jd, delta_t` | heliocentric_longitude, heliocentric_latitude, radius_vector, nutation_longitude, nutation_obliquity, true_obliquity, apparent_longitude, apparent_sidereal_time, right_ascension, declination, equation_of_time |
| `rm_solar_spa_topocentric` | `ricemath.solar.spa_topocentric(...)` | `geocentric, site` | hour_angle, right_ascension, declination, elevation_uncorrected, elevation, zenith, azimuth |
| `rm_solar_sun_rise_transit_set` | `ricemath.solar.sun_rise_transit_set(...)` | `jd_0h_ut, delta_t, site` | transit, sunrise, sunset |
| `rm_solar_sunset_hour_angle[_f32]` | `ricemath.solar.sunset_hour_angle(...)` | `latitude, declination` | numeric array |
| `rm_solar_table_iam[_f32]` | `ricemath.solar.table_iam(...)` | `aoi, angles, values` | numeric array |
| `rm_solar_tracker_ideal_rotation[_f32]` | `ricemath.solar.tracker_ideal_rotation(...)` | `solar_zenith, solar_azimuth, axis_tilt, axis_azimuth` | numeric array |
| `rm_solar_tracker_rotation[_f32]` | `ricemath.solar.tracker_rotation(...)` | `solar_zenith, solar_azimuth, axis_tilt, axis_azimuth, max_angle, gcr, backtrack` | numeric array |
| `rm_solar_tracker_surface[_f32]` | `ricemath.solar.tracker_surface(...)` | `rotation, axis_tilt, axis_azimuth` | surface_tilt, surface_azimuth |
| `rm_solar_unix_to_julian_day` | `ricemath.solar.unix_to_julian_day(...)` | `seconds` | numeric array |
| `rm_solar_version` | `ricemath.solar.version()` | none | version character vector |

The C helpers `rm_solar_error_kind` and `rm_solar_error_kind_name` serve the gateway's error conversion; they have no public MATLAB wrapper.

With one output, a core failure throws `ricemath:solar:<kind_name>`: `invalid_input`, `no_value`, `null_pointer`, `panic`, or `unknown_error`. With two outputs,
success returns `r` and `err = []`; failure returns `r = []` and an error struct. It contains `status`, `kind_name`, `field`, `reason`, `set` and `message`;
`position` is present only for a C argument error and is zero based. Numeric detail fields `expected`, `found`, `index`, `expected_value`, `found_value` are
present only when their corresponding bit in `set` is set. The code encodes `kind + 256 * (position + 1)` or only `kind` when there is no argument. An array
call stops at the first failure and discards all results.

Gateway checks throw even in the two-output form: `ricemath:solar:type` for unsupported arrays, `ricemath:solar:size` for incompatible shapes or fixed-vector
lengths, `ricemath:solar:nargin` for argument count. The gateway uses `ricemath:solar:nargout` for too many outputs and `ricemath:solar:unknown` for an unknown
dispatch function.

## Bits

The gateway copies C ABI values, preserving Rust f64/f32 bits without recomputation. Core transcendental functions use libm. Native Rust fixture replay checks
result bits, status codes and detail fields. Example `%.12g` output complements these checks and the oracle's per-row accuracy bounds.

## Lint and tests

Run `tools/gate.sh`; success ends with `GATE GREEN`. MATLAB steps check generated files (`python3 -I tools/matlab/gen_mex.py --check`), run installed MISS_HIT
tools (`mh_style`, `mh_lint`, `mh_metric --ci`), and lint the gateway with available GCC, clang-tidy and cppcheck. Generated wrappers must never be edited
manually. Exceptions use `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>`. MATLAB `checkcode` remains the owner step
above. The gate builds the MEX and runs every `test_*.m` via `matlab/tests/run_tests.m`. Fixture replay uses native Rust results from `RICEMATH_SOLAR_RESULTS`.
`test_docs.m` checks both example blocks, reports changed output line numbers, and checks every `--list` function. `test_pkg.m` builds, installs, loads, calls
and uninstalls the archive in an isolated Octave process with temporary prefixes and list files. It removes checkout binding paths before calling the installed
MEX; `onCleanup` removes temporary folders on failure. User package state is untouched. The focused tests finish within one minute.

## Example

The script is [example.m](../matlab/examples/example.m). After the `addpath` setup, run `eval(fileread('matlab/examples/example.m'))` from the repository root.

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

<!-- expected output of matlab/examples/example.m -->
```text
julian_day 2460483
haurwitz_ghi 778.766689344
erbs single ghi 500 dni 195.313552856 dhi 350.381134033
isotropic_sky_diffuse 93.3012701892
faiman_temperature 45.1256281407
relative_air_mass status 2 no_value: the zenith angle is above 90 degrees
```
