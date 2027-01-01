# Math::RiceMath::Solar

This module calculates solar position, air mass, irradiance, module temperature,
incidence angle and tracker geometry. It calls the RiceMath C library through FFI::Platypus.

## Install

    cpanm Math::RiceMath::Solar

The module needs the native C library. Get a prebuilt archive from
<https://github.com/ricemath/ricemath-solar/releases>.
Set `RICEMATH_SOLAR_LIB` to the full path of the library file.

## Example

    use Math::RiceMath::Solar qw(relative_air_mass);
    print relative_air_mass(60), "\n";

See [docs/perl.md](https://github.com/ricemath/ricemath-solar/blob/HEAD/docs/perl.md).

## Delta-T

Call `Math::RiceMath::Solar::delta_t($year)` for TT minus UT in seconds.
The decimal year must be finite and in `[-2000, 6000]`. Future values are predictions.
Call `Math::RiceMath::Solar::delta_t_f32($year)` for single precision.
An invalid year throws `Math::RiceMath::Solar::Error::InvalidInput` with field `year`.
A nonfinite result throws `Math::RiceMath::Solar::Error::NoValue`.

```perl
use Math::RiceMath::Solar ();
printf "%.2f\n", Math::RiceMath::Solar::delta_t(2000.0);
```

Output: `63.86`.

Licence: MIT OR Apache-2.0.

## Daily panel energy and bulk summaries

`panel_energy_day` takes `(year, month, day, utc_offset_hours, site, panel, sky, steps)`
returns a hash with `beam`, `sky_diffuse`, `ground_reflected`, `plane_energy`,
`horizontal_energy`, `peak_irradiance`, `peak_hour`, `sun_hours`, `output_kwh`,
and `has_peak_hour`. Call it with the full `Math::RiceMath::Solar::` prefix.
The site hash has the six fields used by `solar_position`. The panel hash has
`tilt`, `azimuth`, `area_m2`, and `efficiency`. The sky hash has
`linke_turbidity`, `albedo`, `solar_constant`, and `delta_t`.
Dates must be valid; steps must be 24 to 86400. Energy is in Wh/m2;
output is in kWh. During polar night, `has_peak_hour` is zero and `peak_hour` is NaN.

`function_id(name)` resolves a scalar function through the C bulk table.
`call_stats(name, inputs, first_row)` returns `values`, `status`, and a native
`stats` summary. Inputs are arrays; a length of one broadcasts. The optional
first row defaults to zero. Failed rows have NaN values and nonzero status;
statistics exclude them. The summary exposes `count`, `failed`, `mean`,
`std_dev`, `min`, `max`, `min_row`, and `max_row` methods; read extrema only
when `has_min` or `has_max` is set. `stats_merge(destination, source)` adds
summaries in place through C and returns the destination. The native state
must remain intact for a subsequent merge. This wrapper requests summary
statistics; it has no histogram, limit, or group options.
