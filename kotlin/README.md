# RiceMath Solar for Kotlin
**Languages:** [Rust](https://github.com/ricemath/ricemath-solar/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-solar/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-solar/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-solar/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-solar/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-solar/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-solar/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-solar/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-solar/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-solar/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-solar/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-solar/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-solar/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-solar/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-solar/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-solar/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-solar/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-solar/blob/main/vb/README.md)

This package lets a Kotlin program calculate the position of the Sun, air mass, sky light on a panel,
cell temperature and solar panel current and power. It is a thin layer over the Java package of this library.
It has named and default arguments, and results with field names. It does no calculation itself: the C
library does all of it.

## Install

The package is for the desktop and server JVM, Java 22 or later. It is not for Android.
Build it from the source folder of this repository with `javac` and `kotlinc`. You need the C library
`libricemath_solar_capi.so` (`.dylib` on macOS, `.dll` on Windows) and the Java classes of this library.

```sh
cargo build --release --locked -p ricemath-solar-capi
mkdir -p target/kotlin/java target/kotlin/classes
javac --release 22 -d target/kotlin/java java/src/main/java/com/ricemath/solar/*.java
kotlinc -jvm-target 22 -cp target/kotlin/java -d target/kotlin/classes \
  kotlin/src/main/kotlin/com/ricemath/solar/kotlin/*.kt
```

The package name is `com.ricemath.solar.kotlin`. The functions are top-level functions.
Set the path of the C library with the property `ricemath.solar.lib` (or the variable `RICEMATH_SOLAR_LIB`)
when you start the program, as the Java package does. Start the JVM with `--enable-native-access=ALL-UNNAMED`.

## Complete example

Save this as `Example.kt`:

```kotlin
import com.ricemath.solar.SolarException
import com.ricemath.solar.kotlin.julianDay
import com.ricemath.solar.kotlin.relativeAirMass

fun main() {
    println("Julian day: %.1f".format(java.util.Locale.ROOT, julianDay(year = 2000, month = 1, day = 1.5)))
    try {
        relativeAirMass(zenith = -1.0)
    } catch (error: SolarException) {
        println("${error.kind()}: ${error.field()}")
    }
}
```

Compile and run on Linux from the repository root, after the steps of the install section:

```sh
kotlinc -jvm-target 22 -cp target/kotlin/java:target/kotlin/classes -d target/kotlin/example Example.kt
java --enable-native-access=ALL-UNNAMED -Dricemath.solar.lib="$PWD/target/release/libricemath_solar_capi.so" \
  -cp "target/kotlin/java:target/kotlin/classes:target/kotlin/example:$KOTLIN_STDLIB" ExampleKt
```

`KOTLIN_STDLIB` is the path of `kotlin-stdlib.jar`; it is in the folder `lib` next to the folder `bin` of `kotlinc`.
On Windows, separate class path entries with `;`.
The output is:

```text
Julian day: 2451545.0
INVALID_INPUT: zenith
```

## Errors

A failed calculation throws the unchecked `SolarException`.
`kind()` is one of `INVALID_INPUT`, `NO_VALUE`, `NULL_POINTER`, `PANIC` or `UNKNOWN_ERROR`.
`field()` names the input, and `reason()` explains the failure.
A wrong argument that Kotlin or Java can see before the call (an array of the wrong length) throws
`IllegalArgumentException`.

## Numbers with a standard deviation

The `Measured` form of a function takes `Measured(value, stdDev)` for each input. Use `Measured.exact(x)` for
an exact input. The result is an `UncertainResult` with `value`, `stdDev`, `gradient` and `warnings`.
`gradient` is the derivative of the result with respect to each input. A warning that starts with
`near_limit` means that an input is within 2 standard deviations of the limit of its range. When the
result has no value, `isAvailable()` is false, `unavailableReason` says why, and reading `value` or `stdDev`
throws `SolarException`. A function named like `rossTemperaturePropagate` does the same with arrays:
`values`, `stdDevs` and an optional correlation matrix `corr` (row by row; `null` means no correlation).

```kotlin
val result = relativeAirMass(Measured(30.0, 0.5))
println("${result.value()} +/- ${result.stdDev()} ${result.warnings()}")
```

## Bulk calls

`bulkCall(name, inputs, out, status)` runs one function on a whole column with one call of the C library.
`inputs` has one array for each input; an array of length 1 is used for every row. A bad row has NaN in `out`
and a code that is not 0 in `status`; it does not stop the call. `bulkCallStats` also calculates statistics
in the same pass; its argument `options` has the default `statsOptions()`, which asks for none. Use named
arguments, for example `statsOptions(summary = true, histogramBins = 10, histogramLow = 0.0, histogramHigh = 1.0)`.
`bulkMerge(first, second)` joins the statistics of two parts.

<!-- functions:begin -->

## Function table

Each name is a function of the package `com.ricemath.solar.kotlin`. The `Float` form takes `Float` inputs and gives a `Float` result. The `Measured` form takes a value and a standard deviation for each input.

| Function | Inputs | Result | Forms |
| --- | --- | --- | --- |
| `julianDay` | `year` (year number), `month` (month number), `day` (days) | Julian day in days | `Double` |
| `unixToJulianDay` | `seconds` (seconds since 1970-01-01 00:00 UTC) | Julian day in days | `Double`, `Measured` (result with a standard deviation), `unixToJulianDayPropagate` (arrays) |
| `spaGeocentric` | `jd` (UT days), `deltaT` (seconds) | `Geocentric`: heliocentric_longitude, heliocentric_latitude, nutation_longitude, nutation_obliquity, true_obliquity, apparent_longitude, apparent_sidereal_time, right_ascension and declination in degrees; radius_vector in AU; equation_of_time in minutes | `Double` |
| `spaTopocentric` | `geocentric` (`Geocentric`), `site` (`Site`, the observer location and air conditions:) | `Topocentric`: hour_angle, right_ascension, declination, elevation_uncorrected, elevation, zenith and azimuth in degrees; azimuth runs eastward from north | `Double` |
| `solarPosition` | `jd` (UT days), `deltaT` (seconds), `site` (`Site`, the observer location and air conditions:) | `Topocentric`: hour_angle, right_ascension, declination, elevation_uncorrected, elevation, zenith and azimuth in degrees | `Double` |
| `panelEnergyDay` | none | `beam`, `sky_diffuse`, `ground_reflected`, `plane_energy`, `horizontal_energy` (Wh/m2), `peak_irradiance` (W/m2), `peak_hour`, `sun_hours` and `output_kwh` | `Double` |
| `cosAngleOfIncidence` | `surfaceTilt` (degrees), `surfaceAzimuth` (degrees eastward from north), `solarZenith` (degrees from vertical), `solarAzimuth` (degrees eastward from north) | Dimensionless cosine in [-1, 1]; negative means the Sun is behind the surface | `Double`, `Float`, `Measured` (result with a standard deviation), `cosAngleOfIncidencePropagate` (arrays) |
| `relativeAirMass` | `zenith` (degrees from vertical) | Relative air mass, dimensionless | `Double`, `Float`, `Measured` (result with a standard deviation), `relativeAirMassPropagate` (arrays) |
| `absoluteAirMass` | `relativeAirMass` (dimensionless), `pressure` (Pa) | Pressure-corrected air mass, dimensionless | `Double`, `Float`, `Measured` (result with a standard deviation), `absoluteAirMassPropagate` (arrays) |
| `extraterrestrialIrradiance` | `dayOfYear` (days), `solarConstant` (W/m²) | Direct normal irradiance in W/m². | `Double`, `Float`, `Measured` (result with a standard deviation), `extraterrestrialIrradiancePropagate` (arrays) |
| `haurwitzGhi` | `zenith` (degrees from vertical) | GHI in W/m²; zero at zenith at least 90 degrees | `Double`, `Float`, `Measured` (result with a standard deviation), `haurwitzGhiPropagate` (arrays) |
| `ineichenPerez` | `zenith` (degrees from vertical), `airMass` (dimensionless), `linkeTurbidity` (dimensionless), `altitude` (m above sea level), `dniExtra` (W/m²) | `Components` with ghi, dni and dhi in W/m²; all zero at zenith at least 90 degrees | `Double`, `Float` |
| `clearnessIndex` | `ghi` (W/m²), `zenith` (degrees from vertical), `dniExtra` (W/m²) | Clearness index, dimensionless, capped at 1 | `Double`, `Float`, `Measured` (result with a standard deviation), `clearnessIndexPropagate` (arrays) |
| `airmassKasten1966` | `zenith` (degrees from vertical) | Relative air mass, dimensionless, at least 1 | `Double`, `Float`, `Measured` (result with a standard deviation), `airmassKasten1966Propagate` (arrays) |
| `discKn` | `kt` (dimensionless), `airmass` (dimensionless) | Direct beam transmittance `Kn`, dimensionless, at least 0 | `Double`, `Float` |
| `disc` | `ghi` (W/m²), `zenith` (degrees from vertical), `i0Normal` (W/m²), `airmassAbsolute` (dimensionless) | Direct normal irradiance in W/m², at least 0; zero when `ghi` is zero | `Double`, `Float` |
| `erbsDiffuseFraction` | `clearnessIndex` (dimensionless) | Diffuse fraction, dimensionless | `Double`, `Float`, `Measured` (result with a standard deviation), `erbsDiffuseFractionPropagate` (arrays) |
| `erbs` | `ghi` (W/m²), `zenith` (degrees from vertical), `dniExtra` (W/m²) | `Components` with ghi, dni and dhi in the input irradiance unit; at zenith at least 87 degrees dni is zero and dhi equals ghi | `Double`, `Float` |
| `isotropicSkyDiffuse` | `surfaceTilt` (degrees), `dhi` (W/m²) | Sky diffuse irradiance on the panel, in the input irradiance unit | `Double`, `Float`, `Measured` (result with a standard deviation), `isotropicSkyDiffusePropagate` (arrays) |
| `groundDiffuse` | `surfaceTilt` (degrees), `ghi` (W/m²), `albedo` (dimensionless) | Ground-reflected irradiance on the panel, in the input irradiance unit | `Double`, `Float`, `Measured` (result with a standard deviation), `groundDiffusePropagate` (arrays) |
| `beamComponent` | `surfaceTilt` (degrees), `surfaceAzimuth` (degrees eastward from north), `solarZenith` (degrees from vertical), `solarAzimuth` (degrees eastward from north), `dni` (W/m²) | Beam irradiance on the panel, in the input irradiance unit; zero for light from behind | `Double`, `Float`, `Measured` (result with a standard deviation), `beamComponentPropagate` (arrays) |
| `hayDaviesSkyDiffuse` | `surfaceTilt` (degrees), `surfaceAzimuth` (degrees eastward from north), `solarZenith` (degrees from vertical), `solarAzimuth` (degrees eastward from north), `dni` (W/m²), `dhi` (W/m²), `dniExtra` (W/m²) | Sky diffuse irradiance on the panel, in the input irradiance unit | `Double`, `Float`, `Measured` (result with a standard deviation), `hayDaviesSkyDiffusePropagate` (arrays) |
| `ashraeIam` | `aoi` (degrees from the surface normal), `b0` (dimensionless) | IAM, dimensionless; zero at AOI at least 90 degrees | `Double`, `Float`, `Measured` (result with a standard deviation), `ashraeIamPropagate` (arrays) |
| `martinRuizIam` | `aoi` (degrees from the surface normal), `aR` (dimensionless) | IAM, dimensionless; zero at AOI at least 90 degrees | `Double`, `Float`, `Measured` (result with a standard deviation), `martinRuizIamPropagate` (arrays) |
| `physicalIam` | `aoi` (degrees from the surface normal), `n` (dimensionless), `extinction` (1/m), `thickness` (m) | IAM, dimensionless; zero at AOI at least 90 degrees | `Double`, `Float`, `Measured` (result with a standard deviation), `physicalIamPropagate` (arrays) |
| `sandiaModuleTemperature` | `poaGlobal` (W/m²), `tempAir` (°C), `windSpeed` (m/s), `a` (logarithmic fit coefficient), `b` (s/m) | Temperature in °C. | `Double`, `Float`, `Measured` (result with a standard deviation), `sandiaModuleTemperaturePropagate` (arrays) |
| `sandiaCellTemperature` | `poaGlobal` (W/m²), `tempAir` (°C), `windSpeed` (m/s), `a` (logarithmic fit coefficient), `b` (s/m), `deltaT` (°C) | Temperature in °C. | `Double`, `Float`, `Measured` (result with a standard deviation), `sandiaCellTemperaturePropagate` (arrays) |
| `faimanTemperature` | `poaGlobal` (W/m²), `tempAir` (°C), `windSpeed` (m/s), `u0` (W/(m²·K)), `u1` (W/(m²·K) per m/s) | Temperature in °C. | `Double`, `Float`, `Measured` (result with a standard deviation), `faimanTemperaturePropagate` (arrays) |
| `pvsystTemperature` | `poaGlobal` (W/m²), `tempAir` (°C), `windSpeed` (m/s), `uC` (W/(m²·K)), `uV` (W/(m²·K) per m/s), `moduleEfficiency` (dimensionless), `alphaAbsorption` (dimensionless) | Temperature in °C. | `Double`, `Float`, `Measured` (result with a standard deviation), `pvsystTemperaturePropagate` (arrays) |
| `rossTemperature` | `poaGlobal` (W/m²), `tempAir` (°C), `noct` (°C) | Temperature in °C. | `Double`, `Float`, `Measured` (result with a standard deviation), `rossTemperaturePropagate` (arrays) |
| `noctSimpleTemperature` | `poaGlobal` (W/m²), `tempAir` (°C), `noct` (°C), `moduleEfficiency` (dimensionless), `transmittanceAbsorptance` (dimensionless) | Temperature in °C. | `Double`, `Float`, `Measured` (result with a standard deviation), `noctSimpleTemperaturePropagate` (arrays) |
| `genericLinearTemperature` | `poaGlobal` (W/m²), `tempAir` (°C), `windSpeed` (m/s), `uConst` (W/(m²·K)), `duWind` (W/(m²·K) per m/s), `moduleEfficiency` (dimensionless), `absorptance` (dimensionless) | Temperature in °C. | `Double`, `Float`, `Measured` (result with a standard deviation), `genericLinearTemperaturePropagate` (arrays) |
| `bolandDiffuseFraction` | `clearnessIndex` (dimensionless), `a` (dimensionless), `b` (dimensionless) | Diffuse fraction, dimensionless | `Double`, `Float`, `Measured` (result with a standard deviation), `bolandDiffuseFractionPropagate` (arrays) |
| `boland` | `ghi` (W/m²), `zenith` (degrees from vertical), `dniExtra` (W/m²), `a` (dimensionless), `b` (dimensionless) | `Components` with ghi, dni and dhi in the input irradiance unit; at zenith at least 87 degrees dni is zero and dhi equals ghi | `Double`, `Float` |
| `orgillHollandsDiffuseFraction` | `clearnessIndex` (dimensionless) | Diffuse fraction, dimensionless | `Double`, `Float`, `Measured` (result with a standard deviation), `orgillHollandsDiffuseFractionPropagate` (arrays) |
| `orgillHollands` | `ghi` (W/m²), `zenith` (degrees from vertical), `dniExtra` (W/m²) | `Components` with ghi, dni and dhi in the input irradiance unit; at zenith at least 87 degrees dni is zero and dhi equals ghi | `Double`, `Float` |
| `closureDni` | `ghi` (W/m²), `dhi` (W/m²), `zenith` (degrees from vertical) | DNI in the input irradiance unit | `Double`, `Float`, `Measured` (result with a standard deviation), `closureDniPropagate` (arrays) |
| `closureGhi` | `dni` (W/m²), `dhi` (W/m²), `zenith` (degrees from vertical) | GHI in the input irradiance unit | `Double`, `Float`, `Measured` (result with a standard deviation), `closureGhiPropagate` (arrays) |
| `closureDhi` | `ghi` (W/m²), `dni` (W/m²), `zenith` (degrees from vertical) | DHI in the input irradiance unit | `Double`, `Float`, `Measured` (result with a standard deviation), `closureDhiPropagate` (arrays) |
| `clearskyIndex` | `ghi` (W/m²), `clearskyGhi` (W/m²), `maxIndex` (dimensionless) | Dimensionless ratio capped at max_index; zero if clearsky_ghi is zero | `Double`, `Float`, `Measured` (result with a standard deviation), `clearskyIndexPropagate` (arrays) |
| `trackerIdealRotation` | `solarZenith` (degrees from vertical), `solarAzimuth` (degrees eastward from north), `axisTilt` (degrees), `axisAzimuth` (degrees eastward from north) | Rotation in degrees; positive is clockwise when looking along the axis azimuth | `Double`, `Float`, `Measured` (result with a standard deviation), `trackerIdealRotationPropagate` (arrays) |
| `profileAngle` | `solarZenith` (degrees from vertical), `solarAzimuth` (degrees eastward from north), `surfaceAzimuth` (degrees eastward from north) | Profile angle in degrees | `Double`, `Float`, `Measured` (result with a standard deviation), `profileAnglePropagate` (arrays) |
| `maskingAngle` | `surfaceTilt` (degrees), `gcr` (dimensionless), `slantHeight` (dimensionless) | Masking angle in degrees | `Double`, `Float`, `Measured` (result with a standard deviation), `maskingAnglePropagate` (arrays) |
| `rowShadedFraction` | `profileAngle` (degrees), `surfaceTilt` (degrees), `gcr` (dimensionless) | Shaded fraction, dimensionless, [0, 1]. | `Double`, `Float`, `Measured` (result with a standard deviation), `rowShadedFractionPropagate` (arrays) |
| `maskedSkyViewFactor` | `surfaceTilt` (degrees), `maskingAngle` (degrees) | Sky view factor, dimensionless | `Double`, `Float`, `Measured` (result with a standard deviation), `maskedSkyViewFactorPropagate` (arrays) |
| `trackerRotation` | `solarZenith` (degrees from vertical), `solarAzimuth` (degrees eastward from north), `axisTilt` (degrees), `axisAzimuth` (degrees eastward from north), `maxAngle` (degrees), `gcr` (dimensionless), `backtrack` (boolean, no unit) | Rotation in degrees, within ±max_angle | `Double`, `Float` |
| `trackerSurface` | `rotation` (degrees), `axisTilt` (degrees), `axisAzimuth` (degrees eastward from north) | Pair (tilt, azimuth) in degrees; azimuth [0, 360) | `Double`, `Float` |
| `schlickIam` | `aoi` (degrees from the surface normal) | IAM, dimensionless; zero at AOI at least 90 degrees | `Double`, `Float`, `Measured` (result with a standard deviation), `schlickIamPropagate` (arrays) |
| `hourAngle` | `hoursUt` (UT hours since midnight), `longitude` (degrees east), `equationOfTime` (minutes) | Hour angle in degrees, [-180, 180) | `Double`, `Float`, `Measured` (result with a standard deviation), `hourAnglePropagate` (arrays) |
| `sunsetHourAngle` | `latitude` (degrees north), `declination` (degrees) | Sunset hour angle in degrees; 180 for polar day and 0 for polar night | `Double`, `Float`, `Measured` (result with a standard deviation), `sunsetHourAnglePropagate` (arrays) |
| `dailyExtraterrestrialHorizontal` | `latitude` (degrees north), `declination` (degrees), `dniExtra` (W/m²) | Daily horizontal irradiation in Wh/m². | `Double`, `Float`, `Measured` (result with a standard deviation), `dailyExtraterrestrialHorizontalPropagate` (arrays) |
| `reindlSkyDiffuse` | `surfaceTilt` (degrees), `surfaceAzimuth` (degrees eastward from north), `solarZenith` (degrees from vertical), `solarAzimuth` (degrees eastward from north), `dni` (W/m²), `ghi` (W/m²), `dhi` (W/m²), `dniExtra` (W/m²) | Sky diffuse irradiance on the panel, in the input irradiance unit | `Double`, `Float`, `Measured` (result with a standard deviation), `reindlSkyDiffusePropagate` (arrays) |
| `perezSkyDiffuse` | `surfaceTilt` (degrees), `surfaceAzimuth` (degrees eastward from north), `solarZenith` (degrees from vertical), `solarAzimuth` (degrees eastward from north), `dni` (W/m²), `dhi` (W/m²), `dniExtra` (W/m²), `airmassAbsolute` (no unit) | Sky diffuse irradiance on the panel, in W/m². | `Double`, `Float` |
| `perezComponents` | `surfaceTilt` (degrees), `surfaceAzimuth` (degrees eastward from north), `solarZenith` (degrees from vertical), `solarAzimuth` (degrees eastward from north), `dni` (W/m²), `dhi` (W/m²), `dniExtra` (W/m²), `airmassAbsolute` (no unit) | The isotropic, circumsolar and horizon parts, in W/m². | `Double`, `Float` |
| `klucherSkyDiffuse` | `surfaceTilt` (degrees), `surfaceAzimuth` (degrees eastward from north), `solarZenith` (degrees from vertical), `solarAzimuth` (degrees eastward from north), `ghi` (W/m²), `dhi` (W/m²) | Sky diffuse irradiance on the panel, in the input irradiance unit | `Double`, `Float`, `Measured` (result with a standard deviation), `klucherSkyDiffusePropagate` (arrays) |
| `kingSkyDiffuse` | `surfaceTilt` (degrees), `solarZenith` (degrees from vertical), `ghi` (W/m²), `dhi` (W/m²) | Sky diffuse irradiance on the panel, in the input irradiance unit | `Double`, `Float`, `Measured` (result with a standard deviation), `kingSkyDiffusePropagate` (arrays) |
| `sunRiseTransitSet` | `jd0hUt` (UT days), `deltaT` (seconds), `site` (`Site`, the observer location and air conditions:) | `SunTimes`: sunrise, transit and sunset as UT day fractions relative to the supplied midnight; corrections may move events outside [0, 1), and events can cross midnight | `Double` |
| `analyticSunPosition` | `latitude` (degrees north), `declination` (degrees), `hourAngle` (degrees) | Pair (zenith, azimuth) in degrees; azimuth [0, 360), using the SPA direction convention at straight up or straight down | `Double`, `Float` |
| `sapmIam` | `aoi` (degrees from the surface normal), `b` (six coefficients, all finite) | IAM, dimensionless; zero at AOI at least 90 degrees | `Double`, `Float` |
| `tableIam` | `aoi` (degrees from the surface normal), `angles` (degrees), `values` (dimensionless) | IAM, dimensionless; uses the first or last value outside the table angle span, including beyond 90 degrees | `Double`, `Float` |
| `errorKind` | `code` | Decode an existing C status without returning a numeric status | `Double` |
| `errorKindName` | `code` | Name an existing C status | `Double` |
| `deltaT` | `year` (decimal year, for example 2024.5 for mid-year (year + (month - 0.5) / 12)) | seconds, TT minus UT. Values for years after the present are predictions, not measurements | `Double`, `Float`, `Measured` (result with a standard deviation), `deltaTPropagate` (arrays) |
| `version` |  | Return the native library version | `Double` |
| `desotoParameters` | `s` (W/m²), `tCell` (°C), `alphaSc` (A/K), `aRef` (V), `ilRef` (A), `i0Ref` (A), `rshRef` (ohm), `rs` (ohm), `egRef` (eV), `degDt` (1/K) | A record with `il` (A), `i0` (A), `a` (V), `rs` (ohm) and `rsh` (ohm; infinite at zero irradiance) | `Double`, `Float` |
| `currentAtVoltage` | `v` (V), `il` (A), `i0` (A), `a` (V), `rs` (ohm), `rsh` (ohm) | Current in A. | `Double`, `Float` |
| `voltageAtCurrent` | `i` (A), `il` (A), `i0` (A), `a` (V), `rs` (ohm), `rsh` (ohm) | Voltage in V. | `Double`, `Float` |
| `openCircuitVoltage` | `il` (A), `i0` (A), `a` (V), `rs` (ohm), `rsh` (ohm) | Voltage in V. | `Double`, `Float` |
| `shortCircuitCurrent` | `il` (A), `i0` (A), `a` (V), `rs` (ohm), `rsh` (ohm) | Current in A. | `Double`, `Float` |
| `maxPowerPoint` | `il` (A), `i0` (A), `a` (V), `rs` (ohm), `rsh` (ohm) | A record with `v_mp` (V), `i_mp` (A), `p_mp` (W), `i_sc` (A), `v_oc` (V) and `fill_factor` (`p_mp / (i_sc v_oc)`, 0 if that product is 0) | `Double`, `Float` |

## Bulk calls

| Function | What it does |
| --- | --- |
| `bulkCall` | Runs the plain function name on every row with one call of rm_solar_bulk_call |
| `bulkCallStats` | Like   link #call  and also calculates statistics of the results in the C library, in the same pass |
| `bulkMerge` | Adds src to dst in the C library: the result is the statistics of the joined rows |
| `bulkCallsMade` | Returns the number of bulk C calls so far. |

## Functions

### julianDay

**In plain words:** Turns a calendar date into a continuous day count. Use it to supply a time to a Sun position calculation.

Calls:

```kotlin
julianDay(year: Int, month: Int, day: Double): Double
```

### unixToJulianDay

**In plain words:** Turns a computer time stamp into a continuous day count. Use it when your time is in seconds since 1970.

Calls:

```kotlin
unixToJulianDay(seconds: Double): Double
unixToJulianDay(seconds: Measured): UncertainResult
```

### spaGeocentric

**In plain words:** Finds the Sun position as seen from the centre of Earth. Calculate it once when several sites need the position at the same time.

Calls:

```kotlin
spaGeocentric(jd: Double, deltaT: Double): Geocentric
```

### spaTopocentric

**In plain words:** Finds where the Sun appears in the sky at your site. Use it after you calculate the position from the centre of Earth.

Calls:

```kotlin
spaTopocentric(geocentric: Geocentric, site: Site): Topocentric
```

### solarPosition

**In plain words:** Finds where the Sun appears in the sky at a place and time. Use it to choose the direction of a panel.

Calls:

```kotlin
solarPosition(jd: Double, deltaT: Double, site: Site): Topocentric
```

### panelEnergyDay

**In plain words:** Gives the clear-sky energy that one panel receives in one day, in one record. Use it when you want the answer for a whole task and not the small functions one by one.

Calls:

```kotlin
panelEnergyDay(year: Int, month: Int, day: Int, utcOffsetHours: Double, site: Site, panel: Panel, sky: ClearSky, steps: Int): PanelEnergyDay
```

### cosAngleOfIncidence

**In plain words:** Tells you how directly sunlight strikes a surface. Use it to compare panel directions.

Calls:

```kotlin
cosAngleOfIncidence(surfaceTilt: Double, surfaceAzimuth: Double, solarZenith: Double, solarAzimuth: Double): Double
cosAngleOfIncidence(surfaceTilt: Float, surfaceAzimuth: Float, solarZenith: Float, solarAzimuth: Float): Float
cosAngleOfIncidence(surfaceTilt: Measured, surfaceAzimuth: Measured, solarZenith: Measured, solarAzimuth: Measured): UncertainResult
```

### relativeAirMass

**In plain words:** Estimates how much air sunlight passes through. Use it to estimate how strongly the air weakens sunlight.

Calls:

```kotlin
relativeAirMass(zenith: Double): Double
relativeAirMass(zenith: Float): Float
relativeAirMass(zenith: Measured): UncertainResult
```

### absoluteAirMass

**In plain words:** Adjusts the sunlight path through air for local pressure. Use it at a site above or below sea level.

Calls:

```kotlin
absoluteAirMass(relativeAirMass: Double, pressure: Double): Double
absoluteAirMass(relativeAirMass: Float, pressure: Float): Float
absoluteAirMass(relativeAirMass: Measured, pressure: Measured): UncertainResult
```

### extraterrestrialIrradiance

**In plain words:** Estimates sunlight power outside the air around Earth for a day of the year. Use it as the starting light level for a sunlight model.

Calls:

```kotlin
extraterrestrialIrradiance(dayOfYear: Double, solarConstant: Double): Double
extraterrestrialIrradiance(dayOfYear: Float, solarConstant: Float): Float
extraterrestrialIrradiance(dayOfYear: Measured, solarConstant: Measured): UncertainResult
```

### haurwitzGhi

**In plain words:** Estimates sunlight on level ground when the sky is clear. Use it when only the Sun height is available.

Calls:

```kotlin
haurwitzGhi(zenith: Double): Double
haurwitzGhi(zenith: Float): Float
haurwitzGhi(zenith: Measured): UncertainResult
```

### ineichenPerez

**In plain words:** Estimates direct and scattered sunlight under a clear sky. Use it when you know the site height and air clarity.

Calls:

```kotlin
ineichenPerez(zenith: Double, airMass: Double, linkeTurbidity: Double, altitude: Double, dniExtra: Double): Components
ineichenPerez(zenith: Float, airMass: Float, linkeTurbidity: Float, altitude: Float, dniExtra: Float): ComponentsF32
```

### clearnessIndex

**In plain words:** Compares sunlight on level ground with sunlight before it enters the air. Use it to estimate the share of scattered light.

Calls:

```kotlin
clearnessIndex(ghi: Double, zenith: Double, dniExtra: Double): Double
clearnessIndex(ghi: Float, zenith: Float, dniExtra: Float): Float
clearnessIndex(ghi: Measured, zenith: Measured, dniExtra: Measured): UncertainResult
```

### airmassKasten1966

**In plain words:** Estimates how much air the sunlight crosses compared with a Sun straight overhead. Use it as the air mass input of the DISC model.

Calls:

```kotlin
airmassKasten1966(zenith: Double): Double
airmassKasten1966(zenith: Float): Float
airmassKasten1966(zenith: Measured): UncertainResult
```

### discKn

**In plain words:** Gives the share of outside-air direct sunlight that reaches the ground in the DISC model. Use it when you already have the clearness index and the air mass.

Calls:

```kotlin
discKn(kt: Double, airmass: Double): Double
discKn(kt: Float, airmass: Float): Float
```

### disc

**In plain words:** Splits measured sunlight on level ground into its direct beam part with the DISC model. Use it with hourly data when you want direct normal irradiance.

Calls:

```kotlin
disc(ghi: Double, zenith: Double, i0Normal: Double, airmassAbsolute: Double): Double
disc(ghi: Float, zenith: Float, i0Normal: Float, airmassAbsolute: Float): Float
```

### erbsDiffuseFraction

**In plain words:** Estimates the share of sunlight that comes from the sky rather than straight from the Sun. Use it with an existing clearness index and the Erbs model.

Calls:

```kotlin
erbsDiffuseFraction(clearnessIndex: Double): Double
erbsDiffuseFraction(clearnessIndex: Float): Float
erbsDiffuseFraction(clearnessIndex: Measured): UncertainResult
```

### erbs

**In plain words:** Splits measured sunlight on level ground into direct and scattered parts. Use it when you have total sunlight but need both parts with the Erbs model.

Calls:

```kotlin
erbs(ghi: Double, zenith: Double, dniExtra: Double): Components
erbs(ghi: Float, zenith: Float, dniExtra: Float): ComponentsF32
```

### isotropicSkyDiffuse

**In plain words:** Estimates scattered sky light on a sloped panel. Use it when you assume the sky is equally bright in every direction.

Calls:

```kotlin
isotropicSkyDiffuse(surfaceTilt: Double, dhi: Double): Double
isotropicSkyDiffuse(surfaceTilt: Float, dhi: Float): Float
isotropicSkyDiffuse(surfaceTilt: Measured, dhi: Measured): UncertainResult
```

### groundDiffuse

**In plain words:** Estimates light that reflects from the ground onto a panel. Add it to the direct and sky light on the panel.

Calls:

```kotlin
groundDiffuse(surfaceTilt: Double, ghi: Double, albedo: Double): Double
groundDiffuse(surfaceTilt: Float, ghi: Float, albedo: Float): Float
groundDiffuse(surfaceTilt: Measured, ghi: Measured, albedo: Measured): UncertainResult
```

### beamComponent

**In plain words:** Finds direct sunlight power on a panel with a given slope and direction. Use it to account for light that strikes at an angle.

Calls:

```kotlin
beamComponent(surfaceTilt: Double, surfaceAzimuth: Double, solarZenith: Double, solarAzimuth: Double, dni: Double): Double
beamComponent(surfaceTilt: Float, surfaceAzimuth: Float, solarZenith: Float, solarAzimuth: Float, dni: Float): Float
beamComponent(surfaceTilt: Measured, surfaceAzimuth: Measured, solarZenith: Measured, solarAzimuth: Measured, dni: Measured): UncertainResult
```

### hayDaviesSkyDiffuse

**In plain words:** Estimates scattered sky light on a sloped panel with extra brightness around the Sun. Use it as the Hay and Davies alternative to a uniformly bright sky.

Calls:

```kotlin
hayDaviesSkyDiffuse(surfaceTilt: Double, surfaceAzimuth: Double, solarZenith: Double, solarAzimuth: Double, dni: Double, dhi: Double, dniExtra: Double): Double
hayDaviesSkyDiffuse(surfaceTilt: Float, surfaceAzimuth: Float, solarZenith: Float, solarAzimuth: Float, dni: Float, dhi: Float, dniExtra: Float): Float
hayDaviesSkyDiffuse(surfaceTilt: Measured, surfaceAzimuth: Measured, solarZenith: Measured, solarAzimuth: Measured, dni: Measured, dhi: Measured, dniExtra: Measured): UncertainResult
```

### ashraeIam

**In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the ASHRAE model to adjust direct light for this loss.

Calls:

```kotlin
ashraeIam(aoi: Double, b0: Double): Double
ashraeIam(aoi: Float, b0: Float): Float
ashraeIam(aoi: Measured, b0: Measured): UncertainResult
```

### martinRuizIam

**In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the Martin and Ruiz model to adjust direct light for this loss.

Calls:

```kotlin
martinRuizIam(aoi: Double, aR: Double): Double
martinRuizIam(aoi: Float, aR: Float): Float
martinRuizIam(aoi: Measured, aR: Measured): UncertainResult
```

### physicalIam

**In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the physical glass model to adjust direct light for this loss.

Calls:

```kotlin
physicalIam(aoi: Double, n: Double, extinction: Double, thickness: Double): Double
physicalIam(aoi: Float, n: Float, extinction: Float, thickness: Float): Float
physicalIam(aoi: Measured, n: Measured, extinction: Measured, thickness: Measured): UncertainResult
```

### sandiaModuleTemperature

**In plain words:** Estimates how hot the panel back will get in sunlight. Use it to account for sunlight heating and wind cooling.

Calls:

```kotlin
sandiaModuleTemperature(poaGlobal: Double, tempAir: Double, windSpeed: Double, a: Double, b: Double): Double
sandiaModuleTemperature(poaGlobal: Float, tempAir: Float, windSpeed: Float, a: Float, b: Float): Float
sandiaModuleTemperature(poaGlobal: Measured, tempAir: Measured, windSpeed: Measured, a: Measured, b: Measured): UncertainResult
```

### sandiaCellTemperature

**In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating and wind cooling.

Calls:

```kotlin
sandiaCellTemperature(poaGlobal: Double, tempAir: Double, windSpeed: Double, a: Double, b: Double, deltaT: Double): Double
sandiaCellTemperature(poaGlobal: Float, tempAir: Float, windSpeed: Float, a: Float, b: Float, deltaT: Float): Float
sandiaCellTemperature(poaGlobal: Measured, tempAir: Measured, windSpeed: Measured, a: Measured, b: Measured, deltaT: Measured): UncertainResult
```

### faimanTemperature

**In plain words:** Estimates how hot the panel will get in sunlight. Use it to account for sunlight heating and wind cooling.

Calls:

```kotlin
faimanTemperature(poaGlobal: Double, tempAir: Double, windSpeed: Double, u0: Double, u1: Double): Double
faimanTemperature(poaGlobal: Float, tempAir: Float, windSpeed: Float, u0: Float, u1: Float): Float
faimanTemperature(poaGlobal: Measured, tempAir: Measured, windSpeed: Measured, u0: Measured, u1: Measured): UncertainResult
```

### pvsystTemperature

**In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating and wind cooling.

Calls:

```kotlin
pvsystTemperature(poaGlobal: Double, tempAir: Double, windSpeed: Double, uC: Double, uV: Double, moduleEfficiency: Double, alphaAbsorption: Double): Double
pvsystTemperature(poaGlobal: Float, tempAir: Float, windSpeed: Float, uC: Float, uV: Float, moduleEfficiency: Float, alphaAbsorption: Float): Float
pvsystTemperature(poaGlobal: Measured, tempAir: Measured, windSpeed: Measured, uC: Measured, uV: Measured, moduleEfficiency: Measured, alphaAbsorption: Measured): UncertainResult
```

### rossTemperature

**In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating with a panel temperature rating.

Calls:

```kotlin
rossTemperature(poaGlobal: Double, tempAir: Double, noct: Double): Double
rossTemperature(poaGlobal: Float, tempAir: Float, noct: Float): Float
rossTemperature(poaGlobal: Measured, tempAir: Measured, noct: Measured): UncertainResult
```

### noctSimpleTemperature

**In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating with a panel temperature rating.

Calls:

```kotlin
noctSimpleTemperature(poaGlobal: Double, tempAir: Double, noct: Double, moduleEfficiency: Double, transmittanceAbsorptance: Double): Double
noctSimpleTemperature(poaGlobal: Float, tempAir: Float, noct: Float, moduleEfficiency: Float, transmittanceAbsorptance: Float): Float
noctSimpleTemperature(poaGlobal: Measured, tempAir: Measured, noct: Measured, moduleEfficiency: Measured, transmittanceAbsorptance: Measured): UncertainResult
```

### genericLinearTemperature

**In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating and wind cooling.

Calls:

```kotlin
genericLinearTemperature(poaGlobal: Double, tempAir: Double, windSpeed: Double, uConst: Double, duWind: Double, moduleEfficiency: Double, absorptance: Double): Double
genericLinearTemperature(poaGlobal: Float, tempAir: Float, windSpeed: Float, uConst: Float, duWind: Float, moduleEfficiency: Float, absorptance: Float): Float
genericLinearTemperature(poaGlobal: Measured, tempAir: Measured, windSpeed: Measured, uConst: Measured, duWind: Measured, moduleEfficiency: Measured, absorptance: Measured): UncertainResult
```

### bolandDiffuseFraction

**In plain words:** Estimates the share of sunlight that comes from the sky rather than straight from the Sun. Use it with an existing clearness index and the Boland model.

Calls:

```kotlin
bolandDiffuseFraction(clearnessIndex: Double, a: Double, b: Double): Double
bolandDiffuseFraction(clearnessIndex: Float, a: Float, b: Float): Float
bolandDiffuseFraction(clearnessIndex: Measured, a: Measured, b: Measured): UncertainResult
```

### boland

**In plain words:** Splits measured sunlight on level ground into direct and scattered parts. Use it when you have total sunlight but need both parts with the Boland model.

Calls:

```kotlin
boland(ghi: Double, zenith: Double, dniExtra: Double, a: Double, b: Double): Components
boland(ghi: Float, zenith: Float, dniExtra: Float, a: Float, b: Float): ComponentsF32
```

### orgillHollandsDiffuseFraction

**In plain words:** Estimates the share of sunlight that comes from the sky rather than straight from the Sun. Use it with an existing clearness index and the Orgill and Hollands model.

Calls:

```kotlin
orgillHollandsDiffuseFraction(clearnessIndex: Double): Double
orgillHollandsDiffuseFraction(clearnessIndex: Float): Float
orgillHollandsDiffuseFraction(clearnessIndex: Measured): UncertainResult
```

### orgillHollands

**In plain words:** Splits measured sunlight on level ground into direct and scattered parts. Use it when you have total sunlight but need both parts with the Orgill and Hollands model.

Calls:

```kotlin
orgillHollands(ghi: Double, zenith: Double, dniExtra: Double): Components
orgillHollands(ghi: Float, zenith: Float, dniExtra: Float): ComponentsF32
```

### closureDni

**In plain words:** Finds direct sunlight when total and scattered sunlight are known. Use it to fill a missing measurement.

Calls:

```kotlin
closureDni(ghi: Double, dhi: Double, zenith: Double): Double
closureDni(ghi: Float, dhi: Float, zenith: Float): Float
closureDni(ghi: Measured, dhi: Measured, zenith: Measured): UncertainResult
```

### closureGhi

**In plain words:** Finds total sunlight on level ground from direct and scattered light. Use it to combine the two measured parts.

Calls:

```kotlin
closureGhi(dni: Double, dhi: Double, zenith: Double): Double
closureGhi(dni: Float, dhi: Float, zenith: Float): Float
closureGhi(dni: Measured, dhi: Measured, zenith: Measured): UncertainResult
```

### closureDhi

**In plain words:** Finds scattered sunlight when total and direct sunlight are known. Use it to fill a missing measurement.

Calls:

```kotlin
closureDhi(ghi: Double, dni: Double, zenith: Double): Double
closureDhi(ghi: Float, dni: Float, zenith: Float): Float
closureDhi(ghi: Measured, dni: Measured, zenith: Measured): UncertainResult
```

### clearskyIndex

**In plain words:** Compares measured sunlight with a clear-sky estimate. Use it to see how much clouds reduce sunlight.

Calls:

```kotlin
clearskyIndex(ghi: Double, clearskyGhi: Double, maxIndex: Double): Double
clearskyIndex(ghi: Float, clearskyGhi: Float, maxIndex: Float): Float
clearskyIndex(ghi: Measured, clearskyGhi: Measured, maxIndex: Measured): UncertainResult
```

### trackerIdealRotation

**In plain words:** Finds the turn that points a panel toward the Sun around one axis. Use it before you apply movement limits or row shade control.

Calls:

```kotlin
trackerIdealRotation(solarZenith: Double, solarAzimuth: Double, axisTilt: Double, axisAzimuth: Double): Double
trackerIdealRotation(solarZenith: Float, solarAzimuth: Float, axisTilt: Float, axisAzimuth: Float): Float
trackerIdealRotation(solarZenith: Measured, solarAzimuth: Measured, axisTilt: Measured, axisAzimuth: Measured): UncertainResult
```

### profileAngle

**In plain words:** Finds the Sun height in a vertical slice across a panel row. Use it to calculate shade from the row in front.

Calls:

```kotlin
profileAngle(solarZenith: Double, solarAzimuth: Double, surfaceAzimuth: Double): Double
profileAngle(solarZenith: Float, solarAzimuth: Float, surfaceAzimuth: Float): Float
profileAngle(solarZenith: Measured, solarAzimuth: Measured, surfaceAzimuth: Measured): UncertainResult
```

### maskingAngle

**In plain words:** Finds how high the next row blocks the sky from a point on a panel. Use it to estimate lost sky light.

Calls:

```kotlin
maskingAngle(surfaceTilt: Double, gcr: Double, slantHeight: Double): Double
maskingAngle(surfaceTilt: Float, gcr: Float, slantHeight: Float): Float
maskingAngle(surfaceTilt: Measured, gcr: Measured, slantHeight: Measured): UncertainResult
```

### rowShadedFraction

**In plain words:** Estimates what part of a panel row is shaded by the row in front. Use it for long rows on flat ground.

Calls:

```kotlin
rowShadedFraction(profileAngle: Double, surfaceTilt: Double, gcr: Double): Double
rowShadedFraction(profileAngle: Float, surfaceTilt: Float, gcr: Float): Float
rowShadedFraction(profileAngle: Measured, surfaceTilt: Measured, gcr: Measured): UncertainResult
```

### maskedSkyViewFactor

**In plain words:** Estimates how much sky light remains after another row blocks part of the view. Use it to reduce sky light on a fixed row.

Calls:

```kotlin
maskedSkyViewFactor(surfaceTilt: Double, maskingAngle: Double): Double
maskedSkyViewFactor(surfaceTilt: Float, maskingAngle: Float): Float
maskedSkyViewFactor(surfaceTilt: Measured, maskingAngle: Measured): UncertainResult
```

### trackerRotation

**In plain words:** Finds a panel turn within its movement limits. You can also reduce shade between rows.

Calls:

```kotlin
trackerRotation(solarZenith: Double, solarAzimuth: Double, axisTilt: Double, axisAzimuth: Double, maxAngle: Double, gcr: Double, backtrack: Int): Double
trackerRotation(solarZenith: Float, solarAzimuth: Float, axisTilt: Float, axisAzimuth: Float, maxAngle: Float, gcr: Float, backtrack: Int): Float
```

### trackerSurface

**In plain words:** Tells you the slope and direction of a panel after a tracker turns it. Use these angles to calculate light on the panel.

Calls:

```kotlin
trackerSurface(rotation: Double, axisTilt: Double, axisAzimuth: Double): SurfaceOrientation
trackerSurface(rotation: Float, axisTilt: Float, axisAzimuth: Float): SurfaceOrientationF32
```

### schlickIam

**In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the Schlick model to adjust direct light for this loss.

Calls:

```kotlin
schlickIam(aoi: Double): Double
schlickIam(aoi: Float): Float
schlickIam(aoi: Measured): UncertainResult
```

### hourAngle

**In plain words:** Tells you how far the Sun is from local solar noon. Use it before a simple Sun direction calculation.

Calls:

```kotlin
hourAngle(hoursUt: Double, longitude: Double, equationOfTime: Double): Double
hourAngle(hoursUt: Float, longitude: Float, equationOfTime: Float): Float
hourAngle(hoursUt: Measured, longitude: Measured, equationOfTime: Measured): UncertainResult
```

### sunsetHourAngle

**In plain words:** Finds how far after solar noon sunset occurs. Use it to estimate day length without air bending.

Calls:

```kotlin
sunsetHourAngle(latitude: Double, declination: Double): Double
sunsetHourAngle(latitude: Float, declination: Float): Float
sunsetHourAngle(latitude: Measured, declination: Measured): UncertainResult
```

### dailyExtraterrestrialHorizontal

**In plain words:** Estimates the sunlight energy for a whole day before air weakens it. Use it as a reference for daily sunlight on level ground.

Calls:

```kotlin
dailyExtraterrestrialHorizontal(latitude: Double, declination: Double, dniExtra: Double): Double
dailyExtraterrestrialHorizontal(latitude: Float, declination: Float, dniExtra: Float): Float
dailyExtraterrestrialHorizontal(latitude: Measured, declination: Measured, dniExtra: Measured): UncertainResult
```

### reindlSkyDiffuse

**In plain words:** Estimates scattered sky light on a sloped panel with extra brightness near the Sun and horizon. Use it as the Reindl alternative to a uniformly bright sky.

Calls:

```kotlin
reindlSkyDiffuse(surfaceTilt: Double, surfaceAzimuth: Double, solarZenith: Double, solarAzimuth: Double, dni: Double, ghi: Double, dhi: Double, dniExtra: Double): Double
reindlSkyDiffuse(surfaceTilt: Float, surfaceAzimuth: Float, solarZenith: Float, solarAzimuth: Float, dni: Float, ghi: Float, dhi: Float, dniExtra: Float): Float
reindlSkyDiffuse(surfaceTilt: Measured, surfaceAzimuth: Measured, solarZenith: Measured, solarAzimuth: Measured, dni: Measured, ghi: Measured, dhi: Measured, dniExtra: Measured): UncertainResult
```

### perezSkyDiffuse

**In plain words:** Estimates scattered sky light on a sloped panel with the Perez 1990 model. Use it when you want the model that most solar energy programs use as the standard.

Calls:

```kotlin
perezSkyDiffuse(surfaceTilt: Double, surfaceAzimuth: Double, solarZenith: Double, solarAzimuth: Double, dni: Double, dhi: Double, dniExtra: Double, airmassAbsolute: Double): Double
perezSkyDiffuse(surfaceTilt: Float, surfaceAzimuth: Float, solarZenith: Float, solarAzimuth: Float, dni: Float, dhi: Float, dniExtra: Float, airmassAbsolute: Float): Float
```

### perezComponents

**In plain words:** Gives the three parts of the Perez sky light on a sloped panel: even, around the Sun and at the horizon.

Calls:

```kotlin
perezComponents(surfaceTilt: Double, surfaceAzimuth: Double, solarZenith: Double, solarAzimuth: Double, dni: Double, dhi: Double, dniExtra: Double, airmassAbsolute: Double): PerezParts
perezComponents(surfaceTilt: Float, surfaceAzimuth: Float, solarZenith: Float, solarAzimuth: Float, dni: Float, dhi: Float, dniExtra: Float, airmassAbsolute: Float): PerezPartsF32
```

### klucherSkyDiffuse

**In plain words:** Estimates scattered sky light on a sloped panel with uneven sky brightness. Use it as the Klucher alternative to a uniformly bright sky.

Calls:

```kotlin
klucherSkyDiffuse(surfaceTilt: Double, surfaceAzimuth: Double, solarZenith: Double, solarAzimuth: Double, ghi: Double, dhi: Double): Double
klucherSkyDiffuse(surfaceTilt: Float, surfaceAzimuth: Float, solarZenith: Float, solarAzimuth: Float, ghi: Float, dhi: Float): Float
klucherSkyDiffuse(surfaceTilt: Measured, surfaceAzimuth: Measured, solarZenith: Measured, solarAzimuth: Measured, ghi: Measured, dhi: Measured): UncertainResult
```

### kingSkyDiffuse

**In plain words:** Estimates scattered sky light on a sloped panel with a correction based on Sun height. Use it as the King alternative to a uniformly bright sky.

Calls:

```kotlin
kingSkyDiffuse(surfaceTilt: Double, solarZenith: Double, ghi: Double, dhi: Double): Double
kingSkyDiffuse(surfaceTilt: Float, solarZenith: Float, ghi: Float, dhi: Float): Float
kingSkyDiffuse(surfaceTilt: Measured, solarZenith: Measured, ghi: Measured, dhi: Measured): UncertainResult
```

### sunRiseTransitSet

**In plain words:** Estimates sunrise, local solar noon and sunset for one day. Use it to find the hours with daylight.

Calls:

```kotlin
sunRiseTransitSet(jd0HUt: Double, deltaT: Double, site: Site): SunTimes
```

### analyticSunPosition

**In plain words:** Finds a simple Sun direction from its seasonal position and time of day. Use it when you do not need air bending or observer-distance corrections.

Calls:

```kotlin
analyticSunPosition(latitude: Double, declination: Double, hourAngle: Double): AnalyticPosition
analyticSunPosition(latitude: Float, declination: Float, hourAngle: Float): AnalyticPositionF32
```

### sapmIam

**In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the Sandia polynomial model to adjust direct light for this loss.

Calls:

```kotlin
sapmIam(aoi: Double, b: DoubleArray): Double
sapmIam(aoi: Float, b: FloatArray): Float
```

### tableIam

**In plain words:** Finds an angle loss factor from your own measurements. Use it when you have a table for the panel instead of model coefficients.

Calls:

```kotlin
tableIam(aoi: Double, angles: DoubleArray, values: DoubleArray): Double
tableIam(aoi: Float, angles: FloatArray, values: FloatArray): Float
```

### errorKind

Calls:

```kotlin
errorKind(code: Int): com.ricemath.solar.SolarException.Kind
```

### errorKindName

Calls:

```kotlin
errorKindName(code: Int): String
```

### deltaT

**In plain words:** Gives the difference between terrestrial time and universal time, in seconds, for a decimal year. Pass the result as `delta_t` to the Sun position functions.

Calls:

```kotlin
deltaT(year: Double): Double
deltaT(year: Float): Float
deltaT(year: Measured): UncertainResult
```

### version

Calls:

```kotlin
version(): String
```

### desotoParameters

**In plain words:** Calculates the five circuit values of a solar module at the sunlight and cell temperature you give.

Calls:

```kotlin
desotoParameters(s: Double, tCell: Double, alphaSc: Double, aRef: Double, ilRef: Double, i0Ref: Double, rshRef: Double, rs: Double, egRef: Double, degDt: Double): DesotoParameters
desotoParameters(s: Float, tCell: Float, alphaSc: Float, aRef: Float, ilRef: Float, i0Ref: Float, rshRef: Float, rs: Float, egRef: Float, degDt: Float): DesotoParametersF32
```

### currentAtVoltage

**In plain words:** Calculates the current a solar module gives at a terminal voltage.

Calls:

```kotlin
currentAtVoltage(v: Double, il: Double, i0: Double, a: Double, rs: Double, rsh: Double): Double
currentAtVoltage(v: Float, il: Float, i0: Float, a: Float, rs: Float, rsh: Float): Float
```

### voltageAtCurrent

**In plain words:** Calculates the voltage a solar module gives at a current.

Calls:

```kotlin
voltageAtCurrent(i: Double, il: Double, i0: Double, a: Double, rs: Double, rsh: Double): Double
voltageAtCurrent(i: Float, il: Float, i0: Float, a: Float, rs: Float, rsh: Float): Float
```

### openCircuitVoltage

**In plain words:** Calculates the voltage of a solar module with no current.

Calls:

```kotlin
openCircuitVoltage(il: Double, i0: Double, a: Double, rs: Double, rsh: Double): Double
openCircuitVoltage(il: Float, i0: Float, a: Float, rs: Float, rsh: Float): Float
```

### shortCircuitCurrent

**In plain words:** Calculates the current of a solar module with no voltage.

Calls:

```kotlin
shortCircuitCurrent(il: Double, i0: Double, a: Double, rs: Double, rsh: Double): Double
shortCircuitCurrent(il: Float, i0: Float, a: Float, rs: Float, rsh: Float): Float
```

### maxPowerPoint

**In plain words:** Finds the voltage and current where a solar module gives the most power.

Calls:

```kotlin
maxPowerPoint(il: Double, i0: Double, a: Double, rs: Double, rsh: Double): MaxPowerPoint
maxPowerPoint(il: Float, i0: Float, a: Float, rs: Float, rsh: Float): MaxPowerPointF32
```

Not in this language: abs, acos, asin, atan, atan2, call_batch, call_batch_f32, call_batch_stats, call_batch_stats_f32, cos, degrees, exp, exp_m1, faiman_temperature_batch, floor, from_f64, function_by_id, function_by_name, is_finite, is_nan, ln, ln_1p, max, min, powf, pvsyst_temperature_batch, radians, ross_temperature_batch, sin, sqrt, tan, to_f64

## C functions that this package does not call

| C function | Reason |
| --- | --- |
| `rm_solar_absolute_air_mass_f32_u` | The Java package has no float form with a standard deviation. |
| `rm_solar_absolute_air_mass_i64` | the forms of this language come with its own task |
| `rm_solar_absolute_air_mass_ratio` | the forms of this language come with its own task |
| `rm_solar_airmass_kasten1966_f32_u` | The Java package has no float form with a standard deviation. |
| `rm_solar_analytic_sun_position_f32_u` | The Java package has no float form with a standard deviation. |
| `rm_solar_analytic_sun_position_propagate` | The Java package has no Propagate call for several outputs. |
| `rm_solar_analytic_sun_position_u` | The Java package has no standard deviation form for several outputs. |
| `rm_solar_ashrae_iam_f32_u` | The Java package has no float form with a standard deviation. |
| `rm_solar_beam_component_f32_u` | The Java package has no float form with a standard deviation. |
| `rm_solar_boland_diffuse_fraction_f32_u` | The Java package has no float form with a standard deviation. |
| `rm_solar_boland_f32_u` | The Java package has no float form with a standard deviation. |
| `rm_solar_boland_propagate` | The Java package has no Propagate call for several outputs. |
| `rm_solar_boland_u` | The Java package has no standard deviation form for several outputs. |
| `rm_solar_bulk_call_f32` | The Java package has bulk calls for double only. |
| `rm_solar_bulk_call_stats_f32` | The Java package has bulk calls for double only. |
| `rm_solar_clearness_index_f32_u` | The Java package has no float form with a standard deviation. |
| `rm_solar_clearsky_index_f32_u` | The Java package has no float form with a standard deviation. |
| `rm_solar_closure_dhi_f32_u` | The Java package has no float form with a standard deviation. |
| `rm_solar_closure_dni_f32_u` | The Java package has no float form with a standard deviation. |
| `rm_solar_closure_ghi_f32_u` | The Java package has no float form with a standard deviation. |
| `rm_solar_cos_angle_of_incidence_f32_u` | The Java package has no float form with a standard deviation. |
| `rm_solar_daily_extraterrestrial_horizontal_f32_u` | The Java package has no float form with a standard deviation. |
| `rm_solar_delta_t_f32_u` | The Java package has no float form with a standard deviation. |
| `rm_solar_erbs_diffuse_fraction_f32_u` | The Java package has no float form with a standard deviation. |
| `rm_solar_erbs_f32_u` | The Java package has no float form with a standard deviation. |
| `rm_solar_erbs_propagate` | The Java package has no Propagate call for several outputs. |
| `rm_solar_erbs_u` | The Java package has no standard deviation form for several outputs. |
| `rm_solar_extraterrestrial_irradiance_f32_u` | The Java package has no float form with a standard deviation. |
| `rm_solar_faiman_temperature_f32_u` | The Java package has no float form with a standard deviation. |
| `rm_solar_faiman_temperature_i64` | the forms of this language come with its own task |
| `rm_solar_faiman_temperature_ratio` | the forms of this language come with its own task |
| `rm_solar_generic_linear_temperature_f32_u` | The Java package has no float form with a standard deviation. |
| `rm_solar_generic_linear_temperature_i64` | the forms of this language come with its own task |
| `rm_solar_generic_linear_temperature_ratio` | the forms of this language come with its own task |
| `rm_solar_ground_diffuse_f32_u` | The Java package has no float form with a standard deviation. |
| `rm_solar_haurwitz_ghi_f32_u` | The Java package has no float form with a standard deviation. |
| `rm_solar_hay_davies_sky_diffuse_f32_u` | The Java package has no float form with a standard deviation. |
| `rm_solar_hour_angle_f32_u` | The Java package has no float form with a standard deviation. |
| `rm_solar_ineichen_perez_f32_u` | The Java package has no float form with a standard deviation. |
| `rm_solar_ineichen_perez_propagate` | The Java package has no Propagate call for several outputs. |
| `rm_solar_ineichen_perez_u` | The Java package has no standard deviation form for several outputs. |
| `rm_solar_isotropic_sky_diffuse_f32_u` | The Java package has no float form with a standard deviation. |
| `rm_solar_julian_day_f32` | the forms of this language come with its own task |
| `rm_solar_king_sky_diffuse_f32_u` | The Java package has no float form with a standard deviation. |
| `rm_solar_klucher_sky_diffuse_f32_u` | The Java package has no float form with a standard deviation. |
| `rm_solar_martin_ruiz_iam_f32_u` | The Java package has no float form with a standard deviation. |
| `rm_solar_masked_sky_view_factor_f32_u` | The Java package has no float form with a standard deviation. |
| `rm_solar_masking_angle_f32_u` | The Java package has no float form with a standard deviation. |
| `rm_solar_noct_simple_temperature_f32_u` | The Java package has no float form with a standard deviation. |
| `rm_solar_noct_simple_temperature_i64` | the forms of this language come with its own task |
| `rm_solar_noct_simple_temperature_ratio` | the forms of this language come with its own task |
| `rm_solar_note_text` | The text is in UncertainResult, field unavailableReason. |
| `rm_solar_orgill_hollands_diffuse_fraction_f32_u` | The Java package has no float form with a standard deviation. |
| `rm_solar_orgill_hollands_f32_u` | The Java package has no float form with a standard deviation. |
| `rm_solar_orgill_hollands_propagate` | The Java package has no Propagate call for several outputs. |
| `rm_solar_orgill_hollands_u` | The Java package has no standard deviation form for several outputs. |
| `rm_solar_perez_components_propagate` | The Java package has no Propagate call for several outputs. |
| `rm_solar_perez_components_u` | The Java package has no standard deviation form for several outputs. |
| `rm_solar_perez_sky_diffuse_f32_u` | The Java package has no float form with a standard deviation. |
| `rm_solar_perez_sky_diffuse_propagate` | The Java package has no Propagate call for several outputs. |
| `rm_solar_perez_sky_diffuse_u` | The Java package has no standard deviation form for several outputs. |
| `rm_solar_physical_iam_f32_u` | The Java package has no float form with a standard deviation. |
| `rm_solar_profile_angle_f32_u` | The Java package has no float form with a standard deviation. |
| `rm_solar_pvsyst_temperature_f32_u` | The Java package has no float form with a standard deviation. |
| `rm_solar_pvsyst_temperature_i64` | the forms of this language come with its own task |
| `rm_solar_pvsyst_temperature_ratio` | the forms of this language come with its own task |
| `rm_solar_reindl_sky_diffuse_f32_u` | The Java package has no float form with a standard deviation. |
| `rm_solar_relative_air_mass_f32_u` | The Java package has no float form with a standard deviation. |
| `rm_solar_ross_temperature_f32_u` | The Java package has no float form with a standard deviation. |
| `rm_solar_ross_temperature_i64` | the forms of this language come with its own task |
| `rm_solar_ross_temperature_ratio` | the forms of this language come with its own task |
| `rm_solar_row_shaded_fraction_f32_u` | The Java package has no float form with a standard deviation. |
| `rm_solar_sandia_cell_temperature_f32_u` | The Java package has no float form with a standard deviation. |
| `rm_solar_sandia_module_temperature_f32_u` | The Java package has no float form with a standard deviation. |
| `rm_solar_schlick_iam_f32_u` | The Java package has no float form with a standard deviation. |
| `rm_solar_solar_position_propagate` | The Java package has no Propagate call for several outputs. |
| `rm_solar_solar_position_u` | The Java package has no standard deviation form for several outputs. |
| `rm_solar_spa_geocentric_propagate` | The Java package has no Propagate call for several outputs. |
| `rm_solar_spa_geocentric_u` | The Java package has no standard deviation form for several outputs. |
| `rm_solar_spa_topocentric_propagate` | The Java package has no Propagate call for several outputs. |
| `rm_solar_spa_topocentric_u` | The Java package has no standard deviation form for several outputs. |
| `rm_solar_sun_rise_transit_set_propagate` | The Java package has no Propagate call for several outputs. |
| `rm_solar_sun_rise_transit_set_u` | The Java package has no standard deviation form for several outputs. |
| `rm_solar_sunset_hour_angle_f32_u` | The Java package has no float form with a standard deviation. |
| `rm_solar_tracker_ideal_rotation_f32_u` | The Java package has no float form with a standard deviation. |
| `rm_solar_tracker_rotation_f32_u` | The Java package has no float form with a standard deviation. |
| `rm_solar_tracker_rotation_propagate` | The Java package has no Propagate call for several outputs. |
| `rm_solar_tracker_rotation_u` | The Java package has no standard deviation form for several outputs. |
| `rm_solar_tracker_surface_f32_u` | The Java package has no float form with a standard deviation. |
| `rm_solar_tracker_surface_propagate` | The Java package has no Propagate call for several outputs. |
| `rm_solar_tracker_surface_u` | The Java package has no standard deviation form for several outputs. |
| `rm_solar_unix_to_julian_day_f32` | the forms of this language come with its own task |
| `rm_solar_unix_to_julian_day_i64` | the forms of this language come with its own task |
| `rm_solar_unix_to_julian_day_ratio` | the forms of this language come with its own task |

<!-- functions:end -->

## Release notes

Release notes are listed in the repository changelog.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-solar/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-solar/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
