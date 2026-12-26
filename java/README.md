# RiceMath Solar for Java
**Languages:** [Rust](https://github.com/ricemath/ricemath-solar/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-solar/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-solar/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-solar/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-solar/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-solar/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-solar/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-solar/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-solar/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-solar/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-solar/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-solar/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-solar/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-solar/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-solar/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-solar/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-solar/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-solar/blob/main/docs/pages/under-construction.md#vb)

This library helps you estimate sunlight on a solar panel.
It finds the Sun position, estimates sunlight on a sloped surface, and calculates panel temperature.
Use Java 22 or later. The package uses the standard Foreign Function and Memory API.
It needs no JNI code or third-party Java package.

## Install

The package is not on Maven Central yet. Until then, build it from the source. Download or clone the [Java source](https://github.com/ricemath/ricemath-solar/tree/main/java).
Build the C library and Java classes from the repository root:

```sh
cargo build --release -p ricemath-solar-capi
mkdir -p target/java/classes
javac --release 22 -Xlint:all -Werror -d target/java/classes java/src/main/java/com/ricemath/solar/*.java
jar --create --file target/java/ricemath-solar.jar -C target/java/classes .
```

Use `target/java/ricemath-solar.jar` on your class path.
Set `-Dricemath.solar.lib` to the absolute path of the C shared library.
Its name is `libricemath_solar_capi.so` on Linux, `libricemath_solar_capi.dylib` on macOS,
and `ricemath_solar_capi.dll` on Windows.
The Java and C libraries must have matching versions and the same machine architecture.
Run Java with `--enable-native-access=ALL-UNNAMED`.

When the package is on Maven Central, this command installs it. The jar will hold the C library for each platform:

Maven:

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-solar</artifactId>
  <version>0.1.2</version>
</dependency>
```

Gradle (Groovy or Kotlin script):

```
implementation("com.ricemath:ricemath-solar:0.1.2")
```

Platforms in the jar (folder `native/<os>-<arch>/`):

- Linux x86_64 and aarch64
- macOS x86_64 and aarch64
- Windows x86_64

The loader writes the library of your platform to a private temporary folder of the process, loads it,
and removes it when the process ends. On another platform it stops with an error that names the platform
and the property `ricemath.solar.lib`.

The loader first uses `ricemath.solar.lib`, then `RICEMATH_SOLAR_LIB`.
If neither is set, it looks for `/native/<os>-<arch>/` followed by the shared library name in the jar.
A packed library is extracted to a private temporary folder for loading and removed at the end.
If there is no packed library, it uses the system library path (`java.library.path`).
An explicit path that fails gives an error. It does not silently load a different library.

## Complete example

Save this as `Example.java`:

```java
import com.ricemath.solar.Solar;
import com.ricemath.solar.SolarException;

public class Example {
    public static void main(String[] args) {
        System.out.printf(java.util.Locale.ROOT, "Julian day: %.1f%n", Solar.julianDay(2000, 1, 1.5));
        try {
            Solar.relativeAirMass(-1.0);
        } catch (SolarException error) {
            System.out.println(error.kind() + ": " + error.field());
        }
    }
}
```

Compile and run on Linux from the repository root:

```sh
javac --release 22 -cp target/java/ricemath-solar.jar -d target/java/classes Example.java
java --enable-native-access=ALL-UNNAMED -Dricemath.solar.lib="$PWD/target/release/libricemath_solar_capi.so" -cp target/java/ricemath-solar.jar:target/java/classes Example
```

On Windows, separate class path entries with `;`.
The output is:

```text
Julian day: 2451545.0
INVALID_INPUT: zenith
```

## Statistics in a bulk call

Java has no optional parameters, so `Bulk.callStats(name, inputs, out, status, options)` is a second
method; `Bulk.call` does not change. `options` is a `Bulk.StatsOptions`; `StatsOptions.none()` asks for
nothing and gives the result of `Bulk.call`. The result is a `Bulk.Stats` with the named fields
`summary()`, `limits()`, `histogramCounts()` and `groups()`, calculated by the C library in the same pass.
`Bulk.merge(first, second)` joins the statistics of two parts. The statistics describe the results of the
formula, not the uncertainty of the inputs.

## Errors and memory

A failed calculation throws the unchecked `SolarException`.
`kind()` is one of `INVALID_INPUT`, `NO_VALUE`, `NULL_POINTER`, `PANIC` or `UNKNOWN_ERROR`.
`field()` names the input, and `reason()` explains the failure.
`position()` gives the zero-based C argument position, or -1 when none is given.
`set()` tells you which numeric details are present: 1 for `expected()`, 2 for `found()`,
4 for `index()`, 8 for `expectedValue()`, and 16 for `foundValue()`.
Unsigned C counts and indices use the bit pattern of a Java `long`.
Use `Long.toUnsignedString` to display a count that exceeds `Long.MAX_VALUE`.
The exception owns a copy of its details. It remains usable after the call.
An array with fewer or more than six SAPM coefficients throws `IllegalArgumentException`.
Null Java objects throw `NullPointerException` before a C call.

Each call uses a confined arena and frees its temporary native memory before it returns.
Returned records contain Java numbers only.
Calls may run on several threads. Do not mutate an input array while a call copies it.

## Methods and units

Call static methods on `Solar` from `com.ricemath.solar`.
Names use lowerCamelCase. Parameters follow the order shown below.
The `double` form uses 64-bit inputs and results.
Every C `_f32` form is an overload with `float` inputs and results.
Time and SPA methods use `double` only.
Arrays are `double[]` or `float[]`; their lengths are passed to C for you.
`sapmIam` needs exactly six coefficients.
Records are nested in `Solar`: `Site`, `Geocentric`, `Topocentric`, `Components`,
`SurfaceOrientation`, `SunTimes`, and `AnalyticPosition`.
The 32-bit result records add `F32` to the name.
Record components use lowerCamelCase and follow the C field order.
A `Site` takes latitude and longitude in degrees, elevation in metres, pressure in millibar,
temperature in degrees Celsius, and atmospheric refraction in degrees, in that order.

All angles are degrees unless a method says otherwise.
Zenith is measured from straight up. Azimuth is measured eastward from north.
Irradiance is W/m². Temperature is degrees Celsius. Wind speed is m/s.
All scalar inputs must be finite and satisfy the bounds below.
The smallest positive normal value is `Double.MIN_NORMAL` or `Float.MIN_NORMAL`, according to the overload.

### julianDay

**In plain words:** Turns a calendar date into a continuous day count. Use it to supply a time to a Sun position calculation.

**Inputs:**

- `year`: year number; calendar year; integer [-2000, 6000].
- `month`: month number; January is 1; integer [1, 12].
- `day`: days; day of month with a fraction for time; [1, 32).

**Result:** Julian day in days. Year 0 means 1 BCE. Days after the end of a month roll into the next month.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses the Julian calendar before 1582-10-15 and the Gregorian calendar from that date.

### unixToJulianDay

**In plain words:** Turns a computer time stamp into a continuous day count. Use it when your time is in seconds since 1970.

**Inputs:**

- `seconds`: seconds since 1970-01-01 00:00 UTC; any finite value; leap seconds are not counted.

**Result:** Julian day in days.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Converts Unix seconds to days and adds the epoch offset.

### spaGeocentric

**In plain words:** Finds the Sun position as seen from the centre of Earth. Calculate it once when several sites need the position at the same time.

**Inputs:**

- `jd`: UT days; Julian day; [990557.5, 3912880.5].
- `deltaT`: seconds; TT minus UT; [-8000, 8000].

**Result:** `Geocentric`: heliocentric_longitude, heliocentric_latitude, nutation_longitude, nutation_obliquity, true_obliquity, apparent_longitude, apparent_sidereal_time, right_ascension and declination in degrees; radius_vector in AU; equation_of_time in minutes.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses the geocentric part of the Reda and Andreas solar position algorithm.

### spaTopocentric

**In plain words:** Finds where the Sun appears in the sky at your site. Use it after you calculate the position from the centre of Earth.

**Inputs:**

- `geocentric`: `Geocentric`; right_ascension and apparent_sidereal_time: any finite degrees; declination: [-90, 90] degrees; radius_vector: greater than 0 AU; other fields are unused.
- `site`: `Site`, the observer location and air conditions:
  - `latitude`: degrees north; site latitude; [-90, 90].
  - `longitude`: degrees east; site longitude; [-180, 180].
  - `elevation`: m above sea level; site height; at least -6500000.
  - `pressure`: millibar (hPa); local air pressure; (0, 5000].
  - `temperature`: °C; local air temperature; [-273, 6000].
  - `atmosphericRefraction`: degrees; air bending at sunrise and sunset; [-5, 5].

**Result:** `Topocentric`: hour_angle, right_ascension, declination, elevation_uncorrected, elevation, zenith and azimuth in degrees; azimuth runs eastward from north.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Applies SPA parallax and air refraction corrections.

### solarPosition

**In plain words:** Finds where the Sun appears in the sky at a place and time. Use it to choose the direction of a panel.

**Inputs:**

- `jd`: UT days; Julian day; [990557.5, 3912880.5].
- `deltaT`: seconds; TT minus UT; [-8000, 8000].
- `site`: `Site`, the observer location and air conditions:
  - `latitude`: degrees north; site latitude; [-90, 90].
  - `longitude`: degrees east; site longitude; [-180, 180].
  - `elevation`: m above sea level; site height; at least -6500000.
  - `pressure`: millibar (hPa); local air pressure; (0, 5000].
  - `temperature`: °C; local air temperature; [-273, 6000].
  - `atmosphericRefraction`: degrees; air bending at sunrise and sunset; [-5, 5].

**Result:** `Topocentric`: hour_angle, right_ascension, declination, elevation_uncorrected, elevation, zenith and azimuth in degrees.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Runs both parts of the Reda and Andreas solar position algorithm.

### sunRiseTransitSet

**In plain words:** Estimates sunrise, local solar noon and sunset for one day. Use it to find the hours with daylight.

**Inputs:**

- `jd_0h_ut`: UT days; Julian day at midnight, ending in .5; [990557.5, 3912880.5], with both neighbouring days in that range.
- `deltaT`: seconds; TT minus UT; [-8000, 8000].
- `site`: `Site`, the observer location and air conditions:
  - `latitude`: degrees north; site latitude; [-90, 90].
  - `longitude`: degrees east; site longitude; [-180, 180].
  - `elevation`: m above sea level; site height; at least -6500000.
  - `pressure`: millibar (hPa); local air pressure; (0, 5000].
  - `temperature`: °C; local air temperature; [-273, 6000].
  - `atmosphericRefraction`: degrees; air bending at sunrise and sunset; [-5, 5].

**Result:** `SunTimes`: sunrise, transit and sunset as UT day fractions relative to the supplied midnight; corrections may move events outside [0, 1), and events can cross midnight.

**It fails when:** An input breaks its stated rule, a neighbouring day is outside the SPA range, no sunrise or sunset crossing exists (including polar day, polar night or tangency), or a result is not finite.

**Method:** Interpolates three SPA days and applies one event correction at a fixed -0.8333 degree horizon.

### hourAngle

**In plain words:** Tells you how far the Sun is from local solar noon. Use it before a simple Sun direction calculation.

**Inputs:**

- `hoursUt`: UT hours since midnight; [0, 24].
- `longitude`: degrees east; site longitude; [-180, 180].
- `equationOfTime`: minutes; apparent minus mean solar time; [-30, 30].

**Result:** Hour angle in degrees, [-180, 180).

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Adjusts UT for longitude and the equation of time.

### analyticSunPosition

**In plain words:** Finds a simple Sun direction from its seasonal position and time of day. Use it when you do not need air bending or observer-distance corrections.

**Inputs:**

- `latitude`: degrees north; site latitude; [-90, 90].
- `declination`: degrees; Sun angle north of the equator; [-24, 24].
- `hourAngle`: degrees; Sun angle relative to local noon; [-180, 180].

**Result:** Pair (zenith, azimuth) in degrees; azimuth [0, 360), using the SPA direction convention at straight up or straight down.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Rotates equatorial coordinates into the local sky.

### sunsetHourAngle

**In plain words:** Finds how far after solar noon sunset occurs. Use it to estimate day length without air bending.

**Inputs:**

- `latitude`: degrees north; site latitude; [-90, 90].
- `declination`: degrees; Sun angle north of the equator; [-24, 24].

**Result:** Sunset hour angle in degrees; 180 for polar day and 0 for polar night.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses the geometric horizon with polar limits.

### dailyExtraterrestrialHorizontal

**In plain words:** Estimates the sunlight energy for a whole day before air weakens it. Use it as a reference for daily sunlight on level ground.

**Inputs:**

- `latitude`: degrees north; site latitude; [-90, 90].
- `declination`: degrees; Sun angle north of the equator; [-24, 24].
- `dniExtra`: W/m²; sunlight outside the atmosphere, held constant for the day; at least 0.

**Result:** Daily horizontal irradiation in Wh/m².

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Integrates geometric sunlight from sunrise to sunset.

### cosAngleOfIncidence

**In plain words:** Tells you how directly sunlight strikes a surface. Use it to compare panel directions.

**Inputs:**

- `surfaceTilt`: degrees; surface slope; [0, 180].
- `surfaceAzimuth`: degrees eastward from north; surface direction; [-360, 360].
- `solarZenith`: degrees from vertical; Sun position; [0, 180].
- `solarAzimuth`: degrees eastward from north; Sun direction; [-360, 360].

**Result:** Dimensionless cosine in [-1, 1]; negative means the Sun is behind the surface.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Takes the dot product of the Sun direction and the surface normal.

### relativeAirMass

**In plain words:** Estimates how much air sunlight passes through. Use it to estimate how strongly the air weakens sunlight.

**Inputs:**

- `zenith`: degrees from vertical; Sun position; [0, 180].

**Result:** Relative air mass, dimensionless.

**It fails when:** Zenith is not finite or outside [0, 180], or the Sun is below the horizon (zenith greater than 90 degrees).

**Method:** Uses the Kasten and Young model.

### absoluteAirMass

**In plain words:** Adjusts the sunlight path through air for local pressure. Use it at a site above or below sea level.

**Inputs:**

- `relativeAirMass`: dimensionless; uncorrected air mass; greater than 0.
- `pressure`: Pa; local air pressure; greater than 0.

**Result:** Pressure-corrected air mass, dimensionless.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Scales relative air mass by pressure relative to 101325 Pa.

### extraterrestrialIrradiance

**In plain words:** Estimates sunlight power outside the air around Earth for a day of the year. Use it as the starting light level for a sunlight model.

**Inputs:**

- `dayOfYear`: days; January 1 at midnight is 1; [1, 367).
- `solarConstant`: W/m²; reference sunlight power; greater than 0.

**Result:** Direct normal irradiance in W/m².

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses the Spencer seasonal series.

### trackerIdealRotation

**In plain words:** Finds the turn that points a panel toward the Sun around one axis. Use it before you apply movement limits or row shade control.

**Inputs:**

- `solarZenith`: degrees from vertical; Sun position; [0, 180].
- `solarAzimuth`: degrees eastward from north; Sun direction; [-360, 360].
- `axisTilt`: degrees; axis slope above horizontal; [0, 90).
- `axisAzimuth`: degrees eastward from north; direction in which axis rises; [-360, 360].

**Result:** Rotation in degrees; positive is clockwise when looking along the axis azimuth.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Projects the Sun direction into the tracker frame.

### trackerRotation

**In plain words:** Finds a panel turn within its movement limits. You can also reduce shade between rows.

**Inputs:**

- `solarZenith`: degrees from vertical; Sun position; [0, 180].
- `solarAzimuth`: degrees eastward from north; Sun direction; [-360, 360].
- `axisTilt`: degrees; axis slope above horizontal; [0, 90).
- `axisAzimuth`: degrees eastward from north; direction in which axis rises; [-360, 360].
- `maxAngle`: degrees; maximum movement each way; (0, 90].
- `gcr`: dimensionless; row width divided by row spacing; (0, 1].
- `backtrack`: boolean, no unit; true enables row shade control, false disables it.

**Result:** Rotation in degrees, within ±max_angle.

**It fails when:** An input breaks its stated rule, solar_zenith is at least 90 degrees, or a result is not finite.

**Method:** Applies optional backtracking to the ideal turn, then limits the movement.

### trackerSurface

**In plain words:** Tells you the slope and direction of a panel after a tracker turns it. Use these angles to calculate light on the panel.

**Inputs:**

- `rotation`: degrees; tracker turn; [-180, 180].
- `axisTilt`: degrees; axis slope above horizontal; [0, 90).
- `axisAzimuth`: degrees eastward from north; direction in which axis rises; [-360, 360].

**Result:** Pair (tilt, azimuth) in degrees; azimuth [0, 360).

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Rotates the panel normal around the tracker axis.

### profileAngle

**In plain words:** Finds the Sun height in a vertical slice across a panel row. Use it to calculate shade from the row in front.

**Inputs:**

- `solarZenith`: degrees from vertical; Sun position; [0, 180].
- `solarAzimuth`: degrees eastward from north; Sun direction; [-360, 360].
- `surfaceAzimuth`: degrees eastward from north; surface direction; [-360, 360].

**Result:** Profile angle in degrees.

**It fails when:** An input breaks its stated rule, zenith is greater than 90 degrees, or a result is not finite.

**Method:** Projects the Sun direction onto the vertical plane across the row.

### maskingAngle

**In plain words:** Finds how high the next row blocks the sky from a point on a panel. Use it to estimate lost sky light.

**Inputs:**

- `surfaceTilt`: degrees; row slope; [0, 90].
- `gcr`: dimensionless; row width divided by row spacing; (0, 1].
- `slantHeight`: dimensionless; point height along the panel, 0 at bottom and 1 at top; [0, 1].

**Result:** Masking angle in degrees.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses the line from the panel point to the neighbouring row edge.

### rowShadedFraction

**In plain words:** Estimates what part of a panel row is shaded by the row in front. Use it for long rows on flat ground.

**Inputs:**

- `profileAngle`: degrees; Sun height in the row slice; [0, 180].
- `surfaceTilt`: degrees; row slope; [0, 90].
- `gcr`: dimensionless; row width divided by row spacing; (0, 1].

**Result:** Shaded fraction, dimensionless, [0, 1].

**It fails when:** An input breaks its stated rule, profile_angle plus surface_tilt is zero or at least 180 degrees, or no front-side light exists.

**Method:** Intersects the Sun ray with the next row in a vertical slice.

### maskedSkyViewFactor

**In plain words:** Estimates how much sky light remains after another row blocks part of the view. Use it to reduce sky light on a fixed row.

**Inputs:**

- `surfaceTilt`: degrees; row slope; [0, 90].
- `maskingAngle`: degrees; obstruction height; [0, 90].

**Result:** Sky view factor, dimensionless.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses the cosine half-angle form for the visible sky.

### haurwitzGhi

**In plain words:** Estimates sunlight on level ground when the sky is clear. Use it when only the Sun height is available.

**Inputs:**

- `zenith`: degrees from vertical; Sun position; [0, 180].

**Result:** GHI in W/m²; zero at zenith at least 90 degrees.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses the Haurwitz clear-sky model.

### ineichenPerez

**In plain words:** Estimates direct and scattered sunlight under a clear sky. Use it when you know the site height and air clarity.

**Inputs:**

- `zenith`: degrees from vertical; Sun position; [0, 180].
- `airMass`: dimensionless; pressure-corrected air mass; greater than 0.
- `linkeTurbidity`: dimensionless; air weakening factor; at least 1.
- `altitude`: m above sea level; site height; [-1000, 10000].
- `dniExtra`: W/m²; direct sunlight outside the atmosphere; greater than 0.

**Result:** `Components` with ghi, dni and dhi in W/m²; all zero at zenith at least 90 degrees.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses Ineichen and Perez without the Perez enhancement factor.

### clearnessIndex

**In plain words:** Compares sunlight on level ground with sunlight before it enters the air. Use it to estimate the share of scattered light.

**Inputs:**

- `ghi`: W/m²; all sunlight on a horizontal surface; at least 0.
- `zenith`: degrees from vertical; Sun position; [0, 180].
- `dniExtra`: W/m²; direct sunlight outside the atmosphere; greater than 0.

**Result:** Clearness index, dimensionless, capped at 1.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses a zenith cosine floor of 0.065 and caps the ratio.

### airmassKasten1966

**In plain words:** Estimates how much air the sunlight crosses compared with a Sun straight overhead. Use it as the air mass input of the DISC model.

**Inputs:**

- `zenith`: degrees from vertical; Sun position; [0, 90).

**Result:** Relative air mass, dimensionless, at least 1.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Computes 1 / (cos z + 0.15 (93.885 - z)^-1.253) (Maxwell 1987).

### discKn

**In plain words:** Gives the share of outside-air direct sunlight that reaches the ground in the DISC model. Use it when you already have the clearness index and the air mass.

**Inputs:**

- `kt`: dimensionless; clearness index of the DISC model; [0, 1].
- `airmass`: dimensionless; absolute air mass; greater than 0 (values above 12 are set to 12).

**Result:** Direct beam transmittance, dimensionless, at least 0.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Kn = Knc - dKn from the DISC fit (Maxwell 1987).

### disc

**In plain words:** Splits measured sunlight on level ground into its direct beam part with the DISC model. Use it with hourly data when you want direct normal irradiance.

**Inputs:**

- `ghi`: W/m²; all sunlight on a horizontal surface; at least 0.
- `zenith`: degrees from vertical; Sun position; [0, 90).
- `i0Normal`: W/m²; direct sunlight outside the atmosphere on a surface facing the Sun; greater than 0.
- `airmassAbsolute`: dimensionless; absolute air mass; greater than 0 (values above 12 are set to 12).

**Result:** Direct normal irradiance in W/m², at least 0; zero when `ghi` is zero.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** In = I0n Kn with Kt = GHI / (I0n cos Z) capped at 1.

### erbsDiffuseFraction

**In plain words:** Estimates the share of sunlight that comes from the sky rather than straight from the Sun. Use it with an existing clearness index and the Erbs model.

**Inputs:**

- `clearnessIndex`: dimensionless; sunlight fraction relative to outside the atmosphere; [0, 1].

**Result:** Diffuse fraction, dimensionless.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses the Erbs diffuse-fraction fit.

### erbs

**In plain words:** Splits measured sunlight on level ground into direct and scattered parts. Use it when you have total sunlight but need both parts with the Erbs model.

**Inputs:**

- `ghi`: W/m²; all sunlight on a horizontal surface; at least 0.
- `zenith`: degrees from vertical; Sun position; [0, 180].
- `dniExtra`: W/m²; direct sunlight outside the atmosphere; greater than 0.

**Result:** `Components` with ghi, dni and dhi in the input irradiance unit; at zenith at least 87 degrees dni is zero and dhi equals ghi.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Applies the Erbs diffuse fraction and the 87-degree direct-light cutoff.

### bolandDiffuseFraction

**In plain words:** Estimates the share of sunlight that comes from the sky rather than straight from the Sun. Use it with an existing clearness index and the Boland model.

**Inputs:**

- `clearnessIndex`: dimensionless; sunlight fraction relative to outside the atmosphere; [0, 1].
- `a`: dimensionless; model fit coefficient; any finite value.
- `b`: dimensionless; model fit coefficient; any finite value.

**Result:** Diffuse fraction, dimensionless.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses the Boland diffuse-fraction fit.

### boland

**In plain words:** Splits measured sunlight on level ground into direct and scattered parts. Use it when you have total sunlight but need both parts with the Boland model.

**Inputs:**

- `ghi`: W/m²; all sunlight on a horizontal surface; at least 0.
- `zenith`: degrees from vertical; Sun position; [0, 180].
- `dniExtra`: W/m²; direct sunlight outside the atmosphere; greater than 0.
- `a`: dimensionless; model fit coefficient; any finite value.
- `b`: dimensionless; model fit coefficient; any finite value.

**Result:** `Components` with ghi, dni and dhi in the input irradiance unit; at zenith at least 87 degrees dni is zero and dhi equals ghi.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Applies the Boland diffuse fraction and the 87-degree direct-light cutoff.

### orgillHollandsDiffuseFraction

**In plain words:** Estimates the share of sunlight that comes from the sky rather than straight from the Sun. Use it with an existing clearness index and the Orgill and Hollands model.

**Inputs:**

- `clearnessIndex`: dimensionless; sunlight fraction relative to outside the atmosphere; [0, 1].

**Result:** Diffuse fraction, dimensionless.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses the Orgill and Hollands diffuse-fraction fit.

### orgillHollands

**In plain words:** Splits measured sunlight on level ground into direct and scattered parts. Use it when you have total sunlight but need both parts with the Orgill and Hollands model.

**Inputs:**

- `ghi`: W/m²; all sunlight on a horizontal surface; at least 0.
- `zenith`: degrees from vertical; Sun position; [0, 180].
- `dniExtra`: W/m²; direct sunlight outside the atmosphere; greater than 0.

**Result:** `Components` with ghi, dni and dhi in the input irradiance unit; at zenith at least 87 degrees dni is zero and dhi equals ghi.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Applies the Orgill and Hollands diffuse fraction and the 87-degree direct-light cutoff.

### closureDni

**In plain words:** Finds direct sunlight when total and scattered sunlight are known. Use it to fill a missing measurement.

**Inputs:**

- `ghi`: W/m²; all sunlight on a horizontal surface; at least 0.
- `dhi`: W/m²; scattered horizontal sunlight; [0, ghi].
- `zenith`: degrees from vertical; Sun position; [0, 180].

**Result:** DNI in the input irradiance unit.

**It fails when:** An input breaks its stated rule, zenith is at least 90 degrees, or the result is not finite.

**Method:** Solves the horizontal light balance for direct normal light.

### closureGhi

**In plain words:** Finds total sunlight on level ground from direct and scattered light. Use it to combine the two measured parts.

**Inputs:**

- `dni`: W/m²; direct sunlight on a surface facing the Sun; at least 0.
- `dhi`: W/m²; scattered sunlight on a horizontal surface; at least 0.
- `zenith`: degrees from vertical; Sun position; [0, 180].

**Result:** GHI in the input irradiance unit.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Adds scattered light to the nonnegative horizontal projection of direct light.

### closureDhi

**In plain words:** Finds scattered sunlight when total and direct sunlight are known. Use it to fill a missing measurement.

**Inputs:**

- `ghi`: W/m²; all sunlight on a horizontal surface; at least 0.
- `dni`: W/m²; direct sunlight on a surface facing the Sun; at least 0.
- `zenith`: degrees from vertical; Sun position; [0, 180].

**Result:** DHI in the input irradiance unit.

**It fails when:** An input breaks its stated rule, the calculated scattered light is negative, or the result is not finite.

**Method:** Subtracts the nonnegative horizontal projection of direct light from total light.

### clearskyIndex

**In plain words:** Compares measured sunlight with a clear-sky estimate. Use it to see how much clouds reduce sunlight.

**Inputs:**

- `ghi`: W/m²; all sunlight on a horizontal surface; at least 0.
- `clearskyGhi`: W/m²; modelled clear-sky horizontal sunlight; at least 0.
- `maxIndex`: dimensionless; upper limit for the returned ratio; greater than 0.

**Result:** Dimensionless ratio capped at max_index; zero if clearsky_ghi is zero.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Divides measured GHI by clear-sky GHI and caps the ratio.

### isotropicSkyDiffuse

**In plain words:** Estimates scattered sky light on a sloped panel. Use it when you assume the sky is equally bright in every direction.

**Inputs:**

- `surfaceTilt`: degrees; surface slope; [0, 180].
- `dhi`: W/m²; scattered sunlight on a horizontal surface; at least 0.

**Result:** Sky diffuse irradiance on the panel, in the input irradiance unit.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses the visible-sky share of a uniformly bright sky.

### groundDiffuse

**In plain words:** Estimates light that reflects from the ground onto a panel. Add it to the direct and sky light on the panel.

**Inputs:**

- `surfaceTilt`: degrees; surface slope; [0, 180].
- `ghi`: W/m²; all sunlight on a horizontal surface; at least 0.
- `albedo`: dimensionless; fraction reflected by the ground; [0, 1].

**Result:** Ground-reflected irradiance on the panel, in the input irradiance unit.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses ground reflection and the surface view of the ground.

### beamComponent

**In plain words:** Finds direct sunlight power on a panel with a given slope and direction. Use it to account for light that strikes at an angle.

**Inputs:**

- `surfaceTilt`: degrees; surface slope; [0, 180].
- `surfaceAzimuth`: degrees eastward from north; surface direction; [-360, 360].
- `solarZenith`: degrees from vertical; Sun position; [0, 180].
- `solarAzimuth`: degrees eastward from north; Sun direction; [-360, 360].
- `dni`: W/m²; direct sunlight on a surface facing the Sun; at least 0.

**Result:** Beam irradiance on the panel, in the input irradiance unit; zero for light from behind.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Projects direct normal light onto the front of the panel.

### hayDaviesSkyDiffuse

**In plain words:** Estimates scattered sky light on a sloped panel with extra brightness around the Sun. Use it as the Hay and Davies alternative to a uniformly bright sky.

**Inputs:**

- `surfaceTilt`: degrees; surface slope; [0, 180].
- `surfaceAzimuth`: degrees eastward from north; surface direction; [-360, 360].
- `solarZenith`: degrees from vertical; Sun position; [0, 180].
- `solarAzimuth`: degrees eastward from north; Sun direction; [-360, 360].
- `dni`: W/m²; direct sunlight on a surface facing the Sun; at least 0.
- `dhi`: W/m²; scattered sunlight on a horizontal surface; at least 0.
- `dniExtra`: W/m²; direct sunlight outside the atmosphere; greater than 0.

**Result:** Sky diffuse irradiance on the panel, in the input irradiance unit.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses the Hay and Davies sky-light model.

### reindlSkyDiffuse

**In plain words:** Estimates scattered sky light on a sloped panel with extra brightness near the Sun and horizon. Use it as the Reindl alternative to a uniformly bright sky.

**Inputs:**

- `surfaceTilt`: degrees; surface slope; [0, 180].
- `surfaceAzimuth`: degrees eastward from north; surface direction; [-360, 360].
- `solarZenith`: degrees from vertical; Sun position; [0, 180].
- `solarAzimuth`: degrees eastward from north; Sun direction; [-360, 360].
- `dni`: W/m²; direct sunlight on a surface facing the Sun; at least 0.
- `ghi`: W/m²; all sunlight on a horizontal surface; at least 0.
- `dhi`: W/m²; scattered sunlight on a horizontal surface; at least 0.
- `dniExtra`: W/m²; direct sunlight outside the atmosphere; greater than 0.

**Result:** Sky diffuse irradiance on the panel, in the input irradiance unit.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses the Reindl sky-light model.

### perezSkyDiffuse

**In plain words:** Estimates scattered sky light on a sloped panel with the Perez 1990 model. Use it when you want the model that most solar energy programs use as the standard.

**Inputs:**

- `surfaceTilt`: degrees; surface slope; [0, 180].
- `surfaceAzimuth`: degrees eastward from north; surface direction; [-360, 360].
- `solarZenith`: degrees from vertical; Sun position; [0, 180].
- `solarAzimuth`: degrees eastward from north; Sun direction; [-360, 360].
- `dni`: W/m²; direct sunlight on a surface facing the Sun; at least 0.
- `dhi`: W/m²; scattered sunlight on a horizontal surface; at least 0.
- `dniExtra`: W/m²; direct sunlight outside the atmosphere; greater than 0.
- `airmassAbsolute`: no unit; air mass corrected for pressure; at least 0.

**Result:** Sky diffuse irradiance on the panel, in W/m².

**It fails when:** An input breaks its stated rule, or a calculated result is not finite. The call throws an exception.

**Method:** Uses the Perez 1990 sky-light model. A `float` overload takes and gives `float`.

### perezComponents

**In plain words:** Gives the three parts of the Perez sky light on a sloped panel: even, around the Sun and at the horizon.

**Inputs:**

- `surfaceTilt`: degrees; surface slope; [0, 180].
- `surfaceAzimuth`: degrees eastward from north; surface direction; [-360, 360].
- `solarZenith`: degrees from vertical; Sun position; [0, 180].
- `solarAzimuth`: degrees eastward from north; Sun direction; [-360, 360].
- `dni`: W/m²; direct sunlight on a surface facing the Sun; at least 0.
- `dhi`: W/m²; scattered sunlight on a horizontal surface; at least 0.
- `dniExtra`: W/m²; direct sunlight outside the atmosphere; greater than 0.
- `airmassAbsolute`: no unit; air mass corrected for pressure; at least 0.

**Result:** A `PerezParts` record with `isotropic`, `circumsolar` and `horizon`, in W/m². The parts are not clamped. The `float` overload gives `PerezPartsF32`.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite. The call throws an exception.

**Method:** Uses the Perez 1990 sky-light model.

### klucherSkyDiffuse

**In plain words:** Estimates scattered sky light on a sloped panel with uneven sky brightness. Use it as the Klucher alternative to a uniformly bright sky.

**Inputs:**

- `surfaceTilt`: degrees; surface slope; [0, 180].
- `surfaceAzimuth`: degrees eastward from north; surface direction; [-360, 360].
- `solarZenith`: degrees from vertical; Sun position; [0, 180].
- `solarAzimuth`: degrees eastward from north; Sun direction; [-360, 360].
- `ghi`: W/m²; all sunlight on a horizontal surface; at least 0.
- `dhi`: W/m²; scattered sunlight on a horizontal surface; at least 0.

**Result:** Sky diffuse irradiance on the panel, in the input irradiance unit.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses the Klucher sky-light model.

### kingSkyDiffuse

**In plain words:** Estimates scattered sky light on a sloped panel with a correction based on Sun height. Use it as the King alternative to a uniformly bright sky.

**Inputs:**

- `surfaceTilt`: degrees; surface slope; [0, 180].
- `solarZenith`: degrees from vertical; Sun position; [0, 180].
- `ghi`: W/m²; all sunlight on a horizontal surface; at least 0.
- `dhi`: W/m²; scattered sunlight on a horizontal surface; at least 0.

**Result:** Sky diffuse irradiance on the panel, in the input irradiance unit.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses the King sky-light model.

### ashraeIam

**In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the ASHRAE model to adjust direct light for this loss.

**Inputs:**

- `aoi`: degrees from the surface normal; light entry angle; [0, 180].
- `b0`: dimensionless; angle-loss coefficient; at least 0.

**Result:** IAM, dimensionless; zero at AOI at least 90 degrees.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses the ASHRAE light-entry fit based on the incidence angle cosine.

### deltaT

**In plain words:** Gives the difference between terrestrial time and universal time, in seconds, for a decimal year. Pass the result as `delta_t` to the Sun position functions.

**Inputs:**

- `year`: decimal year, for example 2024.5 for mid 2024; [-2000, 6000]. Years after the present give predictions.

**Result:** seconds, as `double` (or `float` for a `float` argument).

**It fails when:** `year` is not finite or is outside [-2000, 6000]. A `SolarException` names the field `year`.

**Example:** `Solar.deltaT(-2000.0)` returns 46675.68 (the reference value in `tests/data/delta_t.tsv`, checked by `BindingTest`).

**Method:** Uses the Espenak and Meeus polynomial expressions by year range.

### martinRuizIam

**In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the Martin and Ruiz model to adjust direct light for this loss.

**Inputs:**

- `aoi`: degrees from the surface normal; light entry angle; [0, 180].
- `aR`: dimensionless; angle-loss coefficient; greater than 0.

**Result:** IAM, dimensionless; zero at AOI at least 90 degrees.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses the Martin and Ruiz angle-loss model.

### physicalIam

**In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the physical glass model to adjust direct light for this loss.

**Inputs:**

- `aoi`: degrees from the surface normal; light entry angle; [0, 180].
- `n`: dimensionless; glass refractive index; at least 1.
- `extinction`: 1/m; glass light absorption rate; at least 0.
- `thickness`: m; glass thickness; at least 0.

**Result:** IAM, dimensionless; zero at AOI at least 90 degrees.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Combines Fresnel reflection at glass surfaces with Beer–Lambert absorption within the glass.

### schlickIam

**In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the Schlick model to adjust direct light for this loss.

**Inputs:**

- `aoi`: degrees from the surface normal; light entry angle; [0, 180].

**Result:** IAM, dimensionless; zero at AOI at least 90 degrees.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses the Schlick angle-loss model.

### sapmIam

**In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the Sandia polynomial model to adjust direct light for this loss.

**Inputs:**

- `aoi`: degrees from the surface normal; light entry angle; [0, 180].
- `b`: six coefficients, all finite; coefficient i has units degrees raised to -i.

**Result:** IAM, dimensionless; zero at AOI at least 90 degrees.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Evaluates the six supplied Sandia coefficients as a polynomial in the incidence angle.

### tableIam

**In plain words:** Finds an angle loss factor from your own measurements. Use it when you have a table for the panel instead of model coefficients.

**Inputs:**

- `aoi`: degrees from the surface normal; light entry angle; [0, 180].
- `angles`: degrees; at least two strictly increasing table angles in [0, 90].
- `values`: dimensionless; one finite nonnegative loss factor per angle.

**Result:** IAM, dimensionless; uses the first or last value outside the table angle span, including beyond 90 degrees.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses straight-line interpolation between adjacent table points.

### sandiaModuleTemperature

**In plain words:** Estimates how hot the panel back will get in sunlight. Use it to account for sunlight heating and wind cooling.

**Inputs:**

- `poaGlobal`: W/m²; all sunlight on the panel; at least 0.
- `tempAir`: °C; surrounding air temperature; any finite value.
- `windSpeed`: m/s; wind speed; at least 0.
- `a`: logarithmic fit coefficient; any finite value; a + b × wind_speed is dimensionless.
- `b`: s/m; wind fit coefficient; any finite value.

**Result:** Temperature in °C.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses the Sandia module model.

### sandiaCellTemperature

**In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating and wind cooling.

**Inputs:**

- `poaGlobal`: W/m²; all sunlight on the panel; at least 0.
- `tempAir`: °C; surrounding air temperature; any finite value.
- `windSpeed`: m/s; wind speed; at least 0.
- `a`: logarithmic fit coefficient; any finite value; a + b × wind_speed is dimensionless.
- `b`: s/m; wind fit coefficient; any finite value.
- `deltaT`: °C; cell minus module temperature at 1000 W/m²; any finite value.

**Result:** Temperature in °C.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses the Sandia module model with the cell temperature offset.

### faimanTemperature

**In plain words:** Estimates how hot the panel will get in sunlight. Use it to account for sunlight heating and wind cooling.

**Inputs:**

- `poaGlobal`: W/m²; all sunlight on the panel; at least 0.
- `tempAir`: °C; surrounding air temperature; any finite value.
- `windSpeed`: m/s; wind speed; at least 0.
- `u0`: W/(m²·K); heat loss without wind; greater than 0.
- `u1`: W/(m²·K) per m/s; added heat loss from wind; at least 0.

**Result:** Temperature in °C.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses the Faiman heat-loss model.

### pvsystTemperature

**In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating and wind cooling.

**Inputs:**

- `poaGlobal`: W/m²; all sunlight on the panel; at least 0.
- `tempAir`: °C; surrounding air temperature; any finite value.
- `windSpeed`: m/s; wind speed; at least 0.
- `uC`: W/(m²·K); heat loss without wind; greater than 0.
- `uV`: W/(m²·K) per m/s; added heat loss from wind; at least 0.
- `moduleEfficiency`: dimensionless; fraction converted to electricity; [0, 1).
- `alphaAbsorption`: dimensionless; fraction of light absorbed; [0, 1].

**Result:** Temperature in °C.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses the PVsyst heat balance.

### rossTemperature

**In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating with a panel temperature rating.

**Inputs:**

- `poaGlobal`: W/m²; all sunlight on the panel; at least 0.
- `tempAir`: °C; surrounding air temperature; any finite value.
- `noct`: °C; nominal operating cell temperature; greater than 20, with a finite difference from 20.

**Result:** Temperature in °C.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses the Ross NOCT model.

### noctSimpleTemperature

**In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating with a panel temperature rating.

**Inputs:**

- `poaGlobal`: W/m²; all sunlight on the panel; at least 0.
- `tempAir`: °C; surrounding air temperature; any finite value.
- `noct`: °C; nominal operating cell temperature; greater than 20, with a finite difference from 20.
- `moduleEfficiency`: dimensionless; fraction converted to electricity; [0, 1).
- `transmittanceAbsorptance`: dimensionless; combined glass transmission and cell absorption; [the smallest positive normal value, 1].

**Result:** Temperature in °C.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses the simple NOCT heat balance.

### genericLinearTemperature

**In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating and wind cooling.

**Inputs:**

- `poaGlobal`: W/m²; all sunlight on the panel; at least 0.
- `tempAir`: °C; surrounding air temperature; any finite value.
- `windSpeed`: m/s; wind speed; at least 0.
- `uConst`: W/(m²·K); heat loss without wind; greater than 0.
- `duWind`: W/(m²·K) per m/s; added heat loss from wind; at least 0.
- `moduleEfficiency`: dimensionless; fraction converted to electricity; [0, 1).
- `absorptance`: dimensionless; fraction absorbed; [the smallest positive normal value, 1].

**Result:** Temperature in °C.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses the linear absorbed-power heat balance.

### desotoParameters

**In plain words:** Calculates the five circuit values of a solar module at the sunlight and cell temperature you give.

**Inputs:**

- `s`: W/m²; effective irradiance; at least 0.
- `tCell`: °C; cell temperature; above -273.15.
- `alphaSc`: A/K; short-circuit current temperature coefficient.
- `aRef`: V; ideality factor at 25 °C; greater than 0.
- `ilRef`: A; photocurrent at 1000 W/m² and 25 °C; at least 0.
- `i0Ref`: A; saturation current at reference; greater than 0.
- `rshRef`: ohm; shunt resistance at reference; greater than 0, infinite allowed.
- `rs`: ohm; series resistance; at least 0.
- `egRef`: eV; band gap at 25 °C; greater than 0.
- `degDt`: 1/K; band gap temperature coefficient.

**Result:** A record with `il` (A), `i0` (A), `a` (V), `rs` (ohm) and `rsh` (ohm).

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses the De Soto five-parameter equations.

### currentAtVoltage

**In plain words:** Calculates the current a solar module gives at a terminal voltage.

**Inputs:**

- `v`: V; module voltage.
- `il`: A; photocurrent; at least 0.
- `i0`: A; diode saturation current; greater than 0.
- `a`: V; modified ideality factor; greater than 0.
- `rs`: ohm; series resistance; at least 0.
- `rsh`: ohm; shunt resistance; greater than 0, infinite allowed.

**Result:** Current in A.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Solves the single-diode equation.

### voltageAtCurrent

**In plain words:** Calculates the voltage a solar module gives at a current.

**Inputs:**

- `i`: A; module current.
- `il`: A; photocurrent; at least 0.
- `i0`: A; diode saturation current; greater than 0.
- `a`: V; modified ideality factor; greater than 0.
- `rs`: ohm; series resistance; at least 0.
- `rsh`: ohm; shunt resistance; greater than 0, infinite allowed.

**Result:** Voltage in V.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Solves the single-diode equation.

### openCircuitVoltage

**In plain words:** Calculates the voltage of a solar module with no current.

**Inputs:**

- `il`: A; photocurrent; at least 0.
- `i0`: A; diode saturation current; greater than 0.
- `a`: V; modified ideality factor; greater than 0.
- `rs`: ohm; series resistance; at least 0.
- `rsh`: ohm; shunt resistance; greater than 0, infinite allowed.

**Result:** Voltage in V.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Solves the single-diode equation at zero current.

### shortCircuitCurrent

**In plain words:** Calculates the current of a solar module with no voltage.

**Inputs:**

- `il`: A; photocurrent; at least 0.
- `i0`: A; diode saturation current; greater than 0.
- `a`: V; modified ideality factor; greater than 0.
- `rs`: ohm; series resistance; at least 0.
- `rsh`: ohm; shunt resistance; greater than 0, infinite allowed.

**Result:** Current in A.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Solves the single-diode equation at zero voltage.

### maxPowerPoint

**In plain words:** Finds the voltage and current where a solar module gives the most power.

**Inputs:**

- `il`: A; photocurrent; at least 0.
- `i0`: A; diode saturation current; greater than 0.
- `a`: V; modified ideality factor; greater than 0.
- `rs`: ohm; series resistance; at least 0.
- `rsh`: ohm; shunt resistance; greater than 0, infinite allowed.

**Result:** A record with `vMp` (V), `iMp` (A), `pMp` (W), `iSc` (A), `vOc` (V) and `fillFactor`.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Solves `I' V + I V' = 0` with a bracketed Newton step.

### panelEnergyDay

**In plain words:** Gives the clear-sky energy that one panel receives in one day, in one record. Use it when you want the answer for a whole task and not the small functions one by one.

**Inputs:**

- `year`, `month`, `day`: the local date.
- `utcOffsetHours`: h; local time minus UTC.
- `site`: a `Site` record (latitude, longitude, elevation, pressure, temperature, refraction).
- `panel`: a `Panel` record: tilt (deg), azimuth (deg), `areaM2` (m^2), efficiency (fraction).
- `sky`: a `ClearSky` record: `linkeTurbidity`, `albedo` (fraction), `solarConstant` (W/m^2), `deltaT` (s).
- `steps`: steps in the day, 24 to 86400.

**Result:** A `PanelEnergyDay` record with `beam`, `skyDiffuse`, `groundReflected`, `planeEnergy`, `horizontalEnergy` (Wh/m^2), `peakIrradiance` (W/m^2), `peakHour` (`null` when no step has sun), `sunHours` and `outputKwh` (kWh).

**It fails when:** An input breaks its stated rule, or a calculated result is not finite. The exception names the argument.

**Method:** Adds the clear-sky irradiance on the plane at each step of the day; see docs/methods/whole_task.md.

### errorKind

Takes a C status as an `int` and returns the `SolarException.Kind` enum. No units.

### errorKindName

Takes a C status as an `int` and returns its native category name as a `String`. No units.

### version

Takes no input and returns the C library version as a `String`.

## C function coverage

All 105 functions in the C header have Java methods. The exception list is empty.
The header has no callback function, so no callback interface is needed.
The Rust floating-point helper trait is not a separate Java API.
Use Java arithmetic or `Math` for those operations.

Not in this language: faiman_temperature_batch, pvsyst_temperature_batch, ross_temperature_batch, from_f64, to_f64, abs, min, max, floor, sqrt, powf, exp, exp_m1, ln, ln_1p, sin, cos, tan, asin, acos, atan, atan2, radians, degrees, is_nan, is_finite

## Numbers with an uncertainty

For the plain and the uncertain call side by side, see the [guide on numbers with an uncertainty](https://github.com/ricemath/ricemath-solar/blob/main/docs/guide/numbers-with-an-uncertainty.md).

This section is optional. You need it only when your inputs have a known error.

Plain calls do not change. A call with `double` or `float` arguments gives the same bits as before,
and it compiles without a cast.
For a function that has an uncertain form, `Solar` has a second method with the same name.
It takes a `Measured` (a value and a standard deviation) for each input and returns an `UncertainResult`.
`Measured.exact(x)` is an input with no error.

The plain call and the uncertain call, side by side:

```java
double plain = Solar.faimanTemperature(800.0, 25.0, 2.0, 25.0, 6.84);
UncertainResult measured = Solar.faimanTemperature(
    new Measured(800.0, 40.0), new Measured(25.0, 0.5), Measured.exact(2.0),
    Measured.exact(25.0), Measured.exact(6.84));
```

`plain` is a `double`. `measured.value()` is the same number, bit for bit.
`measured.stdDev()` is the standard deviation of the result, and `measured.gradient()` gives the slope for each input.
`measured.warnings()` has a `near_limit` text when an input is within 2 standard deviations of a limit or a corner.
When the C function gives an error, the method throws `SolarException` with the same reason.
At a jump of the formula, the method throws `SolarException` that names the reason and the input.

## Bulk calls

Use `Bulk.call(name, inputs, out, status)` for a table with many rows: one call of the C library runs the plain function `name` on every row. `inputs` is a `double[][]`, one array for each input. An array of length 1 is used for every row; any other array has `out.length` values. `out` and `status` have one element for each row. A bad row has NaN in `out` and a code that is not 0 in `status`: 1 invalid input, 2 no value, 3 other. The other rows are computed. An unknown name or a wrong length throws `IllegalArgumentException`, and nothing is written. `Bulk.callsMade()` counts the C calls (for tests).

```java
double[] out = new double[3];
int[] status = new int[3];
Bulk.call("ross_temperature", new double[][] {{800, -1, 400}, {20}, {45}}, out, status);
// status is {0, 1, 0}; out[1] is NaN
```

Each row is the plain function of the same name, so its sources are those of that function. The [guide to bulk data](https://github.com/ricemath/ricemath-solar/blob/main/docs/guide/bulk-data.md) has the rules for every language.

## Release notes

- Java: `Measured` overloads of the in-scope functions, with `UncertainResult`. Plain calls do not change.
- Java 0.1.2: C library methods, 32-bit overloads, result records and detailed exceptions.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-solar/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-solar/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
