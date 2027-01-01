# ricemath-solar, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-solar/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-solar/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-solar/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-solar/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-solar/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-solar/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-solar/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-solar/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-solar/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-solar/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-solar/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-solar/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-solar/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-solar/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-solar/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-solar/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-solar/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-solar/blob/main/vb/README.md)

This library helps you estimate sunlight on a solar panel.
It tells you where the Sun will be for a place and time.
It estimates how much sunlight reaches the panel.
It also estimates how hot the panel will get.
Engineers and programmers can use these results to plan a solar energy system.
For example, you can compare a flat panel with one that slopes toward the south.

The C library is a thin layer over the Rust crate `ricemath-solar`. It has no formula of its own.
Each result has the same bits as the Rust result. The header `ricemath_solar.h` also works in C++.

The optional header `ricemath_solar_uncertain.h` includes the plain header, which stays unchanged.
It adds the types `rm_measured`, `rm_measured_out` and their `_f32` forms, measured forms of each
structure of real numbers, and `rm_solar_note_text(note)`, which returns static text.
Always inspect `note` after a call that returns 0. Note 0 means nothing to report. Otherwise
`note` is kind + 256 * (input position + 1): kind 1 is near_limit, kind 2 is unavailable
(`value` and `std_dev` are NaN). Kind alone is a seam with no named input.
A call with a note returns status 0. No status number and no error number changes.

## Install

Install a prebuilt archive from GitHub Releases, or build the C library from a checkout.

You need:

- a Rust toolchain, version 1.85 or newer (`cargo`);
- a C compiler for C99 (for example `cc`);
- a Linux computer. The library is built and tested on Linux.

Build the library:

```sh
cargo build --release -p ricemath-solar-capi
```

This makes a static library (`target/release/libricemath_solar_capi.a`) and a shared library
(`target/release/libricemath_solar_capi.so`). The header is `capi/include/ricemath_solar.h`.

Link the static library:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_solar_capi.a -ldl -lpthread -lm
```

Link the shared library. Set `LD_LIBRARY_PATH` to run the program:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_solar_capi -lm
LD_LIBRARY_PATH=target/release ./a.out
```

The shared library names itself by its file name (SONAME `libricemath_solar_capi.so` on Linux, install name `@rpath/libricemath_solar_capi.dylib` on macOS). A program finds it through the rpath it was linked with or a standard folder, not through the build folder.

Include line in your code:

```c
#include "ricemath_solar.h"
```

## Prebuilt archives

Get the archives from [GitHub Releases](https://github.com/ricemath/ricemath-solar/releases).
The file name is `ricemath-solar-capi-<version>-<target>.tar.gz`.
Windows uses `ricemath-solar-capi-<version>-<target>.zip`.

Use the normal archive unless you need a processor level. It is the recommended one and runs on every
processor of its target. Select the target for your system:

| Target | System | Libraries |
|---|---|---|
| `x86_64-unknown-linux-gnu` | Linux, x86-64, glibc | `.so` and `.a` |
| `aarch64-unknown-linux-gnu` | Linux, ARM64, glibc | `.so` and `.a` |
| `x86_64-apple-darwin` | macOS, Intel | `.dylib` and `.a` |
| `aarch64-apple-darwin` | macOS, Apple silicon | `.dylib` and `.a` |
| `x86_64-pc-windows-msvc` | Windows, x86-64, MSVC | `.dll`, `.dll.lib`, and `.lib` if built |
| `aarch64-pc-windows-msvc` | Windows, ARM64, MSVC | `.dll`, `.dll.lib`, and `.lib` if built |

The archives for a fixed processor level are named `ricemath-solar-capi-<version>-<target>-<level>`.
They have the same files as the normal archive. They give the same result bits.

| Archive | Level | Use |
|---|---|---|
| `ricemath-solar-capi-<version>-<target>` | baseline | Normal and recommended. |
| `ricemath-solar-capi-<version>-x86_64-unknown-linux-gnu-x86-64-v3` | x86-64-v3 | Linux, processor with AVX2. |
| `ricemath-solar-capi-<version>-x86_64-unknown-linux-gnu-x86-64-v4` | x86-64-v4 | Linux, processor with AVX-512. |
| `ricemath-solar-capi-<version>-x86_64-pc-windows-msvc-x86-64-v3` | x86-64-v3 | Windows, processor with AVX2. |
| `ricemath-solar-capi-<version>-x86_64-pc-windows-msvc-x86-64-v4` | x86-64-v4 | Windows, processor with AVX-512. |

To see the level of a Linux processor, run `/lib64/ld-linux-x86-64.so.2 --help`.
The list at the end shows `x86-64-v3 (supported, searched)` and `x86-64-v4 (supported, searched)` for the levels it has.
A program stops on a processor below the level of its archive.
If the release text says `built and not run` for a level, the archive was built but not run on a runner.

Each archive has one folder named `ricemath-solar-capi-<version>-<target>`.
It contains `include/ricemath_solar.h`, `include/ricemath_solar_bulk.h`, `include/ricemath_solar_uncertain.h` and a `lib/` folder.
The `include/` folder holds every public header of the library.
It also contains `LICENSE-MIT`, `LICENSE-APACHE`, and `NOTICE`.
On Windows, `.dll.lib` is the import library for the DLL.
The separate `.lib` file is the static library.
Use the header and libraries from the same archive.
Use a C99 compiler to build your program.

Download `SHA256SUMS.txt` and the archives to the same folder.
Run this command with GNU coreutils:

```sh
sha256sum -c SHA256SUMS.txt
```

Each archive must show `OK`.
The command reports missing files if you download only some archives.
Use `sha256sum --ignore-missing -c SHA256SUMS.txt` to check that subset.
A checksum checks the file contents.
It does not verify the source of the download.

A `v<version>` or `c-v<version>` tag builds and attaches these files.
The tag version must match both Rust package versions.
A manual workflow run builds workflow artifacts only.
It does not attach files to a release.

## Quick start

A program that gets a result. It finds the Sun position for a place in Colorado at one moment:

```c
#include <stdio.h>
#include "ricemath_solar.h"

int main(void) {
    rm_solar_site site = {39.742476, -105.1786, 1830.14, 820, 11, 0.5667};
    rm_solar_topocentric pos = {0};
    double jd = 0;
    int32_t code = rm_solar_julian_day(2003, 10, 17 + 70230 / 86400.0, &jd, NULL);
    if (code != 0) { return 1; }
    code = rm_solar_solar_position(jd, 67, &site, &pos, NULL);
    if (code != 0) { return 1; }
    printf("zenith %.9g azimuth %.9g\n", pos.zenith, pos.azimuth);
    return 0;
}
```

Output:

```text
zenith 50.111622 azimuth 194.340241
```

A program that shows an error. A zenith angle above 90 degrees has no air mass, so the call fails:

```c
#include <stdio.h>
#include "ricemath_solar.h"

int main(void) {
    rm_solar_error_detail detail = {0};
    double mass = 0;
    int32_t code = rm_solar_relative_air_mass(90.5, &mass, &detail);
    if (code != 0) {
        printf("code %d kind %s field %s reason %s\n", (int)code,
               rm_solar_error_kind_name(code), detail.field, detail.reason);
        return 1;
    }
    printf("air mass %.9g\n", mass);
    return 0;
}
```

Output:

```text
code 2 kind no_value field  reason the zenith angle is above 90 degrees
```

The program `capi/examples/example.c` shows more calls. Build it with the static and the shared
library; its output is the block below.

<!-- expected output of capi/examples/example.c -->
```text
julian_day 2452930.3128472222
zenith 50.111622024037 azimuth 194.34024051024
extraterrestrial_irradiance 1408.7030500000001
ineichen_perez ghi 766.47585039745752 dni 873.97770160075299 dhi 96.970088676304385
erbs_f32 ghi 500 dni 192.588348 dhi 352.46875
relative_air_mass(90.5): code 2 kind no_value reason the zenith angle is above 90 degrees
version 0.1.2
```

## Functions

How to read the names:

- `rm_solar_<function>` is the `double` function.
- Where the Rust function works with `float` too, there is also `rm_solar_<function>_f32`.
  It has the same arguments with `float`. Its section says so.
- Arguments come in the order of the Rust function. After them come `out` and `detail`.
- Every function returns an `int32_t` code. Zero is success. See [Errors](#errors).
- A pointer argument can be null only where this page says so. `detail` can always be null.
- You own all memory. The library allocates nothing. `out` must point to your own storage.
- Angles are in degrees, irradiance in W/m^2, and temperature in degrees Celsius.
  A pressure is in millibar for `rm_solar_site` and in Pa for `absolute_air_mass`.

The batch functions are in the Rust library only.

Not in this language: from_f64, to_f64, abs, min, max, floor, sqrt, powf, exp, exp_m1, ln, ln_1p, sin, cos, tan, asin, acos, atan, atan2, radians, degrees, is_nan, is_finite, faiman_temperature_batch, pvsyst_temperature_batch, ross_temperature_batch

Index of the functions:

| Function | Rust module | Result type |
|---|---|---|
| [`julian_day`](#julian_day) | time | `double` |
| [`unix_to_julian_day`](#unix_to_julian_day) | time | `double` |
| [`spa_geocentric`](#spa_geocentric) | spa_geocentric | `rm_solar_geocentric` |
| [`spa_topocentric`](#spa_topocentric) | spa_topocentric | `rm_solar_topocentric` |
| [`solar_position`](#solar_position) | position | `rm_solar_topocentric` |
| [`sun_rise_transit_set`](#sun_rise_transit_set) | position | `rm_solar_sun_times` |
| [`hour_angle`](#hour_angle) | position | `double` |
| [`analytic_sun_position`](#analytic_sun_position) | position | `rm_solar_analytic_position` |
| [`sunset_hour_angle`](#sunset_hour_angle) | position | `double` |
| [`daily_extraterrestrial_horizontal`](#daily_extraterrestrial_horizontal) | position | `double` |
| [`cos_angle_of_incidence`](#cos_angle_of_incidence) | geometry | `double` |
| [`relative_air_mass`](#relative_air_mass) | geometry | `double` |
| [`absolute_air_mass`](#absolute_air_mass) | geometry | `double` |
| [`extraterrestrial_irradiance`](#extraterrestrial_irradiance) | geometry | `double` |
| [`tracker_ideal_rotation`](#tracker_ideal_rotation) | geometry | `double` |
| [`tracker_rotation`](#tracker_rotation) | geometry | `double` |
| [`tracker_surface`](#tracker_surface) | geometry | `rm_solar_surface_orientation` |
| [`profile_angle`](#profile_angle) | geometry | `double` |
| [`masking_angle`](#masking_angle) | geometry | `double` |
| [`row_shaded_fraction`](#row_shaded_fraction) | geometry | `double` |
| [`masked_sky_view_factor`](#masked_sky_view_factor) | geometry | `double` |
| [`haurwitz_ghi`](#haurwitz_ghi) | clearsky | `double` |
| [`ineichen_perez`](#ineichen_perez) | clearsky | `rm_solar_components` |
| [`clearness_index`](#clearness_index) | decomposition | `double` |
| [`erbs_diffuse_fraction`](#erbs_diffuse_fraction) | decomposition | `double` |
| [`erbs`](#erbs) | decomposition | `rm_solar_components` |
| [`boland_diffuse_fraction`](#boland_diffuse_fraction) | decomposition | `double` |
| [`boland`](#boland) | decomposition | `rm_solar_components` |
| [`orgill_hollands_diffuse_fraction`](#orgill_hollands_diffuse_fraction) | decomposition | `double` |
| [`orgill_hollands`](#orgill_hollands) | decomposition | `rm_solar_components` |
| [`closure_dni`](#closure_dni) | decomposition | `double` |
| [`closure_ghi`](#closure_ghi) | decomposition | `double` |
| [`closure_dhi`](#closure_dhi) | decomposition | `double` |
| [`clearsky_index`](#clearsky_index) | decomposition | `double` |
| [`isotropic_sky_diffuse`](#isotropic_sky_diffuse) | transposition | `double` |
| [`ground_diffuse`](#ground_diffuse) | transposition | `double` |
| [`beam_component`](#beam_component) | transposition | `double` |
| [`hay_davies_sky_diffuse`](#hay_davies_sky_diffuse) | transposition | `double` |
| [`reindl_sky_diffuse`](#reindl_sky_diffuse) | transposition | `double` |
| [`perez_sky_diffuse`](#perez_sky_diffuse) | transposition | `double` |
| [`perez_components`](#perez_components) | transposition | `rm_solar_perez_parts` |
| [`klucher_sky_diffuse`](#klucher_sky_diffuse) | transposition | `double` |
| [`king_sky_diffuse`](#king_sky_diffuse) | transposition | `double` |
| [`ashrae_iam`](#ashrae_iam) | iam | `double` |
| [`martin_ruiz_iam`](#martin_ruiz_iam) | iam | `double` |
| [`physical_iam`](#physical_iam) | iam | `double` |
| [`schlick_iam`](#schlick_iam) | iam | `double` |
| [`sapm_iam`](#sapm_iam) | iam | `double` |
| [`table_iam`](#table_iam) | iam | `double` |
| [`sandia_module_temperature`](#sandia_module_temperature) | cell_temperature | `double` |
| [`sandia_cell_temperature`](#sandia_cell_temperature) | cell_temperature | `double` |
| [`delta_t`](#delta_t) | delta_t | `double` |
| [`faiman_temperature`](#faiman_temperature) | cell_temperature | `double` |
| [`pvsyst_temperature`](#pvsyst_temperature) | cell_temperature | `double` |
| [`ross_temperature`](#ross_temperature) | cell_temperature | `double` |
| [`noct_simple_temperature`](#noct_simple_temperature) | cell_temperature | `double` |
| [`generic_linear_temperature`](#generic_linear_temperature) | cell_temperature | `double` |

Helpers (no `out` and no `detail`):

- `int32_t rm_solar_error_kind(int32_t code);` gives the kind of a code (0 to 5).
- `const char *rm_solar_error_kind_name(int32_t code);` gives the name of the kind. The string is static.
- `const char *rm_solar_version(void);` gives the version of the library. The string is static.

### `julian_day`

- **In plain words:** Turns a calendar date into a continuous day count. Use it to supply a time to a Sun position calculation.

- **Call:**

  ```c
  int32_t rm_solar_julian_day(int32_t year, uint32_t month, double day, double *out, rm_solar_error_detail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `year` | `int32_t` | year number | calendar year | integer [-2000, 6000] |
  | `month` | `uint32_t` | month number | January is 1 | integer [1, 12] |
  | `day` | `double` | days | day of month with a fraction for time | [1, 32) |

- **Result:** `double`, written to `out`. Julian day in days. Year 0 means 1 BCE. Days after the end of a month roll into the next month.
- **Errors:** the function returns a non-zero code.
  - Cause: an input breaks its stated rule, or a calculated result is not finite. The code has kind 1 (`invalid_input`) or 2 (`no_value`).
  - Cause: a required pointer (`out`) is null. The code has kind 3 (`null_pointer`).
  - Correct: read `detail->field` and `detail->reason`, then change that input to be inside the limits of the Inputs table. `out` is not written on an error.
- **Example:** the block is the body of `main`. Add `#include <stdio.h>` and `#include "ricemath_solar.h"` before it.

```c
double result = 0;
int32_t code = rm_solar_julian_day(2003, 10, 17.5, &result, NULL);
printf("code %d result %.12g\n", (int)code, result);
```

```text
code 0 result 2452930
```

- **Method:** Uses the Julian calendar before 1582-10-15 and the Gregorian calendar from that date.

### `unix_to_julian_day`

- **In plain words:** Turns a computer time stamp into a continuous day count. Use it when your time is in seconds since 1970.

- **Call:**

  ```c
  int32_t rm_solar_unix_to_julian_day(double seconds, double *out, rm_solar_error_detail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `seconds` | `double` | seconds since 1970-01-01 00:00 UTC | any finite value | leap seconds are not counted |

- **Result:** `double`, written to `out`. Julian day in days.
- **Errors:** the function returns a non-zero code.
  - Cause: an input breaks its stated rule, or a calculated result is not finite. The code has kind 1 (`invalid_input`) or 2 (`no_value`).
  - Cause: a required pointer (`out`) is null. The code has kind 3 (`null_pointer`).
  - Correct: read `detail->field` and `detail->reason`, then change that input to be inside the limits of the Inputs table. `out` is not written on an error.
- **Example:** the block is the body of `main`. Add `#include <stdio.h>` and `#include "ricemath_solar.h"` before it.

```c
double result = 0;
int32_t code = rm_solar_unix_to_julian_day(1066347000, &result, NULL);
printf("code %d result %.12g\n", (int)code, result);
```

```text
code 0 result 2452929.47917
```

- **Method:** Converts Unix seconds to days and adds the epoch offset.

### `spa_geocentric`

- **In plain words:** Finds the Sun position as seen from the centre of Earth. Calculate it once when several sites need the position at the same time.

- **Call:**

  ```c
  int32_t rm_solar_spa_geocentric(double jd, double delta_t, rm_solar_geocentric *out, rm_solar_error_detail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `jd` | `double` | UT days | Julian day | [990557.5, 3912880.5] |
  | `delta_t` | `double` | seconds | TT minus UT | [-8000, 8000] |

- **Result:** `rm_solar_geocentric`, written to `out`. `Geocentric`: heliocentric_longitude, heliocentric_latitude, nutation_longitude, nutation_obliquity, true_obliquity, apparent_longitude, apparent_sidereal_time, right_ascension and declination in degrees; radius_vector in AU; equation_of_time in minutes. Fields: `heliocentric_longitude`, `heliocentric_latitude`, `radius_vector`, `nutation_longitude`, `nutation_obliquity`, `true_obliquity`, `apparent_longitude`, `apparent_sidereal_time`, `right_ascension`, `declination`, `equation_of_time`.
- **Errors:** the function returns a non-zero code.
  - Cause: an input breaks its stated rule, or a calculated result is not finite. The code has kind 1 (`invalid_input`) or 2 (`no_value`).
  - Cause: a required pointer (`out`) is null. The code has kind 3 (`null_pointer`).
  - Correct: read `detail->field` and `detail->reason`, then change that input to be inside the limits of the Inputs table. `out` is not written on an error.
- **Example:** the block is the body of `main`. Add `#include <stdio.h>` and `#include "ricemath_solar.h"` before it.

```c
rm_solar_geocentric result = {0};
int32_t code = rm_solar_spa_geocentric(2452930.3128472222, 67, &result, NULL);
printf("code %d heliocentric_longitude %.12g heliocentric_latitude %.12g radius_vector %.12g nutation_longitude %.12g nutation_obliquity %.12g true_obliquity %.12g apparent_longitude %.12g apparent_sidereal_time %.12g right_ascension %.12g declination %.12g equation_of_time %.12g\n", (int)code, result.heliocentric_longitude, result.heliocentric_latitude, result.radius_vector, result.nutation_longitude, result.nutation_obliquity, result.true_obliquity, result.apparent_longitude, result.apparent_sidereal_time, result.right_ascension, result.declination, result.equation_of_time);
```

```text
code 0 heliocentric_longitude 24.0182616917 heliocentric_latitude -0.0001011219248 radius_vector 0.996542297354 nutation_longitude -0.00399840430333 nutation_obliquity 0.00166656817725 true_obliquity 23.4404645196 apparent_longitude 204.008551928 apparent_sidereal_time 318.511909841 right_ascension 202.227407827 declination -9.31434009085 equation_of_time 14.6415107708
```

- **Method:** Uses the geocentric part of the Reda and Andreas solar position algorithm.

### `spa_topocentric`

- **In plain words:** Finds where the Sun appears in the sky at your site. Use it after you calculate the position from the centre of Earth.

- **Call:**

  ```c
  int32_t rm_solar_spa_topocentric(const rm_solar_geocentric *geocentric, const rm_solar_site *site, rm_solar_topocentric *out, rm_solar_error_detail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `geocentric` | `const rm_solar_geocentric *` | see Structs | the result of `rm_solar_spa_geocentric` | must come from that call |
  | `site` | `const rm_solar_site *` | see Structs | the observer location and air conditions | each field as in the table of `rm_solar_site` |

- **Result:** `rm_solar_topocentric`, written to `out`. `Topocentric`: hour_angle, right_ascension, declination, elevation_uncorrected, elevation, zenith and azimuth in degrees; azimuth runs eastward from north. Fields: `hour_angle`, `right_ascension`, `declination`, `elevation_uncorrected`, `elevation`, `zenith`, `azimuth`.
- **Errors:** the function returns a non-zero code.
  - Cause: an input breaks its stated rule, or a calculated result is not finite. The code has kind 1 (`invalid_input`) or 2 (`no_value`).
  - Cause: a required pointer (`geocentric`, `site`, `out`) is null. The code has kind 3 (`null_pointer`).
  - Correct: read `detail->field` and `detail->reason`, then change that input to be inside the limits of the Inputs table. `out` is not written on an error.
- **Example:** the block is the body of `main`. Add `#include <stdio.h>` and `#include "ricemath_solar.h"` before it.

```c
rm_solar_site site = {39.742476, -105.1786, 1830.14, 820, 11, 0.5667};
rm_solar_geocentric geo = {0};
rm_solar_topocentric result = {0};
int32_t code = rm_solar_spa_geocentric(2452930.3128472222, 67, &geo, NULL);
if (code == 0) { code = rm_solar_spa_topocentric(&geo, &site, &result, NULL); }
printf("code %d hour_angle %.12g right_ascension %.12g declination %.12g elevation_uncorrected %.12g elevation %.12g zenith %.12g azimuth %.12g\n", (int)code, result.hour_angle, result.right_ascension, result.declination, result.elevation_uncorrected, result.elevation, result.zenith, result.azimuth);
```

```text
code 0 hour_angle 11.1062705489 right_ascension 202.227039292 declination -9.31617869971 elevation_uncorrected 39.8720459038 elevation 39.888377976 zenith 50.111622024 azimuth 194.34024051
```

- **Method:** Applies SPA parallax and air refraction corrections.

### `solar_position`

- **In plain words:** Finds where the Sun appears in the sky at a place and time. Use it to choose the direction of a panel.

- **Call:**

  ```c
  int32_t rm_solar_solar_position(double jd, double delta_t, const rm_solar_site *site, rm_solar_topocentric *out, rm_solar_error_detail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `jd` | `double` | UT days | Julian day | [990557.5, 3912880.5] |
  | `delta_t` | `double` | seconds | TT minus UT | [-8000, 8000] |
  | `site` | `const rm_solar_site *` | see Structs | the observer location and air conditions | each field as in the table of `rm_solar_site` |

- **Result:** `rm_solar_topocentric`, written to `out`. `Topocentric`: hour_angle, right_ascension, declination, elevation_uncorrected, elevation, zenith and azimuth in degrees. Fields: `hour_angle`, `right_ascension`, `declination`, `elevation_uncorrected`, `elevation`, `zenith`, `azimuth`.
- **Errors:** the function returns a non-zero code.
  - Cause: an input breaks its stated rule, or a calculated result is not finite. The code has kind 1 (`invalid_input`) or 2 (`no_value`).
  - Cause: a required pointer (`site`, `out`) is null. The code has kind 3 (`null_pointer`).
  - Correct: read `detail->field` and `detail->reason`, then change that input to be inside the limits of the Inputs table. `out` is not written on an error.
- **Example:** the block is the body of `main`. Add `#include <stdio.h>` and `#include "ricemath_solar.h"` before it.

```c
rm_solar_site site = {39.742476, -105.1786, 1830.14, 820, 11, 0.5667};
rm_solar_topocentric result = {0};
int32_t code = rm_solar_solar_position(2452930.3128472222, 67, &site, &result, NULL);
printf("code %d hour_angle %.12g right_ascension %.12g declination %.12g elevation_uncorrected %.12g elevation %.12g zenith %.12g azimuth %.12g\n", (int)code, result.hour_angle, result.right_ascension, result.declination, result.elevation_uncorrected, result.elevation, result.zenith, result.azimuth);
```

```text
code 0 hour_angle 11.1062705489 right_ascension 202.227039292 declination -9.31617869971 elevation_uncorrected 39.8720459038 elevation 39.888377976 zenith 50.111622024 azimuth 194.34024051
```

- **Method:** Runs both parts of the Reda and Andreas solar position algorithm.

### `sun_rise_transit_set`

- **In plain words:** Estimates sunrise, local solar noon and sunset for one day. Use it to find the hours with daylight.

- **Call:**

  ```c
  int32_t rm_solar_sun_rise_transit_set(double jd_0h_ut, double delta_t, const rm_solar_site *site, rm_solar_sun_times *out, rm_solar_error_detail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `jd_0h_ut` | `double` | UT days | Julian day at midnight, ending in .5 | [990557.5, 3912880.5], with both neighbouring days in that range |
  | `delta_t` | `double` | seconds | TT minus UT | [-8000, 8000] |
  | `site` | `const rm_solar_site *` | see Structs | the observer location and air conditions | each field as in the table of `rm_solar_site` |

- **Result:** `rm_solar_sun_times`, written to `out`. `SunTimes`: sunrise, transit and sunset as UT day fractions relative to the supplied midnight; corrections may move events outside [0, 1), and events can cross midnight. Fields: `transit`, `sunrise`, `sunset`.
- **Errors:** the function returns a non-zero code.
  - Cause: an input breaks its stated rule, a neighbouring day is outside the SPA range, no sunrise or sunset crossing exists (including polar day, polar night or tangency), or a result is not finite. The code has kind 1 (`invalid_input`) or 2 (`no_value`).
  - Cause: a required pointer (`site`, `out`) is null. The code has kind 3 (`null_pointer`).
  - Correct: read `detail->field` and `detail->reason`, then change that input to be inside the limits of the Inputs table. `out` is not written on an error.
- **Example:** the block is the body of `main`. Add `#include <stdio.h>` and `#include "ricemath_solar.h"` before it.

```c
rm_solar_site site = {39.742476, -105.1786, 1830.14, 820, 11, 0.5667};
rm_solar_sun_times result = {0};
int32_t code = rm_solar_sun_rise_transit_set(2452929.5, 67, &site, &result, NULL);
printf("code %d transit %.12g sunrise %.12g sunset %.12g\n", (int)code, result.transit, result.sunrise, result.sunset);
```

```text
code 0 transit 0.782001876226 sunrise 0.55050303346 sunset 0.014110847366
```

- **Method:** Interpolates three SPA days and applies one event correction at a fixed -0.8333 degree horizon.

### `hour_angle`

- **In plain words:** Tells you how far the Sun is from local solar noon. Use it before a simple Sun direction calculation.

- **Call:**

  ```c
  int32_t rm_solar_hour_angle(double hours_ut, double longitude, double equation_of_time, double *out, rm_solar_error_detail *detail);
  ```

- **Single precision:** `rm_solar_hour_angle_f32` has the same arguments, with `float` in place of `double`. Only the number type changes.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `hours_ut` | `double` | see meaning | UT hours since midnight; [0, 24]. | see meaning |
  | `longitude` | `double` | degrees east | site longitude | [-180, 180] |
  | `equation_of_time` | `double` | minutes | apparent minus mean solar time | [-30, 30] |

- **Result:** `double`, written to `out`. Hour angle in degrees, [-180, 180).
- **Errors:** the function returns a non-zero code.
  - Cause: an input breaks its stated rule, or a calculated result is not finite. The code has kind 1 (`invalid_input`) or 2 (`no_value`).
  - Cause: a required pointer (`out`) is null. The code has kind 3 (`null_pointer`).
  - Correct: read `detail->field` and `detail->reason`, then change that input to be inside the limits of the Inputs table. `out` is not written on an error.
- **Example:** the block is the body of `main`. Add `#include <stdio.h>` and `#include "ricemath_solar.h"` before it.

```c
double result = 0;
int32_t code = rm_solar_hour_angle(12, -105.1786, 14.5, &result, NULL);
printf("code %d result %.12g\n", (int)code, result);
```

```text
code 0 result -101.5536
```

- **Method:** Adjusts UT for longitude and the equation of time.

### `analytic_sun_position`

- **In plain words:** Finds a simple Sun direction from its seasonal position and time of day. Use it when you do not need air bending or observer-distance corrections.

- **Call:**

  ```c
  int32_t rm_solar_analytic_sun_position(double latitude, double declination, double hour_angle, rm_solar_analytic_position *out, rm_solar_error_detail *detail);
  ```

- **Single precision:** `rm_solar_analytic_sun_position_f32` has the same arguments, with `float` in place of `double` and the `_f32` struct type for the result. Only the number type changes.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `latitude` | `double` | degrees north | site latitude | [-90, 90] |
  | `declination` | `double` | degrees | Sun angle north of the equator | [-24, 24] |
  | `hour_angle` | `double` | degrees | Sun angle relative to local noon | [-180, 180] |

- **Result:** `rm_solar_analytic_position`, written to `out`. Pair (zenith, azimuth) in degrees; azimuth [0, 360), using the SPA direction convention at straight up or straight down. Fields: `zenith`, `azimuth`.
- **Errors:** the function returns a non-zero code.
  - Cause: an input breaks its stated rule, or a calculated result is not finite. The code has kind 1 (`invalid_input`) or 2 (`no_value`).
  - Cause: a required pointer (`out`) is null. The code has kind 3 (`null_pointer`).
  - Correct: read `detail->field` and `detail->reason`, then change that input to be inside the limits of the Inputs table. `out` is not written on an error.
- **Example:** the block is the body of `main`. Add `#include <stdio.h>` and `#include "ricemath_solar.h"` before it.

```c
rm_solar_analytic_position result = {0};
int32_t code = rm_solar_analytic_sun_position(40, -10, 15, &result, NULL);
printf("code %d zenith %.12g azimuth %.12g\n", (int)code, result.zenith, result.azimuth);
```

```text
code 0 zenith 51.8966539095 azimuth 198.899747141
```

- **Method:** Rotates equatorial coordinates into the local sky.

### `sunset_hour_angle`

- **In plain words:** Finds how far after solar noon sunset occurs. Use it to estimate day length without air bending.

- **Call:**

  ```c
  int32_t rm_solar_sunset_hour_angle(double latitude, double declination, double *out, rm_solar_error_detail *detail);
  ```

- **Single precision:** `rm_solar_sunset_hour_angle_f32` has the same arguments, with `float` in place of `double`. Only the number type changes.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `latitude` | `double` | degrees north | site latitude | [-90, 90] |
  | `declination` | `double` | degrees | Sun angle north of the equator | [-24, 24] |

- **Result:** `double`, written to `out`. Sunset hour angle in degrees; 180 for polar day and 0 for polar night.
- **Errors:** the function returns a non-zero code.
  - Cause: an input breaks its stated rule, or a calculated result is not finite. The code has kind 1 (`invalid_input`) or 2 (`no_value`).
  - Cause: a required pointer (`out`) is null. The code has kind 3 (`null_pointer`).
  - Correct: read `detail->field` and `detail->reason`, then change that input to be inside the limits of the Inputs table. `out` is not written on an error.
- **Example:** the block is the body of `main`. Add `#include <stdio.h>` and `#include "ricemath_solar.h"` before it.

```c
double result = 0;
int32_t code = rm_solar_sunset_hour_angle(40, 10, &result, NULL);
printf("code %d result %.12g\n", (int)code, result);
```

```text
code 0 result 98.5084867634
```

- **Method:** Uses the geometric horizon with polar limits.

### `daily_extraterrestrial_horizontal`

- **In plain words:** Estimates the sunlight energy for a whole day before air weakens it. Use it as a reference for daily sunlight on level ground.

- **Call:**

  ```c
  int32_t rm_solar_daily_extraterrestrial_horizontal(double latitude, double declination, double dni_extra, double *out, rm_solar_error_detail *detail);
  ```

- **Single precision:** `rm_solar_daily_extraterrestrial_horizontal_f32` has the same arguments, with `float` in place of `double`. Only the number type changes.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `latitude` | `double` | degrees north | site latitude | [-90, 90] |
  | `declination` | `double` | degrees | Sun angle north of the equator | [-24, 24] |
  | `dni_extra` | `double` | W/m² | sunlight outside the atmosphere, held constant for the day | at least 0 |

- **Result:** `double`, written to `out`. Daily horizontal irradiation in Wh/m².
- **Errors:** the function returns a non-zero code.
  - Cause: an input breaks its stated rule, or a calculated result is not finite. The code has kind 1 (`invalid_input`) or 2 (`no_value`).
  - Cause: a required pointer (`out`) is null. The code has kind 3 (`null_pointer`).
  - Correct: read `detail->field` and `detail->reason`, then change that input to be inside the limits of the Inputs table. `out` is not written on an error.
- **Example:** the block is the body of `main`. Add `#include <stdio.h>` and `#include "ricemath_solar.h"` before it.

```c
double result = 0;
int32_t code = rm_solar_daily_extraterrestrial_horizontal(40, 10, 1367, &result, NULL);
printf("code %d result %.12g\n", (int)code, result);
```

```text
code 0 result 9795.73772597
```

- **Method:** Integrates geometric sunlight from sunrise to sunset.

### `cos_angle_of_incidence`

- **In plain words:** Tells you how directly sunlight strikes a surface. Use it to compare panel directions.

- **Call:**

  ```c
  int32_t rm_solar_cos_angle_of_incidence(double surface_tilt, double surface_azimuth, double solar_zenith, double solar_azimuth, double *out, rm_solar_error_detail *detail);
  ```

- **Single precision:** `rm_solar_cos_angle_of_incidence_f32` has the same arguments, with `float` in place of `double`. Only the number type changes.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `surface_tilt` | `double` | degrees | surface slope | [0, 180] |
  | `surface_azimuth` | `double` | degrees eastward from north | surface direction | [-360, 360] |
  | `solar_zenith` | `double` | degrees from vertical | Sun position | [0, 180] |
  | `solar_azimuth` | `double` | degrees eastward from north | Sun direction | [-360, 360] |

- **Result:** `double`, written to `out`. Dimensionless cosine in [-1, 1]; negative means the Sun is behind the surface.
- **Errors:** the function returns a non-zero code.
  - Cause: an input breaks its stated rule, or a calculated result is not finite. The code has kind 1 (`invalid_input`) or 2 (`no_value`).
  - Cause: a required pointer (`out`) is null. The code has kind 3 (`null_pointer`).
  - Correct: read `detail->field` and `detail->reason`, then change that input to be inside the limits of the Inputs table. `out` is not written on an error.
- **Example:** the block is the body of `main`. Add `#include <stdio.h>` and `#include "ricemath_solar.h"` before it.

```c
double result = 0;
int32_t code = rm_solar_cos_angle_of_incidence(30, 180, 40, 170, &result, NULL);
printf("code %d result %.12g\n", (int)code, result);
```

```text
code 0 result 0.979925058949
```

- **Method:** Takes the dot product of the Sun direction and the surface normal.

### `relative_air_mass`

- **In plain words:** Estimates how much air sunlight passes through. Use it to estimate how strongly the air weakens sunlight.

- **Call:**

  ```c
  int32_t rm_solar_relative_air_mass(double zenith, double *out, rm_solar_error_detail *detail);
  ```

- **Single precision:** `rm_solar_relative_air_mass_f32` has the same arguments, with `float` in place of `double`. Only the number type changes.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `zenith` | `double` | degrees from vertical | Sun position | [0, 180] |

- **Result:** `double`, written to `out`. Relative air mass, dimensionless.
- **Errors:** the function returns a non-zero code.
  - Cause: zenith is not finite or outside [0, 180], or the Sun is below the horizon (zenith greater than 90 degrees). The code has kind 1 (`invalid_input`) or 2 (`no_value`).
  - Cause: a required pointer (`out`) is null. The code has kind 3 (`null_pointer`).
  - Correct: read `detail->field` and `detail->reason`, then change that input to be inside the limits of the Inputs table. `out` is not written on an error.
- **Example:** the block is the body of `main`. Add `#include <stdio.h>` and `#include "ricemath_solar.h"` before it.

```c
double result = 0;
int32_t code = rm_solar_relative_air_mass(60, &result, NULL);
printf("code %d result %.12g\n", (int)code, result);
```

```text
code 0 result 1.99429285253
```

- **Method:** Uses the Kasten and Young model.

### `absolute_air_mass`

- **In plain words:** Adjusts the sunlight path through air for local pressure. Use it at a site above or below sea level.

- **Call:**

  ```c
  int32_t rm_solar_absolute_air_mass(double relative_air_mass, double pressure, double *out, rm_solar_error_detail *detail);
  ```

- **Single precision:** `rm_solar_absolute_air_mass_f32` has the same arguments, with `float` in place of `double`. Only the number type changes.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `relative_air_mass` | `double` | dimensionless | uncorrected air mass | greater than 0 |
  | `pressure` | `double` | Pa | local air pressure | greater than 0 |

- **Result:** `double`, written to `out`. Pressure-corrected air mass, dimensionless.
- **Errors:** the function returns a non-zero code.
  - Cause: an input breaks its stated rule, or a calculated result is not finite. The code has kind 1 (`invalid_input`) or 2 (`no_value`).
  - Cause: a required pointer (`out`) is null. The code has kind 3 (`null_pointer`).
  - Correct: read `detail->field` and `detail->reason`, then change that input to be inside the limits of the Inputs table. `out` is not written on an error.
- **Example:** the block is the body of `main`. Add `#include <stdio.h>` and `#include "ricemath_solar.h"` before it.

```c
double result = 0;
int32_t code = rm_solar_absolute_air_mass(1.99, 83000, &result, NULL);
printf("code %d result %.12g\n", (int)code, result);
```

```text
code 0 result 1.63010115963
```

- **Method:** Scales relative air mass by pressure relative to 101325 Pa.

### `extraterrestrial_irradiance`

- **In plain words:** Estimates sunlight power outside the air around Earth for a day of the year. Use it as the starting light level for a sunlight model.

- **Call:**

  ```c
  int32_t rm_solar_extraterrestrial_irradiance(double day_of_year, double solar_constant, double *out, rm_solar_error_detail *detail);
  ```

- **Single precision:** `rm_solar_extraterrestrial_irradiance_f32` has the same arguments, with `float` in place of `double`. Only the number type changes.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `day_of_year` | `double` | days | January 1 at midnight is 1 | [1, 367) |
  | `solar_constant` | `double` | W/m² | reference sunlight power | greater than 0 |

- **Result:** `double`, written to `out`. Direct normal irradiance in W/m².
- **Errors:** the function returns a non-zero code.
  - Cause: an input breaks its stated rule, or a calculated result is not finite. The code has kind 1 (`invalid_input`) or 2 (`no_value`).
  - Cause: a required pointer (`out`) is null. The code has kind 3 (`null_pointer`).
  - Correct: read `detail->field` and `detail->reason`, then change that input to be inside the limits of the Inputs table. `out` is not written on an error.
- **Example:** the block is the body of `main`. Add `#include <stdio.h>` and `#include "ricemath_solar.h"` before it.

```c
double result = 0;
int32_t code = rm_solar_extraterrestrial_irradiance(100, 1361, &result, NULL);
printf("code %d result %.12g\n", (int)code, result);
```

```text
code 0 result 1355.70961593
```

- **Method:** Uses the Spencer seasonal series.

### `tracker_ideal_rotation`

- **In plain words:** Finds the turn that points a panel toward the Sun around one axis. Use it before you apply movement limits or row shade control.

- **Call:**

  ```c
  int32_t rm_solar_tracker_ideal_rotation(double solar_zenith, double solar_azimuth, double axis_tilt, double axis_azimuth, double *out, rm_solar_error_detail *detail);
  ```

- **Single precision:** `rm_solar_tracker_ideal_rotation_f32` has the same arguments, with `float` in place of `double`. Only the number type changes.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `solar_zenith` | `double` | degrees from vertical | Sun position | [0, 180] |
  | `solar_azimuth` | `double` | degrees eastward from north | Sun direction | [-360, 360] |
  | `axis_tilt` | `double` | degrees | axis slope above horizontal | [0, 90) |
  | `axis_azimuth` | `double` | degrees eastward from north | direction in which axis rises | [-360, 360] |

- **Result:** `double`, written to `out`. Rotation in degrees; positive is clockwise when looking along the axis azimuth.
- **Errors:** the function returns a non-zero code.
  - Cause: an input breaks its stated rule, or a calculated result is not finite. The code has kind 1 (`invalid_input`) or 2 (`no_value`).
  - Cause: a required pointer (`out`) is null. The code has kind 3 (`null_pointer`).
  - Correct: read `detail->field` and `detail->reason`, then change that input to be inside the limits of the Inputs table. `out` is not written on an error.
- **Example:** the block is the body of `main`. Add `#include <stdio.h>` and `#include "ricemath_solar.h"` before it.

```c
double result = 0;
int32_t code = rm_solar_tracker_ideal_rotation(40, 100, 0, 180, &result, NULL);
printf("code %d result %.12g\n", (int)code, result);
```

```text
code 0 result -39.5686869552
```

- **Method:** Projects the Sun direction into the tracker frame.

### `tracker_rotation`

- **In plain words:** Finds a panel turn within its movement limits. You can also reduce shade between rows.

- **Call:**

  ```c
  int32_t rm_solar_tracker_rotation(double solar_zenith, double solar_azimuth, double axis_tilt, double axis_azimuth, double max_angle, double gcr, int32_t backtrack, double *out, rm_solar_error_detail *detail);
  ```

- **Single precision:** `rm_solar_tracker_rotation_f32` has the same arguments, with `float` in place of `double`. Only the number type changes.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `solar_zenith` | `double` | degrees from vertical | Sun position | [0, 180] |
  | `solar_azimuth` | `double` | degrees eastward from north | Sun direction | [-360, 360] |
  | `axis_tilt` | `double` | degrees | axis slope above horizontal | [0, 90) |
  | `axis_azimuth` | `double` | degrees eastward from north | direction in which axis rises | [-360, 360] |
  | `max_angle` | `double` | degrees | maximum movement each way | (0, 90] |
  | `gcr` | `double` | dimensionless | row width divided by row spacing | (0, 1] |
  | `backtrack` | `int32_t` | boolean | boolean, no unit; true enables row shade control, false disables it. | zero is false, nonzero is true |

- **Result:** `double`, written to `out`. Rotation in degrees, within ±max_angle.
- **Errors:** the function returns a non-zero code.
  - Cause: an input breaks its stated rule, solar_zenith is at least 90 degrees, or a result is not finite. The code has kind 1 (`invalid_input`) or 2 (`no_value`).
  - Cause: a required pointer (`out`) is null. The code has kind 3 (`null_pointer`).
  - Correct: read `detail->field` and `detail->reason`, then change that input to be inside the limits of the Inputs table. `out` is not written on an error.
- **Example:** the block is the body of `main`. Add `#include <stdio.h>` and `#include "ricemath_solar.h"` before it.

```c
double result = 0;
int32_t code = rm_solar_tracker_rotation(40, 100, 0, 180, 60, 0.4, 1, &result, NULL);
printf("code %d result %.12g\n", (int)code, result);
```

```text
code 0 result -39.5686869552
```

- **Method:** Applies optional backtracking to the ideal turn, then limits the movement.

### `tracker_surface`

- **In plain words:** Tells you the slope and direction of a panel after a tracker turns it. Use these angles to calculate light on the panel.

- **Call:**

  ```c
  int32_t rm_solar_tracker_surface(double rotation, double axis_tilt, double axis_azimuth, rm_solar_surface_orientation *out, rm_solar_error_detail *detail);
  ```

- **Single precision:** `rm_solar_tracker_surface_f32` has the same arguments, with `float` in place of `double` and the `_f32` struct type for the result. Only the number type changes.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rotation` | `double` | degrees | tracker turn | [-180, 180] |
  | `axis_tilt` | `double` | degrees | axis slope above horizontal | [0, 90) |
  | `axis_azimuth` | `double` | degrees eastward from north | direction in which axis rises | [-360, 360] |

- **Result:** `rm_solar_surface_orientation`, written to `out`. Pair (tilt, azimuth) in degrees; azimuth [0, 360). Fields: `surface_tilt`, `surface_azimuth`.
- **Errors:** the function returns a non-zero code.
  - Cause: an input breaks its stated rule, or a calculated result is not finite. The code has kind 1 (`invalid_input`) or 2 (`no_value`).
  - Cause: a required pointer (`out`) is null. The code has kind 3 (`null_pointer`).
  - Correct: read `detail->field` and `detail->reason`, then change that input to be inside the limits of the Inputs table. `out` is not written on an error.
- **Example:** the block is the body of `main`. Add `#include <stdio.h>` and `#include "ricemath_solar.h"` before it.

```c
rm_solar_surface_orientation result = {0};
int32_t code = rm_solar_tracker_surface(25, 0, 180, &result, NULL);
printf("code %d surface_tilt %.12g surface_azimuth %.12g\n", (int)code, result.surface_tilt, result.surface_azimuth);
```

```text
code 0 surface_tilt 25 surface_azimuth 270
```

- **Method:** Rotates the panel normal around the tracker axis.

### `profile_angle`

- **In plain words:** Finds the Sun height in a vertical slice across a panel row. Use it to calculate shade from the row in front.

- **Call:**

  ```c
  int32_t rm_solar_profile_angle(double solar_zenith, double solar_azimuth, double surface_azimuth, double *out, rm_solar_error_detail *detail);
  ```

- **Single precision:** `rm_solar_profile_angle_f32` has the same arguments, with `float` in place of `double`. Only the number type changes.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `solar_zenith` | `double` | degrees from vertical | Sun position | [0, 180] |
  | `solar_azimuth` | `double` | degrees eastward from north | Sun direction | [-360, 360] |
  | `surface_azimuth` | `double` | degrees eastward from north | surface direction | [-360, 360] |

- **Result:** `double`, written to `out`. Profile angle in degrees.
- **Errors:** the function returns a non-zero code.
  - Cause: an input breaks its stated rule, zenith is greater than 90 degrees, or a result is not finite. The code has kind 1 (`invalid_input`) or 2 (`no_value`).
  - Cause: a required pointer (`out`) is null. The code has kind 3 (`null_pointer`).
  - Correct: read `detail->field` and `detail->reason`, then change that input to be inside the limits of the Inputs table. `out` is not written on an error.
- **Example:** the block is the body of `main`. Add `#include <stdio.h>` and `#include "ricemath_solar.h"` before it.

```c
double result = 0;
int32_t code = rm_solar_profile_angle(40, 100, 180, &result, NULL);
printf("code %d result %.12g\n", (int)code, result);
```

```text
code 0 result 81.7098798494
```

- **Method:** Projects the Sun direction onto the vertical plane across the row.

### `masking_angle`

- **In plain words:** Finds how high the next row blocks the sky from a point on a panel. Use it to estimate lost sky light.

- **Call:**

  ```c
  int32_t rm_solar_masking_angle(double surface_tilt, double gcr, double slant_height, double *out, rm_solar_error_detail *detail);
  ```

- **Single precision:** `rm_solar_masking_angle_f32` has the same arguments, with `float` in place of `double`. Only the number type changes.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `surface_tilt` | `double` | degrees | row slope | [0, 90] |
  | `gcr` | `double` | dimensionless | row width divided by row spacing | (0, 1] |
  | `slant_height` | `double` | dimensionless | point height along the panel, 0 at bottom and 1 at top | [0, 1] |

- **Result:** `double`, written to `out`. Masking angle in degrees.
- **Errors:** the function returns a non-zero code.
  - Cause: an input breaks its stated rule, or a calculated result is not finite. The code has kind 1 (`invalid_input`) or 2 (`no_value`).
  - Cause: a required pointer (`out`) is null. The code has kind 3 (`null_pointer`).
  - Correct: read `detail->field` and `detail->reason`, then change that input to be inside the limits of the Inputs table. `out` is not written on an error.
- **Example:** the block is the body of `main`. Add `#include <stdio.h>` and `#include "ricemath_solar.h"` before it.

```c
double result = 0;
int32_t code = rm_solar_masking_angle(30, 0.4, 1, &result, NULL);
printf("code %d result %.12g\n", (int)code, result);
```

```text
code 0 result 0
```

- **Method:** Uses the line from the panel point to the neighbouring row edge.

### `row_shaded_fraction`

- **In plain words:** Estimates what part of a panel row is shaded by the row in front. Use it for long rows on flat ground.

- **Call:**

  ```c
  int32_t rm_solar_row_shaded_fraction(double profile_angle, double surface_tilt, double gcr, double *out, rm_solar_error_detail *detail);
  ```

- **Single precision:** `rm_solar_row_shaded_fraction_f32` has the same arguments, with `float` in place of `double`. Only the number type changes.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `profile_angle` | `double` | degrees | Sun height in the row slice | [0, 180] |
  | `surface_tilt` | `double` | degrees | row slope | [0, 90] |
  | `gcr` | `double` | dimensionless | row width divided by row spacing | (0, 1] |

- **Result:** `double`, written to `out`. Shaded fraction, dimensionless, [0, 1].
- **Errors:** the function returns a non-zero code.
  - Cause: an input breaks its stated rule, profile_angle plus surface_tilt is zero or at least 180 degrees, or no front-side light exists. The code has kind 1 (`invalid_input`) or 2 (`no_value`).
  - Cause: a required pointer (`out`) is null. The code has kind 3 (`null_pointer`).
  - Correct: read `detail->field` and `detail->reason`, then change that input to be inside the limits of the Inputs table. `out` is not written on an error.
- **Example:** the block is the body of `main`. Add `#include <stdio.h>` and `#include "ricemath_solar.h"` before it.

```c
double result = 0;
int32_t code = rm_solar_row_shaded_fraction(30, 30, 0.4, &result, NULL);
printf("code %d result %.12g\n", (int)code, result);
```

```text
code 0 result 0
```

- **Method:** Intersects the Sun ray with the next row in a vertical slice.

### `masked_sky_view_factor`

- **In plain words:** Estimates how much sky light remains after another row blocks part of the view. Use it to reduce sky light on a fixed row.

- **Call:**

  ```c
  int32_t rm_solar_masked_sky_view_factor(double surface_tilt, double masking_angle, double *out, rm_solar_error_detail *detail);
  ```

- **Single precision:** `rm_solar_masked_sky_view_factor_f32` has the same arguments, with `float` in place of `double`. Only the number type changes.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `surface_tilt` | `double` | degrees | row slope | [0, 90] |
  | `masking_angle` | `double` | degrees | obstruction height | [0, 90] |

- **Result:** `double`, written to `out`. Sky view factor, dimensionless.
- **Errors:** the function returns a non-zero code.
  - Cause: an input breaks its stated rule, or a calculated result is not finite. The code has kind 1 (`invalid_input`) or 2 (`no_value`).
  - Cause: a required pointer (`out`) is null. The code has kind 3 (`null_pointer`).
  - Correct: read `detail->field` and `detail->reason`, then change that input to be inside the limits of the Inputs table. `out` is not written on an error.
- **Example:** the block is the body of `main`. Add `#include <stdio.h>` and `#include "ricemath_solar.h"` before it.

```c
double result = 0;
int32_t code = rm_solar_masked_sky_view_factor(30, 20, &result, NULL);
printf("code %d result %.12g\n", (int)code, result);
```

```text
code 0 result 0.821393804843
```

- **Method:** Uses the cosine half-angle form for the visible sky.

### `haurwitz_ghi`

- **In plain words:** Estimates sunlight on level ground when the sky is clear. Use it when only the Sun height is available.

- **Call:**

  ```c
  int32_t rm_solar_haurwitz_ghi(double zenith, double *out, rm_solar_error_detail *detail);
  ```

- **Single precision:** `rm_solar_haurwitz_ghi_f32` has the same arguments, with `float` in place of `double`. Only the number type changes.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `zenith` | `double` | degrees from vertical | Sun position | [0, 180] |

- **Result:** `double`, written to `out`. GHI in W/m²; zero at zenith at least 90 degrees.
- **Errors:** the function returns a non-zero code.
  - Cause: an input breaks its stated rule, or a calculated result is not finite. The code has kind 1 (`invalid_input`) or 2 (`no_value`).
  - Cause: a required pointer (`out`) is null. The code has kind 3 (`null_pointer`).
  - Correct: read `detail->field` and `detail->reason`, then change that input to be inside the limits of the Inputs table. `out` is not written on an error.
- **Example:** the block is the body of `main`. Add `#include <stdio.h>` and `#include "ricemath_solar.h"` before it.

```c
double result = 0;
int32_t code = rm_solar_haurwitz_ghi(40, &result, NULL);
printf("code %d result %.12g\n", (int)code, result);
```

```text
code 0 result 778.766689344
```

- **Method:** Uses the Haurwitz clear-sky model.

### `ineichen_perez`

- **In plain words:** Estimates direct and scattered sunlight under a clear sky. Use it when you know the site height and air clarity.

- **Call:**

  ```c
  int32_t rm_solar_ineichen_perez(double zenith, double air_mass, double linke_turbidity, double altitude, double dni_extra, rm_solar_components *out, rm_solar_error_detail *detail);
  ```

- **Single precision:** `rm_solar_ineichen_perez_f32` has the same arguments, with `float` in place of `double` and the `_f32` struct type for the result. Only the number type changes.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `zenith` | `double` | degrees from vertical | Sun position | [0, 180] |
  | `air_mass` | `double` | dimensionless | pressure-corrected air mass | greater than 0 |
  | `linke_turbidity` | `double` | dimensionless | air weakening factor | at least 1 |
  | `altitude` | `double` | m above sea level | site height | [-1000, 10000] |
  | `dni_extra` | `double` | W/m² | direct sunlight outside the atmosphere | greater than 0 |

- **Result:** `rm_solar_components`, written to `out`. `Components` with ghi, dni and dhi in W/m²; all zero at zenith at least 90 degrees. Fields: `ghi`, `dni`, `dhi`.
- **Errors:** the function returns a non-zero code.
  - Cause: an input breaks its stated rule, or a calculated result is not finite. The code has kind 1 (`invalid_input`) or 2 (`no_value`).
  - Cause: a required pointer (`out`) is null. The code has kind 3 (`null_pointer`).
  - Correct: read `detail->field` and `detail->reason`, then change that input to be inside the limits of the Inputs table. `out` is not written on an error.
- **Example:** the block is the body of `main`. Add `#include <stdio.h>` and `#include "ricemath_solar.h"` before it.

```c
rm_solar_components result = {0};
int32_t code = rm_solar_ineichen_perez(40, 1.5, 3, 500, 1367, &result, NULL);
printf("code %d ghi %.12g dni %.12g dhi %.12g\n", (int)code, result.ghi, result.dni, result.dhi);
```

```text
code 0 ghi 766.475850397 dni 873.977701601 dhi 96.9700886763
```

- **Method:** Uses Ineichen and Perez without the Perez enhancement factor.

### `clearness_index`

- **In plain words:** Compares sunlight on level ground with sunlight before it enters the air. Use it to estimate the share of scattered light.

- **Call:**

  ```c
  int32_t rm_solar_clearness_index(double ghi, double zenith, double dni_extra, double *out, rm_solar_error_detail *detail);
  ```

- **Single precision:** `rm_solar_clearness_index_f32` has the same arguments, with `float` in place of `double`. Only the number type changes.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ghi` | `double` | W/m² | all sunlight on a horizontal surface | at least 0 |
  | `zenith` | `double` | degrees from vertical | Sun position | [0, 180] |
  | `dni_extra` | `double` | W/m² | direct sunlight outside the atmosphere | greater than 0 |

- **Result:** `double`, written to `out`. Clearness index, dimensionless, capped at 1.
- **Errors:** the function returns a non-zero code.
  - Cause: an input breaks its stated rule, or a calculated result is not finite. The code has kind 1 (`invalid_input`) or 2 (`no_value`).
  - Cause: a required pointer (`out`) is null. The code has kind 3 (`null_pointer`).
  - Correct: read `detail->field` and `detail->reason`, then change that input to be inside the limits of the Inputs table. `out` is not written on an error.
- **Example:** the block is the body of `main`. Add `#include <stdio.h>` and `#include "ricemath_solar.h"` before it.

```c
double result = 0;
int32_t code = rm_solar_clearness_index(500, 40, 1367, &result, NULL);
printf("code %d result %.12g\n", (int)code, result);
```

```text
code 0 result 0.477471576201
```

- **Method:** Uses a zenith cosine floor of 0.065 and caps the ratio.

### `panel_energy_day`

- **In plain words:** Gives the clear-sky energy that one panel receives in one day, in one record. Use it when you want the answer for a whole task and not the small functions one by one.

- **Call:**

  ```c
  int32_t rm_solar_panel_energy_day(int32_t year, uint32_t month, uint32_t day, double utc_offset_hours, const rm_solar_site *site, const rm_solar_panel *panel, const rm_solar_clear_sky *sky, uint32_t steps, rm_solar_panel_energy_day_record *out, rm_solar_error_detail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `year`, `month`, `day` | `int32_t`, `uint32_t` | calendar date | day of the calculation | a real date |
  | `utc_offset_hours` | `double` | hours | local time minus UTC | finite |
  | `site` | `const rm_solar_site *` | degrees, m, hPa, °C | latitude, longitude, elevation, pressure, temperature, refraction | not null; each field in its range |
  | `panel` | `const rm_solar_panel *` | degrees, m², ratio | tilt, azimuth, area, efficiency | not null; each field in its range |
  | `sky` | `const rm_solar_clear_sky *` | W/m², s | Linke turbidity, albedo, solar constant, delta_t | not null; each field in its range |
  | `steps` | `uint32_t` | count | steps in the day | 24 to 86400 |

- **Result:** `rm_solar_panel_energy_day_record`, written to `out`. The fields `beam`, `sky_diffuse`, `ground_reflected`, `plane_energy` and `horizontal_energy` are in Wh/m², `peak_irradiance` is in W/m², `peak_hour` is the local hour of the peak, `sun_hours` is in hours and `output_kwh` is in kWh. When there is no peak (polar night), `peak_hour` is NaN and `has_peak_hour` is 0; otherwise `has_peak_hour` is 1.
- **Errors:** the function returns a non-zero code.
  - Cause: an input breaks its stated rule, or is NaN or infinite. The code has kind 1 (`invalid_input`) or 2 (`no_value`).
  - Cause: a required pointer (`site`, `panel`, `sky` or `out`) is null. The code has kind 3 (`null_pointer`).
  - Correct: read `detail->field` and `detail->reason`, then change that input to be inside the limits of the Inputs table. `out` is not written on an error.
- **Example:** the block is the body of `main`. Add `#include <stdio.h>` and `#include "ricemath_solar.h"` before it.

```c
rm_solar_site site = {48, 11, 500, 954.6, 12, 0.5667};
rm_solar_panel panel = {30, 180, 10, 0.2};
rm_solar_clear_sky sky = {3, 0.2, 1361, 69.2};
rm_solar_panel_energy_day_record out;
int32_t code = rm_solar_panel_energy_day(2026, 6, 21, 1, &site, &panel, &sky, 1440, &out, NULL);
printf("code %d plane %.3f output %.4f\n", (int)code, out.plane_energy, out.output_kwh);
```

```text
code 0 plane 8262.164 output 16.5243
```

- **Method:** The parts are the plain functions of the Rust call of the same name; see `docs/pages/functions.md`.

### `airmass_kasten1966`

- **In plain words:** Estimates how much air the sunlight crosses compared with a Sun straight overhead. Use it as the air mass input of the DISC model.

- **Call:**

  ```c
  int32_t rm_solar_airmass_kasten1966(double zenith, double *out, rm_solar_error_detail *detail);
  ```

- **Single precision:** `rm_solar_airmass_kasten1966_f32` has the same arguments, with `float` in place of `double`. Only the number type changes.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `zenith` | `double` | degrees | angle of the Sun from vertical | [0, 90) |

- **Result:** `double`, written to `out`. Relative air mass, dimensionless, at least 1.
- **Errors:** the function returns a non-zero code.
  - Cause: an input breaks its stated rule, or a calculated result is not finite. The code has kind 1 (`invalid_input`) or 2 (`no_value`).
  - Cause: a required pointer (`out`) is null. The code has kind 3 (`null_pointer`).
  - Correct: read `detail->field` and `detail->reason`, then change that input to be inside the limits of the Inputs table. `out` is not written on an error.
- **Example:** the block is the body of `main`. Add `#include <stdio.h>` and `#include "ricemath_solar.h"` before it.

```c
double result = 0;
int32_t code = rm_solar_airmass_kasten1966(60, &result, NULL);
printf("code %d result %.12g\n", (int)code, result);
```

```text
code 0 result 1.99276434562
```

- **Method:** Computes 1 / (cos z + 0.15 (93.885 - z)^-1.253) (Maxwell 1987).

### `disc_kn`

- **In plain words:** Gives the share of outside-air direct sunlight that reaches the ground in the DISC model. Use it when you already have the clearness index and the air mass.

- **Call:**

  ```c
  int32_t rm_solar_disc_kn(double kt, double airmass, double *out, rm_solar_error_detail *detail);
  ```

- **Single precision:** `rm_solar_disc_kn_f32` has the same arguments, with `float` in place of `double`. Only the number type changes.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `kt` | `double` | dimensionless | clearness index of the DISC model | [0, 1] |
  | `airmass` | `double` | dimensionless | absolute air mass; above 12 is set to 12 | greater than 0 |

- **Result:** `double`, written to `out`. Direct beam transmittance, dimensionless, at least 0.
- **Errors:** the function returns a non-zero code.
  - Cause: an input breaks its stated rule, or a calculated result is not finite. The code has kind 1 (`invalid_input`) or 2 (`no_value`).
  - Cause: a required pointer (`out`) is null. The code has kind 3 (`null_pointer`).
  - Correct: read `detail->field` and `detail->reason`, then change that input to be inside the limits of the Inputs table. `out` is not written on an error.
- **Example:** the block is the body of `main`. Add `#include <stdio.h>` and `#include "ricemath_solar.h"` before it.

```c
double result = 0;
int32_t code = rm_solar_disc_kn(0.5, 1.5, &result, NULL);
printf("code %d result %.12g\n", (int)code, result);
```

```text
code 0 result 0.160475332728
```

- **Method:** Kn = Knc - dKn from the DISC fit (Maxwell 1987).

### `disc`

- **In plain words:** Splits measured sunlight on level ground into its direct beam part with the DISC model. Use it with hourly data when you want direct normal irradiance.

- **Call:**

  ```c
  int32_t rm_solar_disc(double ghi, double zenith, double i0_normal, double airmass_absolute, double *out, rm_solar_error_detail *detail);
  ```

- **Single precision:** `rm_solar_disc_f32` has the same arguments, with `float` in place of `double`. Only the number type changes.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ghi` | `double` | W/m² | all sunlight on a horizontal surface | at least 0 |
  | `zenith` | `double` | degrees | angle of the Sun from vertical | [0, 90) |
  | `i0_normal` | `double` | W/m² | direct sunlight outside the atmosphere | greater than 0 |
  | `airmass_absolute` | `double` | dimensionless | absolute air mass; above 12 is set to 12 | greater than 0 |

- **Result:** `double`, written to `out`. Direct normal irradiance in W/m², at least 0.
- **Errors:** the function returns a non-zero code.
  - Cause: an input breaks its stated rule, or a calculated result is not finite. The code has kind 1 (`invalid_input`) or 2 (`no_value`).
  - Cause: a required pointer (`out`) is null. The code has kind 3 (`null_pointer`).
  - Correct: read `detail->field` and `detail->reason`, then change that input to be inside the limits of the Inputs table. `out` is not written on an error.
- **Example:** the block is the body of `main`. Add `#include <stdio.h>` and `#include "ricemath_solar.h"` before it.

```c
double result = 0;
int32_t code = rm_solar_disc(600, 40, 1361, 1.3, &result, NULL);
printf("code %d result %.12g\n", (int)code, result);
```

```text
code 0 result 333.36512267
```

- **Method:** In = I0n Kn with Kt = GHI / (I0n cos Z) capped at 1.

### `erbs_diffuse_fraction`

- **In plain words:** Estimates the share of sunlight that comes from the sky rather than straight from the Sun. Use it with an existing clearness index and the Erbs model.

- **Call:**

  ```c
  int32_t rm_solar_erbs_diffuse_fraction(double clearness_index, double *out, rm_solar_error_detail *detail);
  ```

- **Single precision:** `rm_solar_erbs_diffuse_fraction_f32` has the same arguments, with `float` in place of `double`. Only the number type changes.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `clearness_index` | `double` | dimensionless | sunlight fraction relative to outside the atmosphere | [0, 1] |

- **Result:** `double`, written to `out`. Diffuse fraction, dimensionless.
- **Errors:** the function returns a non-zero code.
  - Cause: an input breaks its stated rule, or a calculated result is not finite. The code has kind 1 (`invalid_input`) or 2 (`no_value`).
  - Cause: a required pointer (`out`) is null. The code has kind 3 (`null_pointer`).
  - Correct: read `detail->field` and `detail->reason`, then change that input to be inside the limits of the Inputs table. `out` is not written on an error.
- **Example:** the block is the body of `main`. Add `#include <stdio.h>` and `#include "ricemath_solar.h"` before it.

```c
double result = 0;
int32_t code = rm_solar_erbs_diffuse_fraction(0.5, &result, NULL);
printf("code %d result %.12g\n", (int)code, result);
```

```text
code 0 result 0.65915
```

- **Method:** Uses the Erbs diffuse-fraction fit.

### `erbs`

- **In plain words:** Splits measured sunlight on level ground into direct and scattered parts. Use it when you have total sunlight but need both parts with the Erbs model.

- **Call:**

  ```c
  int32_t rm_solar_erbs(double ghi, double zenith, double dni_extra, rm_solar_components *out, rm_solar_error_detail *detail);
  ```

- **Single precision:** `rm_solar_erbs_f32` has the same arguments, with `float` in place of `double` and the `_f32` struct type for the result. Only the number type changes.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ghi` | `double` | W/m² | all sunlight on a horizontal surface | at least 0 |
  | `zenith` | `double` | degrees from vertical | Sun position | [0, 180] |
  | `dni_extra` | `double` | W/m² | direct sunlight outside the atmosphere | greater than 0 |

- **Result:** `rm_solar_components`, written to `out`. `Components` with ghi, dni and dhi in the input irradiance unit; at zenith at least 87 degrees dni is zero and dhi equals ghi. Fields: `ghi`, `dni`, `dhi`.
- **Errors:** the function returns a non-zero code.
  - Cause: an input breaks its stated rule, or a calculated result is not finite. The code has kind 1 (`invalid_input`) or 2 (`no_value`).
  - Cause: a required pointer (`out`) is null. The code has kind 3 (`null_pointer`).
  - Correct: read `detail->field` and `detail->reason`, then change that input to be inside the limits of the Inputs table. `out` is not written on an error.
- **Example:** the block is the body of `main`. Add `#include <stdio.h>` and `#include "ricemath_solar.h"` before it.

```c
rm_solar_components result = {0};
int32_t code = rm_solar_erbs(500, 40, 1367, &result, NULL);
printf("code %d ghi %.12g dni %.12g dhi %.12g\n", (int)code, result.ghi, result.dni, result.dhi);
```

```text
code 0 ghi 500 dni 192.588223743 dhi 352.468861392
```

- **Method:** Applies the Erbs diffuse fraction and the 87-degree direct-light cutoff.

### `boland_diffuse_fraction`

- **In plain words:** Estimates the share of sunlight that comes from the sky rather than straight from the Sun. Use it with an existing clearness index and the Boland model.

- **Call:**

  ```c
  int32_t rm_solar_boland_diffuse_fraction(double clearness_index, double a, double b, double *out, rm_solar_error_detail *detail);
  ```

- **Single precision:** `rm_solar_boland_diffuse_fraction_f32` has the same arguments, with `float` in place of `double`. Only the number type changes.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `clearness_index` | `double` | dimensionless | sunlight fraction relative to outside the atmosphere | [0, 1] |
  | `a` | `double` | dimensionless | model fit coefficient | any finite value |
  | `b` | `double` | degrees raised to -i for coefficient i | six coefficients, all finite | exactly six values |

- **Result:** `double`, written to `out`. Diffuse fraction, dimensionless.
- **Errors:** the function returns a non-zero code.
  - Cause: an input breaks its stated rule, or a calculated result is not finite. The code has kind 1 (`invalid_input`) or 2 (`no_value`).
  - Cause: a required pointer (`out`) is null. The code has kind 3 (`null_pointer`).
  - Correct: read `detail->field` and `detail->reason`, then change that input to be inside the limits of the Inputs table. `out` is not written on an error.
- **Example:** the block is the body of `main`. Add `#include <stdio.h>` and `#include "ricemath_solar.h"` before it.

```c
double result = 0;
int32_t code = rm_solar_boland_diffuse_fraction(0.6, 8.6, 0.5, &result, NULL);
printf("code %d result %.12g\n", (int)code, result);
```

```text
code 0 result 0.297339345655
```

- **Method:** Uses the Boland diffuse-fraction fit.

### `boland`

- **In plain words:** Splits measured sunlight on level ground into direct and scattered parts. Use it when you have total sunlight but need both parts with the Boland model.

- **Call:**

  ```c
  int32_t rm_solar_boland(double ghi, double zenith, double dni_extra, double a, double b, rm_solar_components *out, rm_solar_error_detail *detail);
  ```

- **Single precision:** `rm_solar_boland_f32` has the same arguments, with `float` in place of `double` and the `_f32` struct type for the result. Only the number type changes.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ghi` | `double` | W/m² | all sunlight on a horizontal surface | at least 0 |
  | `zenith` | `double` | degrees from vertical | Sun position | [0, 180] |
  | `dni_extra` | `double` | W/m² | direct sunlight outside the atmosphere | greater than 0 |
  | `a` | `double` | dimensionless | model fit coefficient | any finite value |
  | `b` | `double` | degrees raised to -i for coefficient i | six coefficients, all finite | exactly six values |

- **Result:** `rm_solar_components`, written to `out`. `Components` with ghi, dni and dhi in the input irradiance unit; at zenith at least 87 degrees dni is zero and dhi equals ghi. Fields: `ghi`, `dni`, `dhi`.
- **Errors:** the function returns a non-zero code.
  - Cause: an input breaks its stated rule, or a calculated result is not finite. The code has kind 1 (`invalid_input`) or 2 (`no_value`).
  - Cause: a required pointer (`out`) is null. The code has kind 3 (`null_pointer`).
  - Correct: read `detail->field` and `detail->reason`, then change that input to be inside the limits of the Inputs table. `out` is not written on an error.
- **Example:** the block is the body of `main`. Add `#include <stdio.h>` and `#include "ricemath_solar.h"` before it.

```c
rm_solar_components result = {0};
int32_t code = rm_solar_boland(500, 40, 1367, 8.6, 0.5, &result, NULL);
printf("code %d ghi %.12g dni %.12g dhi %.12g\n", (int)code, result.ghi, result.dni, result.dhi);
```

```text
code 0 ghi 500 dni 294.835918556 dhi 274.142582959
```

- **Method:** Applies the Boland diffuse fraction and the 87-degree direct-light cutoff.

### `orgill_hollands_diffuse_fraction`

- **In plain words:** Estimates the share of sunlight that comes from the sky rather than straight from the Sun. Use it with an existing clearness index and the Orgill and Hollands model.

- **Call:**

  ```c
  int32_t rm_solar_orgill_hollands_diffuse_fraction(double clearness_index, double *out, rm_solar_error_detail *detail);
  ```

- **Single precision:** `rm_solar_orgill_hollands_diffuse_fraction_f32` has the same arguments, with `float` in place of `double`. Only the number type changes.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `clearness_index` | `double` | dimensionless | sunlight fraction relative to outside the atmosphere | [0, 1] |

- **Result:** `double`, written to `out`. Diffuse fraction, dimensionless.
- **Errors:** the function returns a non-zero code.
  - Cause: an input breaks its stated rule, or a calculated result is not finite. The code has kind 1 (`invalid_input`) or 2 (`no_value`).
  - Cause: a required pointer (`out`) is null. The code has kind 3 (`null_pointer`).
  - Correct: read `detail->field` and `detail->reason`, then change that input to be inside the limits of the Inputs table. `out` is not written on an error.
- **Example:** the block is the body of `main`. Add `#include <stdio.h>` and `#include "ricemath_solar.h"` before it.

```c
double result = 0;
int32_t code = rm_solar_orgill_hollands_diffuse_fraction(0.5, &result, NULL);
printf("code %d result %.12g\n", (int)code, result);
```

```text
code 0 result 0.637
```

- **Method:** Uses the Orgill and Hollands diffuse-fraction fit.

### `orgill_hollands`

- **In plain words:** Splits measured sunlight on level ground into direct and scattered parts. Use it when you have total sunlight but need both parts with the Orgill and Hollands model.

- **Call:**

  ```c
  int32_t rm_solar_orgill_hollands(double ghi, double zenith, double dni_extra, rm_solar_components *out, rm_solar_error_detail *detail);
  ```

- **Single precision:** `rm_solar_orgill_hollands_f32` has the same arguments, with `float` in place of `double` and the `_f32` struct type for the result. Only the number type changes.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ghi` | `double` | W/m² | all sunlight on a horizontal surface | at least 0 |
  | `zenith` | `double` | degrees from vertical | Sun position | [0, 180] |
  | `dni_extra` | `double` | W/m² | direct sunlight outside the atmosphere | greater than 0 |

- **Result:** `rm_solar_components`, written to `out`. `Components` with ghi, dni and dhi in the input irradiance unit; at zenith at least 87 degrees dni is zero and dhi equals ghi. Fields: `ghi`, `dni`, `dhi`.
- **Errors:** the function returns a non-zero code.
  - Cause: an input breaks its stated rule, or a calculated result is not finite. The code has kind 1 (`invalid_input`) or 2 (`no_value`).
  - Cause: a required pointer (`out`) is null. The code has kind 3 (`null_pointer`).
  - Correct: read `detail->field` and `detail->reason`, then change that input to be inside the limits of the Inputs table. `out` is not written on an error.
- **Example:** the block is the body of `main`. Add `#include <stdio.h>` and `#include "ricemath_solar.h"` before it.

```c
rm_solar_components result = {0};
int32_t code = rm_solar_orgill_hollands(500, 40, 1367, &result, NULL);
printf("code %d ghi %.12g dni %.12g dhi %.12g\n", (int)code, result.ghi, result.dni, result.dhi);
```

```text
code 0 ghi 500 dni 209.87535586 dhi 339.226149896
```

- **Method:** Applies the Orgill and Hollands diffuse fraction and the 87-degree direct-light cutoff.

### `closure_dni`

- **In plain words:** Finds direct sunlight when total and scattered sunlight are known. Use it to fill a missing measurement.

- **Call:**

  ```c
  int32_t rm_solar_closure_dni(double ghi, double dhi, double zenith, double *out, rm_solar_error_detail *detail);
  ```

- **Single precision:** `rm_solar_closure_dni_f32` has the same arguments, with `float` in place of `double`. Only the number type changes.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ghi` | `double` | W/m² | all sunlight on a horizontal surface | at least 0 |
  | `dhi` | `double` | W/m² | scattered horizontal sunlight | [0, ghi] |
  | `zenith` | `double` | degrees from vertical | Sun position | [0, 180] |

- **Result:** `double`, written to `out`. DNI in the input irradiance unit.
- **Errors:** the function returns a non-zero code.
  - Cause: an input breaks its stated rule, zenith is at least 90 degrees, or the result is not finite. The code has kind 1 (`invalid_input`) or 2 (`no_value`).
  - Cause: a required pointer (`out`) is null. The code has kind 3 (`null_pointer`).
  - Correct: read `detail->field` and `detail->reason`, then change that input to be inside the limits of the Inputs table. `out` is not written on an error.
- **Example:** the block is the body of `main`. Add `#include <stdio.h>` and `#include "ricemath_solar.h"` before it.

```c
double result = 0;
int32_t code = rm_solar_closure_dni(500, 100, 40, &result, NULL);
printf("code %d result %.12g\n", (int)code, result);
```

```text
code 0 result 522.162915733
```

- **Method:** Solves the horizontal light balance for direct normal light.

### `closure_ghi`

- **In plain words:** Finds total sunlight on level ground from direct and scattered light. Use it to combine the two measured parts.

- **Call:**

  ```c
  int32_t rm_solar_closure_ghi(double dni, double dhi, double zenith, double *out, rm_solar_error_detail *detail);
  ```

- **Single precision:** `rm_solar_closure_ghi_f32` has the same arguments, with `float` in place of `double`. Only the number type changes.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `dni` | `double` | W/m² | direct sunlight on a surface facing the Sun | at least 0 |
  | `dhi` | `double` | W/m² | scattered sunlight on a horizontal surface | at least 0 |
  | `zenith` | `double` | degrees from vertical | Sun position | [0, 180] |

- **Result:** `double`, written to `out`. GHI in the input irradiance unit.
- **Errors:** the function returns a non-zero code.
  - Cause: an input breaks its stated rule, or a calculated result is not finite. The code has kind 1 (`invalid_input`) or 2 (`no_value`).
  - Cause: a required pointer (`out`) is null. The code has kind 3 (`null_pointer`).
  - Correct: read `detail->field` and `detail->reason`, then change that input to be inside the limits of the Inputs table. `out` is not written on an error.
- **Example:** the block is the body of `main`. Add `#include <stdio.h>` and `#include "ricemath_solar.h"` before it.

```c
double result = 0;
int32_t code = rm_solar_closure_ghi(600, 100, 40, &result, NULL);
printf("code %d result %.12g\n", (int)code, result);
```

```text
code 0 result 559.626665871
```

- **Method:** Adds scattered light to the nonnegative horizontal projection of direct light.

### `closure_dhi`

- **In plain words:** Finds scattered sunlight when total and direct sunlight are known. Use it to fill a missing measurement.

- **Call:**

  ```c
  int32_t rm_solar_closure_dhi(double ghi, double dni, double zenith, double *out, rm_solar_error_detail *detail);
  ```

- **Single precision:** `rm_solar_closure_dhi_f32` has the same arguments, with `float` in place of `double`. Only the number type changes.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ghi` | `double` | W/m² | all sunlight on a horizontal surface | at least 0 |
  | `dni` | `double` | W/m² | direct sunlight on a surface facing the Sun | at least 0 |
  | `zenith` | `double` | degrees from vertical | Sun position | [0, 180] |

- **Result:** `double`, written to `out`. DHI in the input irradiance unit.
- **Errors:** the function returns a non-zero code.
  - Cause: an input breaks its stated rule, the calculated scattered light is negative, or the result is not finite. The code has kind 1 (`invalid_input`) or 2 (`no_value`).
  - Cause: a required pointer (`out`) is null. The code has kind 3 (`null_pointer`).
  - Correct: read `detail->field` and `detail->reason`, then change that input to be inside the limits of the Inputs table. `out` is not written on an error.
- **Example:** the block is the body of `main`. Add `#include <stdio.h>` and `#include "ricemath_solar.h"` before it.

```c
double result = 0;
int32_t code = rm_solar_closure_dhi(500, 600, 40, &result, NULL);
printf("code %d result %.12g\n", (int)code, result);
```

```text
code 0 result 40.3733341286
```

- **Method:** Subtracts the nonnegative horizontal projection of direct light from total light.

### `clearsky_index`

- **In plain words:** Compares measured sunlight with a clear-sky estimate. Use it to see how much clouds reduce sunlight.

- **Call:**

  ```c
  int32_t rm_solar_clearsky_index(double ghi, double clearsky_ghi, double max_index, double *out, rm_solar_error_detail *detail);
  ```

- **Single precision:** `rm_solar_clearsky_index_f32` has the same arguments, with `float` in place of `double`. Only the number type changes.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ghi` | `double` | W/m² | all sunlight on a horizontal surface | at least 0 |
  | `clearsky_ghi` | `double` | W/m² | modelled clear-sky horizontal sunlight | at least 0 |
  | `max_index` | `double` | dimensionless | upper limit for the returned ratio | greater than 0 |

- **Result:** `double`, written to `out`. Dimensionless ratio capped at max_index; zero if clearsky_ghi is zero.
- **Errors:** the function returns a non-zero code.
  - Cause: an input breaks its stated rule, or a calculated result is not finite. The code has kind 1 (`invalid_input`) or 2 (`no_value`).
  - Cause: a required pointer (`out`) is null. The code has kind 3 (`null_pointer`).
  - Correct: read `detail->field` and `detail->reason`, then change that input to be inside the limits of the Inputs table. `out` is not written on an error.
- **Example:** the block is the body of `main`. Add `#include <stdio.h>` and `#include "ricemath_solar.h"` before it.

```c
double result = 0;
int32_t code = rm_solar_clearsky_index(500, 700, 1.1, &result, NULL);
printf("code %d result %.12g\n", (int)code, result);
```

```text
code 0 result 0.714285714286
```

- **Method:** Divides measured GHI by clear-sky GHI and caps the ratio.

### `isotropic_sky_diffuse`

- **In plain words:** Estimates scattered sky light on a sloped panel. Use it when you assume the sky is equally bright in every direction.

- **Call:**

  ```c
  int32_t rm_solar_isotropic_sky_diffuse(double surface_tilt, double dhi, double *out, rm_solar_error_detail *detail);
  ```

- **Single precision:** `rm_solar_isotropic_sky_diffuse_f32` has the same arguments, with `float` in place of `double`. Only the number type changes.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `surface_tilt` | `double` | degrees | surface slope | [0, 180] |
  | `dhi` | `double` | W/m² | scattered sunlight on a horizontal surface | at least 0 |

- **Result:** `double`, written to `out`. Sky diffuse irradiance on the panel, in the input irradiance unit.
- **Errors:** the function returns a non-zero code.
  - Cause: an input breaks its stated rule, or a calculated result is not finite. The code has kind 1 (`invalid_input`) or 2 (`no_value`).
  - Cause: a required pointer (`out`) is null. The code has kind 3 (`null_pointer`).
  - Correct: read `detail->field` and `detail->reason`, then change that input to be inside the limits of the Inputs table. `out` is not written on an error.
- **Example:** the block is the body of `main`. Add `#include <stdio.h>` and `#include "ricemath_solar.h"` before it.

```c
double result = 0;
int32_t code = rm_solar_isotropic_sky_diffuse(30, 100, &result, NULL);
printf("code %d result %.12g\n", (int)code, result);
```

```text
code 0 result 93.3012701892
```

- **Method:** Uses the visible-sky share of a uniformly bright sky.

### `ground_diffuse`

- **In plain words:** Estimates light that reflects from the ground onto a panel. Add it to the direct and sky light on the panel.

- **Call:**

  ```c
  int32_t rm_solar_ground_diffuse(double surface_tilt, double ghi, double albedo, double *out, rm_solar_error_detail *detail);
  ```

- **Single precision:** `rm_solar_ground_diffuse_f32` has the same arguments, with `float` in place of `double`. Only the number type changes.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `surface_tilt` | `double` | degrees | surface slope | [0, 180] |
  | `ghi` | `double` | W/m² | all sunlight on a horizontal surface | at least 0 |
  | `albedo` | `double` | dimensionless | fraction reflected by the ground | [0, 1] |

- **Result:** `double`, written to `out`. Ground-reflected irradiance on the panel, in the input irradiance unit.
- **Errors:** the function returns a non-zero code.
  - Cause: an input breaks its stated rule, or a calculated result is not finite. The code has kind 1 (`invalid_input`) or 2 (`no_value`).
  - Cause: a required pointer (`out`) is null. The code has kind 3 (`null_pointer`).
  - Correct: read `detail->field` and `detail->reason`, then change that input to be inside the limits of the Inputs table. `out` is not written on an error.
- **Example:** the block is the body of `main`. Add `#include <stdio.h>` and `#include "ricemath_solar.h"` before it.

```c
double result = 0;
int32_t code = rm_solar_ground_diffuse(30, 600, 0.2, &result, NULL);
printf("code %d result %.12g\n", (int)code, result);
```

```text
code 0 result 8.03847577293
```

- **Method:** Uses ground reflection and the surface view of the ground.

### `beam_component`

- **In plain words:** Finds direct sunlight power on a panel with a given slope and direction. Use it to account for light that strikes at an angle.

- **Call:**

  ```c
  int32_t rm_solar_beam_component(double surface_tilt, double surface_azimuth, double solar_zenith, double solar_azimuth, double dni, double *out, rm_solar_error_detail *detail);
  ```

- **Single precision:** `rm_solar_beam_component_f32` has the same arguments, with `float` in place of `double`. Only the number type changes.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `surface_tilt` | `double` | degrees | surface slope | [0, 180] |
  | `surface_azimuth` | `double` | degrees eastward from north | surface direction | [-360, 360] |
  | `solar_zenith` | `double` | degrees from vertical | Sun position | [0, 180] |
  | `solar_azimuth` | `double` | degrees eastward from north | Sun direction | [-360, 360] |
  | `dni` | `double` | W/m² | direct sunlight on a surface facing the Sun | at least 0 |

- **Result:** `double`, written to `out`. Beam irradiance on the panel, in the input irradiance unit; zero for light from behind.
- **Errors:** the function returns a non-zero code.
  - Cause: an input breaks its stated rule, or a calculated result is not finite. The code has kind 1 (`invalid_input`) or 2 (`no_value`).
  - Cause: a required pointer (`out`) is null. The code has kind 3 (`null_pointer`).
  - Correct: read `detail->field` and `detail->reason`, then change that input to be inside the limits of the Inputs table. `out` is not written on an error.
- **Example:** the block is the body of `main`. Add `#include <stdio.h>` and `#include "ricemath_solar.h"` before it.

```c
double result = 0;
int32_t code = rm_solar_beam_component(30, 180, 40, 170, 800, &result, NULL);
printf("code %d result %.12g\n", (int)code, result);
```

```text
code 0 result 783.940047159
```

- **Method:** Projects direct normal light onto the front of the panel.

### `hay_davies_sky_diffuse`

- **In plain words:** Estimates scattered sky light on a sloped panel with extra brightness around the Sun. Use it as the Hay and Davies alternative to a uniformly bright sky.

- **Call:**

  ```c
  int32_t rm_solar_hay_davies_sky_diffuse(double surface_tilt, double surface_azimuth, double solar_zenith, double solar_azimuth, double dni, double dhi, double dni_extra, double *out, rm_solar_error_detail *detail);
  ```

- **Single precision:** `rm_solar_hay_davies_sky_diffuse_f32` has the same arguments, with `float` in place of `double`. Only the number type changes.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `surface_tilt` | `double` | degrees | surface slope | [0, 180] |
  | `surface_azimuth` | `double` | degrees eastward from north | surface direction | [-360, 360] |
  | `solar_zenith` | `double` | degrees from vertical | Sun position | [0, 180] |
  | `solar_azimuth` | `double` | degrees eastward from north | Sun direction | [-360, 360] |
  | `dni` | `double` | W/m² | direct sunlight on a surface facing the Sun | at least 0 |
  | `dhi` | `double` | W/m² | scattered sunlight on a horizontal surface | at least 0 |
  | `dni_extra` | `double` | W/m² | direct sunlight outside the atmosphere | greater than 0 |

- **Result:** `double`, written to `out`. Sky diffuse irradiance on the panel, in the input irradiance unit.
- **Errors:** the function returns a non-zero code.
  - Cause: an input breaks its stated rule, or a calculated result is not finite. The code has kind 1 (`invalid_input`) or 2 (`no_value`).
  - Cause: a required pointer (`out`) is null. The code has kind 3 (`null_pointer`).
  - Correct: read `detail->field` and `detail->reason`, then change that input to be inside the limits of the Inputs table. `out` is not written on an error.
- **Example:** the block is the body of `main`. Add `#include <stdio.h>` and `#include "ricemath_solar.h"` before it.

```c
double result = 0;
int32_t code = rm_solar_hay_davies_sky_diffuse(30, 180, 40, 170, 800, 100, 1367, &result, NULL);
printf("code %d result %.12g\n", (int)code, result);
```

```text
code 0 result 113.561028086
```

- **Method:** Uses the Hay and Davies sky-light model.

### `reindl_sky_diffuse`

- **In plain words:** Estimates scattered sky light on a sloped panel with extra brightness near the Sun and horizon. Use it as the Reindl alternative to a uniformly bright sky.

- **Call:**

  ```c
  int32_t rm_solar_reindl_sky_diffuse(double surface_tilt, double surface_azimuth, double solar_zenith, double solar_azimuth, double dni, double ghi, double dhi, double dni_extra, double *out, rm_solar_error_detail *detail);
  ```

- **Single precision:** `rm_solar_reindl_sky_diffuse_f32` has the same arguments, with `float` in place of `double`. Only the number type changes.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `surface_tilt` | `double` | degrees | surface slope | [0, 180] |
  | `surface_azimuth` | `double` | degrees eastward from north | surface direction | [-360, 360] |
  | `solar_zenith` | `double` | degrees from vertical | Sun position | [0, 180] |
  | `solar_azimuth` | `double` | degrees eastward from north | Sun direction | [-360, 360] |
  | `dni` | `double` | W/m² | direct sunlight on a surface facing the Sun | at least 0 |
  | `ghi` | `double` | W/m² | all sunlight on a horizontal surface | at least 0 |
  | `dhi` | `double` | W/m² | scattered sunlight on a horizontal surface | at least 0 |
  | `dni_extra` | `double` | W/m² | direct sunlight outside the atmosphere | greater than 0 |

- **Result:** `double`, written to `out`. Sky diffuse irradiance on the panel, in the input irradiance unit.
- **Errors:** the function returns a non-zero code.
  - Cause: an input breaks its stated rule, or a calculated result is not finite. The code has kind 1 (`invalid_input`) or 2 (`no_value`).
  - Cause: a required pointer (`out`) is null. The code has kind 3 (`null_pointer`).
  - Correct: read `detail->field` and `detail->reason`, then change that input to be inside the limits of the Inputs table. `out` is not written on an error.
- **Example:** the block is the body of `main`. Add `#include <stdio.h>` and `#include "ricemath_solar.h"` before it.

```c
double result = 0;
int32_t code = rm_solar_reindl_sky_diffuse(30, 180, 40, 170, 800, 500, 100, 1367, &result, NULL);
printf("code %d result %.12g\n", (int)code, result);
```

```text
code 0 result 114.303838129
```

- **Method:** Uses the Reindl sky-light model.

### `perez_sky_diffuse`

- **In plain words:** Estimates scattered sky light on a sloped panel with the Perez 1990 model. Use it when you want the model that most solar energy programs use as the standard.

- **Call:**

  ```c
  int32_t rm_solar_perez_sky_diffuse(double surface_tilt, double surface_azimuth, double solar_zenith, double solar_azimuth, double dni, double dhi, double dni_extra, double airmass_absolute, double *out, rm_solar_error_detail *detail);
  ```

- **Single precision:** `rm_solar_perez_sky_diffuse_f32` has the same arguments, with `float` in place of `double`. Only the number type changes.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `surface_tilt` | `double` | degrees | surface slope | [0, 180] |
  | `surface_azimuth` | `double` | degrees eastward from north | surface direction | [-360, 360] |
  | `solar_zenith` | `double` | degrees from vertical | Sun position | [0, 180] |
  | `solar_azimuth` | `double` | degrees eastward from north | Sun direction | [-360, 360] |
  | `dni` | `double` | W/m² | direct sunlight on a surface facing the Sun | at least 0 |
  | `dhi` | `double` | W/m² | scattered sunlight on a horizontal surface | at least 0 |
  | `dni_extra` | `double` | W/m² | direct sunlight outside the atmosphere | greater than 0 |
  | `airmass_absolute` | `double` | none | pressure-corrected air mass | at least 0 |

- **Result:** `double`, written to `out`. Sky diffuse irradiance on the panel in W/m². A sum below 0 gives 0.
- **Errors:** the function returns a non-zero code.
  - Cause: an input breaks its stated rule, or a calculated result is not finite. The code has kind 1 (`invalid_input`) or 2 (`no_value`).
  - Cause: a required pointer (`out`) is null. The code has kind 3 (`null_pointer`).
  - Correct: read `detail->field` and `detail->reason`, then change that input to be inside the limits of the Inputs table. `out` is not written on an error.
- **Example:** the block is the body of `main`. Add `#include <stdio.h>` and `#include "ricemath_solar.h"` before it.

```c
double result = 0;
int32_t code = rm_solar_perez_sky_diffuse(30, 180, 40, 170, 800, 100, 1367, 1.3, &result, NULL);
printf("code %d result %.12g\n", (int)code, result);
```

```text
code 0 result 119.668177605
```

- **Method:** Uses the Perez 1990 sky-light model.

### `perez_components`

- **In plain words:** Gives the three parts of the Perez sky light on a sloped panel: even, around the Sun and at the horizon.

- **Call:**

  ```c
  int32_t rm_solar_perez_components(double surface_tilt, double surface_azimuth, double solar_zenith, double solar_azimuth, double dni, double dhi, double dni_extra, double airmass_absolute, rm_solar_perez_parts *out, rm_solar_error_detail *detail);
  ```

- **Single precision:** `rm_solar_perez_components_f32` has the same arguments, with `float` in place of `double`, and `rm_solar_perez_parts_f32` in place of `rm_solar_perez_parts`. Only the number type changes.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `surface_tilt` | `double` | degrees | surface slope | [0, 180] |
  | `surface_azimuth` | `double` | degrees eastward from north | surface direction | [-360, 360] |
  | `solar_zenith` | `double` | degrees from vertical | Sun position | [0, 180] |
  | `solar_azimuth` | `double` | degrees eastward from north | Sun direction | [-360, 360] |
  | `dni` | `double` | W/m² | direct sunlight on a surface facing the Sun | at least 0 |
  | `dhi` | `double` | W/m² | scattered sunlight on a horizontal surface | at least 0 |
  | `dni_extra` | `double` | W/m² | direct sunlight outside the atmosphere | greater than 0 |
  | `airmass_absolute` | `double` | none | pressure-corrected air mass | at least 0 |

- **Result:** `rm_solar_perez_parts`, written to `out`, with the fields `isotropic`, `circumsolar` and `horizon` in W/m². The parts are not clamped; they add up to the sum before the clamp of `perez_sky_diffuse`.
- **Errors:** the function returns a non-zero code.
  - Cause: an input breaks its stated rule, or a calculated result is not finite. The code has kind 1 (`invalid_input`) or 2 (`no_value`).
  - Cause: a required pointer (`out`) is null. The code has kind 3 (`null_pointer`).
  - Correct: read `detail->field` and `detail->reason`, then change that input to be inside the limits of the Inputs table. `out` is not written on an error.
- **Example:** the block is the body of `main`. Add `#include <stdio.h>` and `#include "ricemath_solar.h"` before it.

```c
rm_solar_perez_parts parts = {0, 0, 0};
int32_t code = rm_solar_perez_components(30, 180, 40, 170, 800, 100, 1367, 1.3, &parts, NULL);
printf("code %d iso %.12g circ %.12g hor %.12g\n", (int)code, parts.isotropic, parts.circumsolar, parts.horizon);
```

```text
code 0 iso 49.2285695802 circ 60.4256045584 hor 10.0140034668
```

- **Method:** Uses the Perez 1990 sky-light model.

### `klucher_sky_diffuse`

- **In plain words:** Estimates scattered sky light on a sloped panel with uneven sky brightness. Use it as the Klucher alternative to a uniformly bright sky.

- **Call:**

  ```c
  int32_t rm_solar_klucher_sky_diffuse(double surface_tilt, double surface_azimuth, double solar_zenith, double solar_azimuth, double ghi, double dhi, double *out, rm_solar_error_detail *detail);
  ```

- **Single precision:** `rm_solar_klucher_sky_diffuse_f32` has the same arguments, with `float` in place of `double`. Only the number type changes.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `surface_tilt` | `double` | degrees | surface slope | [0, 180] |
  | `surface_azimuth` | `double` | degrees eastward from north | surface direction | [-360, 360] |
  | `solar_zenith` | `double` | degrees from vertical | Sun position | [0, 180] |
  | `solar_azimuth` | `double` | degrees eastward from north | Sun direction | [-360, 360] |
  | `ghi` | `double` | W/m² | all sunlight on a horizontal surface | at least 0 |
  | `dhi` | `double` | W/m² | scattered sunlight on a horizontal surface | at least 0 |

- **Result:** `double`, written to `out`. Sky diffuse irradiance on the panel, in the input irradiance unit.
- **Errors:** the function returns a non-zero code.
  - Cause: an input breaks its stated rule, or a calculated result is not finite. The code has kind 1 (`invalid_input`) or 2 (`no_value`).
  - Cause: a required pointer (`out`) is null. The code has kind 3 (`null_pointer`).
  - Correct: read `detail->field` and `detail->reason`, then change that input to be inside the limits of the Inputs table. `out` is not written on an error.
- **Example:** the block is the body of `main`. Add `#include <stdio.h>` and `#include "ricemath_solar.h"` before it.

```c
double result = 0;
int32_t code = rm_solar_klucher_sky_diffuse(30, 180, 40, 170, 500, 100, &result, NULL);
printf("code %d result %.12g\n", (int)code, result);
```

```text
code 0 result 118.077057353
```

- **Method:** Uses the Klucher sky-light model.

### `king_sky_diffuse`

- **In plain words:** Estimates scattered sky light on a sloped panel with a correction based on Sun height. Use it as the King alternative to a uniformly bright sky.

- **Call:**

  ```c
  int32_t rm_solar_king_sky_diffuse(double surface_tilt, double solar_zenith, double ghi, double dhi, double *out, rm_solar_error_detail *detail);
  ```

- **Single precision:** `rm_solar_king_sky_diffuse_f32` has the same arguments, with `float` in place of `double`. Only the number type changes.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `surface_tilt` | `double` | degrees | surface slope | [0, 180] |
  | `solar_zenith` | `double` | degrees from vertical | Sun position | [0, 180] |
  | `ghi` | `double` | W/m² | all sunlight on a horizontal surface | at least 0 |
  | `dhi` | `double` | W/m² | scattered sunlight on a horizontal surface | at least 0 |

- **Result:** `double`, written to `out`. Sky diffuse irradiance on the panel, in the input irradiance unit.
- **Errors:** the function returns a non-zero code.
  - Cause: an input breaks its stated rule, or a calculated result is not finite. The code has kind 1 (`invalid_input`) or 2 (`no_value`).
  - Cause: a required pointer (`out`) is null. The code has kind 3 (`null_pointer`).
  - Correct: read `detail->field` and `detail->reason`, then change that input to be inside the limits of the Inputs table. `out` is not written on an error.
- **Example:** the block is the body of `main`. Add `#include <stdio.h>` and `#include "ricemath_solar.h"` before it.

```c
double result = 0;
int32_t code = rm_solar_king_sky_diffuse(30, 40, 500, 100, &result, NULL);
printf("code %d result %.12g\n", (int)code, result);
```

```text
code 0 result 108.038475773
```

- **Method:** Uses the King sky-light model.

### `ashrae_iam`

- **In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the ASHRAE model to adjust direct light for this loss.

- **Call:**

  ```c
  int32_t rm_solar_ashrae_iam(double aoi, double b0, double *out, rm_solar_error_detail *detail);
  ```

- **Single precision:** `rm_solar_ashrae_iam_f32` has the same arguments, with `float` in place of `double`. Only the number type changes.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `aoi` | `double` | degrees from the surface normal | light entry angle | [0, 180] |
  | `b0` | `double` | dimensionless | angle-loss coefficient | at least 0 |

- **Result:** `double`, written to `out`. IAM, dimensionless; zero at AOI at least 90 degrees.
- **Errors:** the function returns a non-zero code.
  - Cause: an input breaks its stated rule, or a calculated result is not finite. The code has kind 1 (`invalid_input`) or 2 (`no_value`).
  - Cause: a required pointer (`out`) is null. The code has kind 3 (`null_pointer`).
  - Correct: read `detail->field` and `detail->reason`, then change that input to be inside the limits of the Inputs table. `out` is not written on an error.
- **Example:** the block is the body of `main`. Add `#include <stdio.h>` and `#include "ricemath_solar.h"` before it.

```c
double result = 0;
int32_t code = rm_solar_ashrae_iam(60, 0.05, &result, NULL);
printf("code %d result %.12g\n", (int)code, result);
```

```text
code 0 result 0.95
```

- **Method:** Uses the ASHRAE light-entry fit based on the incidence angle cosine.

### `martin_ruiz_iam`

- **In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the Martin and Ruiz model to adjust direct light for this loss.

- **Call:**

  ```c
  int32_t rm_solar_martin_ruiz_iam(double aoi, double a_r, double *out, rm_solar_error_detail *detail);
  ```

- **Single precision:** `rm_solar_martin_ruiz_iam_f32` has the same arguments, with `float` in place of `double`. Only the number type changes.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `aoi` | `double` | degrees from the surface normal | light entry angle | [0, 180] |
  | `a_r` | `double` | dimensionless | angle-loss coefficient | greater than 0 |

- **Result:** `double`, written to `out`. IAM, dimensionless; zero at AOI at least 90 degrees.
- **Errors:** the function returns a non-zero code.
  - Cause: an input breaks its stated rule, or a calculated result is not finite. The code has kind 1 (`invalid_input`) or 2 (`no_value`).
  - Cause: a required pointer (`out`) is null. The code has kind 3 (`null_pointer`).
  - Correct: read `detail->field` and `detail->reason`, then change that input to be inside the limits of the Inputs table. `out` is not written on an error.
- **Example:** the block is the body of `main`. Add `#include <stdio.h>` and `#include "ricemath_solar.h"` before it.

```c
double result = 0;
int32_t code = rm_solar_martin_ruiz_iam(60, 0.16, &result, NULL);
printf("code %d result %.12g\n", (int)code, result);
```

```text
code 0 result 0.957912272084
```

- **Method:** Uses the Martin and Ruiz angle-loss model.

### `physical_iam`

- **In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the physical glass model to adjust direct light for this loss.

- **Call:**

  ```c
  int32_t rm_solar_physical_iam(double aoi, double n, double extinction, double thickness, double *out, rm_solar_error_detail *detail);
  ```

- **Single precision:** `rm_solar_physical_iam_f32` has the same arguments, with `float` in place of `double`. Only the number type changes.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `aoi` | `double` | degrees from the surface normal | light entry angle | [0, 180] |
  | `n` | `double` | dimensionless | glass refractive index | at least 1 |
  | `extinction` | `double` | 1/m | glass light absorption rate | at least 0 |
  | `thickness` | `double` | m | glass thickness | at least 0 |

- **Result:** `double`, written to `out`. IAM, dimensionless; zero at AOI at least 90 degrees.
- **Errors:** the function returns a non-zero code.
  - Cause: an input breaks its stated rule, or a calculated result is not finite. The code has kind 1 (`invalid_input`) or 2 (`no_value`).
  - Cause: a required pointer (`out`) is null. The code has kind 3 (`null_pointer`).
  - Correct: read `detail->field` and `detail->reason`, then change that input to be inside the limits of the Inputs table. `out` is not written on an error.
- **Example:** the block is the body of `main`. Add `#include <stdio.h>` and `#include "ricemath_solar.h"` before it.

```c
double result = 0;
int32_t code = rm_solar_physical_iam(60, 1.526, 4, 0.002, &result, NULL);
printf("code %d result %.12g\n", (int)code, result);
```

```text
code 0 result 0.946002914223
```

- **Method:** Combines Fresnel reflection at glass surfaces with Beer–Lambert absorption within the glass.

### `schlick_iam`

- **In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the Schlick model to adjust direct light for this loss.

- **Call:**

  ```c
  int32_t rm_solar_schlick_iam(double aoi, double *out, rm_solar_error_detail *detail);
  ```

- **Single precision:** `rm_solar_schlick_iam_f32` has the same arguments, with `float` in place of `double`. Only the number type changes.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `aoi` | `double` | degrees from the surface normal | light entry angle | [0, 180] |

- **Result:** `double`, written to `out`. IAM, dimensionless; zero at AOI at least 90 degrees.
- **Errors:** the function returns a non-zero code.
  - Cause: an input breaks its stated rule, or a calculated result is not finite. The code has kind 1 (`invalid_input`) or 2 (`no_value`).
  - Cause: a required pointer (`out`) is null. The code has kind 3 (`null_pointer`).
  - Correct: read `detail->field` and `detail->reason`, then change that input to be inside the limits of the Inputs table. `out` is not written on an error.
- **Example:** the block is the body of `main`. Add `#include <stdio.h>` and `#include "ricemath_solar.h"` before it.

```c
double result = 0;
int32_t code = rm_solar_schlick_iam(60, &result, NULL);
printf("code %d result %.12g\n", (int)code, result);
```

```text
code 0 result 0.96875
```

- **Method:** Uses the Schlick angle-loss model.

### `sapm_iam`

- **In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the Sandia polynomial model to adjust direct light for this loss.

- **Call:**

  ```c
  int32_t rm_solar_sapm_iam(double aoi, const double *b, double *out, rm_solar_error_detail *detail);
  ```

- **Single precision:** `rm_solar_sapm_iam_f32` has the same arguments, with `float` in place of `double`. Only the number type changes.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `aoi` | `double` | degrees from the surface normal | light entry angle | [0, 180] |
  | `b` | `const double *` | degrees raised to -i for coefficient i | six coefficients, all finite | exactly six values |

- **Result:** `double`, written to `out`. IAM, dimensionless; zero at AOI at least 90 degrees.
- **Errors:** the function returns a non-zero code.
  - Cause: an input breaks its stated rule, or a calculated result is not finite. The code has kind 1 (`invalid_input`) or 2 (`no_value`).
  - Cause: a required pointer (`b`, `out`) is null. The code has kind 3 (`null_pointer`).
  - Correct: read `detail->field` and `detail->reason`, then change that input to be inside the limits of the Inputs table. `out` is not written on an error.
- **Example:** the block is the body of `main`. Add `#include <stdio.h>` and `#include "ricemath_solar.h"` before it.

```c
const double b[6] = {1, -0.0024, 0.00031, -0.0000125, 0.00000021, -0.0000000014};
double result = 0;
int32_t code = rm_solar_sapm_iam(60, b, &result, NULL);
printf("code %d result %.12g\n", (int)code, result);
```

```text
code 0 result 0.90496
```

- **Method:** Evaluates the six supplied Sandia coefficients as a polynomial in the incidence angle.

### `table_iam`

- **In plain words:** Finds an angle loss factor from your own measurements. Use it when you have a table for the panel instead of model coefficients.

- **Call:**

  ```c
  int32_t rm_solar_table_iam(double aoi, const double *angles, uint32_t angles_len, const double *values, uint32_t values_len, double *out, rm_solar_error_detail *detail);
  ```

- **Single precision:** `rm_solar_table_iam_f32` has the same arguments, with `float` in place of `double`. Only the number type changes.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `aoi` | `double` | degrees from the surface normal | light entry angle | [0, 180] |
  | `angles` | `const double *` | see meaning | degrees; at least two strictly increasing table angles in [0, 90]. | see meaning |
  | `angles_len` | `uint32_t` | count | number of values in the array before it | equal to the other length |
  | `values` | `const double *` | see meaning | dimensionless; one finite nonnegative loss factor per angle. | see meaning |
  | `values_len` | `uint32_t` | count | number of values in the array before it | equal to the other length |

- **Result:** `double`, written to `out`. IAM, dimensionless; uses the first or last value outside the table angle span, including beyond 90 degrees.
- **Errors:** the function returns a non-zero code.
  - Cause: an input breaks its stated rule, or a calculated result is not finite. The code has kind 1 (`invalid_input`) or 2 (`no_value`).
  - Cause: a required pointer (`angles`, `values`, `out`) is null. The code has kind 3 (`null_pointer`).
  - Correct: read `detail->field` and `detail->reason`, then change that input to be inside the limits of the Inputs table. `out` is not written on an error.
- **Example:** the block is the body of `main`. Add `#include <stdio.h>` and `#include "ricemath_solar.h"` before it.

```c
const double angles[4] = {0, 30, 60, 90};
const double values[4] = {1, 0.99, 0.94, 0.5};
double result = 0;
int32_t code = rm_solar_table_iam(60, angles, 4, values, 4, &result, NULL);
printf("code %d result %.12g\n", (int)code, result);
```

```text
code 0 result 0.94
```

- **Method:** Uses straight-line interpolation between adjacent table points.

### `sandia_module_temperature`

- **In plain words:** Estimates how hot the panel back will get in sunlight. Use it to account for sunlight heating and wind cooling.

- **Call:**

  ```c
  int32_t rm_solar_sandia_module_temperature(double poa_global, double temp_air, double wind_speed, double a, double b, double *out, rm_solar_error_detail *detail);
  ```

- **Single precision:** `rm_solar_sandia_module_temperature_f32` has the same arguments, with `float` in place of `double`. Only the number type changes.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `poa_global` | `double` | W/m² | all sunlight on the panel | at least 0 |
  | `temp_air` | `double` | °C | surrounding air temperature | any finite value |
  | `wind_speed` | `double` | m/s | wind speed | at least 0 |
  | `a` | `double` | logarithmic fit coefficient | any finite value | a + b × wind_speed is dimensionless |
  | `b` | `double` | degrees raised to -i for coefficient i | six coefficients, all finite | exactly six values |

- **Result:** `double`, written to `out`. Temperature in °C.
- **Errors:** the function returns a non-zero code.
  - Cause: an input breaks its stated rule, or a calculated result is not finite. The code has kind 1 (`invalid_input`) or 2 (`no_value`).
  - Cause: a required pointer (`out`) is null. The code has kind 3 (`null_pointer`).
  - Correct: read `detail->field` and `detail->reason`, then change that input to be inside the limits of the Inputs table. `out` is not written on an error.
- **Example:** the block is the body of `main`. Add `#include <stdio.h>` and `#include "ricemath_solar.h"` before it.

```c
double result = 0;
int32_t code = rm_solar_sandia_module_temperature(800, 20, 2, -3.47, -0.0594, &result, NULL);
printf("code %d result %.12g\n", (int)code, result);
```

```text
code 0 result 42.1051746388
```

- **Method:** Uses the Sandia module model.

### `sandia_cell_temperature`

- **In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating and wind cooling.

- **Call:**

  ```c
  int32_t rm_solar_sandia_cell_temperature(double poa_global, double temp_air, double wind_speed, double a, double b, double delta_t, double *out, rm_solar_error_detail *detail);
  ```

- **Single precision:** `rm_solar_sandia_cell_temperature_f32` has the same arguments, with `float` in place of `double`. Only the number type changes.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `poa_global` | `double` | W/m² | all sunlight on the panel | at least 0 |
  | `temp_air` | `double` | °C | surrounding air temperature | any finite value |
  | `wind_speed` | `double` | m/s | wind speed | at least 0 |
  | `a` | `double` | logarithmic fit coefficient | any finite value | a + b × wind_speed is dimensionless |
  | `b` | `double` | degrees raised to -i for coefficient i | six coefficients, all finite | exactly six values |
  | `delta_t` | `double` | °C | cell minus module temperature at 1000 W/m² | any finite value |

- **Result:** `double`, written to `out`. Temperature in °C.
- **Errors:** the function returns a non-zero code.
  - Cause: an input breaks its stated rule, or a calculated result is not finite. The code has kind 1 (`invalid_input`) or 2 (`no_value`).
  - Cause: a required pointer (`out`) is null. The code has kind 3 (`null_pointer`).
  - Correct: read `detail->field` and `detail->reason`, then change that input to be inside the limits of the Inputs table. `out` is not written on an error.
- **Example:** the block is the body of `main`. Add `#include <stdio.h>` and `#include "ricemath_solar.h"` before it.

```c
double result = 0;
int32_t code = rm_solar_sandia_cell_temperature(800, 20, 2, -3.47, -0.0594, 3, &result, NULL);
printf("code %d result %.12g\n", (int)code, result);
```

```text
code 0 result 44.5051746388
```

- **Method:** Uses the Sandia module model with the cell temperature offset.

### `delta_t`

- **In plain words:** Gives the difference between terrestrial time and universal time, in seconds, for a decimal year. Pass the result as `delta_t` to the Sun position functions.

- **Call:**

  ```c
  int32_t rm_solar_delta_t(double year, double *out, rm_solar_error_detail *detail);
  ```

- **Single precision:** `rm_solar_delta_t_f32` has the same arguments, with `float` in place of `double`. Only the number type changes.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `year` | `double` | year | decimal year, for example 2024.5 | from -2000 to 6000 |

- **Result:** `double`, written to `out`. Terrestrial Time minus Universal Time, in seconds. Values for future years are predictions.
- **Errors:** the function returns a non-zero code.
  - Cause: `year` is not finite or is outside the limits. The code has kind 1 (`invalid_input`).
  - Cause: a required pointer (`out`) is null. The code has kind 3 (`null_pointer`).
  - Correct: read `detail->field` and `detail->reason`, then change `year` to be inside the limits. `out` is not written on an error.
- **Example:** the block is the body of `main`. Add `#include <stdio.h>` and `#include "ricemath_solar.h"` before it.

```c
double result = 0;
int32_t code = rm_solar_delta_t(2024.5, &result, NULL);
printf("code %d result %.12g\n", (int)code, result);
```

```text
code 0 result 74.16796225
```

- **Method:** Uses the piecewise polynomial fits for delta-T.

### `faiman_temperature`

- **In plain words:** Estimates how hot the panel will get in sunlight. Use it to account for sunlight heating and wind cooling.

- **Call:**

  ```c
  int32_t rm_solar_faiman_temperature(double poa_global, double temp_air, double wind_speed, double u0, double u1, double *out, rm_solar_error_detail *detail);
  ```

- **Single precision:** `rm_solar_faiman_temperature_f32` has the same arguments, with `float` in place of `double`. Only the number type changes.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `poa_global` | `double` | W/m² | all sunlight on the panel | at least 0 |
  | `temp_air` | `double` | °C | surrounding air temperature | any finite value |
  | `wind_speed` | `double` | m/s | wind speed | at least 0 |
  | `u0` | `double` | W/(m²·K) | heat loss without wind | greater than 0 |
  | `u1` | `double` | W/(m²·K) per m/s | added heat loss from wind | at least 0 |

- **Result:** `double`, written to `out`. Temperature in °C.
- **Errors:** the function returns a non-zero code.
  - Cause: an input breaks its stated rule, or a calculated result is not finite. The code has kind 1 (`invalid_input`) or 2 (`no_value`).
  - Cause: a required pointer (`out`) is null. The code has kind 3 (`null_pointer`).
  - Correct: read `detail->field` and `detail->reason`, then change that input to be inside the limits of the Inputs table. `out` is not written on an error.
- **Example:** the block is the body of `main`. Add `#include <stdio.h>` and `#include "ricemath_solar.h"` before it.

```c
double result = 0;
int32_t code = rm_solar_faiman_temperature(800, 20, 2, 25, 6.84, &result, NULL);
printf("code %d result %.12g\n", (int)code, result);
```

```text
code 0 result 40.6825232678
```

- **Method:** Uses the Faiman heat-loss model.

### `pvsyst_temperature`

- **In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating and wind cooling.

- **Call:**

  ```c
  int32_t rm_solar_pvsyst_temperature(double poa_global, double temp_air, double wind_speed, double u_c, double u_v, double module_efficiency, double alpha_absorption, double *out, rm_solar_error_detail *detail);
  ```

- **Single precision:** `rm_solar_pvsyst_temperature_f32` has the same arguments, with `float` in place of `double`. Only the number type changes.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `poa_global` | `double` | W/m² | all sunlight on the panel | at least 0 |
  | `temp_air` | `double` | °C | surrounding air temperature | any finite value |
  | `wind_speed` | `double` | m/s | wind speed | at least 0 |
  | `u_c` | `double` | W/(m²·K) | heat loss without wind | greater than 0 |
  | `u_v` | `double` | W/(m²·K) per m/s | added heat loss from wind | at least 0 |
  | `module_efficiency` | `double` | dimensionless | fraction converted to electricity | [0, 1) |
  | `alpha_absorption` | `double` | dimensionless | fraction of light absorbed | [0, 1] |

- **Result:** `double`, written to `out`. Temperature in °C.
- **Errors:** the function returns a non-zero code.
  - Cause: an input breaks its stated rule, or a calculated result is not finite. The code has kind 1 (`invalid_input`) or 2 (`no_value`).
  - Cause: a required pointer (`out`) is null. The code has kind 3 (`null_pointer`).
  - Correct: read `detail->field` and `detail->reason`, then change that input to be inside the limits of the Inputs table. `out` is not written on an error.
- **Example:** the block is the body of `main`. Add `#include <stdio.h>` and `#include "ricemath_solar.h"` before it.

```c
double result = 0;
int32_t code = rm_solar_pvsyst_temperature(800, 20, 2, 29, 0, 0.18, 0.9, &result, NULL);
printf("code %d result %.12g\n", (int)code, result);
```

```text
code 0 result 40.3586206897
```

- **Method:** Uses the PVsyst heat balance.

### `ross_temperature`

- **In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating with a panel temperature rating.

- **Call:**

  ```c
  int32_t rm_solar_ross_temperature(double poa_global, double temp_air, double noct, double *out, rm_solar_error_detail *detail);
  ```

- **Single precision:** `rm_solar_ross_temperature_f32` has the same arguments, with `float` in place of `double`. Only the number type changes.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `poa_global` | `double` | W/m² | all sunlight on the panel | at least 0 |
  | `temp_air` | `double` | °C | surrounding air temperature | any finite value |
  | `noct` | `double` | °C | nominal operating cell temperature | greater than 20, with a finite difference from 20 |

- **Result:** `double`, written to `out`. Temperature in °C.
- **Errors:** the function returns a non-zero code.
  - Cause: an input breaks its stated rule, or a calculated result is not finite. The code has kind 1 (`invalid_input`) or 2 (`no_value`).
  - Cause: a required pointer (`out`) is null. The code has kind 3 (`null_pointer`).
  - Correct: read `detail->field` and `detail->reason`, then change that input to be inside the limits of the Inputs table. `out` is not written on an error.
- **Example:** the block is the body of `main`. Add `#include <stdio.h>` and `#include "ricemath_solar.h"` before it.

```c
double result = 0;
int32_t code = rm_solar_ross_temperature(800, 20, 45, &result, NULL);
printf("code %d result %.12g\n", (int)code, result);
```

```text
code 0 result 45
```

- **Method:** Uses the Ross NOCT model.

### `noct_simple_temperature`

- **In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating with a panel temperature rating.

- **Call:**

  ```c
  int32_t rm_solar_noct_simple_temperature(double poa_global, double temp_air, double noct, double module_efficiency, double transmittance_absorptance, double *out, rm_solar_error_detail *detail);
  ```

- **Single precision:** `rm_solar_noct_simple_temperature_f32` has the same arguments, with `float` in place of `double`. Only the number type changes.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `poa_global` | `double` | W/m² | all sunlight on the panel | at least 0 |
  | `temp_air` | `double` | °C | surrounding air temperature | any finite value |
  | `noct` | `double` | °C | nominal operating cell temperature | greater than 20, with a finite difference from 20 |
  | `module_efficiency` | `double` | dimensionless | fraction converted to electricity | [0, 1) |
  | `transmittance_absorptance` | `double` | dimensionless | combined glass transmission and cell absorption | [T::MIN_POSITIVE, 1] |

- **Result:** `double`, written to `out`. Temperature in °C.
- **Errors:** the function returns a non-zero code.
  - Cause: an input breaks its stated rule, or a calculated result is not finite. The code has kind 1 (`invalid_input`) or 2 (`no_value`).
  - Cause: a required pointer (`out`) is null. The code has kind 3 (`null_pointer`).
  - Correct: read `detail->field` and `detail->reason`, then change that input to be inside the limits of the Inputs table. `out` is not written on an error.
- **Example:** the block is the body of `main`. Add `#include <stdio.h>` and `#include "ricemath_solar.h"` before it.

```c
double result = 0;
int32_t code = rm_solar_noct_simple_temperature(800, 20, 45, 0.18, 0.9, &result, NULL);
printf("code %d result %.12g\n", (int)code, result);
```

```text
code 0 result 40
```

- **Method:** Uses the simple NOCT heat balance.

### `generic_linear_temperature`

- **In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating and wind cooling.

- **Call:**

  ```c
  int32_t rm_solar_generic_linear_temperature(double poa_global, double temp_air, double wind_speed, double u_const, double du_wind, double module_efficiency, double absorptance, double *out, rm_solar_error_detail *detail);
  ```

- **Single precision:** `rm_solar_generic_linear_temperature_f32` has the same arguments, with `float` in place of `double`. Only the number type changes.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `poa_global` | `double` | W/m² | all sunlight on the panel | at least 0 |
  | `temp_air` | `double` | °C | surrounding air temperature | any finite value |
  | `wind_speed` | `double` | m/s | wind speed | at least 0 |
  | `u_const` | `double` | W/(m²·K) | heat loss without wind | greater than 0 |
  | `du_wind` | `double` | W/(m²·K) per m/s | added heat loss from wind | at least 0 |
  | `module_efficiency` | `double` | dimensionless | fraction converted to electricity | [0, 1) |
  | `absorptance` | `double` | dimensionless | fraction absorbed | [T::MIN_POSITIVE, 1] |

- **Result:** `double`, written to `out`. Temperature in °C.
- **Errors:** the function returns a non-zero code.
  - Cause: an input breaks its stated rule, or a calculated result is not finite. The code has kind 1 (`invalid_input`) or 2 (`no_value`).
  - Cause: a required pointer (`out`) is null. The code has kind 3 (`null_pointer`).
  - Correct: read `detail->field` and `detail->reason`, then change that input to be inside the limits of the Inputs table. `out` is not written on an error.
- **Example:** the block is the body of `main`. Add `#include <stdio.h>` and `#include "ricemath_solar.h"` before it.

```c
double result = 0;
int32_t code = rm_solar_generic_linear_temperature(800, 20, 2, 24.8, 4.3, 0.18, 0.9, &result, NULL);
printf("code %d result %.12g\n", (int)code, result);
```

```text
code 0 result 37.245508982
```

- **Method:** Uses the linear absorbed-power heat balance.

### `desoto_parameters`

- **In plain words:** Calculates the five circuit values of a solar module at the sunlight and cell temperature you give.

- **Call:**

  ```c
  int32_t rm_solar_desoto_parameters(double s, double t_cell, double alpha_sc, double a_ref, double il_ref, double i0_ref, double rsh_ref, double rs, double eg_ref, double deg_dt, rm_solar_desoto *out, rm_solar_error_detail *detail);
  ```

- **Single precision:** `rm_solar_desoto_parameters_f32` has the same arguments, with `float` in place of `double`. Only the number type changes.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `s` | `double` | W/m² | effective irradiance | at least 0 |
  | `t_cell` | `double` | °C | cell temperature | above -273.15 |
  | `alpha_sc` | `double` | A/K | short-circuit current temperature coefficient | any finite value |
  | `a_ref` | `double` | V | ideality factor at 25 °C | greater than 0 |
  | `il_ref` | `double` | A | photocurrent at 1000 W/m² and 25 °C | at least 0 |
  | `i0_ref` | `double` | A | saturation current at reference | greater than 0 |
  | `rsh_ref` | `double` | ohm | shunt resistance at reference | greater than 0, infinity allowed |
  | `rs` | `double` | ohm | series resistance | at least 0 |
  | `eg_ref` | `double` | eV | band gap at 25 °C | greater than 0 |
  | `deg_dt` | `double` | 1/K | band gap temperature coefficient | any finite value |

- **Result:** `rm_solar_desoto`, written to `out`. Fields: `il` (A), `i0` (A), `a` (V), `rs` (ohm), `rsh` (ohm).
- **Errors:** the function returns a non-zero code.
  - Cause: an input breaks its stated rule, or a calculated result is not finite. The code has kind 1 (`invalid_input`) or 2 (`no_value`).
  - Cause: a required pointer (`out`) is null. The code has kind 3 (`null_pointer`).
  - Correct: read `detail->field` and `detail->reason`, then change that input to be inside the limits of the Inputs table. `out` is not written on an error.
- **Example:** the block is the body of `main`. Add `#include <stdio.h>` and `#include "ricemath_solar.h"` before it.

```c
rm_solar_desoto r;
int32_t code = rm_solar_desoto_parameters(1000, 25, 0.003, 1.8, 6, 1e-10, 300, 0.3, 1.121, -0.0002677, &r, NULL);
printf("code %d il %.12g rsh %.12g\n", (int)code, r.il, r.rsh);
```

```text
code 0 il 6 rsh 300
```

- **Method:** Solves the single-diode circuit equation.

### `current_at_voltage`

- **In plain words:** Calculates the current a solar module gives at a terminal voltage.

- **Call:**

  ```c
  int32_t rm_solar_current_at_voltage(double v, double il, double i0, double a, double rs, double rsh, double *out, rm_solar_error_detail *detail);
  ```

- **Single precision:** `rm_solar_current_at_voltage_f32` has the same arguments, with `float` in place of `double`. Only the number type changes.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `v` | `double` | V | terminal voltage | at least 0 |
  | `il` | `double` | A | photocurrent | at least 0 |
  | `i0` | `double` | A | diode saturation current | greater than 0 |
  | `a` | `double` | V | modified ideality factor | greater than 0 |
  | `rs` | `double` | ohm | series resistance | at least 0 |
  | `rsh` | `double` | ohm | shunt resistance | greater than 0, infinity allowed |

- **Result:** `double`, written to `out`. Current in A.
- **Errors:** the function returns a non-zero code.
  - Cause: an input breaks its stated rule, or a calculated result is not finite. The code has kind 1 (`invalid_input`) or 2 (`no_value`).
  - Cause: a required pointer (`out`) is null. The code has kind 3 (`null_pointer`).
  - Correct: read `detail->field` and `detail->reason`, then change that input to be inside the limits of the Inputs table. `out` is not written on an error.
- **Example:** the block is the body of `main`. Add `#include <stdio.h>` and `#include "ricemath_solar.h"` before it.

```c
double result = 0;
int32_t code = rm_solar_current_at_voltage(30, 6, 1e-10, 1.8, 0.3, 300, &result, NULL);
printf("code %d result %.12g\n", (int)code, result);
```

```text
code 0 result 5.88949162523
```

- **Method:** Solves the single-diode circuit equation.

### `voltage_at_current`

- **In plain words:** Calculates the voltage a solar module gives at a current.

- **Call:**

  ```c
  int32_t rm_solar_voltage_at_current(double i, double il, double i0, double a, double rs, double rsh, double *out, rm_solar_error_detail *detail);
  ```

- **Single precision:** `rm_solar_voltage_at_current_f32` has the same arguments, with `float` in place of `double`. Only the number type changes.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `i` | `double` | A | current | from 0 to `il` |
  | `il` | `double` | A | photocurrent | at least 0 |
  | `i0` | `double` | A | diode saturation current | greater than 0 |
  | `a` | `double` | V | modified ideality factor | greater than 0 |
  | `rs` | `double` | ohm | series resistance | at least 0 |
  | `rsh` | `double` | ohm | shunt resistance | greater than 0, infinity allowed |

- **Result:** `double`, written to `out`. Voltage in V.
- **Errors:** the function returns a non-zero code.
  - Cause: an input breaks its stated rule, or a calculated result is not finite. The code has kind 1 (`invalid_input`) or 2 (`no_value`).
  - Cause: a required pointer (`out`) is null. The code has kind 3 (`null_pointer`).
  - Correct: read `detail->field` and `detail->reason`, then change that input to be inside the limits of the Inputs table. `out` is not written on an error.
- **Example:** the block is the body of `main`. Add `#include <stdio.h>` and `#include "ricemath_solar.h"` before it.

```c
double result = 0;
int32_t code = rm_solar_voltage_at_current(3, 6, 1e-10, 1.8, 0.3, 300, &result, NULL);
printf("code %d result %.12g\n", (int)code, result);
```

```text
code 0 result 42.4352072827
```

- **Method:** Solves the single-diode circuit equation.

### `open_circuit_voltage`

- **In plain words:** Calculates the voltage of a solar module with no current.

- **Call:**

  ```c
  int32_t rm_solar_open_circuit_voltage(double il, double i0, double a, double rs, double rsh, double *out, rm_solar_error_detail *detail);
  ```

- **Single precision:** `rm_solar_open_circuit_voltage_f32` has the same arguments, with `float` in place of `double`. Only the number type changes.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `il` | `double` | A | photocurrent | at least 0 |
  | `i0` | `double` | A | diode saturation current | greater than 0 |
  | `a` | `double` | V | modified ideality factor | greater than 0 |
  | `rs` | `double` | ohm | series resistance | at least 0 |
  | `rsh` | `double` | ohm | shunt resistance | greater than 0, infinity allowed |

- **Result:** `double`, written to `out`. Voltage in V.
- **Errors:** the function returns a non-zero code.
  - Cause: an input breaks its stated rule, or a calculated result is not finite. The code has kind 1 (`invalid_input`) or 2 (`no_value`).
  - Cause: a required pointer (`out`) is null. The code has kind 3 (`null_pointer`).
  - Correct: read `detail->field` and `detail->reason`, then change that input to be inside the limits of the Inputs table. `out` is not written on an error.
- **Example:** the block is the body of `main`. Add `#include <stdio.h>` and `#include "ricemath_solar.h"` before it.

```c
double result = 0;
int32_t code = rm_solar_open_circuit_voltage(6, 1e-10, 1.8, 0.3, 300, &result, NULL);
printf("code %d result %.12g\n", (int)code, result);
```

```text
code 0 result 44.6265096904
```

- **Method:** Solves the single-diode circuit equation.

### `short_circuit_current`

- **In plain words:** Calculates the current of a solar module with no voltage.

- **Call:**

  ```c
  int32_t rm_solar_short_circuit_current(double il, double i0, double a, double rs, double rsh, double *out, rm_solar_error_detail *detail);
  ```

- **Single precision:** `rm_solar_short_circuit_current_f32` has the same arguments, with `float` in place of `double`. Only the number type changes.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `il` | `double` | A | photocurrent | at least 0 |
  | `i0` | `double` | A | diode saturation current | greater than 0 |
  | `a` | `double` | V | modified ideality factor | greater than 0 |
  | `rs` | `double` | ohm | series resistance | at least 0 |
  | `rsh` | `double` | ohm | shunt resistance | greater than 0, infinity allowed |

- **Result:** `double`, written to `out`. Current in A.
- **Errors:** the function returns a non-zero code.
  - Cause: an input breaks its stated rule, or a calculated result is not finite. The code has kind 1 (`invalid_input`) or 2 (`no_value`).
  - Cause: a required pointer (`out`) is null. The code has kind 3 (`null_pointer`).
  - Correct: read `detail->field` and `detail->reason`, then change that input to be inside the limits of the Inputs table. `out` is not written on an error.
- **Example:** the block is the body of `main`. Add `#include <stdio.h>` and `#include "ricemath_solar.h"` before it.

```c
double result = 0;
int32_t code = rm_solar_short_circuit_current(6, 1e-10, 1.8, 0.3, 300, &result, NULL);
printf("code %d result %.12g\n", (int)code, result);
```

```text
code 0 result 5.99400599383
```

- **Method:** Solves the single-diode circuit equation.

### `max_power_point`

- **In plain words:** Finds the voltage and current where a solar module gives the most power.

- **Call:**

  ```c
  int32_t rm_solar_max_power_point(double il, double i0, double a, double rs, double rsh, rm_solar_max_power *out, rm_solar_error_detail *detail);
  ```

- **Single precision:** `rm_solar_max_power_point_f32` has the same arguments, with `float` in place of `double`. Only the number type changes.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `il` | `double` | A | photocurrent | at least 0 |
  | `i0` | `double` | A | diode saturation current | greater than 0 |
  | `a` | `double` | V | modified ideality factor | greater than 0 |
  | `rs` | `double` | ohm | series resistance | at least 0 |
  | `rsh` | `double` | ohm | shunt resistance | greater than 0, infinity allowed |

- **Result:** `rm_solar_max_power`, written to `out`. Fields: `v_mp` (V), `i_mp` (A), `p_mp` (W), `i_sc` (A), `v_oc` (V), `fill_factor` (no unit).
- **Errors:** the function returns a non-zero code.
  - Cause: an input breaks its stated rule, or a calculated result is not finite. The code has kind 1 (`invalid_input`) or 2 (`no_value`).
  - Cause: a required pointer (`out`) is null. The code has kind 3 (`null_pointer`).
  - Correct: read `detail->field` and `detail->reason`, then change that input to be inside the limits of the Inputs table. `out` is not written on an error.
- **Example:** the block is the body of `main`. Add `#include <stdio.h>` and `#include "ricemath_solar.h"` before it.

```c
rm_solar_max_power r;
int32_t code = rm_solar_max_power_point(6, 1e-10, 1.8, 0.3, 300, &r, NULL);
printf("code %d v_mp %.12g i_mp %.12g p_mp %.12g\n", (int)code, r.v_mp, r.i_mp, r.p_mp);
```

```text
code 0 v_mp 37.4478415827 i_mp 5.59407457502 p_mp 209.486018487
```

- **Method:** Solves the single-diode circuit equation.

## Bulk calls

The [guide to bulk data](guide/bulk-data.md) has examples for one column, a constant input, failed rows, chunks of a large file and threads, and a table of measured times.

Use a bulk call when you have a large table. The optional header `ricemath_solar_bulk.h` declares the calls. One call runs one function on all rows, so you do not make one call for each row. Each row has the same bits as the plain call of the same name. The functions are in the table of the Rust crate (`ricemath_solar::bulk::FUNCTIONS`); the C calls use the same function numbers and the same row codes. A bulk call has no formula of its own: each row is the plain function, so the sources of the method are in the "Sources" line of that function in [the function catalog](pages/functions.md).

### `bulk_function_id`

- **In plain words:** Gives the number of a function of the table from its name.

- **Call:**

  ```c
  int32_t rm_solar_bulk_function_id(const char *name, uint32_t *out, rm_solar_error_detail *detail);
  ```

- **Inputs:** `name` is the name of the plain function, for example `ross_temperature`.
- **Result:** `uint32_t`, written to `out`. The number is the same as in the Rust table and in Python.
- **Errors:** an unknown name gives kind 1 (`invalid_input`) and `out` is not written. A null pointer gives kind 3 (`null_pointer`).

### `bulk_call`

- **In plain words:** Runs one function of the table on many rows with one call.

- **Call:**

  ```c
  int32_t rm_solar_bulk_call(uint32_t function, uint64_t rows, const double *const *inputs, const uint64_t *input_lengths, double *const *outputs, int32_t *row_status, rm_solar_error_detail *detail);
  ```

- **Single precision:** `rm_solar_bulk_call_f32` has the same arguments with `float` in place of `double`.
- **Inputs:** `inputs` has one pointer for each input of the function, in the order of the plain function.
- **One value for every row:** set `input_lengths` to an array with one length for each input: `rows` for an array of rows, or `1` for an input whose one value is used for every row. Pass a null pointer for `input_lengths` when every input has `rows` values.
- **Results:** `outputs` has one pointer to `rows` results. `row_status` has `rows` codes: 0 ok, 1 invalid input, 2 no value, 3 other.
- **A bad row:** the call does not stop. The result of that row is NaN and its code is not 0. The other rows are computed.
- **Errors:** an unknown function number or a length that is not `rows` or 1 gives kind 1 (`invalid_input`); a null pointer gives kind 3 (`null_pointer`). Nothing is written then. With `rows` equal to 0 no array is read or written.
- **Threads:** the call has no state. Cut the rows into parts and call each part on its own thread; the arrays of results must not overlap.
- **Header:** the declarations are in the optional header `ricemath_solar_bulk.h`, which includes the plain header; the plain header does not change.

### `bulk_call_stats`

- **In plain words:** Runs a bulk call and makes statistics of the results in the same pass, for a very large table where you want only an answer about the results.

- **Call:**

  ```c
  int32_t rm_solar_bulk_call_stats(uint32_t function, uint64_t rows, const double *const *inputs, const uint64_t *input_lengths, double *const *outputs, int32_t *row_status, rm_solar_bulk_stats *stats, rm_solar_error_detail *detail);
  ```

- **Single precision:** `rm_solar_bulk_call_stats_f32` has `float` arrays.
- **No statistics:** `stats` NULL gives the status and the result bits of `rm_solar_bulk_call`.
- **The structure:** `size` is the first field: set it to `sizeof(rm_solar_bulk_stats)`. Another size gives kind 1 and nothing is written (the structure may grow in a later version). `parts` is a set of bits: 1 summary, 2 limits, 4 histogram, 8 groups. Zero the structure first: a zero summary is empty. The call adds to what the structure holds, so you can call it again for the next chunk.
- **Row numbers:** `first_row` is the number of the first row of this call in the whole file. The smallest and largest keep that whole-file row. For groups, `group_ids` has one group number for each row of the whole table.
- **Only the statistics:** pass NULL for `outputs` (or a NULL result pointer). `row_status` is still needed.
- **Merge:** `rm_solar_bulk_stats_merge(dst, src, detail)` adds `src` to `dst` (for example one structure for each thread). The two need the same parts, limits, histogram bins and edges, and group count. If not, you get kind 1 and `dst` is not changed.
- **What the statistics mean:** they describe the results of the formula, not the uncertainty of the inputs. A failed row is counted and left out. A percentile from a histogram is a range between two bin edges.
- **Sources:** the method and the references are those of `call_batch_stats` in [the function catalog](pages/functions.md) and in spec/bulk.yaml; the C layer calculates nothing a second time.
- **Build:** statistics need the `std` feature of the C library (the default); without it a non-NULL `stats` gives kind 1.
- **Example:**

```c
#include <stdio.h>
#include "ricemath_solar_bulk.h"

int main(void) {
uint32_t id = 0;
double ghi[2] = {800.0, -1.0}, ambient[1] = {20.0}, noct[1] = {45.0}, out[2] = {0.0, 0.0};
const double *inputs[3] = {ghi, ambient, noct};
const uint64_t lengths[3] = {2, 1, 1};
double *outputs[1] = {out};
int32_t status[2] = {0, 0};
int32_t code = rm_solar_bulk_function_id("ross_temperature", &id, NULL);
if (code == 0) {
    code = rm_solar_bulk_call(id, 2, inputs, lengths, outputs, status, NULL);
}
printf("code %d first %.1f status %d %d\n", (int)code, out[0], (int)status[0], (int)status[1]);
return 0;
}
```

```text
code 0 first 45.0 status 0 1
```

## Errors

Every function returns an `int32_t` code:

| Code | Meaning |
|---|---|
| 0 | success |
| `kind + 256 * (position + 1)` | failure of the zero-based C argument `position` |
| `kind` | failure with no argument |

The kinds are:

| Kind | Name | Meaning |
|---|---|---|
| 1 | `invalid_input` | an input breaks its limit |
| 2 | `no_value` | the inputs are valid, but the model has no value for them |
| 3 | `null_pointer` | a required pointer is null |
| 4 | `panic` | the Rust code stopped (only with the standard library) |
| 5 | `unknown_error` | any other failure |

`rm_solar_error_kind(code)` gives the kind. `rm_solar_error_kind_name(code)` gives its name.
A field of a struct argument counts as the position of that argument.
Example: 769 is 1 + 256 * (2 + 1). It is `invalid_input` for the argument at position 2 of
`rm_solar_solar_position`, which is `site`. A NaN latitude causes it.

How to read the error detail:

- Pass a pointer to a `rm_solar_error_detail` as the last argument. Pass `NULL` when you do not need it.
- On success the struct is all zero.
- `code` is the same code that the function returned.
- `field` is the name of the input in the Rust crate (for example `latitude`). The code gives the C argument
  (for example `site`).
- `reason` is a text. It is the text of the Rust error, or `the pointer is null`.
- `set` has one bit for each number: `RM_SOLAR_DETAIL_EXPECTED`, `RM_SOLAR_DETAIL_FOUND`,
  `RM_SOLAR_DETAIL_INDEX`, `RM_SOLAR_DETAIL_EXPECTED_VALUE` and `RM_SOLAR_DETAIL_FOUND_VALUE`.
  A number is valid only when its bit is set. The errors of this crate hold no number now, so no bit is set.
- Use one struct for each call in progress. It must not overlap another argument.

Rules:

- `out` is written only when the code is 0.
- A required null pointer gives kind 3. A null `detail` never gives kind 3.
- With the standard library, a panic is caught and gives kind 4.
- The library keeps no state. Calls can run at the same time on any thread.
- Returned strings are static. Do not free them.

## Number types

C accepts three forms for a real input. The plain function uses `double`. A name ending in
`_f32` takes and returns `float`. A name ending in `_ratio` takes `rm_ratio { int64_t num;
int64_t den; }` for each real input and returns the exact reduced ratio. A zero denominator
is an invalid input. A result whose numerator or positive denominator does not fit in
`int64_t` gives a no-value error and leaves the output untouched.

The `_i64` form takes `int64_t` for each real input and gives the same exact ratio as
`_ratio`. An `int32_t` enters it without loss. This form is necessary because C silently
converts `int64_t` to `double`, including integers above 2^53 that `double` cannot hold.
The exact forms preserve 2^53 + 1 when the result fits; they never round it to 2^53.

```c
float single = 0;
rm_ratio ratio = {0, 1};
rm_solar_absolute_air_mass_f32(2, 101325, &single, NULL); /* 2 */
rm_solar_absolute_air_mass_ratio((rm_ratio){2, 1}, (rm_ratio){101325, 1},
                                &ratio, NULL); /* 2/1 */
rm_solar_absolute_air_mass_i64(2, 101325, &ratio, NULL); /* 2/1 */
printf("f32 %.0f ratio %lld/%lld\n", (double)single,
       (long long)ratio.num, (long long)ratio.den);
```

```text
f32 2 ratio 2/1
```

The [shared index](number-forms.tsv) decides which forms exist: `-` means no form.
The [C omissions](c-number-form-omissions.md) name the batch forms without a C entry point;
converting their lists needs caller workspace. Existing C array functions keep their native
`float` forms. No library allocation is needed. The batch rows are the only rounded ratio
rows in the present index, and have no C ratio form.

### Structs

All fields are `double` unless the name ends in `_f32`. The `_f32` structs have `float` fields.

- `rm_solar_site` (6 fields): `latitude` degrees, north positive; `longitude` degrees, east positive;
  `elevation` metres; `pressure` millibar; `temperature` degrees Celsius; `atmospheric_refraction` degrees.
- `rm_solar_geocentric` (11 fields, angles in degrees): `heliocentric_longitude`, `heliocentric_latitude`,
  `radius_vector` (astronomical units), `nutation_longitude`, `nutation_obliquity`, `true_obliquity`,
  `apparent_longitude`, `apparent_sidereal_time`, `right_ascension`, `declination`,
  `equation_of_time` (minutes).
- `rm_solar_topocentric` (7 fields, degrees): `hour_angle`, `right_ascension`, `declination`,
  `elevation_uncorrected`, `elevation`, `zenith`, `azimuth`.
- `rm_solar_components` and `rm_solar_components_f32` (W/m^2): `ghi`, `dni`, `dhi`.
- `rm_solar_surface_orientation` and `_f32` (degrees): `surface_tilt`, `surface_azimuth`.
- `rm_solar_sun_times`: `transit`, `sunrise`, `sunset` as UT day fractions.
- `rm_solar_analytic_position` and `_f32` (degrees): `zenith`, `azimuth`.
- `rm_solar_error_detail`: see [Errors](#errors).

Array arguments (`sapm_iam`, `table_iam`): each pointer must point to aligned, initialised storage of
the stated length. A null array pointer gives a null-pointer error, also when the count is zero.
`sapm_iam` reads exactly six values. `table_iam` takes a `uint32_t` length for each array.
Unequal lengths give an invalid-input error for `values`.

## Accuracy

The Rust core does all solar calculations, and the C results keep the bits of its results.
The validation report of the core compares each public function with independent reference values.
For example, a reference calculation with mpmath at 70 digits checks the formulas.
The report gives, for each function, the largest error that was found.
That error is divided by the spacing of the number type and by the size of the result.
It is not in degrees, and it is not a bound on the relative error for all inputs.
Read the
[validation report](https://github.com/ricemath/ricemath-solar/blob/main/docs/validation-report.json)
for the numbers. The C tests also compare the C result with the Rust result bit by bit.

## Release notes

Newest first. The full list is in
[CHANGELOG.md](https://github.com/ricemath/ricemath-solar/blob/main/CHANGELOG.md).

### Unreleased

- The C library builds from a checkout as a static and a shared library.
- More functions are available: sunrise and sunset, simple Sun directions, daily sunlight energy,
  tracker movement and shade between panel rows.
- More models split sunlight into direct and scattered parts. Helpers combine measured parts or
  calculate a missing part.
- More models estimate scattered light on sloped panels, light entry losses and cell temperature.

### Rust crate 0.1.1 and 0.1.0 (2026-12-08)

- The Rust crate `ricemath-solar` is on crates.io. The C library wraps its functions.

## Numbers with an uncertainty

Each number can come with a standard deviation (std_dev), which says how far the number may be wrong.
The optional header `ricemath_solar_uncertain.h` adds a measured call for each function that takes real
numbers. Include it after, or instead of, `ricemath_solar.h`. The plain calls do not change.

The name of a measured call is the plain name plus `_u`. The `f32` form is the plain `_f32` name plus `_u`.
The parameters keep the plain order. Each real input becomes an `rm_measured` (`value`, `std_dev`).
Other arguments, such as integers, stay as they are. The result is one `rm_measured_out`
(`value`, `std_dev`, `note`), or a structure with one such field for each plain field.
The error detail pointer stays last, where the plain call has it. It can be NULL.

| plain call | measured call |
|---|---|
| `rm_solar_sandia_module_temperature(poa, air, wind, a, b, &out, NULL)` | `rm_solar_sandia_module_temperature_u(poa, air, wind, a, b, &out, NULL)` |
| `double poa = 800;` | `rm_measured poa = {800, 5};` |
| `double out;` | `rm_measured_out out;` |

Two functions that the Rust library had in the measured form before the C library are now in the header.
`rm_solar_airmass_kasten1966_u` and `rm_solar_airmass_kasten1966_f32_u` take one `rm_measured` zenith and give
one `rm_measured_out`. `rm_solar_perez_components_u` takes the eight inputs of `rm_solar_perez_components` as
`rm_measured` values and gives an `rm_solar_perez_parts_measured_out` (`isotropic`, `circumsolar`, `horizon`).
The Perez measured form has no `f32` form, because the Rust form takes `f64` only. The calls
`rm_solar_airmass_kasten1966_propagate` and `rm_solar_perez_components_propagate` take arrays of values and
standard deviations, an optional correlation matrix, and give the gradient.

Units are the same as in the plain call. The std_dev has the unit of its value, and it is 0 or more.
A std_dev of 0 means the input is exact. The nominal values follow the same limits as the plain call.

Always inspect `note` after a call that returns 0:

- Note 0: nothing to report.
- Kind 1, near_limit: the input at position `note / 256 - 1` is within 2 standard deviations of a limit or
  a corner, so the std_dev may be too small. The status is still 0 and the value is valid.
- Kind 2, unavailable: this output cannot be found because of a jump. Its `value` and `std_dev` are NaN.
  The other outputs of the same call stay valid.
- `rm_solar_note_text(note)` returns text for a note.

A call fails with a non-zero status when a std_dev is negative or NaN (the detail field is `std_dev`),
when a nominal value is outside its range, when a required pointer is NULL, or when the jump leaves no
output. On a failure the output memory is not changed.

This example runs the plain call, the measured call, a call near a limit, a bad std_dev and the
lower-level call:

```c
#include "ricemath_solar_uncertain.h"
#include <stdio.h>
/* Print the result of a measured call and its note. */
static void show(const char *label, const rm_measured_out *r) {
    printf("%s %.6g +/- %.6g note %d (%s)\n", label, r->value, r->std_dev, (int)r->note,
           r->note == 0 ? "nothing to report" : rm_solar_note_text(r->note));
}
int main(void) {
    rm_solar_error_detail detail = {0};
    double plain = 0;
    rm_measured_out out = {0};
    rm_measured exact_a = {2, 0}, exact_b = {-3.56, 0}, exact_c = {-0.075, 0};
    int32_t code = rm_solar_sandia_module_temperature(800, 25, 2, -3.56, -0.075, &plain, NULL);
    if (code != 0) { return 1; }
    printf("plain %.6g\n", plain);
    rm_measured poa = {800, 5}, air = {25, 0.5};
    code = rm_solar_sandia_module_temperature_u(poa, air, exact_a, exact_b, exact_c, &out, NULL);
    if (code != 0) { return 1; }
    show("measured", &out);
    /* An input within 2 standard deviations of its limit gives status 0 and a note. */
    rm_measured dim = {1, 10};
    code = rm_solar_sandia_module_temperature_u(dim, air, exact_a, exact_b, exact_c, &out, NULL);
    printf("near the limit: status %d\n", (int)code);
    show("measured", &out);
    /* A bad standard deviation is an error: the status and detail name std_dev. */
    rm_measured bad = {800, -1};
    code = rm_solar_sandia_module_temperature_u(bad, air, exact_a, exact_b, exact_c, &out, &detail);
    printf("bad std_dev: status %d field %s\n", (int)code, detail.field);
    /* The lower-level form: arrays, an optional correlation matrix and the gradient. */
    double value[5] = {800, 25, 2, -3.56, -0.075}, std_dev[5] = {5, 0.5, 0, 0, 0};
    double o_value = 0, o_std_dev = 0, grad[5] = {0};
    int32_t o_note = 0;
    code = rm_solar_sandia_module_temperature_propagate(value, std_dev, NULL, &o_value, &o_std_dev,
                                                        &o_note, grad, NULL);
    if (code != 0) { return 1; }
    printf("propagate %.6g +/- %.6g note %d d/d(poa_global) %.6g\n", o_value, o_std_dev,
           (int)o_note, grad[0]);
    return 0;
}
```

Output:

```text
plain 44.582
measured 44.582 +/- 0.514761 note 0 (nothing to report)
near the limit: status 0
measured 25.0245 +/- 0.5567 note 257 (near_limit at input position 0)
bad std_dev: status 513 field std_dev
propagate 44.582 +/- 0.514761 note 0 d/d(poa_global) 0.0244775
```

The lower-level form is last. `rm_solar_<name>_propagate` takes arrays of values and std_dev, an optional
correlation matrix (NULL for no correlation), and gives the output, its std_dev, its note and the gradient
of the output with respect to each input. The measured calls use it. The last part of the example shows it.

## Help

Report a fault or ask a question on the
[issues page](https://github.com/ricemath/ricemath-solar/issues).

## Remaining Rust measured adapters

`disc_kn_u`: not exported, the C form comes with its own task.
`disc_u`: not exported, the C form comes with its own task.
`current_at_voltage_u`: not exported, the C form comes with its own task.
`voltage_at_current_u`: not exported, the C form comes with its own task.
`open_circuit_voltage_u`: not exported, the C form comes with its own task.
`short_circuit_current_u`: not exported, the C form comes with its own task.
`julian_day_u`: not exported, the C form comes with its own task.
`sapm_iam_u`: not exported, the C form comes with its own task.
`desoto_parameters_u`: not exported, the C form comes with its own task.
`max_power_point_u`: not exported, the C form comes with its own task.
`panel_energy_day_u`: not exported, the C form comes with its own task.


## Technical notes

For people who build or change the C library.

- `capi/` is a Rust crate with the crate types `staticlib`, `cdylib` and `rlib`. It holds no formula.
- The header is made by `python3 -I tools/gen_capi.py`. The gate checks that the header is current.
- The no_std static library holds a panic handler, so firmware links one Rust static library only:

  ```sh
  cargo rustc --release -p ricemath-solar-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf
  ```

- Layout of `rm_solar_error_detail` (size 208): `code` (offset 0, `int32_t`), `set` (4, `uint32_t`),
  `expected` (8), `found` (16), `index` (24), `expected_value` (32, double), `found_value` (40, double),
  `field` (48, `char[32]`), `reason` (80, `char[128]`).
- The gate builds `capi/tests/smoke.c` with `-std=c99 -Wall -Wextra -Werror -pedantic`, builds
  `capi/examples/example.c` with the static and the shared library, and compares its output with the
  block in [Quick start](#quick-start).
- The test `capi/tests/page_examples.rs` extracts each `c` block of this page, builds it, runs it and
  compares its output with the `text` block after it.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-solar/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-solar/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
