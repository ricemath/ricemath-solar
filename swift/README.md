# RiceMath Solar for Swift
**Languages:** [Rust](https://github.com/ricemath/ricemath-solar/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-solar/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-solar/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-solar/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-solar/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-solar/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-solar/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-solar/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-solar/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-solar/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-solar/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-solar/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-solar/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-solar/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-solar/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-solar/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-solar/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-solar/blob/main/vb/README.md)

This package lets a Swift 6 program on Linux call the RiceMath Solar library. It finds the position of the sun, the clear-sky light, the light on a tilted panel, the temperature of a cell and the power of a solar cell. Each call is a Swift function that throws an error when an input is not valid.

The package has a wrapper for each function of the C library. It has a `Double` form and a `Float` form of each function. Many functions also have a form that takes a standard deviation for each input and gives a result with a standard deviation.

The parts for iPhone and Mac are not in this release. This release is for Linux only.

## Install

The package calls the C library, so first build the C library with cargo. Do this from the root of the repository:

```sh
cargo build --release -p ricemath-solar-capi
```

This makes `target/release/libricemath_solar_capi.so`. Then add the folder `swift/` as a path dependency in the `Package.swift` of your program:

```swift
dependencies: [
    .package(path: "path/to/ricemath-solar/swift"),
],
targets: [
    .executableTarget(
        name: "MyProgram",
        dependencies: [.product(name: "RiceMathSolar", package: "swift")]
    ),
],
```

When you build your program, tell the linker where the C library is:

```sh
swift build -Xlinker -L -Xlinker path/to/ricemath-solar/target/release \
  -Xlinker -rpath -Xlinker path/to/ricemath-solar/target/release
```

The package is not on a package index. Use the path dependency.

## Complete example

Save this as `main.swift` of an executable target:

```swift
import RiceMathSolar

do {
    let jd = try julianDay(year: 2000, month: 1, day: 1.5)
    print("Julian day: \(jd)")
    _ = try relativeAirMass(zenith: -1.0)
} catch let error as SolarError {
    print("\(error.kind): \(error.field)")
}
```

The output is:

```text
Julian day: 2451545.0
invalidInput: zenith
```

## Errors

A call that fails throws a `SolarError`. It has these fields:

- `kind`: an `ErrorKind`: `invalidInput`, `noValue`, `nullPointer`, `panic` or `unknownError`.
- `field`: the name of the input that is not valid, or an empty text.
- `position`: the zero-based position of that input, or `nil`.
- `reason`: the reason in words.
- `code`: the status number of the C call.

A call with a number that is not valid gives `invalidInput`. Use `do` and `catch let error as SolarError` to read the fields.

## Numbers with a standard deviation

A function that has a standard deviation form takes a `Measured` (a value and a `stdDev`) for each input. It gives a `MeasuredOut`: the value, the standard deviation and a `note`.

```swift
let air = try relativeAirMass(zenith: Measured(value: 40.0, stdDev: 0.5))
print(air.value, air.stdDev, noteKind(air.note))
```

Always read the note. `noteKind(note)` gives `none` (nothing to report), `nearLimit` (an input is near the limit of the function) or `unavailable` (the value and the standard deviation are not a number). `notePosition(note)` gives the position of the input. `noteText(note)` gives the words. A call with a note does not throw.

A `Propagate` call takes arrays: `value`, `stdDev` and, if the inputs are not independent, `corr` (a row-major square matrix). It gives a `PropagateResult` with one `value`, `stdDev` and `note` for each output, and the `gradient` when you pass `wantGradient: true`.

## Bulk calls

A bulk call runs one function on many rows. `bulkFunctionID("relative_air_mass")` gives the number of the function. `bulkCall(function:rows:inputs:outputCount:)` takes one array for each input and gives one array for each output and one `rowStatus` code for each row. `bulkCallStats` also gives a `BulkSummary` (count, mean, standard deviation, smallest and largest value). `bulkStatsMerge` adds the summary of one chunk of rows to another. The `Float` forms take `[[Float]]`.

<!-- functions:begin -->

## Function table

Each name is a function of the module `RiceMathSolar`. The `Float` form takes `Float` inputs and gives a `Float` result. The `Measured` form takes a value and a standard deviation for each input.

| Function | Inputs | Result | Forms |
| --- | --- | --- | --- |
| `absoluteAirMass` | `relativeAirMass` (dimensionless), `pressure` (Pa) | Pressure-corrected air mass, dimensionless | `Double`, `Float`, `Measured` (value and standard deviation in, `MeasuredOut` with a note out), `absoluteAirMassPropagate` (arrays) |
| `airmassKasten1966` | `zenith` (degrees from vertical) | Relative air mass, dimensionless, at least 1 | `Double`, `Float`, `Measured` (value and standard deviation in, `MeasuredOut` with a note out), `airmassKasten1966Propagate` (arrays) |
| `analyticSunPosition` | `latitude` (degrees north), `declination` (degrees), `hourAngle` (degrees) | Pair (zenith, azimuth) in degrees; azimuth [0, 360), using the SPA direction convention at straight up or straight down | `Double`, `Float`, `Measured` (value and standard deviation in, `MeasuredOut` with a note out), `analyticSunPositionPropagate` (arrays) |
| `ashraeIam` | `aoi` (degrees from the surface normal), `b0` (dimensionless) | IAM, dimensionless; zero at AOI at least 90 degrees | `Double`, `Float`, `Measured` (value and standard deviation in, `MeasuredOut` with a note out), `ashraeIamPropagate` (arrays) |
| `beamComponent` | `surfaceTilt` (degrees), `surfaceAzimuth` (degrees eastward from north), `solarZenith` (degrees from vertical), `solarAzimuth` (degrees eastward from north), `dni` (W/m²) | Beam irradiance on the panel, in the input irradiance unit; zero for light from behind | `Double`, `Float`, `Measured` (value and standard deviation in, `MeasuredOut` with a note out), `beamComponentPropagate` (arrays) |
| `boland` | `ghi` (W/m²), `zenith` (degrees from vertical), `dniExtra` (W/m²), `a` (dimensionless), `b` (dimensionless) | `Components` with ghi, dni and dhi in the input irradiance unit; at zenith at least 87 degrees dni is zero and dhi equals ghi | `Double`, `Float`, `Measured` (value and standard deviation in, `MeasuredOut` with a note out), `bolandPropagate` (arrays) |
| `bolandDiffuseFraction` | `clearnessIndex` (dimensionless), `a` (dimensionless), `b` (dimensionless) | Diffuse fraction, dimensionless | `Double`, `Float`, `Measured` (value and standard deviation in, `MeasuredOut` with a note out), `bolandDiffuseFractionPropagate` (arrays) |
| `clearnessIndex` | `ghi` (W/m²), `zenith` (degrees from vertical), `dniExtra` (W/m²) | Clearness index, dimensionless, capped at 1 | `Double`, `Float`, `Measured` (value and standard deviation in, `MeasuredOut` with a note out), `clearnessIndexPropagate` (arrays) |
| `clearskyIndex` | `ghi` (W/m²), `clearskyGhi` (W/m²), `maxIndex` (dimensionless) | Dimensionless ratio capped at max_index; zero if clearsky_ghi is zero | `Double`, `Float`, `Measured` (value and standard deviation in, `MeasuredOut` with a note out), `clearskyIndexPropagate` (arrays) |
| `closureDhi` | `ghi` (W/m²), `dni` (W/m²), `zenith` (degrees from vertical) | DHI in the input irradiance unit | `Double`, `Float`, `Measured` (value and standard deviation in, `MeasuredOut` with a note out), `closureDhiPropagate` (arrays) |
| `closureDni` | `ghi` (W/m²), `dhi` (W/m²), `zenith` (degrees from vertical) | DNI in the input irradiance unit | `Double`, `Float`, `Measured` (value and standard deviation in, `MeasuredOut` with a note out), `closureDniPropagate` (arrays) |
| `closureGhi` | `dni` (W/m²), `dhi` (W/m²), `zenith` (degrees from vertical) | GHI in the input irradiance unit | `Double`, `Float`, `Measured` (value and standard deviation in, `MeasuredOut` with a note out), `closureGhiPropagate` (arrays) |
| `cosAngleOfIncidence` | `surfaceTilt` (degrees), `surfaceAzimuth` (degrees eastward from north), `solarZenith` (degrees from vertical), `solarAzimuth` (degrees eastward from north) | Dimensionless cosine in [-1, 1]; negative means the Sun is behind the surface | `Double`, `Float`, `Measured` (value and standard deviation in, `MeasuredOut` with a note out), `cosAngleOfIncidencePropagate` (arrays) |
| `currentAtVoltage` | `v` (V), `il` (A), `i0` (A), `a` (V), `rs` (ohm), `rsh` (ohm) | Current in A. | `Double`, `Float` |
| `dailyExtraterrestrialHorizontal` | `latitude` (degrees north), `declination` (degrees), `dniExtra` (W/m²) | Daily horizontal irradiation in Wh/m². | `Double`, `Float`, `Measured` (value and standard deviation in, `MeasuredOut` with a note out), `dailyExtraterrestrialHorizontalPropagate` (arrays) |
| `deltaT` | `year` (decimal year, for example 2024.5 for mid-year (year + (month - 0.5) / 12)) | seconds, TT minus UT. Values for years after the present are predictions, not measurements | `Double`, `Float`, `Measured` (value and standard deviation in, `MeasuredOut` with a note out), `deltaTPropagate` (arrays) |
| `desotoParameters` | `s` (W/m²), `tCell` (°C), `alphaSc` (A/K), `aRef` (V), `ilRef` (A), `i0Ref` (A), `rshRef` (ohm), `rs` (ohm), `egRef` (eV), `degDt` (1/K) | A record with `il` (A), `i0` (A), `a` (V), `rs` (ohm) and `rsh` (ohm; infinite at zero irradiance) | `Double`, `Float` |
| `disc` | `ghi` (W/m²), `zenith` (degrees from vertical), `i0Normal` (W/m²), `airmassAbsolute` (dimensionless) | Direct normal irradiance in W/m², at least 0; zero when `ghi` is zero | `Double`, `Float` |
| `discKn` | `kt` (dimensionless), `airmass` (dimensionless) | Direct beam transmittance `Kn`, dimensionless, at least 0 | `Double`, `Float` |
| `erbs` | `ghi` (W/m²), `zenith` (degrees from vertical), `dniExtra` (W/m²) | `Components` with ghi, dni and dhi in the input irradiance unit; at zenith at least 87 degrees dni is zero and dhi equals ghi | `Double`, `Float`, `Measured` (value and standard deviation in, `MeasuredOut` with a note out), `erbsPropagate` (arrays) |
| `erbsDiffuseFraction` | `clearnessIndex` (dimensionless) | Diffuse fraction, dimensionless | `Double`, `Float`, `Measured` (value and standard deviation in, `MeasuredOut` with a note out), `erbsDiffuseFractionPropagate` (arrays) |
| `extraterrestrialIrradiance` | `dayOfYear` (days), `solarConstant` (W/m²) | Direct normal irradiance in W/m². | `Double`, `Float`, `Measured` (value and standard deviation in, `MeasuredOut` with a note out), `extraterrestrialIrradiancePropagate` (arrays) |
| `faimanTemperature` | `poaGlobal` (W/m²), `tempAir` (°C), `windSpeed` (m/s), `u0` (W/(m²·K)), `u1` (W/(m²·K) per m/s) | Temperature in °C. | `Double`, `Float`, `Measured` (value and standard deviation in, `MeasuredOut` with a note out), `faimanTemperaturePropagate` (arrays) |
| `genericLinearTemperature` | `poaGlobal` (W/m²), `tempAir` (°C), `windSpeed` (m/s), `uConst` (W/(m²·K)), `duWind` (W/(m²·K) per m/s), `moduleEfficiency` (dimensionless), `absorptance` (dimensionless) | Temperature in °C. | `Double`, `Float`, `Measured` (value and standard deviation in, `MeasuredOut` with a note out), `genericLinearTemperaturePropagate` (arrays) |
| `groundDiffuse` | `surfaceTilt` (degrees), `ghi` (W/m²), `albedo` (dimensionless) | Ground-reflected irradiance on the panel, in the input irradiance unit | `Double`, `Float`, `Measured` (value and standard deviation in, `MeasuredOut` with a note out), `groundDiffusePropagate` (arrays) |
| `haurwitzGhi` | `zenith` (degrees from vertical) | GHI in W/m²; zero at zenith at least 90 degrees | `Double`, `Float`, `Measured` (value and standard deviation in, `MeasuredOut` with a note out), `haurwitzGhiPropagate` (arrays) |
| `hayDaviesSkyDiffuse` | `surfaceTilt` (degrees), `surfaceAzimuth` (degrees eastward from north), `solarZenith` (degrees from vertical), `solarAzimuth` (degrees eastward from north), `dni` (W/m²), `dhi` (W/m²), `dniExtra` (W/m²) | Sky diffuse irradiance on the panel, in the input irradiance unit | `Double`, `Float`, `Measured` (value and standard deviation in, `MeasuredOut` with a note out), `hayDaviesSkyDiffusePropagate` (arrays) |
| `hourAngle` | `hoursUt` (UT hours since midnight), `longitude` (degrees east), `equationOfTime` (minutes) | Hour angle in degrees, [-180, 180) | `Double`, `Float`, `Measured` (value and standard deviation in, `MeasuredOut` with a note out), `hourAnglePropagate` (arrays) |
| `ineichenPerez` | `zenith` (degrees from vertical), `airMass` (dimensionless), `linkeTurbidity` (dimensionless), `altitude` (m above sea level), `dniExtra` (W/m²) | `Components` with ghi, dni and dhi in W/m²; all zero at zenith at least 90 degrees | `Double`, `Float`, `Measured` (value and standard deviation in, `MeasuredOut` with a note out), `ineichenPerezPropagate` (arrays) |
| `isotropicSkyDiffuse` | `surfaceTilt` (degrees), `dhi` (W/m²) | Sky diffuse irradiance on the panel, in the input irradiance unit | `Double`, `Float`, `Measured` (value and standard deviation in, `MeasuredOut` with a note out), `isotropicSkyDiffusePropagate` (arrays) |
| `julianDay` | `year` (year number), `month` (month number), `day` (days) | Julian day in days | `Double` |
| `kingSkyDiffuse` | `surfaceTilt` (degrees), `solarZenith` (degrees from vertical), `ghi` (W/m²), `dhi` (W/m²) | Sky diffuse irradiance on the panel, in the input irradiance unit | `Double`, `Float`, `Measured` (value and standard deviation in, `MeasuredOut` with a note out), `kingSkyDiffusePropagate` (arrays) |
| `klucherSkyDiffuse` | `surfaceTilt` (degrees), `surfaceAzimuth` (degrees eastward from north), `solarZenith` (degrees from vertical), `solarAzimuth` (degrees eastward from north), `ghi` (W/m²), `dhi` (W/m²) | Sky diffuse irradiance on the panel, in the input irradiance unit | `Double`, `Float`, `Measured` (value and standard deviation in, `MeasuredOut` with a note out), `klucherSkyDiffusePropagate` (arrays) |
| `martinRuizIam` | `aoi` (degrees from the surface normal), `aR` (dimensionless) | IAM, dimensionless; zero at AOI at least 90 degrees | `Double`, `Float`, `Measured` (value and standard deviation in, `MeasuredOut` with a note out), `martinRuizIamPropagate` (arrays) |
| `maskedSkyViewFactor` | `surfaceTilt` (degrees), `maskingAngle` (degrees) | Sky view factor, dimensionless | `Double`, `Float`, `Measured` (value and standard deviation in, `MeasuredOut` with a note out), `maskedSkyViewFactorPropagate` (arrays) |
| `maskingAngle` | `surfaceTilt` (degrees), `gcr` (dimensionless), `slantHeight` (dimensionless) | Masking angle in degrees | `Double`, `Float`, `Measured` (value and standard deviation in, `MeasuredOut` with a note out), `maskingAnglePropagate` (arrays) |
| `maxPowerPoint` | `il` (A), `i0` (A), `a` (V), `rs` (ohm), `rsh` (ohm) | A record with `v_mp` (V), `i_mp` (A), `p_mp` (W), `i_sc` (A), `v_oc` (V) and `fill_factor` (`p_mp / (i_sc v_oc)`, 0 if that product is 0) | `Double`, `Float` |
| `noctSimpleTemperature` | `poaGlobal` (W/m²), `tempAir` (°C), `noct` (°C), `moduleEfficiency` (dimensionless), `transmittanceAbsorptance` (dimensionless) | Temperature in °C. | `Double`, `Float`, `Measured` (value and standard deviation in, `MeasuredOut` with a note out), `noctSimpleTemperaturePropagate` (arrays) |
| `openCircuitVoltage` | `il` (A), `i0` (A), `a` (V), `rs` (ohm), `rsh` (ohm) | Voltage in V. | `Double`, `Float` |
| `orgillHollands` | `ghi` (W/m²), `zenith` (degrees from vertical), `dniExtra` (W/m²) | `Components` with ghi, dni and dhi in the input irradiance unit; at zenith at least 87 degrees dni is zero and dhi equals ghi | `Double`, `Float`, `Measured` (value and standard deviation in, `MeasuredOut` with a note out), `orgillHollandsPropagate` (arrays) |
| `orgillHollandsDiffuseFraction` | `clearnessIndex` (dimensionless) | Diffuse fraction, dimensionless | `Double`, `Float`, `Measured` (value and standard deviation in, `MeasuredOut` with a note out), `orgillHollandsDiffuseFractionPropagate` (arrays) |
| `panelEnergyDay` | none | `beam`, `sky_diffuse`, `ground_reflected`, `plane_energy`, `horizontal_energy` (Wh/m2), `peak_irradiance` (W/m2), `peak_hour`, `sun_hours` and `output_kwh` | `Double` |
| `perezComponents` | `surfaceTilt` (degrees), `surfaceAzimuth` (degrees eastward from north), `solarZenith` (degrees from vertical), `solarAzimuth` (degrees eastward from north), `dni` (W/m²), `dhi` (W/m²), `dniExtra` (W/m²), `airmassAbsolute` (no unit) | The isotropic, circumsolar and horizon parts, in W/m². | `Double`, `Float`, `Measured` (value and standard deviation in, `MeasuredOut` with a note out), `perezComponentsPropagate` (arrays) |
| `perezSkyDiffuse` | `surfaceTilt` (degrees), `surfaceAzimuth` (degrees eastward from north), `solarZenith` (degrees from vertical), `solarAzimuth` (degrees eastward from north), `dni` (W/m²), `dhi` (W/m²), `dniExtra` (W/m²), `airmassAbsolute` (no unit) | Sky diffuse irradiance on the panel, in W/m². | `Double`, `Float`, `Measured` (value and standard deviation in, `MeasuredOut` with a note out), `perezSkyDiffusePropagate` (arrays) |
| `physicalIam` | `aoi` (degrees from the surface normal), `n` (dimensionless), `extinction` (1/m), `thickness` (m) | IAM, dimensionless; zero at AOI at least 90 degrees | `Double`, `Float`, `Measured` (value and standard deviation in, `MeasuredOut` with a note out), `physicalIamPropagate` (arrays) |
| `profileAngle` | `solarZenith` (degrees from vertical), `solarAzimuth` (degrees eastward from north), `surfaceAzimuth` (degrees eastward from north) | Profile angle in degrees | `Double`, `Float`, `Measured` (value and standard deviation in, `MeasuredOut` with a note out), `profileAnglePropagate` (arrays) |
| `pvsystTemperature` | `poaGlobal` (W/m²), `tempAir` (°C), `windSpeed` (m/s), `uC` (W/(m²·K)), `uV` (W/(m²·K) per m/s), `moduleEfficiency` (dimensionless), `alphaAbsorption` (dimensionless) | Temperature in °C. | `Double`, `Float`, `Measured` (value and standard deviation in, `MeasuredOut` with a note out), `pvsystTemperaturePropagate` (arrays) |
| `reindlSkyDiffuse` | `surfaceTilt` (degrees), `surfaceAzimuth` (degrees eastward from north), `solarZenith` (degrees from vertical), `solarAzimuth` (degrees eastward from north), `dni` (W/m²), `ghi` (W/m²), `dhi` (W/m²), `dniExtra` (W/m²) | Sky diffuse irradiance on the panel, in the input irradiance unit | `Double`, `Float`, `Measured` (value and standard deviation in, `MeasuredOut` with a note out), `reindlSkyDiffusePropagate` (arrays) |
| `relativeAirMass` | `zenith` (degrees from vertical) | Relative air mass, dimensionless | `Double`, `Float`, `Measured` (value and standard deviation in, `MeasuredOut` with a note out), `relativeAirMassPropagate` (arrays) |
| `rossTemperature` | `poaGlobal` (W/m²), `tempAir` (°C), `noct` (°C) | Temperature in °C. | `Double`, `Float`, `Measured` (value and standard deviation in, `MeasuredOut` with a note out), `rossTemperaturePropagate` (arrays) |
| `rowShadedFraction` | `profileAngle` (degrees), `surfaceTilt` (degrees), `gcr` (dimensionless) | Shaded fraction, dimensionless, [0, 1]. | `Double`, `Float`, `Measured` (value and standard deviation in, `MeasuredOut` with a note out), `rowShadedFractionPropagate` (arrays) |
| `sandiaCellTemperature` | `poaGlobal` (W/m²), `tempAir` (°C), `windSpeed` (m/s), `a` (logarithmic fit coefficient), `b` (s/m), `deltaT` (°C) | Temperature in °C. | `Double`, `Float`, `Measured` (value and standard deviation in, `MeasuredOut` with a note out), `sandiaCellTemperaturePropagate` (arrays) |
| `sandiaModuleTemperature` | `poaGlobal` (W/m²), `tempAir` (°C), `windSpeed` (m/s), `a` (logarithmic fit coefficient), `b` (s/m) | Temperature in °C. | `Double`, `Float`, `Measured` (value and standard deviation in, `MeasuredOut` with a note out), `sandiaModuleTemperaturePropagate` (arrays) |
| `sapmIam` | `aoi` (degrees from the surface normal), `b` (six coefficients, all finite) | IAM, dimensionless; zero at AOI at least 90 degrees | `Double`, `Float` |
| `schlickIam` | `aoi` (degrees from the surface normal) | IAM, dimensionless; zero at AOI at least 90 degrees | `Double`, `Float`, `Measured` (value and standard deviation in, `MeasuredOut` with a note out), `schlickIamPropagate` (arrays) |
| `shortCircuitCurrent` | `il` (A), `i0` (A), `a` (V), `rs` (ohm), `rsh` (ohm) | Current in A. | `Double`, `Float` |
| `solarPosition` | `jd` (UT days), `deltaT` (seconds), `site` (`Site`, the observer location and air conditions:) | `Topocentric`: hour_angle, right_ascension, declination, elevation_uncorrected, elevation, zenith and azimuth in degrees | `Double`, `Measured` (value and standard deviation in, `MeasuredOut` with a note out), `solarPositionPropagate` (arrays) |
| `spaGeocentric` | `jd` (UT days), `deltaT` (seconds) | `Geocentric`: heliocentric_longitude, heliocentric_latitude, nutation_longitude, nutation_obliquity, true_obliquity, apparent_longitude, apparent_sidereal_time, right_ascension and declination in degrees; radius_vector in AU; equation_of_time in minutes | `Double`, `Measured` (value and standard deviation in, `MeasuredOut` with a note out), `spaGeocentricPropagate` (arrays) |
| `spaTopocentric` | `geocentric` (`Geocentric`), `site` (`Site`, the observer location and air conditions:) | `Topocentric`: hour_angle, right_ascension, declination, elevation_uncorrected, elevation, zenith and azimuth in degrees; azimuth runs eastward from north | `Double`, `Measured` (value and standard deviation in, `MeasuredOut` with a note out), `spaTopocentricPropagate` (arrays) |
| `sunRiseTransitSet` | `jd0hUt` (UT days), `deltaT` (seconds), `site` (`Site`, the observer location and air conditions:) | `SunTimes`: sunrise, transit and sunset as UT day fractions relative to the supplied midnight; corrections may move events outside [0, 1), and events can cross midnight | `Double`, `Measured` (value and standard deviation in, `MeasuredOut` with a note out), `sunRiseTransitSetPropagate` (arrays) |
| `sunsetHourAngle` | `latitude` (degrees north), `declination` (degrees) | Sunset hour angle in degrees; 180 for polar day and 0 for polar night | `Double`, `Float`, `Measured` (value and standard deviation in, `MeasuredOut` with a note out), `sunsetHourAnglePropagate` (arrays) |
| `tableIam` | `aoi` (degrees from the surface normal), `angles` (degrees), `values` (dimensionless) | IAM, dimensionless; uses the first or last value outside the table angle span, including beyond 90 degrees | `Double`, `Float` |
| `trackerIdealRotation` | `solarZenith` (degrees from vertical), `solarAzimuth` (degrees eastward from north), `axisTilt` (degrees), `axisAzimuth` (degrees eastward from north) | Rotation in degrees; positive is clockwise when looking along the axis azimuth | `Double`, `Float`, `Measured` (value and standard deviation in, `MeasuredOut` with a note out), `trackerIdealRotationPropagate` (arrays) |
| `trackerRotation` | `solarZenith` (degrees from vertical), `solarAzimuth` (degrees eastward from north), `axisTilt` (degrees), `axisAzimuth` (degrees eastward from north), `maxAngle` (degrees), `gcr` (dimensionless), `backtrack` (boolean, no unit) | Rotation in degrees, within ±max_angle | `Double`, `Float`, `Measured` (value and standard deviation in, `MeasuredOut` with a note out), `trackerRotationPropagate` (arrays) |
| `trackerSurface` | `rotation` (degrees), `axisTilt` (degrees), `axisAzimuth` (degrees eastward from north) | Pair (tilt, azimuth) in degrees; azimuth [0, 360) | `Double`, `Float`, `Measured` (value and standard deviation in, `MeasuredOut` with a note out), `trackerSurfacePropagate` (arrays) |
| `unixToJulianDay` | `seconds` (seconds since 1970-01-01 00:00 UTC) | Julian day in days | `Double`, `Measured` (value and standard deviation in, `MeasuredOut` with a note out), `unixToJulianDayPropagate` (arrays) |
| `voltageAtCurrent` | `i` (A), `il` (A), `i0` (A), `a` (V), `rs` (ohm), `rsh` (ohm) | Voltage in V. | `Double`, `Float` |

## Bulk calls

| Function | What it does |
| --- | --- |
| `bulkFunctionID` | Finds the number of a bulk function from the name of the plain function. |
| `bulkCall` | Runs one function on many rows of `Double` (the batch form). |
| `bulkCallF32` | Runs one function on many rows of `Float` (the batch form). |
| `bulkCallStats` | Runs one function on many rows of `Double` and also gives a summary. |
| `bulkCallStatsF32` | Runs one function on many rows of `Float` and also gives a summary. |
| `bulkStatsMerge` | Adds the summary of one chunk of rows to the summary of another. |

## Functions

### julianDay

**In plain words:** Turns a calendar date into a continuous day count. Use it to supply a time to a Sun position calculation.

### unixToJulianDay

**In plain words:** Turns a computer time stamp into a continuous day count. Use it when your time is in seconds since 1970.

### deltaT

**In plain words:** Gives the difference between terrestrial time and universal time, in seconds, for a decimal year. Pass the result as `delta_t` to the Sun position functions.

### spaGeocentric

**In plain words:** Finds the Sun position as seen from the centre of Earth. Calculate it once when several sites need the position at the same time.

### spaTopocentric

**In plain words:** Finds where the Sun appears in the sky at your site. Use it after you calculate the position from the centre of Earth.

### solarPosition

**In plain words:** Finds where the Sun appears in the sky at a place and time. Use it to choose the direction of a panel.

### sunRiseTransitSet

**In plain words:** Estimates sunrise, local solar noon and sunset for one day. Use it to find the hours with daylight.

### hourAngle

**In plain words:** Tells you how far the Sun is from local solar noon. Use it before a simple Sun direction calculation.

### analyticSunPosition

**In plain words:** Finds a simple Sun direction from its seasonal position and time of day. Use it when you do not need air bending or observer-distance corrections.

### sunsetHourAngle

**In plain words:** Finds how far after solar noon sunset occurs. Use it to estimate day length without air bending.

### dailyExtraterrestrialHorizontal

**In plain words:** Estimates the sunlight energy for a whole day before air weakens it. Use it as a reference for daily sunlight on level ground.

### cosAngleOfIncidence

**In plain words:** Tells you how directly sunlight strikes a surface. Use it to compare panel directions.

### relativeAirMass

**In plain words:** Estimates how much air sunlight passes through. Use it to estimate how strongly the air weakens sunlight.

### absoluteAirMass

**In plain words:** Adjusts the sunlight path through air for local pressure. Use it at a site above or below sea level.

### extraterrestrialIrradiance

**In plain words:** Estimates sunlight power outside the air around Earth for a day of the year. Use it as the starting light level for a sunlight model.

### trackerIdealRotation

**In plain words:** Finds the turn that points a panel toward the Sun around one axis. Use it before you apply movement limits or row shade control.

### trackerRotation

**In plain words:** Finds a panel turn within its movement limits. You can also reduce shade between rows.

### trackerSurface

**In plain words:** Tells you the slope and direction of a panel after a tracker turns it. Use these angles to calculate light on the panel.

### profileAngle

**In plain words:** Finds the Sun height in a vertical slice across a panel row. Use it to calculate shade from the row in front.

### maskingAngle

**In plain words:** Finds how high the next row blocks the sky from a point on a panel. Use it to estimate lost sky light.

### rowShadedFraction

**In plain words:** Estimates what part of a panel row is shaded by the row in front. Use it for long rows on flat ground.

### maskedSkyViewFactor

**In plain words:** Estimates how much sky light remains after another row blocks part of the view. Use it to reduce sky light on a fixed row.

### haurwitzGhi

**In plain words:** Estimates sunlight on level ground when the sky is clear. Use it when only the Sun height is available.

### ineichenPerez

**In plain words:** Estimates direct and scattered sunlight under a clear sky. Use it when you know the site height and air clarity.

### clearnessIndex

**In plain words:** Compares sunlight on level ground with sunlight before it enters the air. Use it to estimate the share of scattered light.

### erbsDiffuseFraction

**In plain words:** Estimates the share of sunlight that comes from the sky rather than straight from the Sun. Use it with an existing clearness index and the Erbs model.

### erbs

**In plain words:** Splits measured sunlight on level ground into direct and scattered parts. Use it when you have total sunlight but need both parts with the Erbs model.

### bolandDiffuseFraction

**In plain words:** Estimates the share of sunlight that comes from the sky rather than straight from the Sun. Use it with an existing clearness index and the Boland model.

### boland

**In plain words:** Splits measured sunlight on level ground into direct and scattered parts. Use it when you have total sunlight but need both parts with the Boland model.

### orgillHollandsDiffuseFraction

**In plain words:** Estimates the share of sunlight that comes from the sky rather than straight from the Sun. Use it with an existing clearness index and the Orgill and Hollands model.

### orgillHollands

**In plain words:** Splits measured sunlight on level ground into direct and scattered parts. Use it when you have total sunlight but need both parts with the Orgill and Hollands model.

### airmassKasten1966

**In plain words:** Estimates how much air the sunlight crosses compared with a Sun straight overhead. Use it as the air mass input of the DISC model.

### discKn

**In plain words:** Gives the share of outside-air direct sunlight that reaches the ground in the DISC model. Use it when you already have the clearness index and the air mass.

### disc

**In plain words:** Splits measured sunlight on level ground into its direct beam part with the DISC model. Use it with hourly data when you want direct normal irradiance.

### closureDni

**In plain words:** Finds direct sunlight when total and scattered sunlight are known. Use it to fill a missing measurement.

### closureGhi

**In plain words:** Finds total sunlight on level ground from direct and scattered light. Use it to combine the two measured parts.

### closureDhi

**In plain words:** Finds scattered sunlight when total and direct sunlight are known. Use it to fill a missing measurement.

### clearskyIndex

**In plain words:** Compares measured sunlight with a clear-sky estimate. Use it to see how much clouds reduce sunlight.

### isotropicSkyDiffuse

**In plain words:** Estimates scattered sky light on a sloped panel. Use it when you assume the sky is equally bright in every direction.

### groundDiffuse

**In plain words:** Estimates light that reflects from the ground onto a panel. Add it to the direct and sky light on the panel.

### beamComponent

**In plain words:** Finds direct sunlight power on a panel with a given slope and direction. Use it to account for light that strikes at an angle.

### hayDaviesSkyDiffuse

**In plain words:** Estimates scattered sky light on a sloped panel with extra brightness around the Sun. Use it as the Hay and Davies alternative to a uniformly bright sky.

### reindlSkyDiffuse

**In plain words:** Estimates scattered sky light on a sloped panel with extra brightness near the Sun and horizon. Use it as the Reindl alternative to a uniformly bright sky.

### perezSkyDiffuse

**In plain words:** Estimates scattered sky light on a sloped panel with the Perez 1990 model. Use it when you want the model that most solar energy programs use as the standard.

### perezComponents

**In plain words:** Gives the three parts of the Perez sky light on a sloped panel: even, around the Sun and at the horizon.

### klucherSkyDiffuse

**In plain words:** Estimates scattered sky light on a sloped panel with uneven sky brightness. Use it as the Klucher alternative to a uniformly bright sky.

### kingSkyDiffuse

**In plain words:** Estimates scattered sky light on a sloped panel with a correction based on Sun height. Use it as the King alternative to a uniformly bright sky.

### ashraeIam

**In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the ASHRAE model to adjust direct light for this loss.

### martinRuizIam

**In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the Martin and Ruiz model to adjust direct light for this loss.

### physicalIam

**In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the physical glass model to adjust direct light for this loss.

### schlickIam

**In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the Schlick model to adjust direct light for this loss.

### sapmIam

**In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the Sandia polynomial model to adjust direct light for this loss.

### tableIam

**In plain words:** Finds an angle loss factor from your own measurements. Use it when you have a table for the panel instead of model coefficients.

### sandiaModuleTemperature

**In plain words:** Estimates how hot the panel back will get in sunlight. Use it to account for sunlight heating and wind cooling.

### sandiaCellTemperature

**In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating and wind cooling.

### faimanTemperature

**In plain words:** Estimates how hot the panel will get in sunlight. Use it to account for sunlight heating and wind cooling.

### pvsystTemperature

**In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating and wind cooling.

### rossTemperature

**In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating with a panel temperature rating.

### desotoParameters

**In plain words:** Calculates the five circuit values of a solar module at the sunlight and cell temperature you give.

### currentAtVoltage

**In plain words:** Calculates the current a solar module gives at a terminal voltage.

### voltageAtCurrent

**In plain words:** Calculates the voltage a solar module gives at a current.

### openCircuitVoltage

**In plain words:** Calculates the voltage of a solar module with no current.

### shortCircuitCurrent

**In plain words:** Calculates the current of a solar module with no voltage.

### maxPowerPoint

**In plain words:** Finds the voltage and current where a solar module gives the most power.

### noctSimpleTemperature

**In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating with a panel temperature rating.

### genericLinearTemperature

**In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating and wind cooling.

### panelEnergyDay

**In plain words:** Gives the clear-sky energy that one panel receives in one day, in one record. Use it when you want the answer for a whole task and not the small functions one by one.

Not in this language: abs, acos, asin, atan, atan2, call_batch, call_batch_f32, call_batch_stats, call_batch_stats_f32, cos, degrees, exp, exp_m1, faiman_temperature_batch, floor, from_f64, function_by_id, function_by_name, is_finite, is_nan, ln, ln_1p, max, min, powf, pvsyst_temperature_batch, radians, ross_temperature_batch, sin, sqrt, tan, to_f64

<!-- functions:end -->

## Release notes

This is the first release of the Swift package. It is for Swift 6 on Linux.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-solar/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-solar/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
