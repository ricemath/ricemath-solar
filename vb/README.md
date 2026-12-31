# RiceMath Solar for Visual Basic
**Languages:** [Rust](https://github.com/ricemath/ricemath-solar/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-solar/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-solar/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-solar/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-solar/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-solar/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-solar/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-solar/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-solar/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-solar/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-solar/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-solar/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-solar/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-solar/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-solar/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-solar/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-solar/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-solar/blob/main/vb/README.md)

This library helps you estimate sunlight on a solar panel.
It finds the Sun position, estimates sunlight on a sloped surface, and calculates panel temperature.
It is for VB.NET on .NET 10 or newer. Visual Basic calls the assembly `RiceMath.Solar` of the [C# and .NET](https://github.com/ricemath/ricemath-solar/blob/main/csharp/README.md) page: there is no second wrapper.
VBA in Office is not covered. For Excel, use the page [Excel](https://github.com/ricemath/ricemath-solar/blob/main/docs/excel.md).

## Install

Install the C# package used by Visual Basic:

```sh
dotnet add package RiceMath.Solar --version 0.1.2
```

If the registry does not have this version, build it from the source. Run these steps from the repository root:

```sh
cargo build --release -p ricemath-solar-capi
```

Add a project reference to the C# project in your `.vbproj` file:

```xml
<ItemGroup>
  <ProjectReference Include="csharp/src/RiceMath.Solar.csproj" />
</ItemGroup>
```

Set the path in `Include` so that it points to `csharp/src/RiceMath.Solar.csproj` of your copy of the repository.
Set the environment variable `RICEMATH_SOLAR_LIB` to the absolute path of the built C library.
The C library is `libricemath_solar_capi.so` on Linux, `libricemath_solar_capi.dylib` on macOS,
and `ricemath_solar_capi.dll` on Windows. It must match the version and the machine architecture of the assembly.

## Complete example

Save this as `Program.vb` in a project that has the reference:

```vb
Imports System
Imports System.Globalization
Imports RiceMath.Solar

Module Program
    Sub Main()
        Console.WriteLine("Julian day: " & Solar.JulianDay(2000, 1UI, 1.5).ToString("F1", CultureInfo.InvariantCulture))
        Try
            Solar.RelativeAirMass(-1.0)
        Catch problem As SolarException
            Console.WriteLine(problem.Kind.ToString() & ": " & problem.Field)
        End Try
    End Sub
End Module
```

Run it with `RICEMATH_SOLAR_LIB` set to the absolute path of the C library.
The output is:

```text
Julian day: 2451545.0
InvalidInput: zenith
```

## Errors

A failed call throws `SolarException`. A status code never reaches you as a number.
`Kind` is one of `InvalidInput`, `NoValue`, `NullPointer`, `Panic` or `UnknownError`.
`Field` names the input and `Reason` explains the failure.
Catch it with `Catch problem As SolarException`. The process keeps running after the exception.

## Numbers with a standard deviation

If you know the standard deviation of your measurements, give a `Measured(Value, StdDev)` for each input, in the order of the plain call.
The method has the same name and returns an `UncertainResult` with `Value`, `StdDev`, `Gradient` and `Warnings`.
`Measured.Exact(x)` is an exact input (`StdDev` 0). `StdDev` has the unit of its input.
A warning is not a failure: you get the full result. A note such as `near_limit` in `Warnings` says that an input is within 2 standard deviations of its limit.
A negative, infinite or NaN `StdDev` throws `SolarException` with `Kind` `InvalidStdDev` and `Field` `std_dev`.
Read the rules on the page of the [numbers with an uncertainty](https://github.com/ricemath/ricemath-solar/blob/main/docs/guide/numbers-with-an-uncertainty.md).

```vb
Dim r As UncertainResult = Solar.FaimanTemperature(
    New Measured(800.0, 5.0), Measured.Exact(25.0), Measured.Exact(2.0), Measured.Exact(25.0), Measured.Exact(6.0))
Console.WriteLine(r.Value.ToString("F4") & " +/- " & r.StdDev.ToString("F4"))
```

## Function table

Each name is a `Shared` method of the class `Solar` in the namespace `RiceMath.Solar`. A `Single` overload takes `Single` inputs. A `Measured` overload takes a value and a standard deviation for each input.

| Function | What it does |
| --- | --- |
| `JulianDay` | Turns a calendar date into a continuous day count. |
| `UnixToJulianDay` | Turns a computer time stamp into a continuous day count. |
| `SpaGeocentric` | Finds the Sun position as seen from the centre of Earth. |
| `SpaTopocentric` | Finds where the Sun appears in the sky at your site. |
| `SolarPosition` | Finds where the Sun appears in the sky at a place and time. |
| `SunRiseTransitSet` | Estimates sunrise, local solar noon and sunset for one day. |
| `HourAngle` | Tells you how far the Sun is from local solar noon. |
| `AnalyticSunPosition` | Finds a simple Sun direction from its seasonal position and time of day. |
| `SunsetHourAngle` | Finds how far after solar noon sunset occurs. |
| `DailyExtraterrestrialHorizontal` | Estimates the sunlight energy for a whole day before air weakens it. |
| `CosAngleOfIncidence` | Tells you how directly sunlight strikes a surface. |
| `RelativeAirMass` | Estimates how much air sunlight passes through. |
| `AbsoluteAirMass` | Adjusts the sunlight path through air for local pressure. |
| `ExtraterrestrialIrradiance` | Estimates sunlight power outside the air around Earth for a day of the year. |
| `TrackerIdealRotation` | Finds the turn that points a panel toward the Sun around one axis. |
| `TrackerRotation` | Finds a panel turn within its movement limits. |
| `TrackerSurface` | Tells you the slope and direction of a panel after a tracker turns it. |
| `ProfileAngle` | Finds the Sun height in a vertical slice across a panel row. |
| `MaskingAngle` | Finds how high the next row blocks the sky from a point on a panel. |
| `RowShadedFraction` | Estimates what part of a panel row is shaded by the row in front. |
| `MaskedSkyViewFactor` | Estimates how much sky light remains after another row blocks part of the view. |
| `HaurwitzGhi` | Estimates sunlight on level ground when the sky is clear. |
| `IneichenPerez` | Estimates direct and scattered sunlight under a clear sky. |
| `ClearnessIndex` | Compares sunlight on level ground with sunlight before it enters the air. |
| `AirmassKasten1966` | Estimates how much air the sunlight crosses compared with a Sun straight overhead. |
| `DiscKn` | Gives the share of outside-air direct sunlight that reaches the ground in the DISC model. |
| `Disc` | Splits measured sunlight on level ground into its direct beam part with the DISC model. |
| `ErbsDiffuseFraction` | Estimates the share of sunlight that comes from the sky rather than straight from the Sun. |
| `Erbs` | Splits measured sunlight on level ground into direct and scattered parts. |
| `BolandDiffuseFraction` | Estimates the share of sunlight that comes from the sky rather than straight from the Sun. |
| `Boland` | Splits measured sunlight on level ground into direct and scattered parts. |
| `OrgillHollandsDiffuseFraction` | Estimates the share of sunlight that comes from the sky rather than straight from the Sun. |
| `OrgillHollands` | Splits measured sunlight on level ground into direct and scattered parts. |
| `ClosureDni` | Finds direct sunlight when total and scattered sunlight are known. |
| `ClosureGhi` | Finds total sunlight on level ground from direct and scattered light. |
| `ClosureDhi` | Finds scattered sunlight when total and direct sunlight are known. |
| `ClearskyIndex` | Compares measured sunlight with a clear-sky estimate. |
| `IsotropicSkyDiffuse` | Estimates scattered sky light on a sloped panel. |
| `GroundDiffuse` | Estimates light that reflects from the ground onto a panel. |
| `BeamComponent` | Finds direct sunlight power on a panel with a given slope and direction. |
| `HayDaviesSkyDiffuse` | Estimates scattered sky light on a sloped panel with extra brightness around the Sun. |
| `ReindlSkyDiffuse` | Estimates scattered sky light on a sloped panel with extra brightness near the Sun and horizon. |
| `PerezSkyDiffuse` | Estimates scattered sky light on a sloped panel with the Perez 1990 model. |
| `PerezComponents` | Gives the three parts of the Perez sky light on a sloped panel: even, around the Sun and at the horizon. |
| `KlucherSkyDiffuse` | Estimates scattered sky light on a sloped panel with uneven sky brightness. |
| `KingSkyDiffuse` | Estimates scattered sky light on a sloped panel with a correction based on Sun height. |
| `AshraeIam` | Estimates how much light enters a panel when sunlight strikes at an angle. |
| `DeltaT` | Gives the difference between terrestrial time and universal time, in seconds, for a decimal year. |
| `MartinRuizIam` | Estimates how much light enters a panel when sunlight strikes at an angle. |
| `PhysicalIam` | Estimates how much light enters a panel when sunlight strikes at an angle. |
| `SchlickIam` | Estimates how much light enters a panel when sunlight strikes at an angle. |
| `SapmIam` | Estimates how much light enters a panel when sunlight strikes at an angle. |
| `TableIam` | Finds an angle loss factor from your own measurements. |
| `SandiaModuleTemperature` | Estimates how hot the panel back will get in sunlight. |
| `SandiaCellTemperature` | Estimates how hot the cells inside a panel will get in sunlight. |
| `FaimanTemperature` | Estimates how hot the panel will get in sunlight. |
| `PvsystTemperature` | Estimates how hot the cells inside a panel will get in sunlight. |
| `RossTemperature` | Estimates how hot the cells inside a panel will get in sunlight. |
| `NoctSimpleTemperature` | Estimates how hot the cells inside a panel will get in sunlight. |
| `GenericLinearTemperature` | Estimates how hot the cells inside a panel will get in sunlight. |
| `DesotoParameters` | Calculates the five circuit values of a solar module at the sunlight and cell temperature you give. |
| `CurrentAtVoltage` | Calculates the current a solar module gives at a terminal voltage. |
| `VoltageAtCurrent` | Calculates the voltage a solar module gives at a current. |
| `OpenCircuitVoltage` | Calculates the voltage of a solar module with no current. |
| `ShortCircuitCurrent` | Calculates the current of a solar module with no voltage. |
| `MaxPowerPoint` | Finds the voltage and current where a solar module gives the most power. |
| `Version` | Gives the version text of the C library. |
| `ErrorKind` | Turns a C status code from an error detail into an error kind. |
| `ErrorKindName` | Gives the C name of the error kind of a status code, such as `invalid_input`. |

## Functions

### JulianDay

**In plain words:** Turns a calendar date into a continuous day count. Use it to supply a time to a Sun position calculation.

### UnixToJulianDay

**In plain words:** Turns a computer time stamp into a continuous day count. Use it when your time is in seconds since 1970.

### SpaGeocentric

**In plain words:** Finds the Sun position as seen from the centre of Earth. Calculate it once when several sites need the position at the same time.

### SpaTopocentric

**In plain words:** Finds where the Sun appears in the sky at your site. Use it after you calculate the position from the centre of Earth.

### SolarPosition

**In plain words:** Finds where the Sun appears in the sky at a place and time. Use it to choose the direction of a panel.

### SunRiseTransitSet

**In plain words:** Estimates sunrise, local solar noon and sunset for one day. Use it to find the hours with daylight.

### HourAngle

**In plain words:** Tells you how far the Sun is from local solar noon. Use it before a simple Sun direction calculation.

### AnalyticSunPosition

**In plain words:** Finds a simple Sun direction from its seasonal position and time of day. Use it when you do not need air bending or observer-distance corrections.

### SunsetHourAngle

**In plain words:** Finds how far after solar noon sunset occurs. Use it to estimate day length without air bending.

### DailyExtraterrestrialHorizontal

**In plain words:** Estimates the sunlight energy for a whole day before air weakens it. Use it as a reference for daily sunlight on level ground.

### CosAngleOfIncidence

**In plain words:** Tells you how directly sunlight strikes a surface. Use it to compare panel directions.

### RelativeAirMass

**In plain words:** Estimates how much air sunlight passes through. Use it to estimate how strongly the air weakens sunlight.

### AbsoluteAirMass

**In plain words:** Adjusts the sunlight path through air for local pressure. Use it at a site above or below sea level.

### ExtraterrestrialIrradiance

**In plain words:** Estimates sunlight power outside the air around Earth for a day of the year. Use it as the starting light level for a sunlight model.

### TrackerIdealRotation

**In plain words:** Finds the turn that points a panel toward the Sun around one axis. Use it before you apply movement limits or row shade control.

### TrackerRotation

**In plain words:** Finds a panel turn within its movement limits. You can also reduce shade between rows.

### TrackerSurface

**In plain words:** Tells you the slope and direction of a panel after a tracker turns it. Use these angles to calculate light on the panel.

### ProfileAngle

**In plain words:** Finds the Sun height in a vertical slice across a panel row. Use it to calculate shade from the row in front.

### MaskingAngle

**In plain words:** Finds how high the next row blocks the sky from a point on a panel. Use it to estimate lost sky light.

### RowShadedFraction

**In plain words:** Estimates what part of a panel row is shaded by the row in front. Use it for long rows on flat ground.

### MaskedSkyViewFactor

**In plain words:** Estimates how much sky light remains after another row blocks part of the view. Use it to reduce sky light on a fixed row.

### HaurwitzGhi

**In plain words:** Estimates sunlight on level ground when the sky is clear. Use it when only the Sun height is available.

### IneichenPerez

**In plain words:** Estimates direct and scattered sunlight under a clear sky. Use it when you know the site height and air clarity.

### ClearnessIndex

**In plain words:** Compares sunlight on level ground with sunlight before it enters the air. Use it to estimate the share of scattered light.

### AirmassKasten1966

**In plain words:** Estimates how much air the sunlight crosses compared with a Sun straight overhead. Use it as the air mass input of the DISC model.

### DiscKn

**In plain words:** Gives the share of outside-air direct sunlight that reaches the ground in the DISC model. Use it when you already have the clearness index and the air mass.

### Disc

**In plain words:** Splits measured sunlight on level ground into its direct beam part with the DISC model. Use it with hourly data when you want direct normal irradiance.

### ErbsDiffuseFraction

**In plain words:** Estimates the share of sunlight that comes from the sky rather than straight from the Sun. Use it with an existing clearness index and the Erbs model.

### Erbs

**In plain words:** Splits measured sunlight on level ground into direct and scattered parts. Use it when you have total sunlight but need both parts with the Erbs model.

### BolandDiffuseFraction

**In plain words:** Estimates the share of sunlight that comes from the sky rather than straight from the Sun. Use it with an existing clearness index and the Boland model.

### Boland

**In plain words:** Splits measured sunlight on level ground into direct and scattered parts. Use it when you have total sunlight but need both parts with the Boland model.

### OrgillHollandsDiffuseFraction

**In plain words:** Estimates the share of sunlight that comes from the sky rather than straight from the Sun. Use it with an existing clearness index and the Orgill and Hollands model.

### OrgillHollands

**In plain words:** Splits measured sunlight on level ground into direct and scattered parts. Use it when you have total sunlight but need both parts with the Orgill and Hollands model.

### ClosureDni

**In plain words:** Finds direct sunlight when total and scattered sunlight are known. Use it to fill a missing measurement.

### ClosureGhi

**In plain words:** Finds total sunlight on level ground from direct and scattered light. Use it to combine the two measured parts.

### ClosureDhi

**In plain words:** Finds scattered sunlight when total and direct sunlight are known. Use it to fill a missing measurement.

### ClearskyIndex

**In plain words:** Compares measured sunlight with a clear-sky estimate. Use it to see how much clouds reduce sunlight.

### IsotropicSkyDiffuse

**In plain words:** Estimates scattered sky light on a sloped panel. Use it when you assume the sky is equally bright in every direction.

### GroundDiffuse

**In plain words:** Estimates light that reflects from the ground onto a panel. Add it to the direct and sky light on the panel.

### BeamComponent

**In plain words:** Finds direct sunlight power on a panel with a given slope and direction. Use it to account for light that strikes at an angle.

### HayDaviesSkyDiffuse

**In plain words:** Estimates scattered sky light on a sloped panel with extra brightness around the Sun. Use it as the Hay and Davies alternative to a uniformly bright sky.

### ReindlSkyDiffuse

**In plain words:** Estimates scattered sky light on a sloped panel with extra brightness near the Sun and horizon. Use it as the Reindl alternative to a uniformly bright sky.

### PerezSkyDiffuse

**In plain words:** Estimates scattered sky light on a sloped panel with the Perez 1990 model. Use it when you want the model that most solar energy programs use as the standard.

### PerezComponents

**In plain words:** Gives the three parts of the Perez sky light on a sloped panel: even, around the Sun and at the horizon.

### KlucherSkyDiffuse

**In plain words:** Estimates scattered sky light on a sloped panel with uneven sky brightness. Use it as the Klucher alternative to a uniformly bright sky.

### KingSkyDiffuse

**In plain words:** Estimates scattered sky light on a sloped panel with a correction based on Sun height. Use it as the King alternative to a uniformly bright sky.

### AshraeIam

**In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the ASHRAE model to adjust direct light for this loss.

### DeltaT

**In plain words:** Gives the difference between terrestrial time and universal time, in seconds, for a decimal year. Pass the result as `delta_t` to the Sun position functions.

### MartinRuizIam

**In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the Martin and Ruiz model to adjust direct light for this loss.

### PhysicalIam

**In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the physical glass model to adjust direct light for this loss.

### SchlickIam

**In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the Schlick model to adjust direct light for this loss.

### SapmIam

**In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the Sandia polynomial model to adjust direct light for this loss.

### TableIam

**In plain words:** Finds an angle loss factor from your own measurements. Use it when you have a table for the panel instead of model coefficients.

### SandiaModuleTemperature

**In plain words:** Estimates how hot the panel back will get in sunlight. Use it to account for sunlight heating and wind cooling.

### SandiaCellTemperature

**In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating and wind cooling.

### FaimanTemperature

**In plain words:** Estimates how hot the panel will get in sunlight. Use it to account for sunlight heating and wind cooling.

### PvsystTemperature

**In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating and wind cooling.

### RossTemperature

**In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating with a panel temperature rating.

### NoctSimpleTemperature

**In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating with a panel temperature rating.

### GenericLinearTemperature

**In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating and wind cooling.

### DesotoParameters

**In plain words:** Calculates the five circuit values of a solar module at the sunlight and cell temperature you give.

### CurrentAtVoltage

**In plain words:** Calculates the current a solar module gives at a terminal voltage.

### VoltageAtCurrent

**In plain words:** Calculates the voltage a solar module gives at a current.

### OpenCircuitVoltage

**In plain words:** Calculates the voltage of a solar module with no current.

### ShortCircuitCurrent

**In plain words:** Calculates the current of a solar module with no voltage.

### MaxPowerPoint

**In plain words:** Finds the voltage and current where a solar module gives the most power.

### Version

**In plain words:** Gives the version text of the C library.

### ErrorKind

**In plain words:** Turns a C status code from an error detail into an error kind.

### ErrorKindName

**In plain words:** Gives the C name of the error kind of a status code, such as `invalid_input`.

## C function coverage

Not in this language: faiman_temperature_batch, pvsyst_temperature_batch, ross_temperature_batch, from_f64, to_f64, abs, min, max, floor, sqrt, powf, exp, exp_m1, ln, ln_1p, sin, cos, tan, asin, acos, atan, atan2, radians, degrees, is_nan, is_finite

## Release notes

Release notes are listed in the repository changelog.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-solar/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-solar/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
