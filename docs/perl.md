# Perl

## Status

`Math::RiceMath::Solar` in `perl/` is version 0.1.1 and is not on CPAN.
Nothing is published by the gate. The distribution uses Perl 5.20 or later;
FFI::Platypus 2.00 or later is its only runtime dependency. Tests use Test2::V0.
The distribution is licensed MIT OR Apache-2.0.

## Why this route

FFI::Platypus calls the shared C library without a Perl XS extension. The Rust
core performs the calculations; the Perl wrapper supplies positional arguments,
hash-reference results and structured exceptions. This keeps the results equal
in bits to the C library, including the `_f32` calls.

## Setup

Install FFI::Platypus and Test2::V0 through your Perl package manager. From the
repository root, build the C library and run the example:

```sh
nice -n 10 cargo build --offline --locked --release -j 2 -p ricemath-solar-capi
perl -Iperl/lib perl/examples/example.pl
```

`-Iperl/lib` selects the Perl modules. The loader defaults to
`target/release/libricemath_solar_capi.so` on Linux and
`target/release/libricemath_solar_capi.dylib` on macOS. It uses `.so` on other
platforms; no Windows loader support is claimed. To choose another library,
set `RICEMATH_SOLAR_LIB` to an absolute path before the first call:

```sh
RICEMATH_SOLAR_LIB=/absolute/path/libricemath_solar_capi.so perl -Iperl/lib perl/examples/example.pl
```

The shared library is a separate prerequisite and is not bundled in the Perl
tarball. To build a local distribution, run these commands from `perl/`:

```sh
perl Makefile.PL
nice -n 10 make -j 2 distcheck
nice -n 10 make -j 2 dist
```

## API

Functions take positional arguments. Nothing is exported by default. Names in
`@Math::RiceMath::Solar::EXPORT_OK` can be imported, for example
`use Math::RiceMath::Solar qw(erbs);`. Names in
`@Math::RiceMath::Solar::EXPORT_PART3` require a fully qualified call, for example
`Math::RiceMath::Solar::julian_day(2024, 6, 21.5)`.

Each table row explicitly names both precisions where available. Unsuffixed
functions use f64. `_f32` calls round inputs to f32 and return f32 results as
Perl numbers, including fields of hash references. Time and SPA calls use f64
only. Angles are degrees, irradiance W/m², temperatures °C, wind speed m/s,
altitude and elevation metres. Pressure is Pa in `absolute_air_mass` and mbar
in a site. Daily irradiation is Wh/m²; sun times are UT day fractions.
See [C API](c-api.md) and [specs](../spec/) for input ranges and coefficient units.
`backtrack` is numeric: zero is false, nonzero true.

Scalar results are numbers. Records are hash references:

- Components: `ghi`, `dni`, `dhi` (W/m²).
- Surface: `surface_tilt`, `surface_azimuth` (degrees).
- Analytic position: `zenith`, `azimuth` (degrees).
- Topocentric: `hour_angle`, `right_ascension`, `declination`,
  `elevation_uncorrected`, `elevation`, `zenith`, `azimuth` (degrees).
- Geocentric: `heliocentric_longitude`, `heliocentric_latitude`, `radius_vector`,
  `nutation_longitude`, `nutation_obliquity`, `true_obliquity`, `apparent_longitude`,
  `apparent_sidereal_time`, `right_ascension`, `declination`, `equation_of_time`.
  Angles are degrees, radius is AU, equation of time is minutes.
- Sun times: `transit`, `sunrise`, `sunset` (UT day fractions).

A site argument is a hash reference with all six fields: `latitude` (north
positive), `longitude` (east positive), `elevation`, `pressure`, `temperature`,
`atmospheric_refraction` (degrees). `spa_topocentric` takes a geocentric hash
reference returned by `spa_geocentric`. `sapm_iam` takes an array reference of
six coefficients; `table_iam` takes two array references of equal length.
The wrapper supplies C array lengths and output/detail pointers.

| Functions | Arguments in order | Result |
|---|---|---|
| `cos_angle_of_incidence` / `cos_angle_of_incidence_f32` | `surface_tilt, surface_azimuth, solar_zenith, solar_azimuth` | Number |
| `relative_air_mass` / `relative_air_mass_f32` | `zenith` | Number |
| `absolute_air_mass` / `absolute_air_mass_f32` | `relative_air_mass, pressure` | Number |
| `extraterrestrial_irradiance` / `extraterrestrial_irradiance_f32` | `day_of_year, solar_constant` | Number |
| `haurwitz_ghi` / `haurwitz_ghi_f32` | `zenith` | Number |
| `ineichen_perez` / `ineichen_perez_f32` | `zenith, air_mass, linke_turbidity, altitude, dni_extra` | Components hash reference |
| `clearness_index` / `clearness_index_f32` | `ghi, zenith, dni_extra` | Number |
| `erbs_diffuse_fraction` / `erbs_diffuse_fraction_f32` | `clearness_index` | Number |
| `erbs` / `erbs_f32` | `ghi, zenith, dni_extra` | Components hash reference |
| `sandia_module_temperature` / `sandia_module_temperature_f32` | `poa_global, temp_air, wind_speed, a, b` | Number |
| `sandia_cell_temperature` / `sandia_cell_temperature_f32` | `poa_global, temp_air, wind_speed, a, b, delta_t` | Number |
| `faiman_temperature` / `faiman_temperature_f32` | `poa_global, temp_air, wind_speed, u0, u1` | Number |
| `pvsyst_temperature` / `pvsyst_temperature_f32` | `poa_global, temp_air, wind_speed, u_c, u_v, module_efficiency, alpha_absorption` | Number |
| `ross_temperature` / `ross_temperature_f32` | `poa_global, temp_air, noct` | Number |
| `noct_simple_temperature` / `noct_simple_temperature_f32` | `poa_global, temp_air, noct, module_efficiency, transmittance_absorptance` | Number |
| `generic_linear_temperature` / `generic_linear_temperature_f32` | `poa_global, temp_air, wind_speed, u_const, du_wind, module_efficiency, absorptance` | Number |
| `boland_diffuse_fraction` / `boland_diffuse_fraction_f32` | `clearness_index, a, b` | Number |
| `boland` / `boland_f32` | `ghi, zenith, dni_extra, a, b` | Components hash reference |
| `orgill_hollands_diffuse_fraction` / `orgill_hollands_diffuse_fraction_f32` | `clearness_index` | Number |
| `orgill_hollands` / `orgill_hollands_f32` | `ghi, zenith, dni_extra` | Components hash reference |
| `closure_dni` / `closure_dni_f32` | `ghi, dhi, zenith` | Number |
| `closure_ghi` / `closure_ghi_f32` | `dni, dhi, zenith` | Number |
| `closure_dhi` / `closure_dhi_f32` | `ghi, dni, zenith` | Number |
| `clearsky_index` / `clearsky_index_f32` | `ghi, clearsky_ghi, max_index` | Number |
| `tracker_ideal_rotation` / `tracker_ideal_rotation_f32` | `solar_zenith, solar_azimuth, axis_tilt, axis_azimuth` | Number |
| `profile_angle` / `profile_angle_f32` | `solar_zenith, solar_azimuth, surface_azimuth` | Number |
| `masking_angle` / `masking_angle_f32` | `surface_tilt, gcr, slant_height` | Number |
| `row_shaded_fraction` / `row_shaded_fraction_f32` | `profile_angle, surface_tilt, gcr` | Number |
| `masked_sky_view_factor` / `masked_sky_view_factor_f32` | `surface_tilt, masking_angle` | Number |
| `tracker_rotation` / `tracker_rotation_f32` | `solar_zenith, solar_azimuth, axis_tilt, axis_azimuth, max_angle, gcr, backtrack` | Number |
| `tracker_surface` / `tracker_surface_f32` | `rotation, axis_tilt, axis_azimuth` | Surface hash reference |
| `schlick_iam` / `schlick_iam_f32` | `aoi` | Number |
| `ashrae_iam` / `ashrae_iam_f32` | `aoi, b0` | Number |
| `martin_ruiz_iam` / `martin_ruiz_iam_f32` | `aoi, a_r` | Number |
| `physical_iam` / `physical_iam_f32` | `aoi, n, extinction, thickness` | Number |
| `sapm_iam` / `sapm_iam_f32` | `aoi, b` | Number |
| `table_iam` / `table_iam_f32` | `aoi, angles, values` | Number |
| `spa_geocentric` | `jd, delta_t` | Geocentric hash reference |
| `spa_topocentric` | `geocentric, site` | Topocentric hash reference |
| `solar_position` | `jd, delta_t, site` | Topocentric hash reference |
| `sun_rise_transit_set` | `jd_0h_ut, delta_t, site` | Sun times hash reference |
| `hour_angle` / `hour_angle_f32` | `hours_ut, longitude, equation_of_time` | Number |
| `analytic_sun_position` / `analytic_sun_position_f32` | `latitude, declination, hour_angle` | Analytic position hash reference |
| `sunset_hour_angle` / `sunset_hour_angle_f32` | `latitude, declination` | Number |
| `daily_extraterrestrial_horizontal` / `daily_extraterrestrial_horizontal_f32` | `latitude, declination, dni_extra` | Number |
| `julian_day` | `year, month, day` | Number |
| `unix_to_julian_day` | `seconds` | Number |
| `isotropic_sky_diffuse` / `isotropic_sky_diffuse_f32` | `surface_tilt, dhi` | Number |
| `ground_diffuse` / `ground_diffuse_f32` | `surface_tilt, ghi, albedo` | Number |
| `beam_component` / `beam_component_f32` | `surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni` | Number |
| `hay_davies_sky_diffuse` / `hay_davies_sky_diffuse_f32` | `surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni, dhi, dni_extra` | Number |
| `reindl_sky_diffuse` / `reindl_sky_diffuse_f32` | `surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni, ghi, dhi, dni_extra` | Number |
| `klucher_sky_diffuse` / `klucher_sky_diffuse_f32` | `surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, ghi, dhi` | Number |
| `king_sky_diffuse` / `king_sky_diffuse_f32` | `surface_tilt, solar_zenith, ghi, dhi` | Number |

## Errors

Native failures throw subclasses of `Math::RiceMath::Solar::Error`:
`InvalidInput`, `NoValue`, `NullPointer`, `Panic`, or `UnknownError` (each has
that full namespace prefix). `LibraryNotFound` reports an unavailable shared
library and includes the override and default path in its message.
Catch exceptions with `eval`, capture `$@` immediately and check `->isa`, as in
the example. Unexpected errors should be rethrown.

Native error objects expose `status`, `kind`, `kind_name`, `field`, `reason`,
and `position`. `position` is the zero-based C argument index, or `undef` when
there is no argument. `field` is the core field name, which can identify a
field within a site. `status` is the C code, with kind in the low byte;
`kind_name` is such a string as `invalid_input` or `no_value`.
Optional details `expected`, `found`, `index`, `expected_value`, and
`found_value` return `undef` when their bits are unset. Details belong to each
call; no shared error state is retained. `LibraryNotFound` has a message but
no native details. Incorrect argument counts or Perl container types can
raise plain Perl exceptions instead of native error objects.

## Lint and tests

Run `bash tools/gate.sh` from the repository root. Its Perl steps are:

- `perl -Iperl/lib -c` for modules, tests, scripts and `Makefile.PL`, then
  `podchecker -warnings -warnings` for modules.
- `perlcritic --profile perl/.perlcriticrc perl` at severity 3 when installed.
  An exception uses `## no critic (Policy::Name) -- reason` with the specific
  policy and a reason; unrestricted suppressions are rejected.
- `perltidy --profile=perl/.perltidyrc -st FILE` must produce unchanged text
  for every Perl source when perltidy is installed.
- The gate builds the release C library and generates native replay results,
  then runs `prove -I perl/lib -r perl/t` with `RICEMATH_SOLAR_LIB` and
  `RICEMATH_SOLAR_RESULTS` set to those artifacts. It reports a skip when
  FFI::Platypus or Test2::V0 is missing.

`t/20-docs.t` compares the script below with the example file, runs it, compares
its output line by line with the marked text block, and checks every public
function name. A mismatch names the document line. `t/21-dist.t` copies the
distribution to a temporary directory outside the checkout, checks the manifest,
runs `perl Makefile.PL`, `make distcheck`, and `make dist`, and checks for a
nonempty tarball. It skips with a reason when make is missing. Temporary build
products are cleaned automatically. These tests run in under one minute.

## Example

Run `perl -Iperl/lib perl/examples/example.pl` from the repository root.
The script makes five typical calls, then catches an invalid zenith:

```perl
package main;

use 5.020;
use strict;
use warnings;
use Carp                  qw(croak);
use Math::RiceMath::Solar qw(haurwitz_ghi erbs faiman_temperature relative_air_mass);

printf "Julian day: %.6f\n",          Math::RiceMath::Solar::julian_day( 2024, 6, 21.5 );
printf "Clear-sky GHI: %.6f W/m^2\n", haurwitz_ghi(30);
my $components = erbs( 800, 30, 1367 );
printf "Erbs GHI/DNI/DHI: %.6f %.6f %.6f W/m^2\n", @{$components}{qw(ghi dni dhi)};
printf "Faiman temperature: %.6f C\n",             faiman_temperature( 800, 20, 2, 25, 6.84 );
printf "ASHRAE IAM: %.6f\n",                       Math::RiceMath::Solar::ashrae_iam( 45, 0.05 );

my $valid = eval { relative_air_mass(-1); 1; };
if ( !$valid ) {
    my $error = $@;
    croak $error if !ref $error || !$error->isa('Math::RiceMath::Solar::Error::InvalidInput');
    printf "Caught error: %s (%s)\n", $error->field, $error->kind_name;
}

1;
```

<!-- expected output of perl/examples/example.pl -->

```text
Julian day: 2460483.000000
Clear-sky GHI: 888.271335 W/m^2
Erbs GHI/DNI/DHI: 800.000000 660.797501 227.732578 W/m^2
Faiman temperature: 40.682523 C
ASHRAE IAM: 0.979289
Caught error: zenith (invalid_input)
```
