# RiceMath Solar for PHP
**Languages:** [Rust](https://github.com/ricemath/ricemath-solar/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-solar/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-solar/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-solar/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-solar/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-solar/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-solar/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-solar/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-solar/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-solar/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-solar/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-solar/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-solar/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-solar/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-solar/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-solar/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-solar/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-solar/blob/main/vb/README.md)

This package lets a PHP program calculate the position of the Sun, air mass, sky light on a panel,
cell temperature and solar panel current and power. It does no calculation itself: the C library of this
project does all of it, and the package calls it with the FFI extension of PHP.

## Install

You need PHP 8.2 or later with the extension `ffi`, and the Rust tool `cargo` to build the C library.
The package is not on Packagist. Copy the folder `php/` of this repository into your project, build the
C library, and add the folder as a Composer path repository.

```sh
cargo build --release --locked -p ricemath-solar-capi
mkdir -p php/lib
cp target/release/libricemath_solar_capi.so php/lib/
```

On macOS the library is `libricemath_solar_capi.dylib`; on Windows it is `ricemath_solar_capi.dll`.
In the `composer.json` of your project, add the path repository, then run `composer update`:

```json
{
    "repositories": [{ "type": "path", "url": "php" }],
    "require": { "ricemath/solar": "*@dev" }
}
```

A program without Composer can load the classes with `require 'php/src/autoload.php';`.

The package looks for the C library in this order: the variable `RICEMATH_SOLAR_LIB` (the full path of
the file), then the folder `php/lib/`, then the search of the system (`LD_LIBRARY_PATH` or the library
path of your system). When it finds none, `SolarException` names each place that it tried.

### FFI settings

PHP starts with `ffi.enable=preload`. In this mode a program on the command line can use FFI, but a web
server (PHP-FPM, Apache) can use it only from a preloaded script. Choose one way:

- Set `ffi.enable=1` in `php.ini` (or start the command line with `php -d ffi.enable=1`). Any script of the
  server can then use FFI, so use it only on a server where you trust all the PHP code.
- Keep `ffi.enable=preload` and preload the declarations. The file `php/src/preload.php` loads the
  declarations once, when the server starts. Set `opcache.preload` to the full path of that file, set
  `opcache.preload_user`, and set `RICEMATH_SOLAR_LIB` in the environment of the server. The package then
  uses the preloaded declarations and does not search for the library.

## Complete example

Save this as `example.php` in the repository root:

```php
<?php

declare(strict_types=1);

use RiceMath\Solar\Solar;
use RiceMath\Solar\SolarException;

require 'php/src/autoload.php';

printf("Julian day: %.1f\n", Solar::julianDay(2000, 1, 1.5));
try {
    Solar::relativeAirMass(-1.0);
} catch (SolarException $error) {
    echo $error->kind->name, ': ', $error->field, "\n";
}
```

Run it on Linux from the repository root, after the steps of the install section:

```sh
RICEMATH_SOLAR_LIB="$PWD/target/release/libricemath_solar_capi.so" php -d ffi.enable=1 example.php
```

The output is:

```text
Julian day: 2451545.0
InvalidInput: zenith
```

## Errors

A failed calculation throws `SolarException`. It is the only exception class of the package.
`$error->kind` is a value of the enum `ErrorKind`: `InvalidInput`, `NoValue`, `NullPointer`, `Panic` or
`UnknownError`. Two more values come from PHP: `LibraryNotLoaded` (the C library is not found) and
`BadArgument` (for example, an array of the wrong length).
The other fields are those of the error detail of the C library: `$error->field` names the input,
`$error->reason` explains the failure, `$error->position` is the number of the argument (counted from 0, or
`null`), and `$error->status` is the status code. `$error->expected`, `$error->found`, `$error->index`,
`$error->expectedValue` and `$error->foundValue` are numbers when the library gives them, and `null` when it
does not.

## Numbers with a standard deviation

A method with a name that ends in `Measured` takes a `Measured` object for each input:
`new Measured(value, stdDev)`. Use `new Measured(1.0, 0.0)` for an exact input. It gives a `MeasuredOut`
object with `value`, `stdDev` and `note`. A function with several results gives an object with one
`MeasuredOut` for each result, for example `ComponentsMeasuredOut`.

Always read `note` after a call. `0` is no note. `1` (near limit) means that an input is within 2 standard
deviations of the limit of its range. `2` (unavailable) means that `value` and `stdDev` are NaN. In a note
that is larger than 255, the number `note >> 8` minus 1 is the input that causes it. `noteText()` gives the
text of the note.

A method with a name that ends in `Propagate` takes arrays: `values`, `stdDevs`, an optional correlation
matrix `corr` (a list of rows, or one flat list, row by row; `null` means no correlation) and `true` for
`gradient` when you want the derivative of each result with respect to each input. It gives a
`PropagateResult` with `values`, `stdDevs`, `notes` and `gradient`.

```php
$result = Solar::relativeAirMassMeasured(new Measured(30.0, 0.5));
echo $result->value, ' +/- ', $result->stdDev, ' ', $result->noteText(), "\n";
```

## Bulk and batch calls

`Bulk::call($name, $inputs, $rows)` runs one function on a whole column with one call of the C library.
`$name` is the name of the plain C function without the prefix, for example `'ross_temperature'`.
`$inputs` has one array for each input; an array of one value is used for every row. The result has
`values` and `status`. A bad row has NaN in `values` and a code that is not 0 in `status`; it does not stop
the call. `Bulk::callStats` also calculates statistics in the same pass; the argument `BulkOptions` asks for
a summary, limits, a histogram or groups. `Bulk::statsMerge` joins the statistics of two parts. `callF32`
and `callStatsF32` use single precision numbers. `Bulk::functionId` gives the number of a function.

<!-- functions:begin -->

## Function table

Each name is a static method of the class `RiceMath\Solar\Solar`. A name that ends in `F32` takes and gives single precision numbers. A name that ends in `Measured` takes a `Measured` object (value and standard deviation) for each input and gives an object that has a standard deviation and a note. A name that ends in `Propagate` takes arrays.

| Function | Inputs | Result | Forms |
| --- | --- | --- | --- |
| `julianDay` | `$year` (year number), `$month` (month number), `$day` (days) | Julian day in days | `julianDay` |
| `unixToJulianDay` | `$seconds` (seconds since 1970-01-01 00:00 UTC) | Julian day in days | `unixToJulianDay`, `unixToJulianDayPropagate` (arrays, several results), `unixToJulianDayMeasured` (value and standard deviation) |
| `spaGeocentric` | `$jd` (UT days), `$deltaT` (seconds) | `Geocentric`: heliocentric_longitude, heliocentric_latitude, nutation_longitude, nutation_obliquity, true_obliquity, apparent_longitude, apparent_sidereal_time, right_ascension and declination in degrees; radius_vector in AU; equation_of_time in minutes | `spaGeocentric`, `spaGeocentricPropagate` (arrays, several results), `spaGeocentricMeasured` (value and standard deviation) |
| `spaTopocentric` | `$geocentric` (`Geocentric`), `$site` (`Site`, the observer location and air conditions:) | `Topocentric`: hour_angle, right_ascension, declination, elevation_uncorrected, elevation, zenith and azimuth in degrees; azimuth runs eastward from north | `spaTopocentric`, `spaTopocentricPropagate` (arrays, several results), `spaTopocentricMeasured` (value and standard deviation) |
| `solarPosition` | `$jd` (UT days), `$deltaT` (seconds), `$site` (`Site`, the observer location and air conditions:) | `Topocentric`: hour_angle, right_ascension, declination, elevation_uncorrected, elevation, zenith and azimuth in degrees | `solarPosition`, `solarPositionPropagate` (arrays, several results), `solarPositionMeasured` (value and standard deviation) |
| `panelEnergyDay` | `$year`, `$month`, `$day`, `$utcOffsetHours`, `$site`, `$panel`, `$sky`, `$steps` | `beam`, `sky_diffuse`, `ground_reflected`, `plane_energy`, `horizontal_energy` (Wh/m2), `peak_irradiance` (W/m2), `peak_hour`, `sun_hours` and `output_kwh` | `panelEnergyDay` |
| `cosAngleOfIncidence` | `$surfaceTilt` (degrees), `$surfaceAzimuth` (degrees eastward from north), `$solarZenith` (degrees from vertical), `$solarAzimuth` (degrees eastward from north) | Dimensionless cosine in [-1, 1]; negative means the Sun is behind the surface | `cosAngleOfIncidence`, `cosAngleOfIncidenceF32` (single precision), `cosAngleOfIncidencePropagate` (arrays, several results), `cosAngleOfIncidenceMeasured` (value and standard deviation), `cosAngleOfIncidenceF32Measured` (single precision, value and standard deviation) |
| `relativeAirMass` | `$zenith` (degrees from vertical) | Relative air mass, dimensionless | `relativeAirMass`, `relativeAirMassF32` (single precision), `relativeAirMassPropagate` (arrays, several results), `relativeAirMassMeasured` (value and standard deviation), `relativeAirMassF32Measured` (single precision, value and standard deviation) |
| `absoluteAirMass` | `$relativeAirMass` (dimensionless), `$pressure` (Pa) | Pressure-corrected air mass, dimensionless | `absoluteAirMass`, `absoluteAirMassF32` (single precision), `absoluteAirMassPropagate` (arrays, several results), `absoluteAirMassMeasured` (value and standard deviation), `absoluteAirMassF32Measured` (single precision, value and standard deviation) |
| `extraterrestrialIrradiance` | `$dayOfYear` (days), `$solarConstant` (W/m²) | Direct normal irradiance in W/m². | `extraterrestrialIrradiance`, `extraterrestrialIrradianceF32` (single precision), `extraterrestrialIrradiancePropagate` (arrays, several results), `extraterrestrialIrradianceMeasured` (value and standard deviation), `extraterrestrialIrradianceF32Measured` (single precision, value and standard deviation) |
| `haurwitzGhi` | `$zenith` (degrees from vertical) | GHI in W/m²; zero at zenith at least 90 degrees | `haurwitzGhi`, `haurwitzGhiF32` (single precision), `haurwitzGhiPropagate` (arrays, several results), `haurwitzGhiMeasured` (value and standard deviation), `haurwitzGhiF32Measured` (single precision, value and standard deviation) |
| `ineichenPerez` | `$zenith` (degrees from vertical), `$airMass` (dimensionless), `$linkeTurbidity` (dimensionless), `$altitude` (m above sea level), `$dniExtra` (W/m²) | `Components` with ghi, dni and dhi in W/m²; all zero at zenith at least 90 degrees | `ineichenPerez`, `ineichenPerezF32` (single precision), `ineichenPerezPropagate` (arrays, several results), `ineichenPerezMeasured` (value and standard deviation), `ineichenPerezF32Measured` (single precision, value and standard deviation) |
| `clearnessIndex` | `$ghi` (W/m²), `$zenith` (degrees from vertical), `$dniExtra` (W/m²) | Clearness index, dimensionless, capped at 1 | `clearnessIndex`, `clearnessIndexF32` (single precision), `clearnessIndexPropagate` (arrays, several results), `clearnessIndexMeasured` (value and standard deviation), `clearnessIndexF32Measured` (single precision, value and standard deviation) |
| `airmassKasten1966` | `$zenith` (degrees from vertical) | Relative air mass, dimensionless, at least 1 | `airmassKasten1966`, `airmassKasten1966F32` (single precision), `airmassKasten1966Propagate` (arrays, several results), `airmassKasten1966Measured` (value and standard deviation), `airmassKasten1966F32Measured` (single precision, value and standard deviation) |
| `discKn` | `$kt` (dimensionless), `$airmass` (dimensionless) | Direct beam transmittance `Kn`, dimensionless, at least 0 | `discKn`, `discKnF32` (single precision) |
| `disc` | `$ghi` (W/m²), `$zenith` (degrees from vertical), `$i0Normal` (W/m²), `$airmassAbsolute` (dimensionless) | Direct normal irradiance in W/m², at least 0; zero when `ghi` is zero | `disc`, `discF32` (single precision) |
| `erbsDiffuseFraction` | `$clearnessIndex` (dimensionless) | Diffuse fraction, dimensionless | `erbsDiffuseFraction`, `erbsDiffuseFractionF32` (single precision), `erbsDiffuseFractionPropagate` (arrays, several results), `erbsDiffuseFractionMeasured` (value and standard deviation), `erbsDiffuseFractionF32Measured` (single precision, value and standard deviation) |
| `erbs` | `$ghi` (W/m²), `$zenith` (degrees from vertical), `$dniExtra` (W/m²) | `Components` with ghi, dni and dhi in the input irradiance unit; at zenith at least 87 degrees dni is zero and dhi equals ghi | `erbs`, `erbsF32` (single precision), `erbsPropagate` (arrays, several results), `erbsMeasured` (value and standard deviation), `erbsF32Measured` (single precision, value and standard deviation) |
| `isotropicSkyDiffuse` | `$surfaceTilt` (degrees), `$dhi` (W/m²) | Sky diffuse irradiance on the panel, in the input irradiance unit | `isotropicSkyDiffuse`, `isotropicSkyDiffuseF32` (single precision), `isotropicSkyDiffusePropagate` (arrays, several results), `isotropicSkyDiffuseMeasured` (value and standard deviation), `isotropicSkyDiffuseF32Measured` (single precision, value and standard deviation) |
| `groundDiffuse` | `$surfaceTilt` (degrees), `$ghi` (W/m²), `$albedo` (dimensionless) | Ground-reflected irradiance on the panel, in the input irradiance unit | `groundDiffuse`, `groundDiffuseF32` (single precision), `groundDiffusePropagate` (arrays, several results), `groundDiffuseMeasured` (value and standard deviation), `groundDiffuseF32Measured` (single precision, value and standard deviation) |
| `beamComponent` | `$surfaceTilt` (degrees), `$surfaceAzimuth` (degrees eastward from north), `$solarZenith` (degrees from vertical), `$solarAzimuth` (degrees eastward from north), `$dni` (W/m²) | Beam irradiance on the panel, in the input irradiance unit; zero for light from behind | `beamComponent`, `beamComponentF32` (single precision), `beamComponentPropagate` (arrays, several results), `beamComponentMeasured` (value and standard deviation), `beamComponentF32Measured` (single precision, value and standard deviation) |
| `hayDaviesSkyDiffuse` | `$surfaceTilt` (degrees), `$surfaceAzimuth` (degrees eastward from north), `$solarZenith` (degrees from vertical), `$solarAzimuth` (degrees eastward from north), `$dni` (W/m²), `$dhi` (W/m²), `$dniExtra` (W/m²) | Sky diffuse irradiance on the panel, in the input irradiance unit | `hayDaviesSkyDiffuse`, `hayDaviesSkyDiffuseF32` (single precision), `hayDaviesSkyDiffusePropagate` (arrays, several results), `hayDaviesSkyDiffuseMeasured` (value and standard deviation), `hayDaviesSkyDiffuseF32Measured` (single precision, value and standard deviation) |
| `ashraeIam` | `$aoi` (degrees from the surface normal), `$b0` (dimensionless) | IAM, dimensionless; zero at AOI at least 90 degrees | `ashraeIam`, `ashraeIamF32` (single precision), `ashraeIamPropagate` (arrays, several results), `ashraeIamMeasured` (value and standard deviation), `ashraeIamF32Measured` (single precision, value and standard deviation) |
| `martinRuizIam` | `$aoi` (degrees from the surface normal), `$aR` (dimensionless) | IAM, dimensionless; zero at AOI at least 90 degrees | `martinRuizIam`, `martinRuizIamF32` (single precision), `martinRuizIamPropagate` (arrays, several results), `martinRuizIamMeasured` (value and standard deviation), `martinRuizIamF32Measured` (single precision, value and standard deviation) |
| `physicalIam` | `$aoi` (degrees from the surface normal), `$n` (dimensionless), `$extinction` (1/m), `$thickness` (m) | IAM, dimensionless; zero at AOI at least 90 degrees | `physicalIam`, `physicalIamF32` (single precision), `physicalIamPropagate` (arrays, several results), `physicalIamMeasured` (value and standard deviation), `physicalIamF32Measured` (single precision, value and standard deviation) |
| `sandiaModuleTemperature` | `$poaGlobal` (W/m²), `$tempAir` (°C), `$windSpeed` (m/s), `$a` (logarithmic fit coefficient), `$b` (s/m) | Temperature in °C. | `sandiaModuleTemperature`, `sandiaModuleTemperatureF32` (single precision), `sandiaModuleTemperaturePropagate` (arrays, several results), `sandiaModuleTemperatureMeasured` (value and standard deviation), `sandiaModuleTemperatureF32Measured` (single precision, value and standard deviation) |
| `sandiaCellTemperature` | `$poaGlobal` (W/m²), `$tempAir` (°C), `$windSpeed` (m/s), `$a` (logarithmic fit coefficient), `$b` (s/m), `$deltaT` (°C) | Temperature in °C. | `sandiaCellTemperature`, `sandiaCellTemperatureF32` (single precision), `sandiaCellTemperaturePropagate` (arrays, several results), `sandiaCellTemperatureMeasured` (value and standard deviation), `sandiaCellTemperatureF32Measured` (single precision, value and standard deviation) |
| `faimanTemperature` | `$poaGlobal` (W/m²), `$tempAir` (°C), `$windSpeed` (m/s), `$u0` (W/(m²·K)), `$u1` (W/(m²·K) per m/s) | Temperature in °C. | `faimanTemperature`, `faimanTemperatureF32` (single precision), `faimanTemperaturePropagate` (arrays, several results), `faimanTemperatureMeasured` (value and standard deviation), `faimanTemperatureF32Measured` (single precision, value and standard deviation) |
| `pvsystTemperature` | `$poaGlobal` (W/m²), `$tempAir` (°C), `$windSpeed` (m/s), `$uC` (W/(m²·K)), `$uV` (W/(m²·K) per m/s), `$moduleEfficiency` (dimensionless), `$alphaAbsorption` (dimensionless) | Temperature in °C. | `pvsystTemperature`, `pvsystTemperatureF32` (single precision), `pvsystTemperaturePropagate` (arrays, several results), `pvsystTemperatureMeasured` (value and standard deviation), `pvsystTemperatureF32Measured` (single precision, value and standard deviation) |
| `deltaT` | `$year` (decimal year, for example 2024.5 for mid-year (year + (month - 0.5) / 12)) | seconds, TT minus UT. Values for years after the present are predictions, not measurements | `deltaT`, `deltaTF32` (single precision), `deltaTPropagate` (arrays, several results), `deltaTMeasured` (value and standard deviation), `deltaTF32Measured` (single precision, value and standard deviation) |
| `desotoParameters` | `$s` (W/m²), `$tCell` (°C), `$alphaSc` (A/K), `$aRef` (V), `$ilRef` (A), `$i0Ref` (A), `$rshRef` (ohm), `$rs` (ohm), `$egRef` (eV), `$degDt` (1/K) | A record with `il` (A), `i0` (A), `a` (V), `rs` (ohm) and `rsh` (ohm; infinite at zero irradiance) | `desotoParameters`, `desotoParametersF32` (single precision) |
| `currentAtVoltage` | `$v` (V), `$il` (A), `$i0` (A), `$a` (V), `$rs` (ohm), `$rsh` (ohm) | Current in A. | `currentAtVoltage`, `currentAtVoltageF32` (single precision) |
| `voltageAtCurrent` | `$i` (A), `$il` (A), `$i0` (A), `$a` (V), `$rs` (ohm), `$rsh` (ohm) | Voltage in V. | `voltageAtCurrent`, `voltageAtCurrentF32` (single precision) |
| `openCircuitVoltage` | `$il` (A), `$i0` (A), `$a` (V), `$rs` (ohm), `$rsh` (ohm) | Voltage in V. | `openCircuitVoltage`, `openCircuitVoltageF32` (single precision) |
| `shortCircuitCurrent` | `$il` (A), `$i0` (A), `$a` (V), `$rs` (ohm), `$rsh` (ohm) | Current in A. | `shortCircuitCurrent`, `shortCircuitCurrentF32` (single precision) |
| `maxPowerPoint` | `$il` (A), `$i0` (A), `$a` (V), `$rs` (ohm), `$rsh` (ohm) | A record with `v_mp` (V), `i_mp` (A), `p_mp` (W), `i_sc` (A), `v_oc` (V) and `fill_factor` (`p_mp / (i_sc v_oc)`, 0 if that product is 0) | `maxPowerPoint`, `maxPowerPointF32` (single precision) |
| `errorKind` | none | see the section of the function | `errorKind` |
| `errorKindName` | none | see the section of the function | `errorKindName` |
| `version` | none | see the section of the function | `version` |
| `rossTemperature` | `$poaGlobal` (W/m²), `$tempAir` (°C), `$noct` (°C) | Temperature in °C. | `rossTemperature`, `rossTemperatureF32` (single precision), `rossTemperaturePropagate` (arrays, several results), `rossTemperatureMeasured` (value and standard deviation), `rossTemperatureF32Measured` (single precision, value and standard deviation) |
| `noctSimpleTemperature` | `$poaGlobal` (W/m²), `$tempAir` (°C), `$noct` (°C), `$moduleEfficiency` (dimensionless), `$transmittanceAbsorptance` (dimensionless) | Temperature in °C. | `noctSimpleTemperature`, `noctSimpleTemperatureF32` (single precision), `noctSimpleTemperaturePropagate` (arrays, several results), `noctSimpleTemperatureMeasured` (value and standard deviation), `noctSimpleTemperatureF32Measured` (single precision, value and standard deviation) |
| `genericLinearTemperature` | `$poaGlobal` (W/m²), `$tempAir` (°C), `$windSpeed` (m/s), `$uConst` (W/(m²·K)), `$duWind` (W/(m²·K) per m/s), `$moduleEfficiency` (dimensionless), `$absorptance` (dimensionless) | Temperature in °C. | `genericLinearTemperature`, `genericLinearTemperatureF32` (single precision), `genericLinearTemperaturePropagate` (arrays, several results), `genericLinearTemperatureMeasured` (value and standard deviation), `genericLinearTemperatureF32Measured` (single precision, value and standard deviation) |
| `bolandDiffuseFraction` | `$clearnessIndex` (dimensionless), `$a` (dimensionless), `$b` (dimensionless) | Diffuse fraction, dimensionless | `bolandDiffuseFraction`, `bolandDiffuseFractionF32` (single precision), `bolandDiffuseFractionPropagate` (arrays, several results), `bolandDiffuseFractionMeasured` (value and standard deviation), `bolandDiffuseFractionF32Measured` (single precision, value and standard deviation) |
| `boland` | `$ghi` (W/m²), `$zenith` (degrees from vertical), `$dniExtra` (W/m²), `$a` (dimensionless), `$b` (dimensionless) | `Components` with ghi, dni and dhi in the input irradiance unit; at zenith at least 87 degrees dni is zero and dhi equals ghi | `boland`, `bolandF32` (single precision), `bolandPropagate` (arrays, several results), `bolandMeasured` (value and standard deviation), `bolandF32Measured` (single precision, value and standard deviation) |
| `orgillHollandsDiffuseFraction` | `$clearnessIndex` (dimensionless) | Diffuse fraction, dimensionless | `orgillHollandsDiffuseFraction`, `orgillHollandsDiffuseFractionF32` (single precision), `orgillHollandsDiffuseFractionPropagate` (arrays, several results), `orgillHollandsDiffuseFractionMeasured` (value and standard deviation), `orgillHollandsDiffuseFractionF32Measured` (single precision, value and standard deviation) |
| `orgillHollands` | `$ghi` (W/m²), `$zenith` (degrees from vertical), `$dniExtra` (W/m²) | `Components` with ghi, dni and dhi in the input irradiance unit; at zenith at least 87 degrees dni is zero and dhi equals ghi | `orgillHollands`, `orgillHollandsF32` (single precision), `orgillHollandsPropagate` (arrays, several results), `orgillHollandsMeasured` (value and standard deviation), `orgillHollandsF32Measured` (single precision, value and standard deviation) |
| `closureDni` | `$ghi` (W/m²), `$dhi` (W/m²), `$zenith` (degrees from vertical) | DNI in the input irradiance unit | `closureDni`, `closureDniF32` (single precision), `closureDniPropagate` (arrays, several results), `closureDniMeasured` (value and standard deviation), `closureDniF32Measured` (single precision, value and standard deviation) |
| `closureGhi` | `$dni` (W/m²), `$dhi` (W/m²), `$zenith` (degrees from vertical) | GHI in the input irradiance unit | `closureGhi`, `closureGhiF32` (single precision), `closureGhiPropagate` (arrays, several results), `closureGhiMeasured` (value and standard deviation), `closureGhiF32Measured` (single precision, value and standard deviation) |
| `closureDhi` | `$ghi` (W/m²), `$dni` (W/m²), `$zenith` (degrees from vertical) | DHI in the input irradiance unit | `closureDhi`, `closureDhiF32` (single precision), `closureDhiPropagate` (arrays, several results), `closureDhiMeasured` (value and standard deviation), `closureDhiF32Measured` (single precision, value and standard deviation) |
| `clearskyIndex` | `$ghi` (W/m²), `$clearskyGhi` (W/m²), `$maxIndex` (dimensionless) | Dimensionless ratio capped at max_index; zero if clearsky_ghi is zero | `clearskyIndex`, `clearskyIndexF32` (single precision), `clearskyIndexPropagate` (arrays, several results), `clearskyIndexMeasured` (value and standard deviation), `clearskyIndexF32Measured` (single precision, value and standard deviation) |
| `trackerIdealRotation` | `$solarZenith` (degrees from vertical), `$solarAzimuth` (degrees eastward from north), `$axisTilt` (degrees), `$axisAzimuth` (degrees eastward from north) | Rotation in degrees; positive is clockwise when looking along the axis azimuth | `trackerIdealRotation`, `trackerIdealRotationF32` (single precision), `trackerIdealRotationPropagate` (arrays, several results), `trackerIdealRotationMeasured` (value and standard deviation), `trackerIdealRotationF32Measured` (single precision, value and standard deviation) |
| `profileAngle` | `$solarZenith` (degrees from vertical), `$solarAzimuth` (degrees eastward from north), `$surfaceAzimuth` (degrees eastward from north) | Profile angle in degrees | `profileAngle`, `profileAngleF32` (single precision), `profileAnglePropagate` (arrays, several results), `profileAngleMeasured` (value and standard deviation), `profileAngleF32Measured` (single precision, value and standard deviation) |
| `maskingAngle` | `$surfaceTilt` (degrees), `$gcr` (dimensionless), `$slantHeight` (dimensionless) | Masking angle in degrees | `maskingAngle`, `maskingAngleF32` (single precision), `maskingAnglePropagate` (arrays, several results), `maskingAngleMeasured` (value and standard deviation), `maskingAngleF32Measured` (single precision, value and standard deviation) |
| `rowShadedFraction` | `$profileAngle` (degrees), `$surfaceTilt` (degrees), `$gcr` (dimensionless) | Shaded fraction, dimensionless, [0, 1]. | `rowShadedFraction`, `rowShadedFractionF32` (single precision), `rowShadedFractionPropagate` (arrays, several results), `rowShadedFractionMeasured` (value and standard deviation), `rowShadedFractionF32Measured` (single precision, value and standard deviation) |
| `maskedSkyViewFactor` | `$surfaceTilt` (degrees), `$maskingAngle` (degrees) | Sky view factor, dimensionless | `maskedSkyViewFactor`, `maskedSkyViewFactorF32` (single precision), `maskedSkyViewFactorPropagate` (arrays, several results), `maskedSkyViewFactorMeasured` (value and standard deviation), `maskedSkyViewFactorF32Measured` (single precision, value and standard deviation) |
| `trackerRotation` | `$solarZenith` (degrees from vertical), `$solarAzimuth` (degrees eastward from north), `$axisTilt` (degrees), `$axisAzimuth` (degrees eastward from north), `$maxAngle` (degrees), `$gcr` (dimensionless), `$backtrack` (boolean, no unit) | Rotation in degrees, within ±max_angle | `trackerRotation`, `trackerRotationF32` (single precision), `trackerRotationPropagate` (arrays, several results), `trackerRotationMeasured` (value and standard deviation), `trackerRotationF32Measured` (single precision, value and standard deviation) |
| `trackerSurface` | `$rotation` (degrees), `$axisTilt` (degrees), `$axisAzimuth` (degrees eastward from north) | Pair (tilt, azimuth) in degrees; azimuth [0, 360) | `trackerSurface`, `trackerSurfaceF32` (single precision), `trackerSurfacePropagate` (arrays, several results), `trackerSurfaceMeasured` (value and standard deviation), `trackerSurfaceF32Measured` (single precision, value and standard deviation) |
| `schlickIam` | `$aoi` (degrees from the surface normal) | IAM, dimensionless; zero at AOI at least 90 degrees | `schlickIam`, `schlickIamF32` (single precision), `schlickIamPropagate` (arrays, several results), `schlickIamMeasured` (value and standard deviation), `schlickIamF32Measured` (single precision, value and standard deviation) |
| `hourAngle` | `$hoursUt` (UT hours since midnight), `$longitude` (degrees east), `$equationOfTime` (minutes) | Hour angle in degrees, [-180, 180) | `hourAngle`, `hourAngleF32` (single precision), `hourAnglePropagate` (arrays, several results), `hourAngleMeasured` (value and standard deviation), `hourAngleF32Measured` (single precision, value and standard deviation) |
| `sunsetHourAngle` | `$latitude` (degrees north), `$declination` (degrees) | Sunset hour angle in degrees; 180 for polar day and 0 for polar night | `sunsetHourAngle`, `sunsetHourAngleF32` (single precision), `sunsetHourAnglePropagate` (arrays, several results), `sunsetHourAngleMeasured` (value and standard deviation), `sunsetHourAngleF32Measured` (single precision, value and standard deviation) |
| `dailyExtraterrestrialHorizontal` | `$latitude` (degrees north), `$declination` (degrees), `$dniExtra` (W/m²) | Daily horizontal irradiation in Wh/m². | `dailyExtraterrestrialHorizontal`, `dailyExtraterrestrialHorizontalF32` (single precision), `dailyExtraterrestrialHorizontalPropagate` (arrays, several results), `dailyExtraterrestrialHorizontalMeasured` (value and standard deviation), `dailyExtraterrestrialHorizontalF32Measured` (single precision, value and standard deviation) |
| `reindlSkyDiffuse` | `$surfaceTilt` (degrees), `$surfaceAzimuth` (degrees eastward from north), `$solarZenith` (degrees from vertical), `$solarAzimuth` (degrees eastward from north), `$dni` (W/m²), `$ghi` (W/m²), `$dhi` (W/m²), `$dniExtra` (W/m²) | Sky diffuse irradiance on the panel, in the input irradiance unit | `reindlSkyDiffuse`, `reindlSkyDiffuseF32` (single precision), `reindlSkyDiffusePropagate` (arrays, several results), `reindlSkyDiffuseMeasured` (value and standard deviation), `reindlSkyDiffuseF32Measured` (single precision, value and standard deviation) |
| `perezSkyDiffuse` | `$surfaceTilt` (degrees), `$surfaceAzimuth` (degrees eastward from north), `$solarZenith` (degrees from vertical), `$solarAzimuth` (degrees eastward from north), `$dni` (W/m²), `$dhi` (W/m²), `$dniExtra` (W/m²), `$airmassAbsolute` (no unit) | Sky diffuse irradiance on the panel, in W/m². | `perezSkyDiffuse`, `perezSkyDiffuseF32` (single precision), `perezSkyDiffusePropagate` (arrays, several results), `perezSkyDiffuseMeasured` (value and standard deviation), `perezSkyDiffuseF32Measured` (single precision, value and standard deviation) |
| `perezComponents` | `$surfaceTilt` (degrees), `$surfaceAzimuth` (degrees eastward from north), `$solarZenith` (degrees from vertical), `$solarAzimuth` (degrees eastward from north), `$dni` (W/m²), `$dhi` (W/m²), `$dniExtra` (W/m²), `$airmassAbsolute` (no unit) | The isotropic, circumsolar and horizon parts, in W/m². | `perezComponents`, `perezComponentsF32` (single precision), `perezComponentsPropagate` (arrays, several results), `perezComponentsMeasured` (value and standard deviation) |
| `klucherSkyDiffuse` | `$surfaceTilt` (degrees), `$surfaceAzimuth` (degrees eastward from north), `$solarZenith` (degrees from vertical), `$solarAzimuth` (degrees eastward from north), `$ghi` (W/m²), `$dhi` (W/m²) | Sky diffuse irradiance on the panel, in the input irradiance unit | `klucherSkyDiffuse`, `klucherSkyDiffuseF32` (single precision), `klucherSkyDiffusePropagate` (arrays, several results), `klucherSkyDiffuseMeasured` (value and standard deviation), `klucherSkyDiffuseF32Measured` (single precision, value and standard deviation) |
| `kingSkyDiffuse` | `$surfaceTilt` (degrees), `$solarZenith` (degrees from vertical), `$ghi` (W/m²), `$dhi` (W/m²) | Sky diffuse irradiance on the panel, in the input irradiance unit | `kingSkyDiffuse`, `kingSkyDiffuseF32` (single precision), `kingSkyDiffusePropagate` (arrays, several results), `kingSkyDiffuseMeasured` (value and standard deviation), `kingSkyDiffuseF32Measured` (single precision, value and standard deviation) |
| `sunRiseTransitSet` | `$jd0hUt` (UT days), `$deltaT` (seconds), `$site` (`Site`, the observer location and air conditions:) | `SunTimes`: sunrise, transit and sunset as UT day fractions relative to the supplied midnight; corrections may move events outside [0, 1), and events can cross midnight | `sunRiseTransitSet`, `sunRiseTransitSetPropagate` (arrays, several results), `sunRiseTransitSetMeasured` (value and standard deviation) |
| `analyticSunPosition` | `$latitude` (degrees north), `$declination` (degrees), `$hourAngle` (degrees) | Pair (zenith, azimuth) in degrees; azimuth [0, 360), using the SPA direction convention at straight up or straight down | `analyticSunPosition`, `analyticSunPositionF32` (single precision), `analyticSunPositionPropagate` (arrays, several results), `analyticSunPositionMeasured` (value and standard deviation), `analyticSunPositionF32Measured` (single precision, value and standard deviation) |
| `sapmIam` | `$aoi` (degrees from the surface normal), `$b` (six coefficients, all finite) | IAM, dimensionless; zero at AOI at least 90 degrees | `sapmIam`, `sapmIamF32` (single precision) |
| `tableIam` | `$aoi` (degrees from the surface normal), `$angles` (degrees), `$values` (dimensionless) | IAM, dimensionless; uses the first or last value outside the table angle span, including beyond 90 degrees | `tableIam`, `tableIamF32` (single precision) |
| `noteText` | none | see the section of the function | `noteText` |

## Bulk and batch calls

| Method | C function |
| --- | --- |
| `Bulk::functionId` | `rm_solar_bulk_function_id` |
| `Bulk::call` | `rm_solar_bulk_call` |
| `Bulk::callF32` | `rm_solar_bulk_call_f32` |
| `Bulk::callStats` | `rm_solar_bulk_call_stats` |
| `Bulk::callStatsF32` | `rm_solar_bulk_call_stats_f32` |
| `Bulk::statsMerge` | `rm_solar_bulk_stats_merge` |

## Functions

### julianDay

**In plain words:** Turns a calendar date into a continuous day count. Use it to supply a time to a Sun position calculation.

Calls:

```php
Solar::julianDay(int $year, int $month, float $day): float
```

### unixToJulianDay

**In plain words:** Turns a computer time stamp into a continuous day count. Use it when your time is in seconds since 1970.

Calls:

```php
Solar::unixToJulianDay(float $seconds): float
Solar::unixToJulianDayPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
Solar::unixToJulianDayMeasured(Measured $seconds): MeasuredOut
```

### spaGeocentric

**In plain words:** Finds the Sun position as seen from the centre of Earth. Calculate it once when several sites need the position at the same time.

Calls:

```php
Solar::spaGeocentric(float $jd, float $deltaT): Geocentric
Solar::spaGeocentricPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
Solar::spaGeocentricMeasured(Measured $jd, Measured $deltaT): GeocentricMeasuredOut
```

### spaTopocentric

**In plain words:** Finds where the Sun appears in the sky at your site. Use it after you calculate the position from the centre of Earth.

Calls:

```php
Solar::spaTopocentric(Geocentric $geocentric, Site $site): Topocentric
Solar::spaTopocentricPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
Solar::spaTopocentricMeasured(GeocentricMeasured $geocentric, SiteMeasured $site): TopocentricMeasuredOut
```

### solarPosition

**In plain words:** Finds where the Sun appears in the sky at a place and time. Use it to choose the direction of a panel.

Calls:

```php
Solar::solarPosition(float $jd, float $deltaT, Site $site): Topocentric
Solar::solarPositionPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
Solar::solarPositionMeasured(Measured $jd, Measured $deltaT, SiteMeasured $site): TopocentricMeasuredOut
```

### panelEnergyDay

**In plain words:** Gives the clear-sky energy that one panel receives in one day, in one record. Use it when you want the answer for a whole task and not the small functions one by one.

Calls:

```php
Solar::panelEnergyDay(int $year, int $month, int $day, float $utcOffsetHours, Site $site, Panel $panel, ClearSky $sky, int $steps): PanelEnergyDayRecord
```

### cosAngleOfIncidence

**In plain words:** Tells you how directly sunlight strikes a surface. Use it to compare panel directions.

Calls:

```php
Solar::cosAngleOfIncidence(float $surfaceTilt, float $surfaceAzimuth, float $solarZenith, float $solarAzimuth): float
Solar::cosAngleOfIncidenceF32(float $surfaceTilt, float $surfaceAzimuth, float $solarZenith, float $solarAzimuth): float
Solar::cosAngleOfIncidencePropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
Solar::cosAngleOfIncidenceMeasured(Measured $surfaceTilt, Measured $surfaceAzimuth, Measured $solarZenith, Measured $solarAzimuth): MeasuredOut
Solar::cosAngleOfIncidenceF32Measured(Measured $surfaceTilt, Measured $surfaceAzimuth, Measured $solarZenith, Measured $solarAzimuth): MeasuredOut
```

### relativeAirMass

**In plain words:** Estimates how much air sunlight passes through. Use it to estimate how strongly the air weakens sunlight.

Calls:

```php
Solar::relativeAirMass(float $zenith): float
Solar::relativeAirMassF32(float $zenith): float
Solar::relativeAirMassPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
Solar::relativeAirMassMeasured(Measured $zenith): MeasuredOut
Solar::relativeAirMassF32Measured(Measured $zenith): MeasuredOut
```

### absoluteAirMass

**In plain words:** Adjusts the sunlight path through air for local pressure. Use it at a site above or below sea level.

Calls:

```php
Solar::absoluteAirMass(float $relativeAirMass, float $pressure): float
Solar::absoluteAirMassF32(float $relativeAirMass, float $pressure): float
Solar::absoluteAirMassPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
Solar::absoluteAirMassMeasured(Measured $relativeAirMass, Measured $pressure): MeasuredOut
Solar::absoluteAirMassF32Measured(Measured $relativeAirMass, Measured $pressure): MeasuredOut
```

### extraterrestrialIrradiance

**In plain words:** Estimates sunlight power outside the air around Earth for a day of the year. Use it as the starting light level for a sunlight model.

Calls:

```php
Solar::extraterrestrialIrradiance(float $dayOfYear, float $solarConstant): float
Solar::extraterrestrialIrradianceF32(float $dayOfYear, float $solarConstant): float
Solar::extraterrestrialIrradiancePropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
Solar::extraterrestrialIrradianceMeasured(Measured $dayOfYear, Measured $solarConstant): MeasuredOut
Solar::extraterrestrialIrradianceF32Measured(Measured $dayOfYear, Measured $solarConstant): MeasuredOut
```

### haurwitzGhi

**In plain words:** Estimates sunlight on level ground when the sky is clear. Use it when only the Sun height is available.

Calls:

```php
Solar::haurwitzGhi(float $zenith): float
Solar::haurwitzGhiF32(float $zenith): float
Solar::haurwitzGhiPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
Solar::haurwitzGhiMeasured(Measured $zenith): MeasuredOut
Solar::haurwitzGhiF32Measured(Measured $zenith): MeasuredOut
```

### ineichenPerez

**In plain words:** Estimates direct and scattered sunlight under a clear sky. Use it when you know the site height and air clarity.

Calls:

```php
Solar::ineichenPerez(float $zenith, float $airMass, float $linkeTurbidity, float $altitude, float $dniExtra): Components
Solar::ineichenPerezF32(float $zenith, float $airMass, float $linkeTurbidity, float $altitude, float $dniExtra): Components
Solar::ineichenPerezPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
Solar::ineichenPerezMeasured(Measured $zenith, Measured $airMass, Measured $linkeTurbidity, Measured $altitude, Measured $dniExtra): ComponentsMeasuredOut
Solar::ineichenPerezF32Measured(Measured $zenith, Measured $airMass, Measured $linkeTurbidity, Measured $altitude, Measured $dniExtra): ComponentsMeasuredOut
```

### clearnessIndex

**In plain words:** Compares sunlight on level ground with sunlight before it enters the air. Use it to estimate the share of scattered light.

Calls:

```php
Solar::clearnessIndex(float $ghi, float $zenith, float $dniExtra): float
Solar::clearnessIndexF32(float $ghi, float $zenith, float $dniExtra): float
Solar::clearnessIndexPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
Solar::clearnessIndexMeasured(Measured $ghi, Measured $zenith, Measured $dniExtra): MeasuredOut
Solar::clearnessIndexF32Measured(Measured $ghi, Measured $zenith, Measured $dniExtra): MeasuredOut
```

### airmassKasten1966

**In plain words:** Estimates how much air the sunlight crosses compared with a Sun straight overhead. Use it as the air mass input of the DISC model.

Calls:

```php
Solar::airmassKasten1966(float $zenith): float
Solar::airmassKasten1966F32(float $zenith): float
Solar::airmassKasten1966Propagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
Solar::airmassKasten1966Measured(Measured $zenith): MeasuredOut
Solar::airmassKasten1966F32Measured(Measured $zenith): MeasuredOut
```

### discKn

**In plain words:** Gives the share of outside-air direct sunlight that reaches the ground in the DISC model. Use it when you already have the clearness index and the air mass.

Calls:

```php
Solar::discKn(float $kt, float $airmass): float
Solar::discKnF32(float $kt, float $airmass): float
```

### disc

**In plain words:** Splits measured sunlight on level ground into its direct beam part with the DISC model. Use it with hourly data when you want direct normal irradiance.

Calls:

```php
Solar::disc(float $ghi, float $zenith, float $i0Normal, float $airmassAbsolute): float
Solar::discF32(float $ghi, float $zenith, float $i0Normal, float $airmassAbsolute): float
```

### erbsDiffuseFraction

**In plain words:** Estimates the share of sunlight that comes from the sky rather than straight from the Sun. Use it with an existing clearness index and the Erbs model.

Calls:

```php
Solar::erbsDiffuseFraction(float $clearnessIndex): float
Solar::erbsDiffuseFractionF32(float $clearnessIndex): float
Solar::erbsDiffuseFractionPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
Solar::erbsDiffuseFractionMeasured(Measured $clearnessIndex): MeasuredOut
Solar::erbsDiffuseFractionF32Measured(Measured $clearnessIndex): MeasuredOut
```

### erbs

**In plain words:** Splits measured sunlight on level ground into direct and scattered parts. Use it when you have total sunlight but need both parts with the Erbs model.

Calls:

```php
Solar::erbs(float $ghi, float $zenith, float $dniExtra): Components
Solar::erbsF32(float $ghi, float $zenith, float $dniExtra): Components
Solar::erbsPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
Solar::erbsMeasured(Measured $ghi, Measured $zenith, Measured $dniExtra): ComponentsMeasuredOut
Solar::erbsF32Measured(Measured $ghi, Measured $zenith, Measured $dniExtra): ComponentsMeasuredOut
```

### isotropicSkyDiffuse

**In plain words:** Estimates scattered sky light on a sloped panel. Use it when you assume the sky is equally bright in every direction.

Calls:

```php
Solar::isotropicSkyDiffuse(float $surfaceTilt, float $dhi): float
Solar::isotropicSkyDiffuseF32(float $surfaceTilt, float $dhi): float
Solar::isotropicSkyDiffusePropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
Solar::isotropicSkyDiffuseMeasured(Measured $surfaceTilt, Measured $dhi): MeasuredOut
Solar::isotropicSkyDiffuseF32Measured(Measured $surfaceTilt, Measured $dhi): MeasuredOut
```

### groundDiffuse

**In plain words:** Estimates light that reflects from the ground onto a panel. Add it to the direct and sky light on the panel.

Calls:

```php
Solar::groundDiffuse(float $surfaceTilt, float $ghi, float $albedo): float
Solar::groundDiffuseF32(float $surfaceTilt, float $ghi, float $albedo): float
Solar::groundDiffusePropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
Solar::groundDiffuseMeasured(Measured $surfaceTilt, Measured $ghi, Measured $albedo): MeasuredOut
Solar::groundDiffuseF32Measured(Measured $surfaceTilt, Measured $ghi, Measured $albedo): MeasuredOut
```

### beamComponent

**In plain words:** Finds direct sunlight power on a panel with a given slope and direction. Use it to account for light that strikes at an angle.

Calls:

```php
Solar::beamComponent(float $surfaceTilt, float $surfaceAzimuth, float $solarZenith, float $solarAzimuth, float $dni): float
Solar::beamComponentF32(float $surfaceTilt, float $surfaceAzimuth, float $solarZenith, float $solarAzimuth, float $dni): float
Solar::beamComponentPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
Solar::beamComponentMeasured(Measured $surfaceTilt, Measured $surfaceAzimuth, Measured $solarZenith, Measured $solarAzimuth, Measured $dni): MeasuredOut
Solar::beamComponentF32Measured(Measured $surfaceTilt, Measured $surfaceAzimuth, Measured $solarZenith, Measured $solarAzimuth, Measured $dni): MeasuredOut
```

### hayDaviesSkyDiffuse

**In plain words:** Estimates scattered sky light on a sloped panel with extra brightness around the Sun. Use it as the Hay and Davies alternative to a uniformly bright sky.

Calls:

```php
Solar::hayDaviesSkyDiffuse(float $surfaceTilt, float $surfaceAzimuth, float $solarZenith, float $solarAzimuth, float $dni, float $dhi, float $dniExtra): float
Solar::hayDaviesSkyDiffuseF32(float $surfaceTilt, float $surfaceAzimuth, float $solarZenith, float $solarAzimuth, float $dni, float $dhi, float $dniExtra): float
Solar::hayDaviesSkyDiffusePropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
Solar::hayDaviesSkyDiffuseMeasured(Measured $surfaceTilt, Measured $surfaceAzimuth, Measured $solarZenith, Measured $solarAzimuth, Measured $dni, Measured $dhi, Measured $dniExtra): MeasuredOut
Solar::hayDaviesSkyDiffuseF32Measured(Measured $surfaceTilt, Measured $surfaceAzimuth, Measured $solarZenith, Measured $solarAzimuth, Measured $dni, Measured $dhi, Measured $dniExtra): MeasuredOut
```

### ashraeIam

**In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the ASHRAE model to adjust direct light for this loss.

Calls:

```php
Solar::ashraeIam(float $aoi, float $b0): float
Solar::ashraeIamF32(float $aoi, float $b0): float
Solar::ashraeIamPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
Solar::ashraeIamMeasured(Measured $aoi, Measured $b0): MeasuredOut
Solar::ashraeIamF32Measured(Measured $aoi, Measured $b0): MeasuredOut
```

### martinRuizIam

**In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the Martin and Ruiz model to adjust direct light for this loss.

Calls:

```php
Solar::martinRuizIam(float $aoi, float $aR): float
Solar::martinRuizIamF32(float $aoi, float $aR): float
Solar::martinRuizIamPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
Solar::martinRuizIamMeasured(Measured $aoi, Measured $aR): MeasuredOut
Solar::martinRuizIamF32Measured(Measured $aoi, Measured $aR): MeasuredOut
```

### physicalIam

**In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the physical glass model to adjust direct light for this loss.

Calls:

```php
Solar::physicalIam(float $aoi, float $n, float $extinction, float $thickness): float
Solar::physicalIamF32(float $aoi, float $n, float $extinction, float $thickness): float
Solar::physicalIamPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
Solar::physicalIamMeasured(Measured $aoi, Measured $n, Measured $extinction, Measured $thickness): MeasuredOut
Solar::physicalIamF32Measured(Measured $aoi, Measured $n, Measured $extinction, Measured $thickness): MeasuredOut
```

### sandiaModuleTemperature

**In plain words:** Estimates how hot the panel back will get in sunlight. Use it to account for sunlight heating and wind cooling.

Calls:

```php
Solar::sandiaModuleTemperature(float $poaGlobal, float $tempAir, float $windSpeed, float $a, float $b): float
Solar::sandiaModuleTemperatureF32(float $poaGlobal, float $tempAir, float $windSpeed, float $a, float $b): float
Solar::sandiaModuleTemperaturePropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
Solar::sandiaModuleTemperatureMeasured(Measured $poaGlobal, Measured $tempAir, Measured $windSpeed, Measured $a, Measured $b): MeasuredOut
Solar::sandiaModuleTemperatureF32Measured(Measured $poaGlobal, Measured $tempAir, Measured $windSpeed, Measured $a, Measured $b): MeasuredOut
```

### sandiaCellTemperature

**In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating and wind cooling.

Calls:

```php
Solar::sandiaCellTemperature(float $poaGlobal, float $tempAir, float $windSpeed, float $a, float $b, float $deltaT): float
Solar::sandiaCellTemperatureF32(float $poaGlobal, float $tempAir, float $windSpeed, float $a, float $b, float $deltaT): float
Solar::sandiaCellTemperaturePropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
Solar::sandiaCellTemperatureMeasured(Measured $poaGlobal, Measured $tempAir, Measured $windSpeed, Measured $a, Measured $b, Measured $deltaT): MeasuredOut
Solar::sandiaCellTemperatureF32Measured(Measured $poaGlobal, Measured $tempAir, Measured $windSpeed, Measured $a, Measured $b, Measured $deltaT): MeasuredOut
```

### faimanTemperature

**In plain words:** Estimates how hot the panel will get in sunlight. Use it to account for sunlight heating and wind cooling.

Calls:

```php
Solar::faimanTemperature(float $poaGlobal, float $tempAir, float $windSpeed, float $u0, float $u1): float
Solar::faimanTemperatureF32(float $poaGlobal, float $tempAir, float $windSpeed, float $u0, float $u1): float
Solar::faimanTemperaturePropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
Solar::faimanTemperatureMeasured(Measured $poaGlobal, Measured $tempAir, Measured $windSpeed, Measured $u0, Measured $u1): MeasuredOut
Solar::faimanTemperatureF32Measured(Measured $poaGlobal, Measured $tempAir, Measured $windSpeed, Measured $u0, Measured $u1): MeasuredOut
```

### pvsystTemperature

**In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating and wind cooling.

Calls:

```php
Solar::pvsystTemperature(float $poaGlobal, float $tempAir, float $windSpeed, float $uC, float $uV, float $moduleEfficiency, float $alphaAbsorption): float
Solar::pvsystTemperatureF32(float $poaGlobal, float $tempAir, float $windSpeed, float $uC, float $uV, float $moduleEfficiency, float $alphaAbsorption): float
Solar::pvsystTemperaturePropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
Solar::pvsystTemperatureMeasured(Measured $poaGlobal, Measured $tempAir, Measured $windSpeed, Measured $uC, Measured $uV, Measured $moduleEfficiency, Measured $alphaAbsorption): MeasuredOut
Solar::pvsystTemperatureF32Measured(Measured $poaGlobal, Measured $tempAir, Measured $windSpeed, Measured $uC, Measured $uV, Measured $moduleEfficiency, Measured $alphaAbsorption): MeasuredOut
```

### deltaT

**In plain words:** Gives the difference between terrestrial time and universal time, in seconds, for a decimal year. Pass the result as `delta_t` to the Sun position functions.

Calls:

```php
Solar::deltaT(float $year): float
Solar::deltaTF32(float $year): float
Solar::deltaTPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
Solar::deltaTMeasured(Measured $year): MeasuredOut
Solar::deltaTF32Measured(Measured $year): MeasuredOut
```

### desotoParameters

**In plain words:** Calculates the five circuit values of a solar module at the sunlight and cell temperature you give.

Calls:

```php
Solar::desotoParameters(float $s, float $tCell, float $alphaSc, float $aRef, float $ilRef, float $i0Ref, float $rshRef, float $rs, float $egRef, float $degDt): Desoto
Solar::desotoParametersF32(float $s, float $tCell, float $alphaSc, float $aRef, float $ilRef, float $i0Ref, float $rshRef, float $rs, float $egRef, float $degDt): Desoto
```

### currentAtVoltage

**In plain words:** Calculates the current a solar module gives at a terminal voltage.

Calls:

```php
Solar::currentAtVoltage(float $v, float $il, float $i0, float $a, float $rs, float $rsh): float
Solar::currentAtVoltageF32(float $v, float $il, float $i0, float $a, float $rs, float $rsh): float
```

### voltageAtCurrent

**In plain words:** Calculates the voltage a solar module gives at a current.

Calls:

```php
Solar::voltageAtCurrent(float $i, float $il, float $i0, float $a, float $rs, float $rsh): float
Solar::voltageAtCurrentF32(float $i, float $il, float $i0, float $a, float $rs, float $rsh): float
```

### openCircuitVoltage

**In plain words:** Calculates the voltage of a solar module with no current.

Calls:

```php
Solar::openCircuitVoltage(float $il, float $i0, float $a, float $rs, float $rsh): float
Solar::openCircuitVoltageF32(float $il, float $i0, float $a, float $rs, float $rsh): float
```

### shortCircuitCurrent

**In plain words:** Calculates the current of a solar module with no voltage.

Calls:

```php
Solar::shortCircuitCurrent(float $il, float $i0, float $a, float $rs, float $rsh): float
Solar::shortCircuitCurrentF32(float $il, float $i0, float $a, float $rs, float $rsh): float
```

### maxPowerPoint

**In plain words:** Finds the voltage and current where a solar module gives the most power.

Calls:

```php
Solar::maxPowerPoint(float $il, float $i0, float $a, float $rs, float $rsh): MaxPower
Solar::maxPowerPointF32(float $il, float $i0, float $a, float $rs, float $rsh): MaxPower
```

### errorKind

Calls:

```php
Solar::errorKind(int $code): int
```

### errorKindName

Calls:

```php
Solar::errorKindName(int $code): string
```

### version

Calls:

```php
Solar::version(): string
```

### rossTemperature

**In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating with a panel temperature rating.

Calls:

```php
Solar::rossTemperature(float $poaGlobal, float $tempAir, float $noct): float
Solar::rossTemperatureF32(float $poaGlobal, float $tempAir, float $noct): float
Solar::rossTemperaturePropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
Solar::rossTemperatureMeasured(Measured $poaGlobal, Measured $tempAir, Measured $noct): MeasuredOut
Solar::rossTemperatureF32Measured(Measured $poaGlobal, Measured $tempAir, Measured $noct): MeasuredOut
```

### noctSimpleTemperature

**In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating with a panel temperature rating.

Calls:

```php
Solar::noctSimpleTemperature(float $poaGlobal, float $tempAir, float $noct, float $moduleEfficiency, float $transmittanceAbsorptance): float
Solar::noctSimpleTemperatureF32(float $poaGlobal, float $tempAir, float $noct, float $moduleEfficiency, float $transmittanceAbsorptance): float
Solar::noctSimpleTemperaturePropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
Solar::noctSimpleTemperatureMeasured(Measured $poaGlobal, Measured $tempAir, Measured $noct, Measured $moduleEfficiency, Measured $transmittanceAbsorptance): MeasuredOut
Solar::noctSimpleTemperatureF32Measured(Measured $poaGlobal, Measured $tempAir, Measured $noct, Measured $moduleEfficiency, Measured $transmittanceAbsorptance): MeasuredOut
```

### genericLinearTemperature

**In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating and wind cooling.

Calls:

```php
Solar::genericLinearTemperature(float $poaGlobal, float $tempAir, float $windSpeed, float $uConst, float $duWind, float $moduleEfficiency, float $absorptance): float
Solar::genericLinearTemperatureF32(float $poaGlobal, float $tempAir, float $windSpeed, float $uConst, float $duWind, float $moduleEfficiency, float $absorptance): float
Solar::genericLinearTemperaturePropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
Solar::genericLinearTemperatureMeasured(Measured $poaGlobal, Measured $tempAir, Measured $windSpeed, Measured $uConst, Measured $duWind, Measured $moduleEfficiency, Measured $absorptance): MeasuredOut
Solar::genericLinearTemperatureF32Measured(Measured $poaGlobal, Measured $tempAir, Measured $windSpeed, Measured $uConst, Measured $duWind, Measured $moduleEfficiency, Measured $absorptance): MeasuredOut
```

### bolandDiffuseFraction

**In plain words:** Estimates the share of sunlight that comes from the sky rather than straight from the Sun. Use it with an existing clearness index and the Boland model.

Calls:

```php
Solar::bolandDiffuseFraction(float $clearnessIndex, float $a, float $b): float
Solar::bolandDiffuseFractionF32(float $clearnessIndex, float $a, float $b): float
Solar::bolandDiffuseFractionPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
Solar::bolandDiffuseFractionMeasured(Measured $clearnessIndex, Measured $a, Measured $b): MeasuredOut
Solar::bolandDiffuseFractionF32Measured(Measured $clearnessIndex, Measured $a, Measured $b): MeasuredOut
```

### boland

**In plain words:** Splits measured sunlight on level ground into direct and scattered parts. Use it when you have total sunlight but need both parts with the Boland model.

Calls:

```php
Solar::boland(float $ghi, float $zenith, float $dniExtra, float $a, float $b): Components
Solar::bolandF32(float $ghi, float $zenith, float $dniExtra, float $a, float $b): Components
Solar::bolandPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
Solar::bolandMeasured(Measured $ghi, Measured $zenith, Measured $dniExtra, Measured $a, Measured $b): ComponentsMeasuredOut
Solar::bolandF32Measured(Measured $ghi, Measured $zenith, Measured $dniExtra, Measured $a, Measured $b): ComponentsMeasuredOut
```

### orgillHollandsDiffuseFraction

**In plain words:** Estimates the share of sunlight that comes from the sky rather than straight from the Sun. Use it with an existing clearness index and the Orgill and Hollands model.

Calls:

```php
Solar::orgillHollandsDiffuseFraction(float $clearnessIndex): float
Solar::orgillHollandsDiffuseFractionF32(float $clearnessIndex): float
Solar::orgillHollandsDiffuseFractionPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
Solar::orgillHollandsDiffuseFractionMeasured(Measured $clearnessIndex): MeasuredOut
Solar::orgillHollandsDiffuseFractionF32Measured(Measured $clearnessIndex): MeasuredOut
```

### orgillHollands

**In plain words:** Splits measured sunlight on level ground into direct and scattered parts. Use it when you have total sunlight but need both parts with the Orgill and Hollands model.

Calls:

```php
Solar::orgillHollands(float $ghi, float $zenith, float $dniExtra): Components
Solar::orgillHollandsF32(float $ghi, float $zenith, float $dniExtra): Components
Solar::orgillHollandsPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
Solar::orgillHollandsMeasured(Measured $ghi, Measured $zenith, Measured $dniExtra): ComponentsMeasuredOut
Solar::orgillHollandsF32Measured(Measured $ghi, Measured $zenith, Measured $dniExtra): ComponentsMeasuredOut
```

### closureDni

**In plain words:** Finds direct sunlight when total and scattered sunlight are known. Use it to fill a missing measurement.

Calls:

```php
Solar::closureDni(float $ghi, float $dhi, float $zenith): float
Solar::closureDniF32(float $ghi, float $dhi, float $zenith): float
Solar::closureDniPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
Solar::closureDniMeasured(Measured $ghi, Measured $dhi, Measured $zenith): MeasuredOut
Solar::closureDniF32Measured(Measured $ghi, Measured $dhi, Measured $zenith): MeasuredOut
```

### closureGhi

**In plain words:** Finds total sunlight on level ground from direct and scattered light. Use it to combine the two measured parts.

Calls:

```php
Solar::closureGhi(float $dni, float $dhi, float $zenith): float
Solar::closureGhiF32(float $dni, float $dhi, float $zenith): float
Solar::closureGhiPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
Solar::closureGhiMeasured(Measured $dni, Measured $dhi, Measured $zenith): MeasuredOut
Solar::closureGhiF32Measured(Measured $dni, Measured $dhi, Measured $zenith): MeasuredOut
```

### closureDhi

**In plain words:** Finds scattered sunlight when total and direct sunlight are known. Use it to fill a missing measurement.

Calls:

```php
Solar::closureDhi(float $ghi, float $dni, float $zenith): float
Solar::closureDhiF32(float $ghi, float $dni, float $zenith): float
Solar::closureDhiPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
Solar::closureDhiMeasured(Measured $ghi, Measured $dni, Measured $zenith): MeasuredOut
Solar::closureDhiF32Measured(Measured $ghi, Measured $dni, Measured $zenith): MeasuredOut
```

### clearskyIndex

**In plain words:** Compares measured sunlight with a clear-sky estimate. Use it to see how much clouds reduce sunlight.

Calls:

```php
Solar::clearskyIndex(float $ghi, float $clearskyGhi, float $maxIndex): float
Solar::clearskyIndexF32(float $ghi, float $clearskyGhi, float $maxIndex): float
Solar::clearskyIndexPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
Solar::clearskyIndexMeasured(Measured $ghi, Measured $clearskyGhi, Measured $maxIndex): MeasuredOut
Solar::clearskyIndexF32Measured(Measured $ghi, Measured $clearskyGhi, Measured $maxIndex): MeasuredOut
```

### trackerIdealRotation

**In plain words:** Finds the turn that points a panel toward the Sun around one axis. Use it before you apply movement limits or row shade control.

Calls:

```php
Solar::trackerIdealRotation(float $solarZenith, float $solarAzimuth, float $axisTilt, float $axisAzimuth): float
Solar::trackerIdealRotationF32(float $solarZenith, float $solarAzimuth, float $axisTilt, float $axisAzimuth): float
Solar::trackerIdealRotationPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
Solar::trackerIdealRotationMeasured(Measured $solarZenith, Measured $solarAzimuth, Measured $axisTilt, Measured $axisAzimuth): MeasuredOut
Solar::trackerIdealRotationF32Measured(Measured $solarZenith, Measured $solarAzimuth, Measured $axisTilt, Measured $axisAzimuth): MeasuredOut
```

### profileAngle

**In plain words:** Finds the Sun height in a vertical slice across a panel row. Use it to calculate shade from the row in front.

Calls:

```php
Solar::profileAngle(float $solarZenith, float $solarAzimuth, float $surfaceAzimuth): float
Solar::profileAngleF32(float $solarZenith, float $solarAzimuth, float $surfaceAzimuth): float
Solar::profileAnglePropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
Solar::profileAngleMeasured(Measured $solarZenith, Measured $solarAzimuth, Measured $surfaceAzimuth): MeasuredOut
Solar::profileAngleF32Measured(Measured $solarZenith, Measured $solarAzimuth, Measured $surfaceAzimuth): MeasuredOut
```

### maskingAngle

**In plain words:** Finds how high the next row blocks the sky from a point on a panel. Use it to estimate lost sky light.

Calls:

```php
Solar::maskingAngle(float $surfaceTilt, float $gcr, float $slantHeight): float
Solar::maskingAngleF32(float $surfaceTilt, float $gcr, float $slantHeight): float
Solar::maskingAnglePropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
Solar::maskingAngleMeasured(Measured $surfaceTilt, Measured $gcr, Measured $slantHeight): MeasuredOut
Solar::maskingAngleF32Measured(Measured $surfaceTilt, Measured $gcr, Measured $slantHeight): MeasuredOut
```

### rowShadedFraction

**In plain words:** Estimates what part of a panel row is shaded by the row in front. Use it for long rows on flat ground.

Calls:

```php
Solar::rowShadedFraction(float $profileAngle, float $surfaceTilt, float $gcr): float
Solar::rowShadedFractionF32(float $profileAngle, float $surfaceTilt, float $gcr): float
Solar::rowShadedFractionPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
Solar::rowShadedFractionMeasured(Measured $profileAngle, Measured $surfaceTilt, Measured $gcr): MeasuredOut
Solar::rowShadedFractionF32Measured(Measured $profileAngle, Measured $surfaceTilt, Measured $gcr): MeasuredOut
```

### maskedSkyViewFactor

**In plain words:** Estimates how much sky light remains after another row blocks part of the view. Use it to reduce sky light on a fixed row.

Calls:

```php
Solar::maskedSkyViewFactor(float $surfaceTilt, float $maskingAngle): float
Solar::maskedSkyViewFactorF32(float $surfaceTilt, float $maskingAngle): float
Solar::maskedSkyViewFactorPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
Solar::maskedSkyViewFactorMeasured(Measured $surfaceTilt, Measured $maskingAngle): MeasuredOut
Solar::maskedSkyViewFactorF32Measured(Measured $surfaceTilt, Measured $maskingAngle): MeasuredOut
```

### trackerRotation

**In plain words:** Finds a panel turn within its movement limits. You can also reduce shade between rows.

Calls:

```php
Solar::trackerRotation(float $solarZenith, float $solarAzimuth, float $axisTilt, float $axisAzimuth, float $maxAngle, float $gcr, int $backtrack): float
Solar::trackerRotationF32(float $solarZenith, float $solarAzimuth, float $axisTilt, float $axisAzimuth, float $maxAngle, float $gcr, int $backtrack): float
Solar::trackerRotationPropagate(array $values, array $stdDevs, int $backtrack, ?array $corr = null, bool $gradient = false): PropagateResult
Solar::trackerRotationMeasured(Measured $solarZenith, Measured $solarAzimuth, Measured $axisTilt, Measured $axisAzimuth, Measured $maxAngle, Measured $gcr, int $backtrack): MeasuredOut
Solar::trackerRotationF32Measured(Measured $solarZenith, Measured $solarAzimuth, Measured $axisTilt, Measured $axisAzimuth, Measured $maxAngle, Measured $gcr, int $backtrack): MeasuredOut
```

### trackerSurface

**In plain words:** Tells you the slope and direction of a panel after a tracker turns it. Use these angles to calculate light on the panel.

Calls:

```php
Solar::trackerSurface(float $rotation, float $axisTilt, float $axisAzimuth): SurfaceOrientation
Solar::trackerSurfaceF32(float $rotation, float $axisTilt, float $axisAzimuth): SurfaceOrientation
Solar::trackerSurfacePropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
Solar::trackerSurfaceMeasured(Measured $rotation, Measured $axisTilt, Measured $axisAzimuth): SurfaceOrientationMeasuredOut
Solar::trackerSurfaceF32Measured(Measured $rotation, Measured $axisTilt, Measured $axisAzimuth): SurfaceOrientationMeasuredOut
```

### schlickIam

**In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the Schlick model to adjust direct light for this loss.

Calls:

```php
Solar::schlickIam(float $aoi): float
Solar::schlickIamF32(float $aoi): float
Solar::schlickIamPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
Solar::schlickIamMeasured(Measured $aoi): MeasuredOut
Solar::schlickIamF32Measured(Measured $aoi): MeasuredOut
```

### hourAngle

**In plain words:** Tells you how far the Sun is from local solar noon. Use it before a simple Sun direction calculation.

Calls:

```php
Solar::hourAngle(float $hoursUt, float $longitude, float $equationOfTime): float
Solar::hourAngleF32(float $hoursUt, float $longitude, float $equationOfTime): float
Solar::hourAnglePropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
Solar::hourAngleMeasured(Measured $hoursUt, Measured $longitude, Measured $equationOfTime): MeasuredOut
Solar::hourAngleF32Measured(Measured $hoursUt, Measured $longitude, Measured $equationOfTime): MeasuredOut
```

### sunsetHourAngle

**In plain words:** Finds how far after solar noon sunset occurs. Use it to estimate day length without air bending.

Calls:

```php
Solar::sunsetHourAngle(float $latitude, float $declination): float
Solar::sunsetHourAngleF32(float $latitude, float $declination): float
Solar::sunsetHourAnglePropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
Solar::sunsetHourAngleMeasured(Measured $latitude, Measured $declination): MeasuredOut
Solar::sunsetHourAngleF32Measured(Measured $latitude, Measured $declination): MeasuredOut
```

### dailyExtraterrestrialHorizontal

**In plain words:** Estimates the sunlight energy for a whole day before air weakens it. Use it as a reference for daily sunlight on level ground.

Calls:

```php
Solar::dailyExtraterrestrialHorizontal(float $latitude, float $declination, float $dniExtra): float
Solar::dailyExtraterrestrialHorizontalF32(float $latitude, float $declination, float $dniExtra): float
Solar::dailyExtraterrestrialHorizontalPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
Solar::dailyExtraterrestrialHorizontalMeasured(Measured $latitude, Measured $declination, Measured $dniExtra): MeasuredOut
Solar::dailyExtraterrestrialHorizontalF32Measured(Measured $latitude, Measured $declination, Measured $dniExtra): MeasuredOut
```

### reindlSkyDiffuse

**In plain words:** Estimates scattered sky light on a sloped panel with extra brightness near the Sun and horizon. Use it as the Reindl alternative to a uniformly bright sky.

Calls:

```php
Solar::reindlSkyDiffuse(float $surfaceTilt, float $surfaceAzimuth, float $solarZenith, float $solarAzimuth, float $dni, float $ghi, float $dhi, float $dniExtra): float
Solar::reindlSkyDiffuseF32(float $surfaceTilt, float $surfaceAzimuth, float $solarZenith, float $solarAzimuth, float $dni, float $ghi, float $dhi, float $dniExtra): float
Solar::reindlSkyDiffusePropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
Solar::reindlSkyDiffuseMeasured(Measured $surfaceTilt, Measured $surfaceAzimuth, Measured $solarZenith, Measured $solarAzimuth, Measured $dni, Measured $ghi, Measured $dhi, Measured $dniExtra): MeasuredOut
Solar::reindlSkyDiffuseF32Measured(Measured $surfaceTilt, Measured $surfaceAzimuth, Measured $solarZenith, Measured $solarAzimuth, Measured $dni, Measured $ghi, Measured $dhi, Measured $dniExtra): MeasuredOut
```

### perezSkyDiffuse

**In plain words:** Estimates scattered sky light on a sloped panel with the Perez 1990 model. Use it when you want the model that most solar energy programs use as the standard.

Calls:

```php
Solar::perezSkyDiffuse(float $surfaceTilt, float $surfaceAzimuth, float $solarZenith, float $solarAzimuth, float $dni, float $dhi, float $dniExtra, float $airmassAbsolute): float
Solar::perezSkyDiffuseF32(float $surfaceTilt, float $surfaceAzimuth, float $solarZenith, float $solarAzimuth, float $dni, float $dhi, float $dniExtra, float $airmassAbsolute): float
Solar::perezSkyDiffusePropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
Solar::perezSkyDiffuseMeasured(Measured $surfaceTilt, Measured $surfaceAzimuth, Measured $solarZenith, Measured $solarAzimuth, Measured $dni, Measured $dhi, Measured $dniExtra, Measured $airmassAbsolute): MeasuredOut
Solar::perezSkyDiffuseF32Measured(Measured $surfaceTilt, Measured $surfaceAzimuth, Measured $solarZenith, Measured $solarAzimuth, Measured $dni, Measured $dhi, Measured $dniExtra, Measured $airmassAbsolute): MeasuredOut
```

### perezComponents

**In plain words:** Gives the three parts of the Perez sky light on a sloped panel: even, around the Sun and at the horizon.

Calls:

```php
Solar::perezComponents(float $surfaceTilt, float $surfaceAzimuth, float $solarZenith, float $solarAzimuth, float $dni, float $dhi, float $dniExtra, float $airmassAbsolute): PerezParts
Solar::perezComponentsF32(float $surfaceTilt, float $surfaceAzimuth, float $solarZenith, float $solarAzimuth, float $dni, float $dhi, float $dniExtra, float $airmassAbsolute): PerezParts
Solar::perezComponentsPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
Solar::perezComponentsMeasured(Measured $surfaceTilt, Measured $surfaceAzimuth, Measured $solarZenith, Measured $solarAzimuth, Measured $dni, Measured $dhi, Measured $dniExtra, Measured $airmassAbsolute): PerezPartsMeasuredOut
```

### klucherSkyDiffuse

**In plain words:** Estimates scattered sky light on a sloped panel with uneven sky brightness. Use it as the Klucher alternative to a uniformly bright sky.

Calls:

```php
Solar::klucherSkyDiffuse(float $surfaceTilt, float $surfaceAzimuth, float $solarZenith, float $solarAzimuth, float $ghi, float $dhi): float
Solar::klucherSkyDiffuseF32(float $surfaceTilt, float $surfaceAzimuth, float $solarZenith, float $solarAzimuth, float $ghi, float $dhi): float
Solar::klucherSkyDiffusePropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
Solar::klucherSkyDiffuseMeasured(Measured $surfaceTilt, Measured $surfaceAzimuth, Measured $solarZenith, Measured $solarAzimuth, Measured $ghi, Measured $dhi): MeasuredOut
Solar::klucherSkyDiffuseF32Measured(Measured $surfaceTilt, Measured $surfaceAzimuth, Measured $solarZenith, Measured $solarAzimuth, Measured $ghi, Measured $dhi): MeasuredOut
```

### kingSkyDiffuse

**In plain words:** Estimates scattered sky light on a sloped panel with a correction based on Sun height. Use it as the King alternative to a uniformly bright sky.

Calls:

```php
Solar::kingSkyDiffuse(float $surfaceTilt, float $solarZenith, float $ghi, float $dhi): float
Solar::kingSkyDiffuseF32(float $surfaceTilt, float $solarZenith, float $ghi, float $dhi): float
Solar::kingSkyDiffusePropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
Solar::kingSkyDiffuseMeasured(Measured $surfaceTilt, Measured $solarZenith, Measured $ghi, Measured $dhi): MeasuredOut
Solar::kingSkyDiffuseF32Measured(Measured $surfaceTilt, Measured $solarZenith, Measured $ghi, Measured $dhi): MeasuredOut
```

### sunRiseTransitSet

**In plain words:** Estimates sunrise, local solar noon and sunset for one day. Use it to find the hours with daylight.

Calls:

```php
Solar::sunRiseTransitSet(float $jd0hUt, float $deltaT, Site $site): SunTimes
Solar::sunRiseTransitSetPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
Solar::sunRiseTransitSetMeasured(Measured $jd0hUt, Measured $deltaT, SiteMeasured $site): SunTimesMeasuredOut
```

### analyticSunPosition

**In plain words:** Finds a simple Sun direction from its seasonal position and time of day. Use it when you do not need air bending or observer-distance corrections.

Calls:

```php
Solar::analyticSunPosition(float $latitude, float $declination, float $hourAngle): AnalyticPosition
Solar::analyticSunPositionF32(float $latitude, float $declination, float $hourAngle): AnalyticPosition
Solar::analyticSunPositionPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
Solar::analyticSunPositionMeasured(Measured $latitude, Measured $declination, Measured $hourAngle): AnalyticPositionMeasuredOut
Solar::analyticSunPositionF32Measured(Measured $latitude, Measured $declination, Measured $hourAngle): AnalyticPositionMeasuredOut
```

### sapmIam

**In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the Sandia polynomial model to adjust direct light for this loss.

Calls:

```php
Solar::sapmIam(float $aoi, array $b): float
Solar::sapmIamF32(float $aoi, array $b): float
```

### tableIam

**In plain words:** Finds an angle loss factor from your own measurements. Use it when you have a table for the panel instead of model coefficients.

Calls:

```php
Solar::tableIam(float $aoi, array $angles, array $values): float
Solar::tableIamF32(float $aoi, array $angles, array $values): float
```

### noteText

Calls:

```php
Solar::noteText(int $note): string
```

Not in this language: abs, acos, asin, atan, atan2, call_batch, call_batch_f32, call_batch_stats, call_batch_stats_f32, cos, degrees, exp, exp_m1, faiman_temperature_batch, floor, from_f64, function_by_id, function_by_name, is_finite, is_nan, ln, ln_1p, max, min, powf, pvsyst_temperature_batch, radians, ross_temperature_batch, sin, sqrt, tan, to_f64

<!-- functions:end -->

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-solar/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-solar/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
