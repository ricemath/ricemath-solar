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
