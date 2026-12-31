# Math::RiceMath::Solar, for Perl
**Languages:** [Rust](https://github.com/ricemath/ricemath-solar/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-solar/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-solar/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-solar/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-solar/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-solar/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-solar/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-solar/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-solar/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-solar/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-solar/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-solar/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-solar/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-solar/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-solar/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-solar/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-solar/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-solar/blob/main/vb/README.md)

This library helps you estimate sunlight on a solar panel.
It tells you where the Sun will be for a place and time.
It estimates how much sunlight reaches the panel.
It also estimates how hot the panel will get.
Engineers and programmers can use these results to plan a solar energy system.
For example, you can compare a flat panel with one that slopes toward the south.

`Math::RiceMath::Solar` gives these calculations to Perl. The Rust core does the work. The Perl module calls it through a shared C library.

## Install

Install the module from CPAN, or build it from a checkout.

- **Install from CPAN:** run this command:

```sh
cpanm Math::RiceMath::Solar
```

- **CPAN page:** [Math::RiceMath::Solar on MetaCPAN](https://metacpan.org/pod/Math::RiceMath::Solar).
- **Get the C library first.** The module loads the C library at run time. Download a prebuilt archive from [GitHub Releases](https://github.com/ricemath/ricemath-solar/releases). Then set `RICEMATH_SOLAR_LIB` to the full path of the library file. You can also install the library in a system library path.
- **Needs:** Perl 5.20 or later, and the CPAN module FFI::Platypus 2.00 or later. The tests also need Test2::V0.
- **Platforms:** Linux (`.so`), macOS (`.dylib`), and Windows (`.dll`).
- **Build the C library** from the repository root:

```sh
cargo build --release -p ricemath-solar-capi
```

- **Run a program** with `-Iperl/lib`, so that Perl finds the module:

```sh
perl -Iperl/lib perl/examples/example.pl
```

- **Choose another library file.** Set `RICEMATH_SOLAR_LIB` to its full path before you run Perl. A missing explicit path raises `LibraryNotFound`.
- Without an override, the loader checks `Alien::RiceMath`, installed share directories, `FFI::CheckLib`, system library paths, and `target/release`, in that order. The helper modules are optional.
- Get a prebuilt C archive from [GitHub Releases](https://github.com/ricemath/ricemath-solar/releases). Use `ricemath_solar_capi.dll` or `libricemath_solar_capi.dll` on Windows. Use `libricemath_solar_capi.dylib` on macOS. Use `libricemath_solar_capi.so` on Linux.
- **Import line:** `use Math::RiceMath::Solar qw(erbs);`. The module exports nothing by default. Some functions are not exportable. Call them by their full name, for example `Math::RiceMath::Solar::julian_day( 2024, 6, 21.5 )`. Each section below shows the right form.

## Quick start

This program gets five results. Then it makes one bad call and catches the error:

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

This shorter program shows only the error. A zenith of -1 degrees is not valid:

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Solar qw(relative_air_mass);

my $ok = eval { relative_air_mass(-1); 1 };
if ( !$ok ) {
    my $error = $@;
    printf "%s (%s)\n", $error->field, $error->kind_name;
}
```

```text
zenith (invalid_input)
```

## Functions

Every function takes positional arguments. Angles are in degrees. Irradiance is in W/m². Temperatures are in °C. Wind speed is in m/s. Heights are in metres. A function that returns several values returns a hash reference.

Most functions also have a single-precision call with the suffix `_f32`. It rounds the inputs to single precision (32-bit numbers) and gives a result that Perl shows as an ordinary number. Time and solar position functions work in double precision only.

The batch functions are in the Rust library only.

Not in this language: from_f64, to_f64, abs, min, max, floor, sqrt, powf, exp, exp_m1, ln, ln_1p, sin, cos, tan, asin, acos, atan, atan2, radians, degrees, is_nan, is_finite, faiman_temperature_batch, pvsyst_temperature_batch, ross_temperature_batch

The Perl module has no call for the number operations above. Use the operators and functions of Perl instead.

### delta_t

**Call:** `Math::RiceMath::Solar::delta_t($year)`. Call
`Math::RiceMath::Solar::delta_t_f32($year)` for single precision. Use the full names.

**In plain words:** Gives the difference between terrestrial time and universal time, in seconds, for a decimal year. Pass the result as `delta_t` to the Sun position functions.

**Inputs:** `year` is a decimal year, finite and in `[-2000, 6000]`.

**Result:** Seconds, TT minus UT. Future values are predictions.

**It fails when:** The year is not finite or outside the range. The exception is
`Math::RiceMath::Solar::Error::InvalidInput` and its field is `year`.
A nonfinite result throws `Math::RiceMath::Solar::Error::NoValue`.

**Method:** Uses the polynomial expressions by year range of Espenak and Meeus.

```perl
use strict;
use warnings;
use Math::RiceMath::Solar ();
printf "%.2f\n", Math::RiceMath::Solar::delta_t(2000.0);
```

```text
63.86
```

### Words to know

- Irradiance is the power of sunlight on each square metre, in watts per square metre (W/m²).
- Irradiation is the energy received over a time, here in watt-hours per square metre (Wh/m²).
- A module is a solar panel made of cells that turn light into electricity.
- A model is a calculation that estimates a real process from given inputs.
- A coefficient is a number that adjusts a model to a panel or site.
- A logarithm reverses an exponential calculation, which describes repeated growth or decay.
- Zenith is the angle from straight up to the Sun.
- Azimuth is direction around the horizon, measured eastward from north.
- Tilt is the angle of a surface above a horizontal plane.
- Elevation is height above sea level for a site, or angle above the horizon for the Sun.
- A normal is a line at a right angle to a surface.
- Angle of incidence (AOI) is the angle between incoming light and the surface normal.
- Plane of array (POA) means the plane of the solar panels.
- Global horizontal irradiance (GHI) is all sunlight power on a horizontal surface.
- Direct normal irradiance (DNI) is sunlight power from the Sun on a surface that faces it.
- Diffuse horizontal irradiance (DHI) is scattered sunlight power on a horizontal surface.
- Extraterrestrial irradiance is sunlight power before it enters the air around Earth.
- Air mass compares the path of sunlight through air with a vertical path at sea level.
- Linke turbidity is a number that describes how much the air weakens sunlight.
- Albedo is the fraction of light that a surface reflects.
- An incidence angle modifier (IAM) compares light entry at an angle with light entry straight on.
- Refraction is the bending of light as it passes through air or glass.
- A refractive index describes how much a material bends light.
- Extinction describes how much light a material absorbs per metre of travel.
- Parallax is the change in apparent direction when the observer moves.
- A Julian day (JD) is a continuous count of days, with the integer boundary at noon.
- Universal Time (UT) follows Earth's rotation; supply it for solar position calculations.
- UTC is the civil time reference used by Unix time.
- Terrestrial Time (TT) is a uniform time reference used for Earth's orbit.
- Delta-T is TT minus UT, in seconds.
- An astronomical unit (AU) is a distance unit based on the distance from Earth to the Sun.
- Geocentric means viewed from the centre of Earth.
- Heliocentric means viewed from the centre of the Sun.
- Topocentric means viewed from the observer's site.
- Right ascension and declination locate the Sun relative to Earth's equator.
- Nutation is a small wobble in the direction of Earth's axis.
- Obliquity is the tilt of Earth's equator relative to its orbit.
- The ecliptic is the plane of Earth's orbit.
- Sidereal time measures Earth's turn relative to distant stars.
- The equation of time is the difference between apparent solar time and mean solar time.
- Hour angle measures the Sun's position before or after local solar noon.
- Transit is the time when the Sun crosses the site's north-south sky line.
- A tracker turns panels around an axis to follow the Sun.
- Backtracking turns a tracker away from the Sun to reduce shade from nearby rows.
- Ground coverage ratio (GCR) is row width divided by row spacing.
- A profile angle is the Sun's height in a vertical slice across a row.
- A masking angle is the height of a nearby row above a point's horizon.
- A sky view factor is the fraction of sky contribution that reaches a surface.
- Nominal operating cell temperature (NOCT) is a panel rating used by temperature models.
- A dimensionless number has no physical unit.
- A radian is an angle unit; one full turn is 2π radians or 360 degrees.
- A cosine is a number that describes the alignment of two directions.
- A polynomial adds powers of an input, each multiplied by a coefficient.
- A floating-point number stores an approximate number in single precision (32 bits) or double precision (64 bits).
- Finite means neither infinite nor NaN, the marker for an undefined number.

### Index

- [`julian_day`](#julian_day)
- [`unix_to_julian_day`](#unix_to_julian_day)
- [`spa_geocentric`](#spa_geocentric)
- [`spa_topocentric`](#spa_topocentric)
- [`solar_position`](#solar_position)
- [`sun_rise_transit_set`](#sun_rise_transit_set)
- [`hour_angle`](#hour_angle)
- [`analytic_sun_position`](#analytic_sun_position)
- [`desoto_parameters`](#desoto_parameters)
- [`current_at_voltage`](#current_at_voltage)
- [`voltage_at_current`](#voltage_at_current)
- [`open_circuit_voltage`](#open_circuit_voltage)
- [`short_circuit_current`](#short_circuit_current)
- [`max_power_point`](#max_power_point)
- [`sunset_hour_angle`](#sunset_hour_angle)
- [`daily_extraterrestrial_horizontal`](#daily_extraterrestrial_horizontal)
- [`cos_angle_of_incidence`](#cos_angle_of_incidence)
- [`relative_air_mass`](#relative_air_mass)
- [`absolute_air_mass`](#absolute_air_mass)
- [`extraterrestrial_irradiance`](#extraterrestrial_irradiance)
- [`tracker_ideal_rotation`](#tracker_ideal_rotation)
- [`tracker_rotation`](#tracker_rotation)
- [`tracker_surface`](#tracker_surface)
- [`profile_angle`](#profile_angle)
- [`masking_angle`](#masking_angle)
- [`row_shaded_fraction`](#row_shaded_fraction)
- [`masked_sky_view_factor`](#masked_sky_view_factor)
- [`haurwitz_ghi`](#haurwitz_ghi)
- [`ineichen_perez`](#ineichen_perez)
- [`clearness_index`](#clearness_index)
- [`erbs_diffuse_fraction`](#erbs_diffuse_fraction)
- [`erbs`](#erbs)
- [`boland_diffuse_fraction`](#boland_diffuse_fraction)
- [`boland`](#boland)
- [`orgill_hollands_diffuse_fraction`](#orgill_hollands_diffuse_fraction)
- [`orgill_hollands`](#orgill_hollands)
- [`closure_dni`](#closure_dni)
- [`closure_ghi`](#closure_ghi)
- [`closure_dhi`](#closure_dhi)
- [`clearsky_index`](#clearsky_index)
- [`isotropic_sky_diffuse`](#isotropic_sky_diffuse)
- [`ground_diffuse`](#ground_diffuse)
- [`beam_component`](#beam_component)
- [`hay_davies_sky_diffuse`](#hay_davies_sky_diffuse)
- [`reindl_sky_diffuse`](#reindl_sky_diffuse)
- [`klucher_sky_diffuse`](#klucher_sky_diffuse)
- [`king_sky_diffuse`](#king_sky_diffuse)
- [`airmass_kasten1966`](#airmass_kasten1966)
- [`disc_kn`](#disc_kn)
- [`disc`](#disc)
- [`perez_sky_diffuse`](#perez_sky_diffuse)
- [`perez_components`](#perez_components)
- [`ashrae_iam`](#ashrae_iam)
- [`martin_ruiz_iam`](#martin_ruiz_iam)
- [`physical_iam`](#physical_iam)
- [`schlick_iam`](#schlick_iam)
- [`sapm_iam`](#sapm_iam)
- [`table_iam`](#table_iam)
- [`sandia_module_temperature`](#sandia_module_temperature)
- [`sandia_cell_temperature`](#sandia_cell_temperature)
- [`faiman_temperature`](#faiman_temperature)
- [`pvsyst_temperature`](#pvsyst_temperature)
- [`ross_temperature`](#ross_temperature)
- [`noct_simple_temperature`](#noct_simple_temperature)
- [`generic_linear_temperature`](#generic_linear_temperature)

### `julian_day`

- **In plain words:** Turns a calendar date into a continuous day count. Use it to supply a time to a Sun position calculation.

- **Call:**

  ```perl
  my $result = Math::RiceMath::Solar::julian_day( $year, $month, $day );
  ```

  `julian_day` has no single-precision call: it works in double precision only.
- **Inputs:** Perl numbers, in this order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `year` | Integer | year number | calendar year | integer [-2000, 6000]. |
| `month` | Integer | month number | January is 1 | integer [1, 12]. |
| `day` | Number | days | day of month with a fraction for time | [1, 32). |

- **Result:** Julian day in days. Year 0 means 1 BCE. Days after the end of a month roll into the next month.
- **Errors:** An input breaks its stated rule, or a calculated result is not finite. Perl throws an `InvalidInput` error object for a bad input. Its `field` method names the input to correct. Perl throws a `NoValue` error object when the inputs are valid but no finite result exists. See Errors for the full class names.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Solar ();

my $result = Math::RiceMath::Solar::julian_day(2024, 6, 21.5);
printf "%.6f\n", $result;
```

```text
2460483.000000
```

- **Method:** Uses the Julian calendar before 1582-10-15 and the Gregorian calendar from that date.

### `unix_to_julian_day`

- **In plain words:** Turns a computer time stamp into a continuous day count. Use it when your time is in seconds since 1970.

- **Call:**

  ```perl
  my $result = Math::RiceMath::Solar::unix_to_julian_day( $seconds );
  ```

  `unix_to_julian_day` has no single-precision call: it works in double precision only.
- **Inputs:** Perl numbers, in this order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `seconds` | Number | seconds since 1970-01-01 00:00 UTC | any finite value | leap seconds are not counted. |

- **Result:** Julian day in days.
- **Errors:** An input breaks its stated rule, or a calculated result is not finite. Perl throws an `InvalidInput` error object for a bad input. Its `field` method names the input to correct. Perl throws a `NoValue` error object when the inputs are valid but no finite result exists. See Errors for the full class names.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Solar ();

my $result = Math::RiceMath::Solar::unix_to_julian_day(1718971200);
printf "%.6f\n", $result;
```

```text
2460483.000000
```

- **Method:** Converts Unix seconds to days and adds the epoch offset.

### `spa_geocentric`

- **In plain words:** Finds the Sun position as seen from the centre of Earth. Calculate it once when several sites need the position at the same time.

- **Call:**

  ```perl
  my $result = Math::RiceMath::Solar::spa_geocentric( $jd, $delta_t );
  ```

  `spa_geocentric` has no single-precision call: it works in double precision only.
- **Inputs:** Perl numbers, in this order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd` | Number | UT days | Julian day | [990557.5, 3912880.5]. |
| `delta_t` | Number | seconds | TT minus UT | [-8000, 8000]. |

- **Result:** `Geocentric`: heliocentric_longitude, heliocentric_latitude, nutation_longitude, nutation_obliquity, true_obliquity, apparent_longitude, apparent_sidereal_time, right_ascension and declination in degrees; radius_vector in AU; equation_of_time in minutes.
- **Errors:** An input breaks its stated rule, or a calculated result is not finite. Perl throws an `InvalidInput` error object for a bad input. Its `field` method names the input to correct. Perl throws a `NoValue` error object when the inputs are valid but no finite result exists. See Errors for the full class names.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Solar ();

my $jd = Math::RiceMath::Solar::julian_day( 2024, 6, 21.5 );
my $result = Math::RiceMath::Solar::spa_geocentric($jd, 69);
printf "heliocentric_longitude: %.6f\n", $result->{heliocentric_longitude};
printf "heliocentric_latitude: %.6f\n", $result->{heliocentric_latitude};
printf "radius_vector: %.6f\n", $result->{radius_vector};
printf "nutation_longitude: %.6f\n", $result->{nutation_longitude};
printf "nutation_obliquity: %.6f\n", $result->{nutation_obliquity};
printf "true_obliquity: %.6f\n", $result->{true_obliquity};
printf "apparent_longitude: %.6f\n", $result->{apparent_longitude};
printf "apparent_sidereal_time: %.6f\n", $result->{apparent_sidereal_time};
printf "right_ascension: %.6f\n", $result->{right_ascension};
printf "declination: %.6f\n", $result->{declination};
printf "equation_of_time: %.6f\n", $result->{equation_of_time};
```

```text
heliocentric_longitude: 270.608788
heliocentric_latitude: 0.000182
radius_vector: 1.016235
nutation_longitude: -0.000968
nutation_obliquity: 0.002291
true_obliquity: 23.438400
apparent_longitude: 90.602219
apparent_sidereal_time: 90.175913
right_ascension: 90.656373
declination: 23.436846
equation_of_time: -1.918449
```

- **Method:** Uses the geocentric part of the Reda and Andreas solar position algorithm.

### `spa_topocentric`

- **In plain words:** Finds where the Sun appears in the sky at your site. Use it after you calculate the position from the centre of Earth.

- **Call:**

  ```perl
  my $result = Math::RiceMath::Solar::spa_topocentric( $geocentric, $site );
  ```

  `spa_topocentric` has no single-precision call: it works in double precision only.
- **Inputs:** Perl numbers, in this order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `geocentric` | Hash reference | `Geocentric` | right_ascension and apparent_sidereal_time: any finite degrees | declination: [-90, 90] degrees; radius_vector: greater than 0 AU; other fields are unused. |
| `site` | Hash reference | `Site`, the observer location and air conditions: |  |  |
| `site.latitude` | Number | degrees north | site latitude | [-90, 90]. |
| `site.longitude` | Number | degrees east | site longitude | [-180, 180]. |
| `site.elevation` | Number | m above sea level | site height | at least -6500000. |
| `site.pressure` | Number | millibar (hPa) | local air pressure | (0, 5000]. |
| `site.temperature` | Number | °C | local air temperature | [-273, 6000]. |
| `site.atmospheric_refraction` | Number | degrees | air bending at sunrise and sunset | [-5, 5]. |

- **Result:** `Topocentric`: hour_angle, right_ascension, declination, elevation_uncorrected, elevation, zenith and azimuth in degrees; azimuth runs eastward from north.
- **Errors:** An input breaks its stated rule, or a calculated result is not finite. Perl throws an `InvalidInput` error object for a bad input. Its `field` method names the input to correct. Perl throws a `NoValue` error object when the inputs are valid but no finite result exists. See Errors for the full class names.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Solar ();

my $site = { latitude => 40, longitude => -105, elevation => 1600, pressure => 835, temperature => 15, atmospheric_refraction => 0.5667 };
my $jd = Math::RiceMath::Solar::julian_day( 2024, 6, 21.5 );
my $geo = Math::RiceMath::Solar::spa_geocentric( $jd, 69 );
my $result = Math::RiceMath::Solar::spa_topocentric($geo, $site);
printf "hour_angle: %.6f\n", $result->{hour_angle};
printf "right_ascension: %.6f\n", $result->{right_ascension};
printf "declination: %.6f\n", $result->{declination};
printf "elevation_uncorrected: %.6f\n", $result->{elevation_uncorrected};
printf "elevation: %.6f\n", $result->{elevation};
printf "zenith: %.6f\n", $result->{zenith};
printf "azimuth: %.6f\n", $result->{azimuth};
```

```text
hour_angle: 254.517604
right_ascension: 90.658310
declination: 23.435240
elevation_uncorrected: 3.900453
elevation: 4.056936
zenith: 85.943064
azimuth: 62.408077
```

- **Method:** Applies SPA parallax and air refraction corrections.

### `solar_position`

- **In plain words:** Finds where the Sun appears in the sky at a place and time. Use it to choose the direction of a panel.

- **Call:**

  ```perl
  my $result = Math::RiceMath::Solar::solar_position( $jd, $delta_t, $site );
  ```

  `solar_position` has no single-precision call: it works in double precision only.
- **Inputs:** Perl numbers, in this order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd` | Number | UT days | Julian day | [990557.5, 3912880.5]. |
| `delta_t` | Number | seconds | TT minus UT | [-8000, 8000]. |
| `site` | Hash reference | `Site`, the observer location and air conditions: |  |  |
| `site.latitude` | Number | degrees north | site latitude | [-90, 90]. |
| `site.longitude` | Number | degrees east | site longitude | [-180, 180]. |
| `site.elevation` | Number | m above sea level | site height | at least -6500000. |
| `site.pressure` | Number | millibar (hPa) | local air pressure | (0, 5000]. |
| `site.temperature` | Number | °C | local air temperature | [-273, 6000]. |
| `site.atmospheric_refraction` | Number | degrees | air bending at sunrise and sunset | [-5, 5]. |

- **Result:** `Topocentric`: hour_angle, right_ascension, declination, elevation_uncorrected, elevation, zenith and azimuth in degrees.
- **Errors:** An input breaks its stated rule, or a calculated result is not finite. Perl throws an `InvalidInput` error object for a bad input. Its `field` method names the input to correct. Perl throws a `NoValue` error object when the inputs are valid but no finite result exists. See Errors for the full class names.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Solar ();

my $site = { latitude => 40, longitude => -105, elevation => 1600, pressure => 835, temperature => 15, atmospheric_refraction => 0.5667 };
my $jd = Math::RiceMath::Solar::julian_day( 2024, 6, 21.5 );
my $result = Math::RiceMath::Solar::solar_position($jd, 69, $site);
printf "hour_angle: %.6f\n", $result->{hour_angle};
printf "right_ascension: %.6f\n", $result->{right_ascension};
printf "declination: %.6f\n", $result->{declination};
printf "elevation_uncorrected: %.6f\n", $result->{elevation_uncorrected};
printf "elevation: %.6f\n", $result->{elevation};
printf "zenith: %.6f\n", $result->{zenith};
printf "azimuth: %.6f\n", $result->{azimuth};
```

```text
hour_angle: 254.517604
right_ascension: 90.658310
declination: 23.435240
elevation_uncorrected: 3.900453
elevation: 4.056936
zenith: 85.943064
azimuth: 62.408077
```

- **Method:** Runs both parts of the Reda and Andreas solar position algorithm.

### `sun_rise_transit_set`

- **In plain words:** Estimates sunrise, local solar noon and sunset for one day. Use it to find the hours with daylight.

- **Call:**

  ```perl
  my $result = Math::RiceMath::Solar::sun_rise_transit_set( $jd_0h_ut, $delta_t, $site );
  ```

  `sun_rise_transit_set` has no single-precision call: it works in double precision only.
- **Inputs:** Perl numbers, in this order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd_0h_ut` | Number | UT days | Julian day at midnight, ending in .5 | [990557.5, 3912880.5], with both neighbouring days in that range. |
| `delta_t` | Number | seconds | TT minus UT | [-8000, 8000]. |
| `site` | Hash reference | `Site`, the observer location and air conditions: |  |  |
| `site.latitude` | Number | degrees north | site latitude | [-90, 90]. |
| `site.longitude` | Number | degrees east | site longitude | [-180, 180]. |
| `site.elevation` | Number | m above sea level | site height | at least -6500000. |
| `site.pressure` | Number | millibar (hPa) | local air pressure | (0, 5000]. |
| `site.temperature` | Number | °C | local air temperature | [-273, 6000]. |
| `site.atmospheric_refraction` | Number | degrees | air bending at sunrise and sunset | [-5, 5]. |

- **Result:** `SunTimes`: sunrise, transit and sunset as UT day fractions relative to the supplied midnight; corrections may move events outside [0, 1), and events can cross midnight.
- **Errors:** An input breaks its stated rule, a neighbouring day is outside the SPA range, no sunrise or sunset crossing exists (including polar day, polar night or tangency), or a result is not finite. Perl throws an `InvalidInput` error object for a bad input. Its `field` method names the input to correct. Perl throws a `NoValue` error object when the inputs are valid but no finite result exists. See Errors for the full class names.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Solar ();

my $site = { latitude => 40, longitude => -105, elevation => 1600, pressure => 835, temperature => 15, atmospheric_refraction => 0.5667 };
my $jd0 = Math::RiceMath::Solar::julian_day( 2024, 6, 21 );
my $result = Math::RiceMath::Solar::sun_rise_transit_set($jd0, 69, $site);
printf "transit: %.6f\n", $result->{transit};
printf "sunrise: %.6f\n", $result->{sunrise};
printf "sunset: %.6f\n", $result->{sunset};
```

```text
transit: 0.793045
sunrise: 0.480195
sunset: 0.105749
```

- **Method:** Interpolates three SPA days and applies one event correction at a fixed -0.8333 degree horizon.

### `hour_angle`

- **In plain words:** Tells you how far the Sun is from local solar noon. Use it before a simple Sun direction calculation.

- **Call:**

  ```perl
  my $result = Math::RiceMath::Solar::hour_angle( $hours_ut, $longitude, $equation_of_time );
  ```

  `hour_angle_f32` takes the same arguments, rounds them to single precision and returns single-precision numbers.
- **Inputs:** Perl numbers, in this order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `hours_ut` | Number | UT hours since midnight | [0, 24]. |  |
| `longitude` | Number | degrees east | site longitude | [-180, 180]. |
| `equation_of_time` | Number | minutes | apparent minus mean solar time | [-30, 30]. |

- **Result:** Hour angle in degrees, [-180, 180).
- **Errors:** An input breaks its stated rule, or a calculated result is not finite. Perl throws an `InvalidInput` error object for a bad input. Its `field` method names the input to correct. Perl throws a `NoValue` error object when the inputs are valid but no finite result exists. See Errors for the full class names.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Solar ();

my $result = Math::RiceMath::Solar::hour_angle(18, -105, 1.7);
printf "%.6f\n", $result;
```

```text
-14.575000
```

- **Method:** Adjusts UT for longitude and the equation of time.

### `analytic_sun_position`

- **In plain words:** Finds a simple Sun direction from its seasonal position and time of day. Use it when you do not need air bending or observer-distance corrections.

- **Call:**

  ```perl
  my $result = Math::RiceMath::Solar::analytic_sun_position( $latitude, $declination, $hour_angle );
  ```

  `analytic_sun_position_f32` takes the same arguments, rounds them to single precision and returns single-precision numbers.
- **Inputs:** Perl numbers, in this order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `latitude` | Number | degrees north | site latitude | [-90, 90]. |
| `declination` | Number | degrees | Sun angle north of the equator | [-24, 24]. |
| `hour_angle` | Number | degrees | Sun angle relative to local noon | [-180, 180]. |

- **Result:** Pair (zenith, azimuth) in degrees; azimuth [0, 360), using the SPA direction convention at straight up or straight down.
- **Errors:** An input breaks its stated rule, or a calculated result is not finite. Perl throws an `InvalidInput` error object for a bad input. Its `field` method names the input to correct. Perl throws a `NoValue` error object when the inputs are valid but no finite result exists. See Errors for the full class names.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Solar ();

my $result = Math::RiceMath::Solar::analytic_sun_position(40, 23.4, 15);
printf "zenith: %.6f\n", $result->{zenith};
printf "azimuth: %.6f\n", $result->{azimuth};
```

```text
zenith: 20.873875
azimuth: 221.808383
```

- **Method:** Rotates equatorial coordinates into the local sky.

### `sunset_hour_angle`

- **In plain words:** Finds how far after solar noon sunset occurs. Use it to estimate day length without air bending.

- **Call:**

  ```perl
  my $result = Math::RiceMath::Solar::sunset_hour_angle( $latitude, $declination );
  ```

  `sunset_hour_angle_f32` takes the same arguments, rounds them to single precision and returns single-precision numbers.
- **Inputs:** Perl numbers, in this order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `latitude` | Number | degrees north | site latitude | [-90, 90]. |
| `declination` | Number | degrees | Sun angle north of the equator | [-24, 24]. |

- **Result:** Sunset hour angle in degrees; 180 for polar day and 0 for polar night.
- **Errors:** An input breaks its stated rule, or a calculated result is not finite. Perl throws an `InvalidInput` error object for a bad input. Its `field` method names the input to correct. Perl throws a `NoValue` error object when the inputs are valid but no finite result exists. See Errors for the full class names.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Solar ();

my $result = Math::RiceMath::Solar::sunset_hour_angle(40, 23.4);
printf "%.6f\n", $result;
```

```text
111.291366
```

- **Method:** Uses the geometric horizon with polar limits.

### `daily_extraterrestrial_horizontal`

- **In plain words:** Estimates the sunlight energy for a whole day before air weakens it. Use it as a reference for daily sunlight on level ground.

- **Call:**

  ```perl
  my $result = Math::RiceMath::Solar::daily_extraterrestrial_horizontal( $latitude, $declination, $dni_extra );
  ```

  `daily_extraterrestrial_horizontal_f32` takes the same arguments, rounds them to single precision and returns single-precision numbers.
- **Inputs:** Perl numbers, in this order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `latitude` | Number | degrees north | site latitude | [-90, 90]. |
| `declination` | Number | degrees | Sun angle north of the equator | [-24, 24]. |
| `dni_extra` | Number | W/m² | sunlight outside the atmosphere, held constant for the day | at least 0. |

- **Result:** Daily horizontal irradiation in Wh/m².
- **Errors:** An input breaks its stated rule, or a calculated result is not finite. Perl throws an `InvalidInput` error object for a bad input. Its `field` method names the input to correct. Perl throws a `NoValue` error object when the inputs are valid but no finite result exists. See Errors for the full class names.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Solar ();

my $result = Math::RiceMath::Solar::daily_extraterrestrial_horizontal(40, 23.4, 1367);
printf "%.6f\n", $result;
```

```text
12019.131812
```

- **Method:** Integrates geometric sunlight from sunrise to sunset.

### `cos_angle_of_incidence`

- **In plain words:** Tells you how directly sunlight strikes a surface. Use it to compare panel directions.

- **Call:**

  ```perl
  my $result = cos_angle_of_incidence( $surface_tilt, $surface_azimuth, $solar_zenith, $solar_azimuth );
  ```

  `cos_angle_of_incidence_f32` takes the same arguments, rounds them to single precision and returns single-precision numbers.
- **Inputs:** Perl numbers, in this order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `surface_tilt` | Number | degrees | surface slope | [0, 180]. |
| `surface_azimuth` | Number | degrees eastward from north | surface direction | [-360, 360]. |
| `solar_zenith` | Number | degrees from vertical | Sun position | [0, 180]. |
| `solar_azimuth` | Number | degrees eastward from north | Sun direction | [-360, 360]. |

- **Result:** Dimensionless cosine in [-1, 1]; negative means the Sun is behind the surface.
- **Errors:** An input breaks its stated rule, or a calculated result is not finite. Perl throws an `InvalidInput` error object for a bad input. Its `field` method names the input to correct. Perl throws a `NoValue` error object when the inputs are valid but no finite result exists. See Errors for the full class names.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Solar qw(cos_angle_of_incidence);

my $result = cos_angle_of_incidence(20, 180, 30, 170);
printf "%.6f\n", $result;
```

```text
0.982210
```

- **Method:** Takes the dot product of the Sun direction and the surface normal.

### `relative_air_mass`

- **In plain words:** Estimates how much air sunlight passes through. Use it to estimate how strongly the air weakens sunlight.

- **Call:**

  ```perl
  my $result = relative_air_mass( $zenith );
  ```

  `relative_air_mass_f32` takes the same arguments, rounds them to single precision and returns single-precision numbers.
- **Inputs:** Perl numbers, in this order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `zenith` | Number | degrees from vertical | Sun position | [0, 180]. |

- **Result:** Relative air mass, dimensionless.
- **Errors:** Zenith is not finite or outside [0, 180], or the Sun is below the horizon (zenith greater than 90 degrees). Perl throws an `InvalidInput` error object for a bad input. Its `field` method names the input to correct. Perl throws a `NoValue` error object when the inputs are valid but no finite result exists. See Errors for the full class names.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Solar qw(relative_air_mass);

my $result = relative_air_mass(30);
printf "%.6f\n", $result;
```

```text
1.153992
```

- **Method:** Uses the Kasten and Young model.

### `absolute_air_mass`

- **In plain words:** Adjusts the sunlight path through air for local pressure. Use it at a site above or below sea level.

- **Call:**

  ```perl
  my $result = absolute_air_mass( $relative_air_mass, $pressure );
  ```

  `absolute_air_mass_f32` takes the same arguments, rounds them to single precision and returns single-precision numbers.
- **Inputs:** Perl numbers, in this order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `relative_air_mass` | Number | dimensionless | uncorrected air mass | greater than 0. |
| `pressure` | Number | Pa | local air pressure | greater than 0. |

- **Result:** Pressure-corrected air mass, dimensionless.
- **Errors:** An input breaks its stated rule, or a calculated result is not finite. Perl throws an `InvalidInput` error object for a bad input. Its `field` method names the input to correct. Perl throws a `NoValue` error object when the inputs are valid but no finite result exists. See Errors for the full class names.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Solar qw(absolute_air_mass);

my $result = absolute_air_mass(1.15, 101325);
printf "%.6f\n", $result;
```

```text
1.150000
```

- **Method:** Scales relative air mass by pressure relative to 101325 Pa.

### `extraterrestrial_irradiance`

- **In plain words:** Estimates sunlight power outside the air around Earth for a day of the year. Use it as the starting light level for a sunlight model.

- **Call:**

  ```perl
  my $result = extraterrestrial_irradiance( $day_of_year, $solar_constant );
  ```

  `extraterrestrial_irradiance_f32` takes the same arguments, rounds them to single precision and returns single-precision numbers.
- **Inputs:** Perl numbers, in this order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `day_of_year` | Number | days | January 1 at midnight is 1 | [1, 367). |
| `solar_constant` | Number | W/m² | reference sunlight power | greater than 0. |

- **Result:** Direct normal irradiance in W/m².
- **Errors:** An input breaks its stated rule, or a calculated result is not finite. Perl throws an `InvalidInput` error object for a bad input. Its `field` method names the input to correct. Perl throws a `NoValue` error object when the inputs are valid but no finite result exists. See Errors for the full class names.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Solar qw(extraterrestrial_irradiance);

my $result = extraterrestrial_irradiance(172, 1367);
printf "%.6f\n", $result;
```

```text
1322.494291
```

- **Method:** Uses the Spencer seasonal series.

### `tracker_ideal_rotation`

- **In plain words:** Finds the turn that points a panel toward the Sun around one axis. Use it before you apply movement limits or row shade control.

- **Call:**

  ```perl
  my $result = tracker_ideal_rotation( $solar_zenith, $solar_azimuth, $axis_tilt, $axis_azimuth );
  ```

  `tracker_ideal_rotation_f32` takes the same arguments, rounds them to single precision and returns single-precision numbers.
- **Inputs:** Perl numbers, in this order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `solar_zenith` | Number | degrees from vertical | Sun position | [0, 180]. |
| `solar_azimuth` | Number | degrees eastward from north | Sun direction | [-360, 360]. |
| `axis_tilt` | Number | degrees | axis slope above horizontal | [0, 90). |
| `axis_azimuth` | Number | degrees eastward from north | direction in which axis rises | [-360, 360]. |

- **Result:** Rotation in degrees; positive is clockwise when looking along the axis azimuth.
- **Errors:** An input breaks its stated rule, or a calculated result is not finite. Perl throws an `InvalidInput` error object for a bad input. Its `field` method names the input to correct. Perl throws a `NoValue` error object when the inputs are valid but no finite result exists. See Errors for the full class names.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Solar qw(tracker_ideal_rotation);

my $result = tracker_ideal_rotation(40, 100, 0, 180);
printf "%.6f\n", $result;
```

```text
-39.568687
```

- **Method:** Projects the Sun direction into the tracker frame.

### `tracker_rotation`

- **In plain words:** Finds a panel turn within its movement limits. You can also reduce shade between rows.

- **Call:**

  ```perl
  my $result = tracker_rotation( $solar_zenith, $solar_azimuth, $axis_tilt, $axis_azimuth, $max_angle, $gcr, $backtrack );
  ```

  `tracker_rotation_f32` takes the same arguments, rounds them to single precision and returns single-precision numbers.
- **Inputs:** Perl numbers, in this order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `solar_zenith` | Number | degrees from vertical | Sun position | [0, 180]. |
| `solar_azimuth` | Number | degrees eastward from north | Sun direction | [-360, 360]. |
| `axis_tilt` | Number | degrees | axis slope above horizontal | [0, 90). |
| `axis_azimuth` | Number | degrees eastward from north | direction in which axis rises | [-360, 360]. |
| `max_angle` | Number | degrees | maximum movement each way | (0, 90]. |
| `gcr` | Number | dimensionless | row width divided by row spacing | (0, 1]. |
| `backtrack` | Number (0 or 1) | boolean, no unit | true enables row shade control, false disables it. |  |

- **Result:** Rotation in degrees, within ±max_angle.
- **Errors:** An input breaks its stated rule, solar_zenith is at least 90 degrees, or a result is not finite. Perl throws an `InvalidInput` error object for a bad input. Its `field` method names the input to correct. Perl throws a `NoValue` error object when the inputs are valid but no finite result exists. See Errors for the full class names.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Solar qw(tracker_rotation);

my $result = tracker_rotation(40, 100, 0, 180, 60, 0.4, 1);
printf "%.6f\n", $result;
```

```text
-39.568687
```

- **Method:** Applies optional backtracking to the ideal turn, then limits the movement.

### `tracker_surface`

- **In plain words:** Tells you the slope and direction of a panel after a tracker turns it. Use these angles to calculate light on the panel.

- **Call:**

  ```perl
  my $result = tracker_surface( $rotation, $axis_tilt, $axis_azimuth );
  ```

  `tracker_surface_f32` takes the same arguments, rounds them to single precision and returns single-precision numbers.
- **Inputs:** Perl numbers, in this order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rotation` | Number | degrees | tracker turn | [-180, 180]. |
| `axis_tilt` | Number | degrees | axis slope above horizontal | [0, 90). |
| `axis_azimuth` | Number | degrees eastward from north | direction in which axis rises | [-360, 360]. |

- **Result:** Pair (tilt, azimuth) in degrees; azimuth [0, 360).
- **Errors:** An input breaks its stated rule, or a calculated result is not finite. Perl throws an `InvalidInput` error object for a bad input. Its `field` method names the input to correct. Perl throws a `NoValue` error object when the inputs are valid but no finite result exists. See Errors for the full class names.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Solar qw(tracker_surface);

my $result = tracker_surface(25, 0, 180);
printf "surface_tilt: %.6f\n", $result->{surface_tilt};
printf "surface_azimuth: %.6f\n", $result->{surface_azimuth};
```

```text
surface_tilt: 25.000000
surface_azimuth: 270.000000
```

- **Method:** Rotates the panel normal around the tracker axis.

### `profile_angle`

- **In plain words:** Finds the Sun height in a vertical slice across a panel row. Use it to calculate shade from the row in front.

- **Call:**

  ```perl
  my $result = profile_angle( $solar_zenith, $solar_azimuth, $surface_azimuth );
  ```

  `profile_angle_f32` takes the same arguments, rounds them to single precision and returns single-precision numbers.
- **Inputs:** Perl numbers, in this order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `solar_zenith` | Number | degrees from vertical | Sun position | [0, 180]. |
| `solar_azimuth` | Number | degrees eastward from north | Sun direction | [-360, 360]. |
| `surface_azimuth` | Number | degrees eastward from north | surface direction | [-360, 360]. |

- **Result:** Profile angle in degrees.
- **Errors:** An input breaks its stated rule, zenith is greater than 90 degrees, or a result is not finite. Perl throws an `InvalidInput` error object for a bad input. Its `field` method names the input to correct. Perl throws a `NoValue` error object when the inputs are valid but no finite result exists. See Errors for the full class names.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Solar qw(profile_angle);

my $result = profile_angle(40, 100, 180);
printf "%.6f\n", $result;
```

```text
81.709880
```

- **Method:** Projects the Sun direction onto the vertical plane across the row.

### `masking_angle`

- **In plain words:** Finds how high the next row blocks the sky from a point on a panel. Use it to estimate lost sky light.

- **Call:**

  ```perl
  my $result = masking_angle( $surface_tilt, $gcr, $slant_height );
  ```

  `masking_angle_f32` takes the same arguments, rounds them to single precision and returns single-precision numbers.
- **Inputs:** Perl numbers, in this order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `surface_tilt` | Number | degrees | row slope | [0, 90]. |
| `gcr` | Number | dimensionless | row width divided by row spacing | (0, 1]. |
| `slant_height` | Number | dimensionless | point height along the panel, 0 at bottom and 1 at top | [0, 1]. |

- **Result:** Masking angle in degrees.
- **Errors:** An input breaks its stated rule, or a calculated result is not finite. Perl throws an `InvalidInput` error object for a bad input. Its `field` method names the input to correct. Perl throws a `NoValue` error object when the inputs are valid but no finite result exists. See Errors for the full class names.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Solar qw(masking_angle);

my $result = masking_angle(20, 0.4, 0.5);
printf "%.6f\n", $result;
```

```text
4.814945
```

- **Method:** Uses the line from the panel point to the neighbouring row edge.

### `row_shaded_fraction`

- **In plain words:** Estimates what part of a panel row is shaded by the row in front. Use it for long rows on flat ground.

- **Call:**

  ```perl
  my $result = row_shaded_fraction( $profile_angle, $surface_tilt, $gcr );
  ```

  `row_shaded_fraction_f32` takes the same arguments, rounds them to single precision and returns single-precision numbers.
- **Inputs:** Perl numbers, in this order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `profile_angle` | Number | degrees | Sun height in the row slice | [0, 180]. |
| `surface_tilt` | Number | degrees | row slope | [0, 90]. |
| `gcr` | Number | dimensionless | row width divided by row spacing | (0, 1]. |

- **Result:** Shaded fraction, dimensionless, [0, 1].
- **Errors:** An input breaks its stated rule, profile_angle plus surface_tilt is zero or at least 180 degrees, or no front-side light exists. Perl throws an `InvalidInput` error object for a bad input. Its `field` method names the input to correct. Perl throws a `NoValue` error object when the inputs are valid but no finite result exists. See Errors for the full class names.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Solar qw(row_shaded_fraction);

my $result = row_shaded_fraction(30, 20, 0.4);
printf "%.6f\n", $result;
```

```text
0.000000
```

- **Method:** Intersects the Sun ray with the next row in a vertical slice.

### `masked_sky_view_factor`

- **In plain words:** Estimates how much sky light remains after another row blocks part of the view. Use it to reduce sky light on a fixed row.

- **Call:**

  ```perl
  my $result = masked_sky_view_factor( $surface_tilt, $masking_angle );
  ```

  `masked_sky_view_factor_f32` takes the same arguments, rounds them to single precision and returns single-precision numbers.
- **Inputs:** Perl numbers, in this order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `surface_tilt` | Number | degrees | row slope | [0, 90]. |
| `masking_angle` | Number | degrees | obstruction height | [0, 90]. |

- **Result:** Sky view factor, dimensionless.
- **Errors:** An input breaks its stated rule, or a calculated result is not finite. Perl throws an `InvalidInput` error object for a bad input. Its `field` method names the input to correct. Perl throws a `NoValue` error object when the inputs are valid but no finite result exists. See Errors for the full class names.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Solar qw(masked_sky_view_factor);

my $result = masked_sky_view_factor(20, 10);
printf "%.6f\n", $result;
```

```text
0.933013
```

- **Method:** Uses the cosine half-angle form for the visible sky.

### `haurwitz_ghi`

- **In plain words:** Estimates sunlight on level ground when the sky is clear. Use it when only the Sun height is available.

- **Call:**

  ```perl
  my $result = haurwitz_ghi( $zenith );
  ```

  `haurwitz_ghi_f32` takes the same arguments, rounds them to single precision and returns single-precision numbers.
- **Inputs:** Perl numbers, in this order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `zenith` | Number | degrees from vertical | Sun position | [0, 180]. |

- **Result:** GHI in W/m²; zero at zenith at least 90 degrees.
- **Errors:** An input breaks its stated rule, or a calculated result is not finite. Perl throws an `InvalidInput` error object for a bad input. Its `field` method names the input to correct. Perl throws a `NoValue` error object when the inputs are valid but no finite result exists. See Errors for the full class names.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Solar qw(haurwitz_ghi);

my $result = haurwitz_ghi(30);
printf "%.6f\n", $result;
```

```text
888.271335
```

- **Method:** Uses the Haurwitz clear-sky model.

### `ineichen_perez`

- **In plain words:** Estimates direct and scattered sunlight under a clear sky. Use it when you know the site height and air clarity.

- **Call:**

  ```perl
  my $result = ineichen_perez( $zenith, $air_mass, $linke_turbidity, $altitude, $dni_extra );
  ```

  `ineichen_perez_f32` takes the same arguments, rounds them to single precision and returns single-precision numbers.
- **Inputs:** Perl numbers, in this order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `zenith` | Number | degrees from vertical | Sun position | [0, 180]. |
| `air_mass` | Number | dimensionless | pressure-corrected air mass | greater than 0. |
| `linke_turbidity` | Number | dimensionless | air weakening factor | at least 1. |
| `altitude` | Number | m above sea level | site height | [-1000, 10000]. |
| `dni_extra` | Number | W/m² | direct sunlight outside the atmosphere | greater than 0. |

- **Result:** `Components` with ghi, dni and dhi in W/m²; all zero at zenith at least 90 degrees.
- **Errors:** An input breaks its stated rule, or a calculated result is not finite. Perl throws an `InvalidInput` error object for a bad input. Its `field` method names the input to correct. Perl throws a `NoValue` error object when the inputs are valid but no finite result exists. See Errors for the full class names.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Solar qw(ineichen_perez);

my $result = ineichen_perez(30, 1.15, 3, 100, 1367);
printf "ghi: %.6f\n", $result->{ghi};
printf "dni: %.6f\n", $result->{dni};
printf "dhi: %.6f\n", $result->{dhi};
```

```text
ghi: 899.575163
dni: 921.404717
dhi: 101.615271
```

- **Method:** Uses Ineichen and Perez without the Perez enhancement factor.

### `clearness_index`

- **In plain words:** Compares sunlight on level ground with sunlight before it enters the air. Use it to estimate the share of scattered light.

- **Call:**

  ```perl
  my $result = clearness_index( $ghi, $zenith, $dni_extra );
  ```

  `clearness_index_f32` takes the same arguments, rounds them to single precision and returns single-precision numbers.
- **Inputs:** Perl numbers, in this order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ghi` | Number | W/m² | all sunlight on a horizontal surface | at least 0. |
| `zenith` | Number | degrees from vertical | Sun position | [0, 180]. |
| `dni_extra` | Number | W/m² | direct sunlight outside the atmosphere | greater than 0. |

- **Result:** Clearness index, dimensionless, capped at 1.
- **Errors:** An input breaks its stated rule, or a calculated result is not finite. Perl throws an `InvalidInput` error object for a bad input. Its `field` method names the input to correct. Perl throws a `NoValue` error object when the inputs are valid but no finite result exists. See Errors for the full class names.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Solar qw(clearness_index);

my $result = clearness_index(800, 30, 1367);
printf "%.6f\n", $result;
```

```text
0.675757
```

- **Method:** Uses a zenith cosine floor of 0.065 and caps the ratio.

### `erbs_diffuse_fraction`

- **In plain words:** Estimates the share of sunlight that comes from the sky rather than straight from the Sun. Use it with an existing clearness index and the Erbs model.

- **Call:**

  ```perl
  my $result = erbs_diffuse_fraction( $clearness_index );
  ```

  `erbs_diffuse_fraction_f32` takes the same arguments, rounds them to single precision and returns single-precision numbers.
- **Inputs:** Perl numbers, in this order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `clearness_index` | Number | dimensionless | sunlight fraction relative to outside the atmosphere | [0, 1]. |

- **Result:** Diffuse fraction, dimensionless.
- **Errors:** An input breaks its stated rule, or a calculated result is not finite. Perl throws an `InvalidInput` error object for a bad input. Its `field` method names the input to correct. Perl throws a `NoValue` error object when the inputs are valid but no finite result exists. See Errors for the full class names.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Solar qw(erbs_diffuse_fraction);

my $result = erbs_diffuse_fraction(0.5);
printf "%.6f\n", $result;
```

```text
0.659150
```

- **Method:** Uses the Erbs diffuse-fraction fit.

### `erbs`

- **In plain words:** Splits measured sunlight on level ground into direct and scattered parts. Use it when you have total sunlight but need both parts with the Erbs model.

- **Call:**

  ```perl
  my $result = erbs( $ghi, $zenith, $dni_extra );
  ```

  `erbs_f32` takes the same arguments, rounds them to single precision and returns single-precision numbers.
- **Inputs:** Perl numbers, in this order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ghi` | Number | W/m² | all sunlight on a horizontal surface | at least 0. |
| `zenith` | Number | degrees from vertical | Sun position | [0, 180]. |
| `dni_extra` | Number | W/m² | direct sunlight outside the atmosphere | greater than 0. |

- **Result:** `Components` with ghi, dni and dhi in the input irradiance unit; at zenith at least 87 degrees dni is zero and dhi equals ghi.
- **Errors:** An input breaks its stated rule, or a calculated result is not finite. Perl throws an `InvalidInput` error object for a bad input. Its `field` method names the input to correct. Perl throws a `NoValue` error object when the inputs are valid but no finite result exists. See Errors for the full class names.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Solar qw(erbs);

my $result = erbs(800, 30, 1367);
printf "ghi: %.6f\n", $result->{ghi};
printf "dni: %.6f\n", $result->{dni};
printf "dhi: %.6f\n", $result->{dhi};
```

```text
ghi: 800.000000
dni: 660.797501
dhi: 227.732578
```

- **Method:** Applies the Erbs diffuse fraction and the 87-degree direct-light cutoff.

### `boland_diffuse_fraction`

- **In plain words:** Estimates the share of sunlight that comes from the sky rather than straight from the Sun. Use it with an existing clearness index and the Boland model.

- **Call:**

  ```perl
  my $result = boland_diffuse_fraction( $clearness_index, $a, $b );
  ```

  `boland_diffuse_fraction_f32` takes the same arguments, rounds them to single precision and returns single-precision numbers.
- **Inputs:** Perl numbers, in this order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `clearness_index` | Number | dimensionless | sunlight fraction relative to outside the atmosphere | [0, 1]. |
| `a` | Number | dimensionless | model fit coefficient | any finite value. |
| `b` | Number | dimensionless | model fit coefficient | any finite value. |

- **Result:** Diffuse fraction, dimensionless.
- **Errors:** An input breaks its stated rule, or a calculated result is not finite. Perl throws an `InvalidInput` error object for a bad input. Its `field` method names the input to correct. Perl throws a `NoValue` error object when the inputs are valid but no finite result exists. See Errors for the full class names.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Solar qw(boland_diffuse_fraction);

my $result = boland_diffuse_fraction(0.5, 8.6, 6.1);
printf "%.6f\n", $result;
```

```text
1.000000
```

- **Method:** Uses the Boland diffuse-fraction fit.

### `boland`

- **In plain words:** Splits measured sunlight on level ground into direct and scattered parts. Use it when you have total sunlight but need both parts with the Boland model.

- **Call:**

  ```perl
  my $result = boland( $ghi, $zenith, $dni_extra, $a, $b );
  ```

  `boland_f32` takes the same arguments, rounds them to single precision and returns single-precision numbers.
- **Inputs:** Perl numbers, in this order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ghi` | Number | W/m² | all sunlight on a horizontal surface | at least 0. |
| `zenith` | Number | degrees from vertical | Sun position | [0, 180]. |
| `dni_extra` | Number | W/m² | direct sunlight outside the atmosphere | greater than 0. |
| `a` | Number | dimensionless | model fit coefficient | any finite value. |
| `b` | Number | dimensionless | model fit coefficient | any finite value. |

- **Result:** `Components` with ghi, dni and dhi in the input irradiance unit; at zenith at least 87 degrees dni is zero and dhi equals ghi.
- **Errors:** An input breaks its stated rule, or a calculated result is not finite. Perl throws an `InvalidInput` error object for a bad input. Its `field` method names the input to correct. Perl throws a `NoValue` error object when the inputs are valid but no finite result exists. See Errors for the full class names.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Solar qw(boland);

my $result = boland(800, 30, 1367, 8.6, 6.1);
printf "ghi: %.6f\n", $result->{ghi};
printf "dni: %.6f\n", $result->{dni};
printf "dhi: %.6f\n", $result->{dhi};
```

```text
ghi: 800.000000
dni: 0.000000
dhi: 800.000000
```

- **Method:** Applies the Boland diffuse fraction and the 87-degree direct-light cutoff.

### `orgill_hollands_diffuse_fraction`

- **In plain words:** Estimates the share of sunlight that comes from the sky rather than straight from the Sun. Use it with an existing clearness index and the Orgill and Hollands model.

- **Call:**

  ```perl
  my $result = orgill_hollands_diffuse_fraction( $clearness_index );
  ```

  `orgill_hollands_diffuse_fraction_f32` takes the same arguments, rounds them to single precision and returns single-precision numbers.
- **Inputs:** Perl numbers, in this order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `clearness_index` | Number | dimensionless | sunlight fraction relative to outside the atmosphere | [0, 1]. |

- **Result:** Diffuse fraction, dimensionless.
- **Errors:** An input breaks its stated rule, or a calculated result is not finite. Perl throws an `InvalidInput` error object for a bad input. Its `field` method names the input to correct. Perl throws a `NoValue` error object when the inputs are valid but no finite result exists. See Errors for the full class names.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Solar qw(orgill_hollands_diffuse_fraction);

my $result = orgill_hollands_diffuse_fraction(0.5);
printf "%.6f\n", $result;
```

```text
0.637000
```

- **Method:** Uses the Orgill and Hollands diffuse-fraction fit.

### `orgill_hollands`

- **In plain words:** Splits measured sunlight on level ground into direct and scattered parts. Use it when you have total sunlight but need both parts with the Orgill and Hollands model.

- **Call:**

  ```perl
  my $result = orgill_hollands( $ghi, $zenith, $dni_extra );
  ```

  `orgill_hollands_f32` takes the same arguments, rounds them to single precision and returns single-precision numbers.
- **Inputs:** Perl numbers, in this order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ghi` | Number | W/m² | all sunlight on a horizontal surface | at least 0. |
| `zenith` | Number | degrees from vertical | Sun position | [0, 180]. |
| `dni_extra` | Number | W/m² | direct sunlight outside the atmosphere | greater than 0. |

- **Result:** `Components` with ghi, dni and dhi in the input irradiance unit; at zenith at least 87 degrees dni is zero and dhi equals ghi.
- **Errors:** An input breaks its stated rule, or a calculated result is not finite. Perl throws an `InvalidInput` error object for a bad input. Its `field` method names the input to correct. Perl throws a `NoValue` error object when the inputs are valid but no finite result exists. See Errors for the full class names.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Solar qw(orgill_hollands);

my $result = orgill_hollands(800, 30, 1367);
printf "ghi: %.6f\n", $result->{ghi};
printf "dni: %.6f\n", $result->{dni};
printf "dhi: %.6f\n", $result->{dhi};
```

```text
ghi: 800.000000
dni: 634.063343
dhi: 250.885037
```

- **Method:** Applies the Orgill and Hollands diffuse fraction and the 87-degree direct-light cutoff.

### `closure_dni`

- **In plain words:** Finds direct sunlight when total and scattered sunlight are known. Use it to fill a missing measurement.

- **Call:**

  ```perl
  my $result = closure_dni( $ghi, $dhi, $zenith );
  ```

  `closure_dni_f32` takes the same arguments, rounds them to single precision and returns single-precision numbers.
- **Inputs:** Perl numbers, in this order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ghi` | Number | W/m² | all sunlight on a horizontal surface | at least 0. |
| `dhi` | Number | W/m² | scattered horizontal sunlight | [0, ghi]. |
| `zenith` | Number | degrees from vertical | Sun position | [0, 180]. |

- **Result:** DNI in the input irradiance unit.
- **Errors:** An input breaks its stated rule, zenith is at least 90 degrees, or the result is not finite. Perl throws an `InvalidInput` error object for a bad input. Its `field` method names the input to correct. Perl throws a `NoValue` error object when the inputs are valid but no finite result exists. See Errors for the full class names.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Solar qw(closure_dni);

my $result = closure_dni(800, 100, 30);
printf "%.6f\n", $result;
```

```text
808.290377
```

- **Method:** Solves the horizontal light balance for direct normal light.

### `closure_ghi`

- **In plain words:** Finds total sunlight on level ground from direct and scattered light. Use it to combine the two measured parts.

- **Call:**

  ```perl
  my $result = closure_ghi( $dni, $dhi, $zenith );
  ```

  `closure_ghi_f32` takes the same arguments, rounds them to single precision and returns single-precision numbers.
- **Inputs:** Perl numbers, in this order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `dni` | Number | W/m² | direct sunlight on a surface facing the Sun | at least 0. |
| `dhi` | Number | W/m² | scattered sunlight on a horizontal surface | at least 0. |
| `zenith` | Number | degrees from vertical | Sun position | [0, 180]. |

- **Result:** GHI in the input irradiance unit.
- **Errors:** An input breaks its stated rule, or a calculated result is not finite. Perl throws an `InvalidInput` error object for a bad input. Its `field` method names the input to correct. Perl throws a `NoValue` error object when the inputs are valid but no finite result exists. See Errors for the full class names.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Solar qw(closure_ghi);

my $result = closure_ghi(700, 100, 30);
printf "%.6f\n", $result;
```

```text
706.217783
```

- **Method:** Adds scattered light to the nonnegative horizontal projection of direct light.

### `closure_dhi`

- **In plain words:** Finds scattered sunlight when total and direct sunlight are known. Use it to fill a missing measurement.

- **Call:**

  ```perl
  my $result = closure_dhi( $ghi, $dni, $zenith );
  ```

  `closure_dhi_f32` takes the same arguments, rounds them to single precision and returns single-precision numbers.
- **Inputs:** Perl numbers, in this order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ghi` | Number | W/m² | all sunlight on a horizontal surface | at least 0. |
| `dni` | Number | W/m² | direct sunlight on a surface facing the Sun | at least 0. |
| `zenith` | Number | degrees from vertical | Sun position | [0, 180]. |

- **Result:** DHI in the input irradiance unit.
- **Errors:** An input breaks its stated rule, the calculated scattered light is negative, or the result is not finite. Perl throws an `InvalidInput` error object for a bad input. Its `field` method names the input to correct. Perl throws a `NoValue` error object when the inputs are valid but no finite result exists. See Errors for the full class names.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Solar qw(closure_dhi);

my $result = closure_dhi(800, 700, 30);
printf "%.6f\n", $result;
```

```text
193.782217
```

- **Method:** Subtracts the nonnegative horizontal projection of direct light from total light.

### `clearsky_index`

- **In plain words:** Compares measured sunlight with a clear-sky estimate. Use it to see how much clouds reduce sunlight.

- **Call:**

  ```perl
  my $result = clearsky_index( $ghi, $clearsky_ghi, $max_index );
  ```

  `clearsky_index_f32` takes the same arguments, rounds them to single precision and returns single-precision numbers.
- **Inputs:** Perl numbers, in this order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ghi` | Number | W/m² | all sunlight on a horizontal surface | at least 0. |
| `clearsky_ghi` | Number | W/m² | modelled clear-sky horizontal sunlight | at least 0. |
| `max_index` | Number | dimensionless | upper limit for the returned ratio | greater than 0. |

- **Result:** Dimensionless ratio capped at max_index; zero if clearsky_ghi is zero.
- **Errors:** An input breaks its stated rule, or a calculated result is not finite. Perl throws an `InvalidInput` error object for a bad input. Its `field` method names the input to correct. Perl throws a `NoValue` error object when the inputs are valid but no finite result exists. See Errors for the full class names.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Solar qw(clearsky_index);

my $result = clearsky_index(600, 800, 2);
printf "%.6f\n", $result;
```

```text
0.750000
```

- **Method:** Divides measured GHI by clear-sky GHI and caps the ratio.

### `isotropic_sky_diffuse`

- **In plain words:** Estimates scattered sky light on a sloped panel. Use it when you assume the sky is equally bright in every direction.

- **Call:**

  ```perl
  my $result = Math::RiceMath::Solar::isotropic_sky_diffuse( $surface_tilt, $dhi );
  ```

  `isotropic_sky_diffuse_f32` takes the same arguments, rounds them to single precision and returns single-precision numbers.
- **Inputs:** Perl numbers, in this order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `surface_tilt` | Number | degrees | surface slope | [0, 180]. |
| `dhi` | Number | W/m² | scattered sunlight on a horizontal surface | at least 0. |

- **Result:** Sky diffuse irradiance on the panel, in the input irradiance unit.
- **Errors:** An input breaks its stated rule, or a calculated result is not finite. Perl throws an `InvalidInput` error object for a bad input. Its `field` method names the input to correct. Perl throws a `NoValue` error object when the inputs are valid but no finite result exists. See Errors for the full class names.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Solar ();

my $result = Math::RiceMath::Solar::isotropic_sky_diffuse(20, 100);
printf "%.6f\n", $result;
```

```text
96.984631
```

- **Method:** Uses the visible-sky share of a uniformly bright sky.

### `ground_diffuse`

- **In plain words:** Estimates light that reflects from the ground onto a panel. Add it to the direct and sky light on the panel.

- **Call:**

  ```perl
  my $result = Math::RiceMath::Solar::ground_diffuse( $surface_tilt, $ghi, $albedo );
  ```

  `ground_diffuse_f32` takes the same arguments, rounds them to single precision and returns single-precision numbers.
- **Inputs:** Perl numbers, in this order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `surface_tilt` | Number | degrees | surface slope | [0, 180]. |
| `ghi` | Number | W/m² | all sunlight on a horizontal surface | at least 0. |
| `albedo` | Number | dimensionless | fraction reflected by the ground | [0, 1]. |

- **Result:** Ground-reflected irradiance on the panel, in the input irradiance unit.
- **Errors:** An input breaks its stated rule, or a calculated result is not finite. Perl throws an `InvalidInput` error object for a bad input. Its `field` method names the input to correct. Perl throws a `NoValue` error object when the inputs are valid but no finite result exists. See Errors for the full class names.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Solar ();

my $result = Math::RiceMath::Solar::ground_diffuse(20, 800, 0.2);
printf "%.6f\n", $result;
```

```text
4.824590
```

- **Method:** Uses ground reflection and the surface view of the ground.

### `beam_component`

- **In plain words:** Finds direct sunlight power on a panel with a given slope and direction. Use it to account for light that strikes at an angle.

- **Call:**

  ```perl
  my $result = Math::RiceMath::Solar::beam_component( $surface_tilt, $surface_azimuth, $solar_zenith, $solar_azimuth, $dni );
  ```

  `beam_component_f32` takes the same arguments, rounds them to single precision and returns single-precision numbers.
- **Inputs:** Perl numbers, in this order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `surface_tilt` | Number | degrees | surface slope | [0, 180]. |
| `surface_azimuth` | Number | degrees eastward from north | surface direction | [-360, 360]. |
| `solar_zenith` | Number | degrees from vertical | Sun position | [0, 180]. |
| `solar_azimuth` | Number | degrees eastward from north | Sun direction | [-360, 360]. |
| `dni` | Number | W/m² | direct sunlight on a surface facing the Sun | at least 0. |

- **Result:** Beam irradiance on the panel, in the input irradiance unit; zero for light from behind.
- **Errors:** An input breaks its stated rule, or a calculated result is not finite. Perl throws an `InvalidInput` error object for a bad input. Its `field` method names the input to correct. Perl throws a `NoValue` error object when the inputs are valid but no finite result exists. See Errors for the full class names.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Solar ();

my $result = Math::RiceMath::Solar::beam_component(20, 180, 30, 170, 700);
printf "%.6f\n", $result;
```

```text
687.546808
```

- **Method:** Projects direct normal light onto the front of the panel.

### `hay_davies_sky_diffuse`

- **In plain words:** Estimates scattered sky light on a sloped panel with extra brightness around the Sun. Use it as the Hay and Davies alternative to a uniformly bright sky.

- **Call:**

  ```perl
  my $result = Math::RiceMath::Solar::hay_davies_sky_diffuse( $surface_tilt, $surface_azimuth, $solar_zenith, $solar_azimuth, $dni, $dhi, $dni_extra );
  ```

  `hay_davies_sky_diffuse_f32` takes the same arguments, rounds them to single precision and returns single-precision numbers.
- **Inputs:** Perl numbers, in this order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `surface_tilt` | Number | degrees | surface slope | [0, 180]. |
| `surface_azimuth` | Number | degrees eastward from north | surface direction | [-360, 360]. |
| `solar_zenith` | Number | degrees from vertical | Sun position | [0, 180]. |
| `solar_azimuth` | Number | degrees eastward from north | Sun direction | [-360, 360]. |
| `dni` | Number | W/m² | direct sunlight on a surface facing the Sun | at least 0. |
| `dhi` | Number | W/m² | scattered sunlight on a horizontal surface | at least 0. |
| `dni_extra` | Number | W/m² | direct sunlight outside the atmosphere | greater than 0. |

- **Result:** Sky diffuse irradiance on the panel, in the input irradiance unit.
- **Errors:** An input breaks its stated rule, or a calculated result is not finite. Perl throws an `InvalidInput` error object for a bad input. Its `field` method names the input to correct. Perl throws a `NoValue` error object when the inputs are valid but no finite result exists. See Errors for the full class names.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Solar ();

my $result = Math::RiceMath::Solar::hay_davies_sky_diffuse(20, 180, 30, 170, 700, 100, 1367);
printf "%.6f\n", $result;
```

```text
105.398549
```

- **Method:** Uses the Hay and Davies sky-light model.

### `reindl_sky_diffuse`

- **In plain words:** Estimates scattered sky light on a sloped panel with extra brightness near the Sun and horizon. Use it as the Reindl alternative to a uniformly bright sky.

- **Call:**

  ```perl
  my $result = Math::RiceMath::Solar::reindl_sky_diffuse( $surface_tilt, $surface_azimuth, $solar_zenith, $solar_azimuth, $dni, $ghi, $dhi, $dni_extra );
  ```

  `reindl_sky_diffuse_f32` takes the same arguments, rounds them to single precision and returns single-precision numbers.
- **Inputs:** Perl numbers, in this order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `surface_tilt` | Number | degrees | surface slope | [0, 180]. |
| `surface_azimuth` | Number | degrees eastward from north | surface direction | [-360, 360]. |
| `solar_zenith` | Number | degrees from vertical | Sun position | [0, 180]. |
| `solar_azimuth` | Number | degrees eastward from north | Sun direction | [-360, 360]. |
| `dni` | Number | W/m² | direct sunlight on a surface facing the Sun | at least 0. |
| `ghi` | Number | W/m² | all sunlight on a horizontal surface | at least 0. |
| `dhi` | Number | W/m² | scattered sunlight on a horizontal surface | at least 0. |
| `dni_extra` | Number | W/m² | direct sunlight outside the atmosphere | greater than 0. |

- **Result:** Sky diffuse irradiance on the panel, in the input irradiance unit.
- **Errors:** An input breaks its stated rule, or a calculated result is not finite. Perl throws an `InvalidInput` error object for a bad input. Its `field` method names the input to correct. Perl throws a `NoValue` error object when the inputs are valid but no finite result exists. See Errors for the full class names.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Solar ();

my $result = Math::RiceMath::Solar::reindl_sky_diffuse(20, 180, 30, 170, 700, 800, 100, 1367);
printf "%.6f\n", $result;
```

```text
105.614244
```

- **Method:** Uses the Reindl sky-light model.

### `klucher_sky_diffuse`

- **In plain words:** Estimates scattered sky light on a sloped panel with uneven sky brightness. Use it as the Klucher alternative to a uniformly bright sky.

- **Call:**

  ```perl
  my $result = Math::RiceMath::Solar::klucher_sky_diffuse( $surface_tilt, $surface_azimuth, $solar_zenith, $solar_azimuth, $ghi, $dhi );
  ```

  `klucher_sky_diffuse_f32` takes the same arguments, rounds them to single precision and returns single-precision numbers.
- **Inputs:** Perl numbers, in this order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `surface_tilt` | Number | degrees | surface slope | [0, 180]. |
| `surface_azimuth` | Number | degrees eastward from north | surface direction | [-360, 360]. |
| `solar_zenith` | Number | degrees from vertical | Sun position | [0, 180]. |
| `solar_azimuth` | Number | degrees eastward from north | Sun direction | [-360, 360]. |
| `ghi` | Number | W/m² | all sunlight on a horizontal surface | at least 0. |
| `dhi` | Number | W/m² | scattered sunlight on a horizontal surface | at least 0. |

- **Result:** Sky diffuse irradiance on the panel, in the input irradiance unit.
- **Errors:** An input breaks its stated rule, or a calculated result is not finite. Perl throws an `InvalidInput` error object for a bad input. Its `field` method names the input to correct. Perl throws a `NoValue` error object when the inputs are valid but no finite result exists. See Errors for the full class names.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Solar ();

my $result = Math::RiceMath::Solar::klucher_sky_diffuse(20, 180, 30, 170, 800, 100);
printf "%.6f\n", $result;
```

```text
109.056688
```

- **Method:** Uses the Klucher sky-light model.

### `king_sky_diffuse`

- **In plain words:** Estimates scattered sky light on a sloped panel with a correction based on Sun height. Use it as the King alternative to a uniformly bright sky.

- **Call:**

  ```perl
  my $result = Math::RiceMath::Solar::king_sky_diffuse( $surface_tilt, $solar_zenith, $ghi, $dhi );
  ```

  `king_sky_diffuse_f32` takes the same arguments, rounds them to single precision and returns single-precision numbers.
- **Inputs:** Perl numbers, in this order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `surface_tilt` | Number | degrees | surface slope | [0, 180]. |
| `solar_zenith` | Number | degrees from vertical | Sun position | [0, 180]. |
| `ghi` | Number | W/m² | all sunlight on a horizontal surface | at least 0. |
| `dhi` | Number | W/m² | scattered sunlight on a horizontal surface | at least 0. |

- **Result:** Sky diffuse irradiance on the panel, in the input irradiance unit.
- **Errors:** An input breaks its stated rule, or a calculated result is not finite. Perl throws an `InvalidInput` error object for a bad input. Its `field` method names the input to correct. Perl throws a `NoValue` error object when the inputs are valid but no finite result exists. See Errors for the full class names.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Solar ();

my $result = Math::RiceMath::Solar::king_sky_diffuse(20, 30, 800, 100);
printf "%.6f\n", $result;
```

```text
104.703976
```

- **Method:** Uses the King sky-light model.

### `airmass_kasten1966`

- **In plain words:** Estimates how much air the sunlight crosses compared with a Sun straight overhead. Use it as the air mass input of the DISC model.

- **Call:**

  ```perl
  my $result = Math::RiceMath::Solar::airmass_kasten1966( $zenith );
  ```

  `airmass_kasten1966_f32` takes the same arguments, rounds them to single precision and returns single-precision numbers.
- **Inputs:** Perl numbers, in this order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `zenith` | Number | degrees | angle of the Sun from vertical | [0, 90). |

- **Result:** Relative air mass, dimensionless, at least 1.
- **Errors:** An input breaks its stated rule, or a calculated result is not finite. Perl throws an `InvalidInput` error object for a bad input. Its `field` method names the input to correct. Perl throws a `NoValue` error object when the inputs are valid but no finite result exists. See Errors for the full class names.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Solar ();

my $result = Math::RiceMath::Solar::airmass_kasten1966(60);
printf "%.6f\n", $result;
```

```text
1.992764
```

- **Method:** Computes 1 / (cos z + 0.15 (93.885 - z)^-1.253) (Maxwell 1987).

### `disc_kn`

- **In plain words:** Gives the share of outside-air direct sunlight that reaches the ground in the DISC model. Use it when you already have the clearness index and the air mass.

- **Call:**

  ```perl
  my $result = Math::RiceMath::Solar::disc_kn( $kt, $airmass );
  ```

  `disc_kn_f32` takes the same arguments, rounds them to single precision and returns single-precision numbers.
- **Inputs:** Perl numbers, in this order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `kt` | Number | dimensionless | clearness index of the DISC model | [0, 1]. |
| `airmass` | Number | dimensionless | absolute air mass; above 12 is set to 12 | greater than 0. |

- **Result:** Direct beam transmittance, dimensionless, at least 0.
- **Errors:** An input breaks its stated rule, or a calculated result is not finite. Perl throws an `InvalidInput` error object for a bad input. Its `field` method names the input to correct. Perl throws a `NoValue` error object when the inputs are valid but no finite result exists. See Errors for the full class names.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Solar ();

my $result = Math::RiceMath::Solar::disc_kn(0.5, 1.5);
printf "%.6f\n", $result;
```

```text
0.160475
```

- **Method:** Kn = Knc - dKn from the DISC fit (Maxwell 1987).

### `disc`

- **In plain words:** Splits measured sunlight on level ground into its direct beam part with the DISC model. Use it with hourly data when you want direct normal irradiance.

- **Call:**

  ```perl
  my $result = Math::RiceMath::Solar::disc( $ghi, $zenith, $i0_normal, $airmass_absolute );
  ```

  `disc_f32` takes the same arguments, rounds them to single precision and returns single-precision numbers.
- **Inputs:** Perl numbers, in this order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ghi` | Number | W/m² | all sunlight on a horizontal surface | at least 0. |
| `zenith` | Number | degrees | angle of the Sun from vertical | [0, 90). |
| `i0_normal` | Number | W/m² | direct sunlight outside the atmosphere | greater than 0. |
| `airmass_absolute` | Number | dimensionless | absolute air mass; above 12 is set to 12 | greater than 0. |

- **Result:** Direct normal irradiance in W/m², at least 0.
- **Errors:** An input breaks its stated rule, or a calculated result is not finite. Perl throws an `InvalidInput` error object for a bad input. Its `field` method names the input to correct. Perl throws a `NoValue` error object when the inputs are valid but no finite result exists. See Errors for the full class names.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Solar ();

my $result = Math::RiceMath::Solar::disc(600, 40, 1361, 1.3);
printf "%.6f\n", $result;
```

```text
333.365123
```

- **Method:** In = I0n Kn with Kt = GHI / (I0n cos Z) capped at 1.

### `perez_sky_diffuse`

- **In plain words:** Estimates scattered sky light on a sloped panel with the Perez 1990 model. Use it when you want the model that most solar energy programs use as the standard.

- **Call:**

  ```perl
  my $result = Math::RiceMath::Solar::perez_sky_diffuse( $surface_tilt, $surface_azimuth, $solar_zenith, $solar_azimuth, $dni, $dhi, $dni_extra, $airmass_absolute );
  ```

  `perez_sky_diffuse_f32` takes the same arguments, rounds them to single precision and returns single-precision numbers.
- **Inputs:** Perl numbers, in this order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `surface_tilt` | Number | degrees | surface slope | [0, 180]. |
| `surface_azimuth` | Number | degrees eastward from north | surface direction | [-360, 360]. |
| `solar_zenith` | Number | degrees from vertical | Sun position | [0, 180]. |
| `solar_azimuth` | Number | degrees eastward from north | Sun direction | [-360, 360]. |
| `dni` | Number | W/m² | direct sunlight on a surface facing the Sun | at least 0. |
| `dhi` | Number | W/m² | scattered sunlight on a horizontal surface | at least 0. |
| `dni_extra` | Number | W/m² | direct sunlight outside the atmosphere | greater than 0. |
| `airmass_absolute` | Number | none | absolute air mass | at least 0. |

- **Result:** Sky diffuse irradiance on the panel, in W/m². A sum below 0 gives 0. A `dhi` of 0 gives 0.
- **Errors:** An input breaks its stated rule, or a calculated result is not finite. Perl throws an `InvalidInput` error object for a bad input. Its `field` method names the input to correct. Perl throws a `NoValue` error object when the inputs are valid but no finite result exists. See Errors for the full class names.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Solar ();

my $result = Math::RiceMath::Solar::perez_sky_diffuse(20, 180, 30, 170, 700, 100, 1367, 1.5);
printf "%.6f\n", $result;
```

```text
110.047183
```

- **Method:** Uses the Perez 1990 sky-light model.

### `perez_components`

- **In plain words:** Gives the three parts of the Perez sky light on a sloped panel: even, around the Sun and at the horizon.

- **Call:**

  ```perl
  my $parts = Math::RiceMath::Solar::perez_components( $surface_tilt, $surface_azimuth, $solar_zenith, $solar_azimuth, $dni, $dhi, $dni_extra, $airmass_absolute );
  ```

  `perez_components_f32` takes the same arguments, rounds them to single precision and returns single-precision numbers.
- **Inputs:** Perl numbers, in this order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `surface_tilt` | Number | degrees | surface slope | [0, 180]. |
| `surface_azimuth` | Number | degrees eastward from north | surface direction | [-360, 360]. |
| `solar_zenith` | Number | degrees from vertical | Sun position | [0, 180]. |
| `solar_azimuth` | Number | degrees eastward from north | Sun direction | [-360, 360]. |
| `dni` | Number | W/m² | direct sunlight on a surface facing the Sun | at least 0. |
| `dhi` | Number | W/m² | scattered sunlight on a horizontal surface | at least 0. |
| `dni_extra` | Number | W/m² | direct sunlight outside the atmosphere | greater than 0. |
| `airmass_absolute` | Number | none | absolute air mass | at least 0. |

- **Result:** A hash reference with the keys `isotropic`, `circumsolar` and `horizon`, in W/m².
- **Errors:** An input breaks its stated rule, or a calculated result is not finite. Perl throws an `InvalidInput` error object for a bad input. Its `field` method names the input to correct. Perl throws a `NoValue` error object when the inputs are valid but no finite result exists. See Errors for the full class names.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Solar ();

my $parts = Math::RiceMath::Solar::perez_components(20, 180, 30, 170, 700, 100, 1367, 1.5);
printf "%.6f %.6f %.6f\n", @{$parts}{qw(isotropic circumsolar horizon)};
```

```text
47.404263 57.980296 4.662624
```

- **Method:** Uses the Perez 1990 sky-light model.

### `ashrae_iam`

- **In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the ASHRAE model to adjust direct light for this loss.

- **Call:**

  ```perl
  my $result = Math::RiceMath::Solar::ashrae_iam( $aoi, $b0 );
  ```

  `ashrae_iam_f32` takes the same arguments, rounds them to single precision and returns single-precision numbers.
- **Inputs:** Perl numbers, in this order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `aoi` | Number | degrees from the surface normal | light entry angle | [0, 180]. |
| `b0` | Number | dimensionless | angle-loss coefficient | at least 0. |

- **Result:** IAM, dimensionless; zero at AOI at least 90 degrees.
- **Errors:** An input breaks its stated rule, or a calculated result is not finite. Perl throws an `InvalidInput` error object for a bad input. Its `field` method names the input to correct. Perl throws a `NoValue` error object when the inputs are valid but no finite result exists. See Errors for the full class names.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Solar ();

my $result = Math::RiceMath::Solar::ashrae_iam(45, 0.05);
printf "%.6f\n", $result;
```

```text
0.979289
```

- **Method:** Uses the ASHRAE light-entry fit based on the incidence angle cosine.

### `martin_ruiz_iam`

- **In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the Martin and Ruiz model to adjust direct light for this loss.

- **Call:**

  ```perl
  my $result = Math::RiceMath::Solar::martin_ruiz_iam( $aoi, $a_r );
  ```

  `martin_ruiz_iam_f32` takes the same arguments, rounds them to single precision and returns single-precision numbers.
- **Inputs:** Perl numbers, in this order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `aoi` | Number | degrees from the surface normal | light entry angle | [0, 180]. |
| `a_r` | Number | dimensionless | angle-loss coefficient | greater than 0. |

- **Result:** IAM, dimensionless; zero at AOI at least 90 degrees.
- **Errors:** An input breaks its stated rule, or a calculated result is not finite. Perl throws an `InvalidInput` error object for a bad input. Its `field` method names the input to correct. Perl throws a `NoValue` error object when the inputs are valid but no finite result exists. See Errors for the full class names.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Solar ();

my $result = Math::RiceMath::Solar::martin_ruiz_iam(45, 0.16);
printf "%.6f\n", $result;
```

```text
0.989870
```

- **Method:** Uses the Martin and Ruiz angle-loss model.

### `physical_iam`

- **In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the physical glass model to adjust direct light for this loss.

- **Call:**

  ```perl
  my $result = Math::RiceMath::Solar::physical_iam( $aoi, $n, $extinction, $thickness );
  ```

  `physical_iam_f32` takes the same arguments, rounds them to single precision and returns single-precision numbers.
- **Inputs:** Perl numbers, in this order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `aoi` | Number | degrees from the surface normal | light entry angle | [0, 180]. |
| `n` | Number | dimensionless | glass refractive index | at least 1. |
| `extinction` | Number | 1/m | glass light absorption rate | at least 0. |
| `thickness` | Number | m | glass thickness | at least 0. |

- **Result:** IAM, dimensionless; zero at AOI at least 90 degrees.
- **Errors:** An input breaks its stated rule, or a calculated result is not finite. Perl throws an `InvalidInput` error object for a bad input. Its `field` method names the input to correct. Perl throws a `NoValue` error object when the inputs are valid but no finite result exists. See Errors for the full class names.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Solar ();

my $result = Math::RiceMath::Solar::physical_iam(45, 1.526, 4, 0.002);
printf "%.6f\n", $result;
```

```text
0.987978
```

- **Method:** Combines Fresnel reflection at glass surfaces with Beer–Lambert absorption within the glass.

### `schlick_iam`

- **In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the Schlick model to adjust direct light for this loss.

- **Call:**

  ```perl
  my $result = Math::RiceMath::Solar::schlick_iam( $aoi );
  ```

  `schlick_iam_f32` takes the same arguments, rounds them to single precision and returns single-precision numbers.
- **Inputs:** Perl numbers, in this order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `aoi` | Number | degrees from the surface normal | light entry angle | [0, 180]. |

- **Result:** IAM, dimensionless; zero at AOI at least 90 degrees.
- **Errors:** An input breaks its stated rule, or a calculated result is not finite. Perl throws an `InvalidInput` error object for a bad input. Its `field` method names the input to correct. Perl throws a `NoValue` error object when the inputs are valid but no finite result exists. See Errors for the full class names.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Solar ();

my $result = Math::RiceMath::Solar::schlick_iam(45);
printf "%.6f\n", $result;
```

```text
0.997845
```

- **Method:** Uses the Schlick angle-loss model.

### `sapm_iam`

- **In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the Sandia polynomial model to adjust direct light for this loss.

- **Call:**

  ```perl
  my $result = Math::RiceMath::Solar::sapm_iam( $aoi, $b );
  ```

  `sapm_iam_f32` takes the same arguments, rounds them to single precision and returns single-precision numbers.
- **Inputs:** Perl numbers, in this order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `aoi` | Number | degrees from the surface normal | light entry angle | [0, 180]. |
| `b` | Array reference of numbers | six coefficients, all finite | coefficient i has units degrees raised to -i. |  |

- **Result:** IAM, dimensionless; zero at AOI at least 90 degrees.
- **Errors:** An input breaks its stated rule, or a calculated result is not finite. Perl throws an `InvalidInput` error object for a bad input. Its `field` method names the input to correct. Perl throws a `NoValue` error object when the inputs are valid but no finite result exists. See Errors for the full class names.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Solar ();

my $result = Math::RiceMath::Solar::sapm_iam(45, [1, -0.002, 0.0003, -0.00001, 2e-7, -1e-9]);
printf "%.6f\n", $result;
```

```text
1.241847
```

- **Method:** Evaluates the six supplied Sandia coefficients as a polynomial in the incidence angle.

### `table_iam`

- **In plain words:** Finds an angle loss factor from your own measurements. Use it when you have a table for the panel instead of model coefficients.

- **Call:**

  ```perl
  my $result = Math::RiceMath::Solar::table_iam( $aoi, $angles, $values );
  ```

  `table_iam_f32` takes the same arguments, rounds them to single precision and returns single-precision numbers.
- **Inputs:** Perl numbers, in this order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `aoi` | Number | degrees from the surface normal | light entry angle | [0, 180]. |
| `angles` | Array reference of numbers | degrees | at least two strictly increasing table angles in [0, 90]. |  |
| `values` | Array reference of numbers | dimensionless | one finite nonnegative loss factor per angle. |  |

- **Result:** IAM, dimensionless; uses the first or last value outside the table angle span, including beyond 90 degrees.
- **Errors:** An input breaks its stated rule, or a calculated result is not finite. Perl throws an `InvalidInput` error object for a bad input. Its `field` method names the input to correct. Perl throws a `NoValue` error object when the inputs are valid but no finite result exists. See Errors for the full class names.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Solar ();

my $result = Math::RiceMath::Solar::table_iam(45, [0, 30, 60, 90], [1, 0.98, 0.9, 0]);
printf "%.6f\n", $result;
```

```text
0.940000
```

- **Method:** Uses straight-line interpolation between adjacent table points.

### `sandia_module_temperature`

- **In plain words:** Estimates how hot the panel back will get in sunlight. Use it to account for sunlight heating and wind cooling.

- **Call:**

  ```perl
  my $result = sandia_module_temperature( $poa_global, $temp_air, $wind_speed, $a, $b );
  ```

  `sandia_module_temperature_f32` takes the same arguments, rounds them to single precision and returns single-precision numbers.
- **Inputs:** Perl numbers, in this order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `poa_global` | Number | W/m² | all sunlight on the panel | at least 0. |
| `temp_air` | Number | °C | surrounding air temperature | any finite value. |
| `wind_speed` | Number | m/s | wind speed | at least 0. |
| `a` | Number | logarithmic fit coefficient | any finite value | a + b × wind_speed is dimensionless. |
| `b` | Number | s/m | wind fit coefficient | any finite value. |

- **Result:** Temperature in °C.
- **Errors:** An input breaks its stated rule, or a calculated result is not finite. Perl throws an `InvalidInput` error object for a bad input. Its `field` method names the input to correct. Perl throws a `NoValue` error object when the inputs are valid but no finite result exists. See Errors for the full class names.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Solar qw(sandia_module_temperature);

my $result = sandia_module_temperature(800, 20, 2, -3.47, -0.0594);
printf "%.6f\n", $result;
```

```text
42.105175
```

- **Method:** Uses the Sandia module model.

### `sandia_cell_temperature`

- **In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating and wind cooling.

- **Call:**

  ```perl
  my $result = sandia_cell_temperature( $poa_global, $temp_air, $wind_speed, $a, $b, $delta_t );
  ```

  `sandia_cell_temperature_f32` takes the same arguments, rounds them to single precision and returns single-precision numbers.
- **Inputs:** Perl numbers, in this order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `poa_global` | Number | W/m² | all sunlight on the panel | at least 0. |
| `temp_air` | Number | °C | surrounding air temperature | any finite value. |
| `wind_speed` | Number | m/s | wind speed | at least 0. |
| `a` | Number | logarithmic fit coefficient | any finite value | a + b × wind_speed is dimensionless. |
| `b` | Number | s/m | wind fit coefficient | any finite value. |
| `delta_t` | Number | °C | cell minus module temperature at 1000 W/m² | any finite value. |

- **Result:** Temperature in °C.
- **Errors:** An input breaks its stated rule, or a calculated result is not finite. Perl throws an `InvalidInput` error object for a bad input. Its `field` method names the input to correct. Perl throws a `NoValue` error object when the inputs are valid but no finite result exists. See Errors for the full class names.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Solar qw(sandia_cell_temperature);

my $result = sandia_cell_temperature(800, 20, 2, -3.47, -0.0594, 3);
printf "%.6f\n", $result;
```

```text
44.505175
```

- **Method:** Uses the Sandia module model with the cell temperature offset.

### `faiman_temperature`

- **In plain words:** Estimates how hot the panel will get in sunlight. Use it to account for sunlight heating and wind cooling.

- **Call:**

  ```perl
  my $result = faiman_temperature( $poa_global, $temp_air, $wind_speed, $u0, $u1 );
  ```

  `faiman_temperature_f32` takes the same arguments, rounds them to single precision and returns single-precision numbers.
- **Inputs:** Perl numbers, in this order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `poa_global` | Number | W/m² | all sunlight on the panel | at least 0. |
| `temp_air` | Number | °C | surrounding air temperature | any finite value. |
| `wind_speed` | Number | m/s | wind speed | at least 0. |
| `u0` | Number | W/(m²·K) | heat loss without wind | greater than 0. |
| `u1` | Number | W/(m²·K) per m/s | added heat loss from wind | at least 0. |

- **Result:** Temperature in °C.
- **Errors:** An input breaks its stated rule, or a calculated result is not finite. Perl throws an `InvalidInput` error object for a bad input. Its `field` method names the input to correct. Perl throws a `NoValue` error object when the inputs are valid but no finite result exists. See Errors for the full class names.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Solar qw(faiman_temperature);

my $result = faiman_temperature(800, 20, 2, 25, 6.84);
printf "%.6f\n", $result;
```

```text
40.682523
```

- **Method:** Uses the Faiman heat-loss model.

### `pvsyst_temperature`

- **In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating and wind cooling.

- **Call:**

  ```perl
  my $result = pvsyst_temperature( $poa_global, $temp_air, $wind_speed, $u_c, $u_v, $module_efficiency, $alpha_absorption );
  ```

  `pvsyst_temperature_f32` takes the same arguments, rounds them to single precision and returns single-precision numbers.
- **Inputs:** Perl numbers, in this order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `poa_global` | Number | W/m² | all sunlight on the panel | at least 0. |
| `temp_air` | Number | °C | surrounding air temperature | any finite value. |
| `wind_speed` | Number | m/s | wind speed | at least 0. |
| `u_c` | Number | W/(m²·K) | heat loss without wind | greater than 0. |
| `u_v` | Number | W/(m²·K) per m/s | added heat loss from wind | at least 0. |
| `module_efficiency` | Number | dimensionless | fraction converted to electricity | [0, 1). |
| `alpha_absorption` | Number | dimensionless | fraction of light absorbed | [0, 1]. |

- **Result:** Temperature in °C.
- **Errors:** An input breaks its stated rule, or a calculated result is not finite. Perl throws an `InvalidInput` error object for a bad input. Its `field` method names the input to correct. Perl throws a `NoValue` error object when the inputs are valid but no finite result exists. See Errors for the full class names.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Solar qw(pvsyst_temperature);

my $result = pvsyst_temperature(800, 20, 2, 29, 0, 0.15, 0.9);
printf "%.6f\n", $result;
```

```text
41.103448
```

- **Method:** Uses the PVsyst heat balance.

### `ross_temperature`

- **In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating with a panel temperature rating.

- **Call:**

  ```perl
  my $result = ross_temperature( $poa_global, $temp_air, $noct );
  ```

  `ross_temperature_f32` takes the same arguments, rounds them to single precision and returns single-precision numbers.
- **Inputs:** Perl numbers, in this order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `poa_global` | Number | W/m² | all sunlight on the panel | at least 0. |
| `temp_air` | Number | °C | surrounding air temperature | any finite value. |
| `noct` | Number | °C | nominal operating cell temperature | greater than 20, with a finite difference from 20. |

- **Result:** Temperature in °C.
- **Errors:** An input breaks its stated rule, or a calculated result is not finite. Perl throws an `InvalidInput` error object for a bad input. Its `field` method names the input to correct. Perl throws a `NoValue` error object when the inputs are valid but no finite result exists. See Errors for the full class names.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Solar qw(ross_temperature);

my $result = ross_temperature(800, 20, 45);
printf "%.6f\n", $result;
```

```text
45.000000
```

- **Method:** Uses the Ross NOCT model.

### `noct_simple_temperature`

- **In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating with a panel temperature rating.

- **Call:**

  ```perl
  my $result = noct_simple_temperature( $poa_global, $temp_air, $noct, $module_efficiency, $transmittance_absorptance );
  ```

  `noct_simple_temperature_f32` takes the same arguments, rounds them to single precision and returns single-precision numbers.
- **Inputs:** Perl numbers, in this order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `poa_global` | Number | W/m² | all sunlight on the panel | at least 0. |
| `temp_air` | Number | °C | surrounding air temperature | any finite value. |
| `noct` | Number | °C | nominal operating cell temperature | greater than 20, with a finite difference from 20. |
| `module_efficiency` | Number | dimensionless | fraction converted to electricity | [0, 1). |
| `transmittance_absorptance` | Number | dimensionless | combined glass transmission and cell absorption | [T::MIN_POSITIVE, 1]. |

- **Result:** Temperature in °C.
- **Errors:** An input breaks its stated rule, or a calculated result is not finite. Perl throws an `InvalidInput` error object for a bad input. Its `field` method names the input to correct. Perl throws a `NoValue` error object when the inputs are valid but no finite result exists. See Errors for the full class names.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Solar qw(noct_simple_temperature);

my $result = noct_simple_temperature(800, 20, 45, 0.15, 0.9);
printf "%.6f\n", $result;
```

```text
40.833333
```

- **Method:** Uses the simple NOCT heat balance.

### `generic_linear_temperature`

- **In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating and wind cooling.

- **Call:**

  ```perl
  my $result = generic_linear_temperature( $poa_global, $temp_air, $wind_speed, $u_const, $du_wind, $module_efficiency, $absorptance );
  ```

  `generic_linear_temperature_f32` takes the same arguments, rounds them to single precision and returns single-precision numbers.
- **Inputs:** Perl numbers, in this order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `poa_global` | Number | W/m² | all sunlight on the panel | at least 0. |
| `temp_air` | Number | °C | surrounding air temperature | any finite value. |
| `wind_speed` | Number | m/s | wind speed | at least 0. |
| `u_const` | Number | W/(m²·K) | heat loss without wind | greater than 0. |
| `du_wind` | Number | W/(m²·K) per m/s | added heat loss from wind | at least 0. |
| `module_efficiency` | Number | dimensionless | fraction converted to electricity | [0, 1). |
| `absorptance` | Number | dimensionless | fraction absorbed | [T::MIN_POSITIVE, 1]. |

- **Result:** Temperature in °C.
- **Errors:** An input breaks its stated rule, or a calculated result is not finite. Perl throws an `InvalidInput` error object for a bad input. Its `field` method names the input to correct. Perl throws a `NoValue` error object when the inputs are valid but no finite result exists. See Errors for the full class names.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Solar qw(generic_linear_temperature);

my $result = generic_linear_temperature(800, 20, 2, 25, 6.84, 0.15, 0.9);
printf "%.6f\n", $result;
```

```text
35.511892
```

- **Method:** Uses the linear absorbed-power heat balance.

### `desoto_parameters`

- **In plain words:** Calculates the five circuit values of a solar module at the sunlight and cell temperature you give.

- **Call:**

  ```perl
  my $result = Math::RiceMath::Solar::desoto_parameters( $s, $t_cell, $alpha_sc, $a_ref, $il_ref, $i0_ref, $rsh_ref, $rs, $eg_ref, $deg_dt );
  ```

  `desoto_parameters_f32` takes the same arguments, rounds them to single precision and returns single-precision numbers.
- **Inputs:** Perl numbers, in this order. Use `9**9**9` for an infinite shunt resistance.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | Number | W/m² | effective irradiance, with the air mass modifier | at least 0. |
| `t_cell` | Number | °C | cell temperature | above -273.15. |
| `alpha_sc` | Number | A/K | short-circuit current temperature coefficient. | no limit. |
| `a_ref` | Number | V | ideality factor at 25 °C | greater than 0. |
| `il_ref` | Number | A | photocurrent at 1000 W/m² and 25 °C | at least 0. |
| `i0_ref` | Number | A | saturation current at reference | greater than 0. |
| `rsh_ref` | Number | ohm | shunt resistance at reference | greater than 0, infinite allowed. |
| `rs` | Number | ohm | series resistance | at least 0. |
| `eg_ref` | Number | eV | band gap at 25 °C | greater than 0. |
| `deg_dt` | Number | 1/K | band gap temperature coefficient. | no limit. |

- **Result:** A record with `il` (A), `i0` (A), `a` (V), `rs` (ohm) and `rsh` (ohm; infinite at zero irradiance). A record result is a hash reference with those keys.
- **Errors:** An input breaks its stated rule, or a calculated result is not finite. The photocurrent must not fall below 0. Perl throws an `InvalidInput` error object for a bad input. Its `field` method names the input to correct. Perl throws a `NoValue` error object when the inputs are valid but no finite result exists. See Errors for the full class names.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Solar ();

my $result = Math::RiceMath::Solar::desoto_parameters(1000, 25, 0.003, 1.8, 6, 1e-10, 300, 0.3, 1.121, -0.0002677);
printf "il: %.6f\n", $result->{il};
printf "rsh: %.6f\n", $result->{rsh};
```

```text
il: 6.000000
rsh: 300.000000
```

- **Method:** Uses the De Soto five-parameter equations.

### `current_at_voltage`

- **In plain words:** Calculates the current a solar module gives at a terminal voltage.

- **Call:**

  ```perl
  my $result = Math::RiceMath::Solar::current_at_voltage( $v, $il, $i0, $a, $rs, $rsh );
  ```

  `current_at_voltage_f32` takes the same arguments, rounds them to single precision and returns single-precision numbers.
- **Inputs:** Perl numbers, in this order. Use `9**9**9` for an infinite shunt resistance.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | Number | V | terminal voltage | at least 0. |
| `il` | Number | A | photocurrent | at least 0. |
| `i0` | Number | A | diode saturation current | greater than 0. |
| `a` | Number | V | modified ideality factor | greater than 0. |
| `rs` | Number | ohm | series resistance | at least 0. |
| `rsh` | Number | ohm | shunt resistance | greater than 0, infinite allowed. |

- **Result:** Current in A. A record result is a hash reference with those keys.
- **Errors:** An input breaks its stated rule, or a calculated result is not finite. Perl throws an `InvalidInput` error object for a bad input. Its `field` method names the input to correct. Perl throws a `NoValue` error object when the inputs are valid but no finite result exists. See Errors for the full class names.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Solar ();

my $result = Math::RiceMath::Solar::current_at_voltage(30, 6, 1e-10, 1.8, 0.3, 300);
printf "result: %.6f\n", $result;
```

```text
result: 5.889492
```

- **Method:** Solves `I = IL - I0 (exp((V + I Rs)/a) - 1) - (V + I Rs)/Rsh` by its diode voltage.

### `voltage_at_current`

- **In plain words:** Calculates the voltage a solar module gives at a current.

- **Call:**

  ```perl
  my $result = Math::RiceMath::Solar::voltage_at_current( $i, $il, $i0, $a, $rs, $rsh );
  ```

  `voltage_at_current_f32` takes the same arguments, rounds them to single precision and returns single-precision numbers.
- **Inputs:** Perl numbers, in this order. Use `9**9**9` for an infinite shunt resistance.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `i` | Number | A | current | from 0 to `il`. |
| `il` | Number | A | photocurrent | at least 0. |
| `i0` | Number | A | diode saturation current | greater than 0. |
| `a` | Number | V | modified ideality factor | greater than 0. |
| `rs` | Number | ohm | series resistance | at least 0. |
| `rsh` | Number | ohm | shunt resistance | greater than 0, infinite allowed. |

- **Result:** Voltage in V. A record result is a hash reference with those keys.
- **Errors:** An input breaks its stated rule, or a calculated result is not finite. `i` above `il` is an error. Perl throws an `InvalidInput` error object for a bad input. Its `field` method names the input to correct. Perl throws a `NoValue` error object when the inputs are valid but no finite result exists. See Errors for the full class names.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Solar ();

my $result = Math::RiceMath::Solar::voltage_at_current(3, 6, 1e-10, 1.8, 0.3, 300);
printf "result: %.6f\n", $result;
```

```text
result: 42.435207
```

- **Method:** Solves the circuit equation by its diode voltage.

### `open_circuit_voltage`

- **In plain words:** Calculates the voltage of a solar module with no current.

- **Call:**

  ```perl
  my $result = Math::RiceMath::Solar::open_circuit_voltage( $il, $i0, $a, $rs, $rsh );
  ```

  `open_circuit_voltage_f32` takes the same arguments, rounds them to single precision and returns single-precision numbers.
- **Inputs:** Perl numbers, in this order. Use `9**9**9` for an infinite shunt resistance.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `il` | Number | A | photocurrent | at least 0. |
| `i0` | Number | A | diode saturation current | greater than 0. |
| `a` | Number | V | modified ideality factor | greater than 0. |
| `rs` | Number | ohm | series resistance | at least 0. |
| `rsh` | Number | ohm | shunt resistance | greater than 0, infinite allowed. |

- **Result:** Voltage in V. A record result is a hash reference with those keys.
- **Errors:** An input breaks its stated rule, or a calculated result is not finite. Perl throws an `InvalidInput` error object for a bad input. Its `field` method names the input to correct. Perl throws a `NoValue` error object when the inputs are valid but no finite result exists. See Errors for the full class names.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Solar ();

my $result = Math::RiceMath::Solar::open_circuit_voltage(6, 1e-10, 1.8, 0.3, 300);
printf "result: %.6f\n", $result;
```

```text
result: 44.626510
```

- **Method:** Solves `I = 0` for the diode voltage.

### `short_circuit_current`

- **In plain words:** Calculates the current of a solar module with no voltage.

- **Call:**

  ```perl
  my $result = Math::RiceMath::Solar::short_circuit_current( $il, $i0, $a, $rs, $rsh );
  ```

  `short_circuit_current_f32` takes the same arguments, rounds them to single precision and returns single-precision numbers.
- **Inputs:** Perl numbers, in this order. Use `9**9**9` for an infinite shunt resistance.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `il` | Number | A | photocurrent | at least 0. |
| `i0` | Number | A | diode saturation current | greater than 0. |
| `a` | Number | V | modified ideality factor | greater than 0. |
| `rs` | Number | ohm | series resistance | at least 0. |
| `rsh` | Number | ohm | shunt resistance | greater than 0, infinite allowed. |

- **Result:** Current in A. A record result is a hash reference with those keys.
- **Errors:** An input breaks its stated rule, or a calculated result is not finite. Perl throws an `InvalidInput` error object for a bad input. Its `field` method names the input to correct. Perl throws a `NoValue` error object when the inputs are valid but no finite result exists. See Errors for the full class names.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Solar ();

my $result = Math::RiceMath::Solar::short_circuit_current(6, 1e-10, 1.8, 0.3, 300);
printf "result: %.6f\n", $result;
```

```text
result: 5.994006
```

- **Method:** Solves `V = 0` for the diode voltage.

### `max_power_point`

- **In plain words:** Finds the voltage and current where a solar module gives the most power.

- **Call:**

  ```perl
  my $result = Math::RiceMath::Solar::max_power_point( $il, $i0, $a, $rs, $rsh );
  ```

  `max_power_point_f32` takes the same arguments, rounds them to single precision and returns single-precision numbers.
- **Inputs:** Perl numbers, in this order. Use `9**9**9` for an infinite shunt resistance.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `il` | Number | A | photocurrent | at least 0. |
| `i0` | Number | A | diode saturation current | greater than 0. |
| `a` | Number | V | modified ideality factor | greater than 0. |
| `rs` | Number | ohm | series resistance | at least 0. |
| `rsh` | Number | ohm | shunt resistance | greater than 0, infinite allowed. |

- **Result:** A record with `v_mp` (V), `i_mp` (A), `p_mp` (W), `i_sc` (A), `v_oc` (V) and `fill_factor` (`p_mp / (i_sc v_oc)`, 0 if that product is 0). A record result is a hash reference with those keys.
- **Errors:** An input breaks its stated rule, or a calculated result is not finite. Perl throws an `InvalidInput` error object for a bad input. Its `field` method names the input to correct. Perl throws a `NoValue` error object when the inputs are valid but no finite result exists. See Errors for the full class names.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Solar ();

my $result = Math::RiceMath::Solar::max_power_point(6, 1e-10, 1.8, 0.3, 300);
printf "v_mp: %.6f\n", $result->{v_mp};
printf "i_mp: %.6f\n", $result->{i_mp};
printf "p_mp: %.6f\n", $result->{p_mp};
printf "fill_factor: %.6f\n", $result->{fill_factor};
```

```text
v_mp: 37.447842
i_mp: 5.594075
p_mp: 209.486018
fill_factor: 0.783150
```

- **Method:** Solves `I' V + I V' = 0` with a bracketed Newton step.

## Measured inputs

Plain calls do not change. Every example above still works as it is. This section is for
inputs that you know only with an error bar.

Use the same function name. Pass a record `{ value => ..., std_dev => ... }` for a measured input
and a plain number for an exact input, in the original argument order. The call returns
`value`, `std_dev` and `gradient` (one slope per input, also for an exact input).
A function with several results returns a hash of such records, one for each result name.

The inputs are independent. A plain number, or a record with `std_dev` 0, is exact.
A temperature `std_dev` is a difference in degrees.
The nominal `value` is the same as the plain call.

Here are the two calls side by side:

```perl
use strict;
use warnings;
use Math::RiceMath::Solar ();

# Plain call: one number.
my $plain = Math::RiceMath::Solar::sandia_module_temperature( 800, 25, 2, -3.56, -0.075 );

# Measured call: same name and order. The result is a hash.
my $measured = Math::RiceMath::Solar::sandia_module_temperature(
    { value => 800, std_dev => 8 }, { value => 25, std_dev => 0.5 }, 2, -3.56, -0.075 );
print "$measured->{value} +/- $measured->{std_dev}\n";
print "slope for poa_global: $measured->{gradient}[0]\n";
```

```text
44.5820186173221 +/- 0.536978160927346
slope for poa_global: 0.0244775232716527
```

A `std_dev` that is negative, infinite or NaN fails and the error names `std_dev`.
An object of RiceMath Uncertain is rejected, because converting it would lose its correlations.
The `_f32` calls do not take records.

If two inputs are correlated, the independent result is not right. Use the `gradient` with your
own covariance: the variance is the sum of `g[i] * g[j] * cov(i, j)` over all pairs.

```perl
use strict;
use warnings;
use Math::RiceMath::Solar ();

my $result = Math::RiceMath::Solar::sandia_module_temperature(
    { value => 800, std_dev => 8 }, { value => 25, std_dev => 0.5 }, 2, -3.56, -0.075 );
my @g   = @{ $result->{gradient} };
my @cov = ( [ 64, 1.2 ], [ 1.2, 0.25 ] );    # poa_global and temp_air only
my $variance = 0;
for my $i ( 0 .. 1 ) {
    for my $j ( 0 .. 1 ) {
        $variance += $g[$i] * $g[$j] * $cov[$i][$j];
    }
}
print "correlated std_dev: ", sqrt($variance), "\n";
```

```text
correlated std_dev: 0.589144804920557
```

If an input is within two standard deviations of its valid range or of a nearby seam, the call
still returns the full result and `carp` writes `near_limit` and the input name. At a corner
(a step of at most 0.01 of `std_dev`) the result is `u + s` with a consistent gradient.
At a jump, the affected result is `undef`, and the key `unavailable`
of the returned hash maps the result name to the reason. The other results stay available.
If no result is left, the call throws an error that starts with `unavailable`.
A function with a site (`solar_position`, `sun_rise_transit_set`) takes its fields as numbers or
records inside the site hash.

## Errors

When a call fails, the module throws an error object. Its class is a subclass of `Math::RiceMath::Solar::Error`:

- `Math::RiceMath::Solar::Error::InvalidInput`: an input breaks its rule.
- `Math::RiceMath::Solar::Error::NoValue`: the inputs are valid, but no finite result exists.
- `Math::RiceMath::Solar::Error::NullPointer`, `Panic` and `UnknownError`: faults inside the library. They are rare.
- `Math::RiceMath::Solar::Error::LibraryNotFound`: the shared library is missing. Its message names the default path and the `RICEMATH_SOLAR_LIB` setting.

Each native error object has these methods:

- `status`: the C code. The kind is in the low byte.
- `kind`, `kind_name`: the kind as a number and as text, for example `invalid_input` or `no_value`.
- `field`: the name of the input that failed. For a site, it names the field inside the site.
- `reason`: the cause, in words.
- `position`: the zero-based index of the argument, or `undef`.
- `expected`, `found`, `index`, `expected_value`, `found_value`: details. Each gives `undef` when the library has no such detail.

`LibraryNotFound` has a message but no native details. A wrong count of arguments or a wrong container type can raise an ordinary Perl error with no native details.

To catch an error, use `eval`. Copy `$@` at once. Check the class with `isa`. Throw again any error that you do not expect:

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Solar qw(masking_angle);

my $value = eval { masking_angle( 20, 2, 0.5 ) };
if ( !defined $value ) {
    my $error = $@;
    die $error if !ref $error || !$error->isa('Math::RiceMath::Solar::Error');
    printf "%s, %s\n", $error->kind_name, $error->field;
}
else {
    printf "%.6f\n", $value;
}
```

```text
invalid_input, gcr
```

## Number types

- A number you pass is a Perl number. The module sends it to the library as a double-precision number (64 bits).
- A `_f32` call rounds each input to a single-precision number (32 bits). Its results are single-precision values, shown as Perl numbers.
- A result that has several values is a hash reference. Its keys are the field names that each section gives.
- `backtrack` in `tracker_rotation` is a number: 0 means false and any other value means true.
- A site is a hash reference with six keys: `latitude`, `longitude`, `elevation`, `pressure`, `temperature` and `atmospheric_refraction`. A geocentric value is the hash reference that `spa_geocentric` returns.
- `sapm_iam` takes an array reference of six numbers. `table_iam` takes two array references of the same length.

## Accuracy

The Rust core does all calculations. The Perl results keep the exact bits of the C library results, including the `_f32` calls. A replay test checks this against native results.

The validation report of the core compares 2941 double-precision rows and 1994 single-precision rows with reference values. The references come from independent calculations, for example the mpmath library at 70 digits. The report covers 25 functions. It gives the error of each row as a multiple of the machine epsilon (the size of the smallest relative step of the number type) times the size of the values. The largest such error is 82.17 for double precision and 70.56 for single precision. This is not an error in degrees. It is not one bound for all inputs. Read the [validation report](https://github.com/ricemath/ricemath-solar/blob/main/docs/validation-report.json).

### Missing: bulk call

The bulk call (one call for a whole column) is missing in Perl. Rust, C, Python, R, MATLAB, Go, JavaScript, Java, C# and Fortran have it; read the [guide to bulk data](https://github.com/ricemath/ricemath-solar/blob/main/docs/guide/bulk-data.md).

### Missing: bulk statistics

The statistics of the bulk call (summary, limits, histogram, groups and merge) are missing in Perl. Rust, C, Python, R, MATLAB, Go, JavaScript, Java, C# and Fortran have them; read the [guide to bulk data](https://github.com/ricemath/ricemath-solar/blob/main/docs/guide/bulk-data.md).

## Release notes

Newest first. These notes list only what a Perl user can see.

- **Unreleased:** Perl users can build `Math::RiceMath::Solar` from a checkout. It gives the Sun position, sunrise and sunset, clear-sky, split and combine, sloped panel, light entry loss and panel temperature functions that this page lists.

The full list of changes is in the [CHANGELOG](https://github.com/ricemath/ricemath-solar/blob/main/CHANGELOG.md).

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-solar/issues).

## Technical notes

### Why this route

FFI::Platypus calls the shared C library without a Perl XS extension. The Rust
core performs the calculations; the Perl wrapper supplies positional arguments,
hash-reference results and structured exceptions. This keeps the results equal
in bits to the C library, including the `_f32` calls.

### Setup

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

### Argument and result notes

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
See [C API](https://github.com/ricemath/ricemath-solar/blob/main/docs/c-api.md) and [specs](https://github.com/ricemath/ricemath-solar/blob/main/spec/) for input ranges and coefficient units.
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
| `airmass_kasten1966` / `airmass_kasten1966_f32` | `zenith` | Number |
| `disc_kn` / `disc_kn_f32` | `kt, airmass` | Number |
| `disc` / `disc_f32` | `ghi, zenith, i0_normal, airmass_absolute` | Number |
| `perez_sky_diffuse` / `perez_sky_diffuse_f32` | `surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni, dhi, dni_extra, airmass_absolute` | Number |
| `perez_components` / `perez_components_f32` | `surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni, dhi, dni_extra, airmass_absolute` | Hash reference |

### Errors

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

### Lint and tests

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

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-solar/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-solar/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-solar/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-solar/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-solar/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-solar/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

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


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-solar/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-solar/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
