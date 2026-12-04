# MATLAB and Octave

## Status

The `ricemath.solar` functions are not published. They call the Rust core through
one MEX gateway and the C library. The local Octave binary package is
`ricemath-solar`, version 0.1.0, licensed MIT OR Apache-2.0.

## Build with Octave

Use Octave 8 or newer, its development tools (`mkoctfile`), a C compiler,
Rust/Cargo, Python 3 and tar. From the repository root on Linux, build as the gate does:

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

`addpath` also permits direct use without installing a package. For installed use
in a fresh Octave session, only `pkg load ricemath-solar` is needed. `build_pkg`
returns `ricemath-solar-<version>.tar.gz` in the supplied output directory, which
must be outside the checkout. It stages the wrappers, gateway helper and supplied
MEX file there, creates INDEX from the generator's `--list`, includes both licence
files and removes staging on completion. It does not compile or download anything.
The binary archive is specific to the Octave ABI, architecture and operating
system used to build the MEX file; rebuild it for another target.

## Build with MATLAB

First build the same C static library. On Linux, run this from the repository root
in MATLAB with a configured C compiler:

```matlab
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'CFLAGS=$CFLAGS -std=c99', 'matlab/src/mex_core.c', ...
    'target/release/libricemath_solar_capi.a', '-ldl', '-lpthread', '-lm', ...
    '-outdir', 'target/matlab', '-output', 'ricemath_solar_mex');
addpath(fullfile(pwd, 'matlab/src'), fullfile(pwd, 'matlab/generated'), ...
        fullfile(pwd, 'target/matlab'));
```

Adapt system libraries and the static library name for other platforms.
The gate does not run MATLAB and has no MATLAB licence. MATLAB compilation and
`checkcode` remain an owner step (D54). The Octave package builder uses Octave
utilities and is not a MATLAB installer.

## API

Every numeric call below returns `r`; use `[r, err] = ricemath.solar.<function>(...)`
for the two-output form. `version()` returns only the version character vector. Numeric inputs must be full, real `double` or `single`
arrays. Scalars broadcast; every nonscalar numeric input must have the same
shape. Output arrays retain that shape, including empty arrays. Struct results
are scalar structs whose fields contain arrays of that shape.

A `single` input selects the `_f32` C export and single output when available;
mixed inputs are converted to single in that case. Time and SPA calls always use
double. In the table, `[_f32]` means both C exports exist, with the suffix optional;
the MATLAB function name never has that suffix. The gateway supplies C output
and detail pointers and derives slice lengths.

`site` is a six-element vector: `latitude, longitude, elevation, pressure,
temperature, atmospheric_refraction`. `geocentric` is an eleven-element vector
in the field order listed for `spa_geocentric` below. These are vectors, not
struct inputs. Coefficient and table slices are row or column vectors shared
by every element of a broadcast call: `b` has six elements; `angles` and `values`
have equal lengths and at least two elements. `backtrack` is numeric: zero is
false, nonzero true.

Angles are degrees; azimuth is eastward from north, zenith from vertical.
Irradiance is W/m²; temperature °C; wind m/s. Pressure is Pa for
`absolute_air_mass` and mbar for SPA `site`. Julian days are UT; `delta_t` is TT−UT
in seconds. Sun times are UT day fractions; daily horizontal irradiation is Wh/m².
See [C API](c-api.md) and [specs](../spec/) for parameter domains and coefficient units.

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

The C helpers `rm_solar_error_kind` and `rm_solar_error_kind_name` serve the
gateway's error conversion; they have no public MATLAB wrapper.

With one output, a core failure throws `ricemath:solar:<kind_name>`:
`invalid_input`, `no_value`, `null_pointer`, `panic`, or `unknown_error`.
With two outputs, success returns `r` and `err = []`; failure returns `r = []`
and an error struct. It contains `status`, `kind_name`, `field`, `reason`, `set`
and `message`; `position` is present only for a C argument error and is zero based.
Numeric detail fields `expected`, `found`, `index`, `expected_value`, `found_value`
are present only when their corresponding bit in `set` is set. The code encodes
`kind + 256 * (position + 1)` or only `kind` when there is no argument.
An array call stops at the first failure and discards all results.

Gateway checks throw even in the two-output form: `ricemath:solar:type` for
unsupported arrays, `ricemath:solar:size` for incompatible shapes or fixed-vector
lengths, `ricemath:solar:nargin` for argument count. The gateway uses
`ricemath:solar:nargout` for too many outputs and `ricemath:solar:unknown` for an
unknown dispatch function.

## Bits

The gateway contains no solar formulas. It copies values through the C ABI,
keeping the Rust core's f64 or f32 bits. All transcendental functions use libm
in the core. Single results keep their f32 bits rather than being recomputed in
double. The gate's native Rust replay checks every fixture record: result bits,
status codes and detail fields. Decimal example output uses `%.12g`; it is not
a replacement for the bit checks or the oracle's per-row accuracy bounds.

## Lint and tests

Run `tools/gate.sh` from the repository root. Success ends with `GATE GREEN`.
The MATLAB steps check generated files with `python3 -I tools/matlab/gen_mex.py --check`,
run MISS_HIT (`mh_style`, `mh_lint`, and `mh_metric --ci`) when installed,
and lint `matlab/src/mex_core.c` with GCC, clang-tidy and cppcheck when available.
The gate builds the MEX file and runs `matlab/tests/run_tests.m` with Octave.
The runner discovers every `test_*.m`, including documentation and package tests.
It replays native Rust fixture results supplied through `RICEMATH_SOLAR_RESULTS`.

MATLAB lint exceptions must use `%| pragma Justify(mh_metric, "<metric>", "<reason>");`
or `% mh:ignore_style -- <reason>`. Generated wrappers are checked by the generator;
never edit them manually. MATLAB `checkcode` is the separate owner step above.

`test_docs.m` executes the example, checks the script block and names any changed
output line in this document. It also checks every `--list` function is documented.
`test_pkg.m` builds, installs locally and loads the archive in a separate Octave
process with temporary package prefixes and package list files. It removes checkout
binding paths before calling the installed gateway, then uninstalls the package.
`onCleanup` removes temporary folders even after failure; user package state is untouched.
These focused tests finish in less than one minute.

## Example

The script is [example.m](../matlab/examples/example.m). After the `addpath` setup,
run `eval(fileread('matlab/examples/example.m'))` from the repository root.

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
