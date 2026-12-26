# Ada library

**Languages:** [Rust](https://github.com/ricemath/ricemath-solar/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-solar/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-solar/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-solar/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-solar/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-solar/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-solar/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-solar/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-solar/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-solar/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-solar/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-solar/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-solar/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-solar/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-solar/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-solar/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-solar/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-solar/blob/main/docs/pages/under-construction.md#vb)

The Ada package `Ricemath_Solar` is a native Ada 2022 port of the Rust crate `ricemath-solar`. It tells you where the Sun is for a place and time. It estimates how much sunlight reaches a solar panel. It also estimates how hot the panel gets. Use it to plan a solar energy system. For example, you can compare a flat panel with one that slopes toward the south.

The library has no dependency. An error is a value, not an exception.

## Install

The Ada library is not on the Alire index yet. Use a copy of this repository.

With [Alire](https://alire.ada.dev/), make a copy of the repository. In your crate, run this command. The crate name is the name in `ada/alire.toml`. Replace `<path of the copy>` with the path of your copy:

```sh
git clone https://github.com/ricemath/ricemath-solar
alr with ricemath_solar --use=<path of the copy>/ada
```

Or use the project file `ada/ricemath_solar.gpr` with `gprbuild`. Add it to your project file:

```ada
with "path/to/ricemath-solar/ada/ricemath_solar.gpr";
```

The code needs a GNAT compiler with Ada 2022 support. The project sets the compiler switches itself.

## Units and types

Angles are in degrees. Irradiance is in W/m². Temperature is in °C. Wind speed is in m/s. Pressure is in Pa. Height is in metres. Time is in Julian days, in days, or in seconds, as each function says.

Most models are in a generic package `Generic_Models` with one parameter `Real`. Create it for `Float` or for `Long_Float`:

```ada
package Temperature is new
  Ricemath_Solar.Cell_Temperature.Generic_Models (Long_Float);
```

The functions of `Time`, `Spa_Geocentric`, `Spa_Topocentric` and `Position` use `Long_Float` only. Some of them are not generic.

## Errors

Each function returns a `Result` record. When `Ok` is `True`, the field `Value` holds the answer. When `Ok` is `False`, the field `Failure` holds an `Error`. The kind of the error is `Invalid_Input` (an input breaks its rule; `Name` and `Reason` tell which) or `No_Value` (the result is not a finite number). Functions that return several numbers use `Components_Result`, `Topocentric_Result` and similar records with the same fields. `Ricemath_Solar.Display` gives the text of the Rust crate: `invalid input NAME: REASON` or `no value: REASON`.

## Functions

### Absolute_Air_Mass

**In plain words:** Adjusts the sunlight path through air for local pressure. Use it at a site above or below sea level.

**Ada call:**

```ada
function Absolute_Air_Mass (Relative_Air_Mass, Pressure : Real) return Result;
```

It is in the package `Ricemath_Solar.Geometry` (`Generic_Models`).

**Inputs and units:**

- `relative_air_mass`: dimensionless; uncorrected air mass; greater than 0.
- `pressure`: Pa; local air pressure; greater than 0.

**Result:** Pressure-corrected air mass, dimensionless. The type is `Result`.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite. The error is in the field `Failure`.

**Example:**

```ada
R : constant Model.Result := Model.Absolute_Air_Mass (Relative_Air_Mass, Pressure);
```

### Airmass_Kasten1966

**In plain words:** Estimates how much air the sunlight crosses compared with a Sun straight overhead. Use it as the air mass input of the DISC model.

**Ada call:**

```ada
function Airmass_Kasten1966 (Zenith : Real) return Result;
```

It is in the package `Ricemath_Solar.Disc` (`Generic_Models`).

**Inputs and units:**

- `zenith`: degrees; apparent zenith angle of the Sun; [0, 90).

**Result:** The relative air mass, no unit, at least 1. The type is `Result`.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite. The error is in the field `Failure`.

**Example:**

```ada
R : constant Model.Result := Model.Airmass_Kasten1966 (Zenith);
```

### Analytic_Sun_Position

**In plain words:** Finds a simple Sun direction from its seasonal position and time of day. Use it when you do not need air bending or observer-distance corrections.

**Ada call:**

```ada
function Analytic_Sun_Position (Latitude, Declination, Hour_Angle : Real) return Pair_Result;
```

It is in the package `Ricemath_Solar.Position` (`Generic_Models`).

**Inputs and units:**

- `latitude`: degrees north; site latitude; [-90, 90].
- `declination`: degrees; Sun angle north of the equator; [-24, 24].
- `hour_angle`: degrees; Sun angle relative to local noon; [-180, 180].

**Result:** Pair (zenith, azimuth) in degrees; azimuth [0, 360), using the SPA direction convention at straight up or straight down. The type is `Pair_Result`.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite. The error is in the field `Failure`.

**Example:**

```ada
R : constant Model.Result := Model.Analytic_Sun_Position (Latitude, Declination, Hour_Angle);
```

### Ashrae_Iam

**In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the ASHRAE model to adjust direct light for this loss.

**Ada call:**

```ada
function Ashrae_Iam (Aoi, B0 : Real) return Result;
```

It is in the package `Ricemath_Solar.Iam` (`Generic_Models`).

**Inputs and units:**

- `aoi`: degrees from the surface normal; light entry angle; [0, 180].
- `b0`: dimensionless; angle-loss coefficient; at least 0.

**Result:** IAM, dimensionless; zero at AOI at least 90 degrees. The type is `Result`.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite. The error is in the field `Failure`.

**Example:**

```ada
R : constant Model.Result := Model.Ashrae_Iam (Aoi, B0);
```

### Beam_Component

**In plain words:** Finds direct sunlight power on a panel with a given slope and direction. Use it to account for light that strikes at an angle.

**Ada call:**

```ada
function Beam_Component (Surface_Tilt, Surface_Azimuth : Real; Solar_Zenith, Solar_Azimuth, Dni : Real) return Result;
```

It is in the package `Ricemath_Solar.Transposition` (`Generic_Models`).

**Inputs and units:**

- `surface_tilt`: degrees; surface slope; [0, 180].
- `surface_azimuth`: degrees eastward from north; surface direction; [-360, 360].
- `solar_zenith`: degrees from vertical; Sun position; [0, 180].
- `solar_azimuth`: degrees eastward from north; Sun direction; [-360, 360].
- `dni`: W/m²; direct sunlight on a surface facing the Sun; at least 0.

**Result:** Beam irradiance on the panel, in the input irradiance unit; zero for light from behind. The type is `Result`.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite. The error is in the field `Failure`.

**Example:**

```ada
R : constant Model.Result := Model.Beam_Component (Surface_Tilt, Surface_Azimuth, Solar_Zenith, Solar_Azimuth, Dni);
```

### Boland

**In plain words:** Splits measured sunlight on level ground into direct and scattered parts. Use it when you have total sunlight but need both parts with the Boland model.

**Ada call:**

```ada
function Boland (Ghi, Zenith, Dni_Extra, A, B : Real) return Components_Result;
```

It is in the package `Ricemath_Solar.Decomposition` (`Generic_Models`).

**Inputs and units:**

- `ghi`: W/m²; all sunlight on a horizontal surface; at least 0.
- `zenith`: degrees from vertical; Sun position; [0, 180].
- `dni_extra`: W/m²; direct sunlight outside the atmosphere; greater than 0.
- `a`: dimensionless; model fit coefficient; any finite value.
- `b`: dimensionless; model fit coefficient; any finite value.

**Result:** `Components` with ghi, dni and dhi in the input irradiance unit; at zenith at least 87 degrees dni is zero and dhi equals ghi. The type is `Components_Result`.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite. The error is in the field `Failure`.

**Example:**

```ada
R : constant Model.Result := Model.Boland (Ghi, Zenith, Dni_Extra, A, B);
```

### Boland_Diffuse_Fraction

**In plain words:** Estimates the share of sunlight that comes from the sky rather than straight from the Sun. Use it with an existing clearness index and the Boland model.

**Ada call:**

```ada
function Boland_Diffuse_Fraction (Clearness_Index, A, B : Real) return Result;
```

It is in the package `Ricemath_Solar.Decomposition` (`Generic_Models`).

**Inputs and units:**

- `clearness_index`: dimensionless; sunlight fraction relative to outside the atmosphere; [0, 1].
- `a`: dimensionless; model fit coefficient; any finite value.
- `b`: dimensionless; model fit coefficient; any finite value.

**Result:** Diffuse fraction, dimensionless. The type is `Result`.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite. The error is in the field `Failure`.

**Example:**

```ada
R : constant Model.Result := Model.Boland_Diffuse_Fraction (Clearness_Index, A, B);
```

### Clearness_Index

**In plain words:** Compares sunlight on level ground with sunlight before it enters the air. Use it to estimate the share of scattered light.

**Ada call:**

```ada
function Clearness_Index (Ghi, Zenith, Dni_Extra : Real) return Result;
```

It is in the package `Ricemath_Solar.Decomposition` (`Generic_Models`).

**Inputs and units:**

- `ghi`: W/m²; all sunlight on a horizontal surface; at least 0.
- `zenith`: degrees from vertical; Sun position; [0, 180].
- `dni_extra`: W/m²; direct sunlight outside the atmosphere; greater than 0.

**Result:** Clearness index, dimensionless, capped at 1. The type is `Result`.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite. The error is in the field `Failure`.

**Example:**

```ada
R : constant Model.Result := Model.Clearness_Index (Ghi, Zenith, Dni_Extra);
```

### Clearsky_Index

**In plain words:** Compares measured sunlight with a clear-sky estimate. Use it to see how much clouds reduce sunlight.

**Ada call:**

```ada
function Clearsky_Index (Ghi, Clearsky_Ghi, Max_Index : Real) return Result;
```

It is in the package `Ricemath_Solar.Decomposition` (`Generic_Models`).

**Inputs and units:**

- `ghi`: W/m²; all sunlight on a horizontal surface; at least 0.
- `clearsky_ghi`: W/m²; modelled clear-sky horizontal sunlight; at least 0.
- `max_index`: dimensionless; upper limit for the returned ratio; greater than 0.

**Result:** Dimensionless ratio capped at max_index; zero if clearsky_ghi is zero. The type is `Result`.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite. The error is in the field `Failure`.

**Example:**

```ada
R : constant Model.Result := Model.Clearsky_Index (Ghi, Clearsky_Ghi, Max_Index);
```

### Closure_Dhi

**In plain words:** Finds scattered sunlight when total and direct sunlight are known. Use it to fill a missing measurement.

**Ada call:**

```ada
function Closure_Dhi (Ghi, Dni, Zenith : Real) return Result;
```

It is in the package `Ricemath_Solar.Decomposition` (`Generic_Models`).

**Inputs and units:**

- `ghi`: W/m²; all sunlight on a horizontal surface; at least 0.
- `dni`: W/m²; direct sunlight on a surface facing the Sun; at least 0.
- `zenith`: degrees from vertical; Sun position; [0, 180].

**Result:** DHI in the input irradiance unit. The type is `Result`.

**It fails when:** An input breaks its stated rule, the calculated scattered light is negative, or the result is not finite. The error is in the field `Failure`.

**Example:**

```ada
R : constant Model.Result := Model.Closure_Dhi (Ghi, Dni, Zenith);
```

### Closure_Dni

**In plain words:** Finds direct sunlight when total and scattered sunlight are known. Use it to fill a missing measurement.

**Ada call:**

```ada
function Closure_Dni (Ghi, Dhi, Zenith : Real) return Result;
```

It is in the package `Ricemath_Solar.Decomposition` (`Generic_Models`).

**Inputs and units:**

- `ghi`: W/m²; all sunlight on a horizontal surface; at least 0.
- `dhi`: W/m²; scattered horizontal sunlight; [0, ghi].
- `zenith`: degrees from vertical; Sun position; [0, 180].

**Result:** DNI in the input irradiance unit. The type is `Result`.

**It fails when:** An input breaks its stated rule, zenith is at least 90 degrees, or the result is not finite. The error is in the field `Failure`.

**Example:**

```ada
R : constant Model.Result := Model.Closure_Dni (Ghi, Dhi, Zenith);
```

### Airmass_Kasten1966

**In plain words:** Estimates how much air the sunlight crosses compared with a Sun straight overhead. Use it as the air mass input of the DISC model.

**Ada call:**

```ada
function Airmass_Kasten1966 (Zenith : Real) return Result;
```

It is in the package `Ricemath_Solar.Decomposition` (`Generic_Models`). It computes in `Long_Float` and rounds once to `Real`.

**Inputs and units:**

- `zenith`: degrees from vertical; Sun position; [0, 90).

**Result:** Relative air mass, dimensionless, at least 1. The type is `Result`.

**It fails when:** `zenith` is not finite or is outside [0, 90), or the result is not finite. The error is in the field `Failure`.

**Example:**

```ada
R : constant Model.Result := Model.Airmass_Kasten1966 (Zenith);
```

### Disc_Kn

**In plain words:** Gives the share of outside-air direct sunlight that reaches the ground in the DISC model. Use it when you already have the clearness index and the air mass.

**Ada call:**

```ada
function Disc_Kn (Kt, Airmass : Real) return Result;
```

It is in the package `Ricemath_Solar.Decomposition` (`Generic_Models`). It computes in `Long_Float` and rounds once to `Real`.

**Inputs and units:**

- `kt`: dimensionless; clearness index GHI / (I0n cos Z); [0, 1].
- `airmass`: dimensionless; absolute air mass; greater than 0 (values above 12 are set to 12).

**Result:** Direct beam transmittance `Kn`, dimensionless, at least 0. The type is `Result`.

**It fails when:** An input breaks its stated rule, or the result is not finite. The error is in the field `Failure`.

**Example:**

```ada
R : constant Model.Result := Model.Disc_Kn (Kt, Airmass);
```

### Disc

**In plain words:** Splits measured sunlight on level ground into its direct beam part with the DISC model. Use it with hourly data when you want direct normal irradiance.

**Ada call:**

```ada
function Disc (Ghi, Zenith, I0_Normal, Airmass_Absolute : Real) return Result;
```

It is in the package `Ricemath_Solar.Decomposition` (`Generic_Models`). It computes in `Long_Float` and rounds once to `Real`.

**Inputs and units:**

- `ghi`: W/m²; all sunlight on a horizontal surface; at least 0.
- `zenith`: degrees from vertical; Sun position; [0, 90).
- `i0_normal`: W/m²; direct sunlight outside the atmosphere on a surface facing the Sun; greater than 0.
- `airmass_absolute`: dimensionless; absolute air mass; greater than 0 (values above 12 are set to 12).

**Result:** Direct normal irradiance in W/m², at least 0; zero when `ghi` is zero. The type is `Result`.

**It fails when:** An input breaks its stated rule, or the result is not finite. The error is in the field `Failure`.

**Example:**

```ada
R : constant Model.Result := Model.Disc (Ghi, Zenith, I0_Normal, Airmass_Absolute);
```

### Closure_Ghi

**In plain words:** Finds total sunlight on level ground from direct and scattered light. Use it to combine the two measured parts.

**Ada call:**

```ada
function Closure_Ghi (Dni, Dhi, Zenith : Real) return Result;
```

It is in the package `Ricemath_Solar.Decomposition` (`Generic_Models`).

**Inputs and units:**

- `dni`: W/m²; direct sunlight on a surface facing the Sun; at least 0.
- `dhi`: W/m²; scattered sunlight on a horizontal surface; at least 0.
- `zenith`: degrees from vertical; Sun position; [0, 180].

**Result:** GHI in the input irradiance unit. The type is `Result`.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite. The error is in the field `Failure`.

**Example:**

```ada
R : constant Model.Result := Model.Closure_Ghi (Dni, Dhi, Zenith);
```

### Cos_Angle_Of_Incidence

**In plain words:** Tells you how directly sunlight strikes a surface. Use it to compare panel directions.

**Ada call:**

```ada
function Cos_Angle_Of_Incidence (Surface_Tilt, Surface_Azimuth, Solar_Zenith, Solar_Azimuth : Real) return Result;
```

It is in the package `Ricemath_Solar.Geometry` (`Generic_Models`).

**Inputs and units:**

- `surface_tilt`: degrees; surface slope; [0, 180].
- `surface_azimuth`: degrees eastward from north; surface direction; [-360, 360].
- `solar_zenith`: degrees from vertical; Sun position; [0, 180].
- `solar_azimuth`: degrees eastward from north; Sun direction; [-360, 360].

**Result:** Dimensionless cosine in [-1, 1]; negative means the Sun is behind the surface. The type is `Result`.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite. The error is in the field `Failure`.

**Example:**

```ada
R : constant Model.Result := Model.Cos_Angle_Of_Incidence (Surface_Tilt, Surface_Azimuth, Solar_Zenith, Solar_Azimuth);
```

### Daily_Extraterrestrial_Horizontal

**In plain words:** Estimates the sunlight energy for a whole day before air weakens it. Use it as a reference for daily sunlight on level ground.

**Ada call:**

```ada
function Daily_Extraterrestrial_Horizontal (Latitude, Declination, Dni_Extra : Real) return Result;
```

It is in the package `Ricemath_Solar.Position` (`Generic_Models`).

**Inputs and units:**

- `latitude`: degrees north; site latitude; [-90, 90].
- `declination`: degrees; Sun angle north of the equator; [-24, 24].
- `dni_extra`: W/m²; sunlight outside the atmosphere, held constant for the day; at least 0.

**Result:** Daily horizontal irradiation in Wh/m². The type is `Result`.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite. The error is in the field `Failure`.

**Example:**

```ada
R : constant Model.Result := Model.Daily_Extraterrestrial_Horizontal (Latitude, Declination, Dni_Extra);
```

### Disc

**In plain words:** Splits measured sunlight on level ground into its direct beam part with the DISC model. Use it with hourly data when you want direct normal irradiance.

**Ada call:**

```ada
function Disc
  (Ghi, Zenith, I0_Normal, Airmass_Absolute : Real) return Result;
```

It is in the package `Ricemath_Solar.Disc` (`Generic_Models`).

**Inputs and units:**

- `ghi`: W/m2; all sunlight on a horizontal surface; at least 0.
- `zenith`: degrees; apparent zenith angle of the Sun; [0, 90).
- `i0_normal`: W/m2; direct sunlight outside the atmosphere on a surface facing the Sun; above 0.
- `airmass_absolute`: no unit; absolute air mass; above 0 (above 12 is set to 12).

**Result:** The direct normal irradiance in W/m2, at least 0; zero when `ghi` is zero. The type is `Result`.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite. The error is in the field `Failure`.

**Example:**

```ada
R : constant Model.Result :=
  Model.Disc (Ghi, Zenith, I0_Normal, Airmass_Absolute);
```

### Disc_Kn

**In plain words:** Gives the share of outside-air direct sunlight that reaches the ground in the DISC model. Use it when you already have the clearness index and the air mass.

**Ada call:**

```ada
function Disc_Kn (Kt, Airmass : Real) return Result;
```

It is in the package `Ricemath_Solar.Disc` (`Generic_Models`).

**Inputs and units:**

- `kt`: no unit; clearness index; [0, 1].
- `airmass`: no unit; absolute air mass; above 0 (above 12 is set to 12).

**Result:** The direct beam transmittance Kn, no unit, at least 0. The type is `Result`.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite. The error is in the field `Failure`.

**Example:**

```ada
R : constant Model.Result := Model.Disc_Kn (Kt, Airmass);
```

### Erbs

**In plain words:** Splits measured sunlight on level ground into direct and scattered parts. Use it when you have total sunlight but need both parts with the Erbs model.

**Ada call:**

```ada
function Erbs (Ghi, Zenith, Dni_Extra : Real) return Components_Result;
```

It is in the package `Ricemath_Solar.Decomposition` (`Generic_Models`).

**Inputs and units:**

- `ghi`: W/m²; all sunlight on a horizontal surface; at least 0.
- `zenith`: degrees from vertical; Sun position; [0, 180].
- `dni_extra`: W/m²; direct sunlight outside the atmosphere; greater than 0.

**Result:** `Components` with ghi, dni and dhi in the input irradiance unit; at zenith at least 87 degrees dni is zero and dhi equals ghi. The type is `Components_Result`.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite. The error is in the field `Failure`.

**Example:**

```ada
R : constant Model.Result := Model.Erbs (Ghi, Zenith, Dni_Extra);
```

### Erbs_Diffuse_Fraction

**In plain words:** Estimates the share of sunlight that comes from the sky rather than straight from the Sun. Use it with an existing clearness index and the Erbs model.

**Ada call:**

```ada
function Erbs_Diffuse_Fraction (Clearness_Index : Real) return Result;
```

It is in the package `Ricemath_Solar.Decomposition` (`Generic_Models`).

**Inputs and units:**

- `clearness_index`: dimensionless; sunlight fraction relative to outside the atmosphere; [0, 1].

**Result:** Diffuse fraction, dimensionless. The type is `Result`.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite. The error is in the field `Failure`.

**Example:**

```ada
R : constant Model.Result := Model.Erbs_Diffuse_Fraction (Clearness_Index);
```

### Extraterrestrial_Irradiance

**In plain words:** Estimates sunlight power outside the air around Earth for a day of the year. Use it as the starting light level for a sunlight model.

**Ada call:**

```ada
function Extraterrestrial_Irradiance (Day_Of_Year, Solar_Constant : Real) return Result;
```

It is in the package `Ricemath_Solar.Geometry` (`Generic_Models`).

**Inputs and units:**

- `day_of_year`: days; January 1 at midnight is 1; [1, 367).
- `solar_constant`: W/m²; reference sunlight power; greater than 0.

**Result:** Direct normal irradiance in W/m². The type is `Result`.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite. The error is in the field `Failure`.

**Example:**

```ada
R : constant Model.Result := Model.Extraterrestrial_Irradiance (Day_Of_Year, Solar_Constant);
```

### Faiman_Temperature

**In plain words:** Estimates how hot the panel will get in sunlight. Use it to account for sunlight heating and wind cooling.

**Ada call:**

```ada
function Faiman_Temperature (Poa, Air, Wind, U0, U1 : Real) return Result;
```

It is in the package `Ricemath_Solar.Cell_Temperature` (`Generic_Models`).

**Inputs and units:**

- `poa_global`: W/m²; all sunlight on the panel; at least 0.
- `temp_air`: °C; surrounding air temperature; any finite value.
- `wind_speed`: m/s; wind speed; at least 0.
- `u0`: W/(m²·K); heat loss without wind; greater than 0.
- `u1`: W/(m²·K) per m/s; added heat loss from wind; at least 0.

**Result:** Temperature in °C. The type is `Result`.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite. The error is in the field `Failure`.

**Example:**

```ada
R : constant Model.Result := Model.Faiman_Temperature (Poa, Air, Wind, U0, U1);
```

### Generic_Linear_Temperature

**In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating and wind cooling.

**Ada call:**

```ada
function Generic_Linear_Temperature (Poa, Air, Wind, U0, U1, Eff, Absorp : Real) return Result;
```

It is in the package `Ricemath_Solar.Cell_Temperature` (`Generic_Models`).

**Inputs and units:**

- `poa_global`: W/m²; all sunlight on the panel; at least 0.
- `temp_air`: °C; surrounding air temperature; any finite value.
- `wind_speed`: m/s; wind speed; at least 0.
- `u_const`: W/(m²·K); heat loss without wind; greater than 0.
- `du_wind`: W/(m²·K) per m/s; added heat loss from wind; at least 0.
- `module_efficiency`: dimensionless; fraction converted to electricity; [0, 1).
- `absorptance`: dimensionless; fraction absorbed; [T::MIN_POSITIVE, 1].

**Result:** Temperature in °C. The type is `Result`.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite. The error is in the field `Failure`.

**Example:**

```ada
R : constant Model.Result := Model.Generic_Linear_Temperature (Poa, Air, Wind, U0, U1, Eff, Absorp);
```

### Ground_Diffuse

**In plain words:** Estimates light that reflects from the ground onto a panel. Add it to the direct and sky light on the panel.

**Ada call:**

```ada
function Ground_Diffuse (Surface_Tilt, Ghi, Albedo : Real) return Result;
```

It is in the package `Ricemath_Solar.Transposition` (`Generic_Models`).

**Inputs and units:**

- `surface_tilt`: degrees; surface slope; [0, 180].
- `ghi`: W/m²; all sunlight on a horizontal surface; at least 0.
- `albedo`: dimensionless; fraction reflected by the ground; [0, 1].

**Result:** Ground-reflected irradiance on the panel, in the input irradiance unit. The type is `Result`.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite. The error is in the field `Failure`.

**Example:**

```ada
R : constant Model.Result := Model.Ground_Diffuse (Surface_Tilt, Ghi, Albedo);
```

### Haurwitz_Ghi

**In plain words:** Estimates sunlight on level ground when the sky is clear. Use it when only the Sun height is available.

**Ada call:**

```ada
function Haurwitz_Ghi (Zenith : Real) return Result;
```

It is in the package `Ricemath_Solar.Clearsky` (`Generic_Models`).

**Inputs and units:**

- `zenith`: degrees from vertical; Sun position; [0, 180].

**Result:** GHI in W/m²; zero at zenith at least 90 degrees. The type is `Result`.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite. The error is in the field `Failure`.

**Example:**

```ada
R : constant Model.Result := Model.Haurwitz_Ghi (Zenith);
```

### Hay_Davies_Sky_Diffuse

**In plain words:** Estimates scattered sky light on a sloped panel with extra brightness around the Sun. Use it as the Hay and Davies alternative to a uniformly bright sky.

**Ada call:**

```ada
function Hay_Davies_Sky_Diffuse (Surface_Tilt, Surface_Azimuth, Solar_Zenith, Solar_Azimuth : Real; Dni, Dhi, Dni_Extra : Real) return Result;
```

It is in the package `Ricemath_Solar.Transposition` (`Generic_Models`).

**Inputs and units:**

- `surface_tilt`: degrees; surface slope; [0, 180].
- `surface_azimuth`: degrees eastward from north; surface direction; [-360, 360].
- `solar_zenith`: degrees from vertical; Sun position; [0, 180].
- `solar_azimuth`: degrees eastward from north; Sun direction; [-360, 360].
- `dni`: W/m²; direct sunlight on a surface facing the Sun; at least 0.
- `dhi`: W/m²; scattered sunlight on a horizontal surface; at least 0.
- `dni_extra`: W/m²; direct sunlight outside the atmosphere; greater than 0.

**Result:** Sky diffuse irradiance on the panel, in the input irradiance unit. The type is `Result`.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite. The error is in the field `Failure`.

**Example:**

```ada
R : constant Model.Result := Model.Hay_Davies_Sky_Diffuse (Surface_Tilt, Surface_Azimuth, Solar_Zenith, Solar_Azimuth, Dni, Dhi, Dni_Extra);
```

### Hour_Angle

**In plain words:** Tells you how far the Sun is from local solar noon. Use it before a simple Sun direction calculation.

**Ada call:**

```ada
function Hour_Angle (Hours_Ut, Longitude, Equation_Of_Time : Real) return Result;
```

It is in the package `Ricemath_Solar.Position` (`Generic_Models`).

**Inputs and units:**

- `hours_ut`: UT hours since midnight; [0, 24].
- `longitude`: degrees east; site longitude; [-180, 180].
- `equation_of_time`: minutes; apparent minus mean solar time; [-30, 30].

**Result:** Hour angle in degrees, [-180, 180). The type is `Result`.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite. The error is in the field `Failure`.

**Example:**

```ada
R : constant Model.Result := Model.Hour_Angle (Hours_Ut, Longitude, Equation_Of_Time);
```

### Ineichen_Perez

**In plain words:** Estimates direct and scattered sunlight under a clear sky. Use it when you know the site height and air clarity.

**Ada call:**

```ada
function Ineichen_Perez (Zenith, Air_Mass, Linke_Turbidity, Altitude, Dni_Extra : Real) return Components_Result;
```

It is in the package `Ricemath_Solar.Clearsky` (`Generic_Models`).

**Inputs and units:**

- `zenith`: degrees from vertical; Sun position; [0, 180].
- `air_mass`: dimensionless; pressure-corrected air mass; greater than 0.
- `linke_turbidity`: dimensionless; air weakening factor; at least 1.
- `altitude`: m above sea level; site height; [-1000, 10000].
- `dni_extra`: W/m²; direct sunlight outside the atmosphere; greater than 0.

**Result:** `Components` with ghi, dni and dhi in W/m²; all zero at zenith at least 90 degrees. The type is `Components_Result`.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite. The error is in the field `Failure`.

**Example:**

```ada
R : constant Model.Result := Model.Ineichen_Perez (Zenith, Air_Mass, Linke_Turbidity, Altitude, Dni_Extra);
```

### Isotropic_Sky_Diffuse

**In plain words:** Estimates scattered sky light on a sloped panel. Use it when you assume the sky is equally bright in every direction.

**Ada call:**

```ada
function Isotropic_Sky_Diffuse (Surface_Tilt, Dhi : Real) return Result;
```

It is in the package `Ricemath_Solar.Transposition` (`Generic_Models`).

**Inputs and units:**

- `surface_tilt`: degrees; surface slope; [0, 180].
- `dhi`: W/m²; scattered sunlight on a horizontal surface; at least 0.

**Result:** Sky diffuse irradiance on the panel, in the input irradiance unit. The type is `Result`.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite. The error is in the field `Failure`.

**Example:**

```ada
R : constant Model.Result := Model.Isotropic_Sky_Diffuse (Surface_Tilt, Dhi);
```

### Julian_Day

**In plain words:** Turns a calendar date into a continuous day count. Use it to supply a time to a Sun position calculation.

**Ada call:**

```ada
function Julian_Day (Year : Integer; Month : Natural; Day : Long_Float) return Result;
```

It is in the package `Ricemath_Solar.Time` (not generic).

**Inputs and units:**

- `year`: year number; calendar year; integer [-2000, 6000].
- `month`: month number; January is 1; integer [1, 12].
- `day`: days; day of month with a fraction for time; [1, 32).

**Result:** Julian day in days. Year 0 means 1 BCE. Days after the end of a month roll into the next month. The type is `Result`.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite. The error is in the field `Failure`.

**Example:**

```ada
R : constant Result := Julian_Day (Year, Month, Day);
```

### King_Sky_Diffuse

**In plain words:** Estimates scattered sky light on a sloped panel with a correction based on Sun height. Use it as the King alternative to a uniformly bright sky.

**Ada call:**

```ada
function King_Sky_Diffuse (Surface_Tilt, Solar_Zenith, Ghi, Dhi : Real) return Result;
```

It is in the package `Ricemath_Solar.Transposition` (`Generic_Models`).

**Inputs and units:**

- `surface_tilt`: degrees; surface slope; [0, 180].
- `solar_zenith`: degrees from vertical; Sun position; [0, 180].
- `ghi`: W/m²; all sunlight on a horizontal surface; at least 0.
- `dhi`: W/m²; scattered sunlight on a horizontal surface; at least 0.

**Result:** Sky diffuse irradiance on the panel, in the input irradiance unit. The type is `Result`.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite. The error is in the field `Failure`.

**Example:**

```ada
R : constant Model.Result := Model.King_Sky_Diffuse (Surface_Tilt, Solar_Zenith, Ghi, Dhi);
```

### Klucher_Sky_Diffuse

**In plain words:** Estimates scattered sky light on a sloped panel with uneven sky brightness. Use it as the Klucher alternative to a uniformly bright sky.

**Ada call:**

```ada
function Klucher_Sky_Diffuse (Surface_Tilt, Surface_Azimuth, Solar_Zenith, Solar_Azimuth : Real; Ghi, Dhi : Real) return Result;
```

It is in the package `Ricemath_Solar.Transposition` (`Generic_Models`).

**Inputs and units:**

- `surface_tilt`: degrees; surface slope; [0, 180].
- `surface_azimuth`: degrees eastward from north; surface direction; [-360, 360].
- `solar_zenith`: degrees from vertical; Sun position; [0, 180].
- `solar_azimuth`: degrees eastward from north; Sun direction; [-360, 360].
- `ghi`: W/m²; all sunlight on a horizontal surface; at least 0.
- `dhi`: W/m²; scattered sunlight on a horizontal surface; at least 0.

**Result:** Sky diffuse irradiance on the panel, in the input irradiance unit. The type is `Result`.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite. The error is in the field `Failure`.

**Example:**

```ada
R : constant Model.Result := Model.Klucher_Sky_Diffuse (Surface_Tilt, Surface_Azimuth, Solar_Zenith, Solar_Azimuth, Ghi, Dhi);
```

### Martin_Ruiz_Iam

**In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the Martin and Ruiz model to adjust direct light for this loss.

**Ada call:**

```ada
function Martin_Ruiz_Iam (Aoi, A_R : Real) return Result;
```

It is in the package `Ricemath_Solar.Iam` (`Generic_Models`).

**Inputs and units:**

- `aoi`: degrees from the surface normal; light entry angle; [0, 180].
- `a_r`: dimensionless; angle-loss coefficient; greater than 0.

**Result:** IAM, dimensionless; zero at AOI at least 90 degrees. The type is `Result`.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite. The error is in the field `Failure`.

**Example:**

```ada
R : constant Model.Result := Model.Martin_Ruiz_Iam (Aoi, A_R);
```

### Masked_Sky_View_Factor

**In plain words:** Estimates how much sky light remains after another row blocks part of the view. Use it to reduce sky light on a fixed row.

**Ada call:**

```ada
function Masked_Sky_View_Factor (Surface_Tilt, Masking_Angle : Real) return Result;
```

It is in the package `Ricemath_Solar.Geometry` (`Generic_Models`).

**Inputs and units:**

- `surface_tilt`: degrees; row slope; [0, 90].
- `masking_angle`: degrees; obstruction height; [0, 90].

**Result:** Sky view factor, dimensionless. The type is `Result`.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite. The error is in the field `Failure`.

**Example:**

```ada
R : constant Model.Result := Model.Masked_Sky_View_Factor (Surface_Tilt, Masking_Angle);
```

### Masking_Angle

**In plain words:** Finds how high the next row blocks the sky from a point on a panel. Use it to estimate lost sky light.

**Ada call:**

```ada
function Masking_Angle (Surface_Tilt, Gcr, Slant_Height : Real) return Result;
```

It is in the package `Ricemath_Solar.Geometry` (`Generic_Models`).

**Inputs and units:**

- `surface_tilt`: degrees; row slope; [0, 90].
- `gcr`: dimensionless; row width divided by row spacing; (0, 1].
- `slant_height`: dimensionless; point height along the panel, 0 at bottom and 1 at top; [0, 1].

**Result:** Masking angle in degrees. The type is `Result`.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite. The error is in the field `Failure`.

**Example:**

```ada
R : constant Model.Result := Model.Masking_Angle (Surface_Tilt, Gcr, Slant_Height);
```

### Noct_Simple_Temperature

**In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating with a panel temperature rating.

**Ada call:**

```ada
function Noct_Simple_Temperature (Poa, Air, Noct, Eff, Tau : Real) return Result;
```

It is in the package `Ricemath_Solar.Cell_Temperature` (`Generic_Models`).

**Inputs and units:**

- `poa_global`: W/m²; all sunlight on the panel; at least 0.
- `temp_air`: °C; surrounding air temperature; any finite value.
- `noct`: °C; nominal operating cell temperature; greater than 20, with a finite difference from 20.
- `module_efficiency`: dimensionless; fraction converted to electricity; [0, 1).
- `transmittance_absorptance`: dimensionless; combined glass transmission and cell absorption; [T::MIN_POSITIVE, 1].

**Result:** Temperature in °C. The type is `Result`.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite. The error is in the field `Failure`.

**Example:**

```ada
R : constant Model.Result := Model.Noct_Simple_Temperature (Poa, Air, Noct, Eff, Tau);
```

### Orgill_Hollands

**In plain words:** Splits measured sunlight on level ground into direct and scattered parts. Use it when you have total sunlight but need both parts with the Orgill and Hollands model.

**Ada call:**

```ada
function Orgill_Hollands (Ghi, Zenith, Dni_Extra : Real) return Components_Result;
```

It is in the package `Ricemath_Solar.Decomposition` (`Generic_Models`).

**Inputs and units:**

- `ghi`: W/m²; all sunlight on a horizontal surface; at least 0.
- `zenith`: degrees from vertical; Sun position; [0, 180].
- `dni_extra`: W/m²; direct sunlight outside the atmosphere; greater than 0.

**Result:** `Components` with ghi, dni and dhi in the input irradiance unit; at zenith at least 87 degrees dni is zero and dhi equals ghi. The type is `Components_Result`.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite. The error is in the field `Failure`.

**Example:**

```ada
R : constant Model.Result := Model.Orgill_Hollands (Ghi, Zenith, Dni_Extra);
```

### Orgill_Hollands_Diffuse_Fraction

**In plain words:** Estimates the share of sunlight that comes from the sky rather than straight from the Sun. Use it with an existing clearness index and the Orgill and Hollands model.

**Ada call:**

```ada
function Orgill_Hollands_Diffuse_Fraction (Clearness_Index : Real) return Result;
```

It is in the package `Ricemath_Solar.Decomposition` (`Generic_Models`).

**Inputs and units:**

- `clearness_index`: dimensionless; sunlight fraction relative to outside the atmosphere; [0, 1].

**Result:** Diffuse fraction, dimensionless. The type is `Result`.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite. The error is in the field `Failure`.

**Example:**

```ada
R : constant Model.Result := Model.Orgill_Hollands_Diffuse_Fraction (Clearness_Index);
```

### Physical_Iam

**In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the physical glass model to adjust direct light for this loss.

**Ada call:**

```ada
function Physical_Iam (Aoi, N, Extinction, Thickness : Real) return Result;
```

It is in the package `Ricemath_Solar.Iam` (`Generic_Models`).

**Inputs and units:**

- `aoi`: degrees from the surface normal; light entry angle; [0, 180].
- `n`: dimensionless; glass refractive index; at least 1.
- `extinction`: 1/m; glass light absorption rate; at least 0.
- `thickness`: m; glass thickness; at least 0.

**Result:** IAM, dimensionless; zero at AOI at least 90 degrees. The type is `Result`.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite. The error is in the field `Failure`.

**Example:**

```ada
R : constant Model.Result := Model.Physical_Iam (Aoi, N, Extinction, Thickness);
```

### Profile_Angle

**In plain words:** Finds the Sun height in a vertical slice across a panel row. Use it to calculate shade from the row in front.

**Ada call:**

```ada
function Profile_Angle (Solar_Zenith, Solar_Azimuth, Surface_Azimuth : Real) return Result;
```

It is in the package `Ricemath_Solar.Geometry` (`Generic_Models`).

**Inputs and units:**

- `solar_zenith`: degrees from vertical; Sun position; [0, 180].
- `solar_azimuth`: degrees eastward from north; Sun direction; [-360, 360].
- `surface_azimuth`: degrees eastward from north; surface direction; [-360, 360].

**Result:** Profile angle in degrees. The type is `Result`.

**It fails when:** An input breaks its stated rule, zenith is greater than 90 degrees, or a result is not finite. The error is in the field `Failure`.

**Example:**

```ada
R : constant Model.Result := Model.Profile_Angle (Solar_Zenith, Solar_Azimuth, Surface_Azimuth);
```

### Pvsyst_Temperature

**In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating and wind cooling.

**Ada call:**

```ada
function Pvsyst_Temperature (Poa, Air, Wind, U_C, U_V, Eff, Alpha : Real) return Result;
```

It is in the package `Ricemath_Solar.Cell_Temperature` (`Generic_Models`).

**Inputs and units:**

- `poa_global`: W/m²; all sunlight on the panel; at least 0.
- `temp_air`: °C; surrounding air temperature; any finite value.
- `wind_speed`: m/s; wind speed; at least 0.
- `u_c`: W/(m²·K); heat loss without wind; greater than 0.
- `u_v`: W/(m²·K) per m/s; added heat loss from wind; at least 0.
- `module_efficiency`: dimensionless; fraction converted to electricity; [0, 1).
- `alpha_absorption`: dimensionless; fraction of light absorbed; [0, 1].

**Result:** Temperature in °C. The type is `Result`.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite. The error is in the field `Failure`.

**Example:**

```ada
R : constant Model.Result := Model.Pvsyst_Temperature (Poa, Air, Wind, U_C, U_V, Eff, Alpha);
```

### Perez_Sky_Diffuse

**In plain words:** Estimates scattered sky light on a sloped panel with the Perez 1990 model. Use it when you want the model that most solar energy programs use as the standard.

**Ada call:**

```ada
function Perez_Sky_Diffuse (Surface_Tilt, Surface_Azimuth, Solar_Zenith, Solar_Azimuth : Real; Dni, Dhi, Dni_Extra, Airmass_Absolute : Real) return Result;
```

It is in the package `Ricemath_Solar.Transposition` (`Generic_Models`).

**Inputs and units:**

- `surface_tilt`: degrees; surface slope; [0, 180].
- `surface_azimuth`: degrees eastward from north; surface direction; [-360, 360].
- `solar_zenith`: degrees from vertical; Sun position; [0, 180].
- `solar_azimuth`: degrees eastward from north; Sun direction; [-360, 360].
- `dni`: W/m²; direct sunlight on a surface facing the Sun; at least 0.
- `dhi`: W/m²; scattered sunlight on a horizontal surface; at least 0.
- `dni_extra`: W/m²; direct sunlight outside the atmosphere; greater than 0.
- `airmass_absolute`: no unit; absolute air mass; at least 0.

**Result:** Sky diffuse irradiance on the panel, in W/m². The type is `Result`.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite. The error is in the field `Failure`.

**Example:** The call with tilt 30, azimuth 180, zenith 40, Sun azimuth 180, DNI 800, DHI 100, extra 1361 and air mass 1.3 gives 119.9355632 (the test runner checks this value).

```ada
R : constant Model.Result := Model.Perez_Sky_Diffuse (30.0, 180.0, 40.0, 180.0, 800.0, 100.0, 1361.0, 1.3);
```

### Perez_Components

**In plain words:** Gives the three parts of the Perez sky light on a sloped panel: even, around the Sun and at the horizon.

**Ada call:**

```ada
function Perez_Components (Surface_Tilt, Surface_Azimuth, Solar_Zenith, Solar_Azimuth : Real; Dni, Dhi, Dni_Extra, Airmass_Absolute : Real) return Perez_Result;
```

It is in the package `Ricemath_Solar.Transposition` (`Generic_Models`).

**Inputs and units:** As `Perez_Sky_Diffuse`.

**Result:** The type is `Perez_Result`. Its field `Value` is the record `Perez_Parts` with the fields `Isotropic`, `Circumsolar` and `Horizon`, in W/m².

**It fails when:** As `Perez_Sky_Diffuse`. The error is in the field `Failure`.

**Example:** The same call as above gives 49.24136054, 60.70906419 and 9.985138444 (the test runner checks the sum).

```ada
R : constant Model.Perez_Result := Model.Perez_Components (30.0, 180.0, 40.0, 180.0, 800.0, 100.0, 1361.0, 1.3);
```

### Reindl_Sky_Diffuse

**In plain words:** Estimates scattered sky light on a sloped panel with extra brightness near the Sun and horizon. Use it as the Reindl alternative to a uniformly bright sky.

**Ada call:**

```ada
function Reindl_Sky_Diffuse (Surface_Tilt, Surface_Azimuth, Solar_Zenith, Solar_Azimuth : Real; Dni, Ghi, Dhi, Dni_Extra : Real) return Result;
```

It is in the package `Ricemath_Solar.Transposition` (`Generic_Models`).

**Inputs and units:**

- `surface_tilt`: degrees; surface slope; [0, 180].
- `surface_azimuth`: degrees eastward from north; surface direction; [-360, 360].
- `solar_zenith`: degrees from vertical; Sun position; [0, 180].
- `solar_azimuth`: degrees eastward from north; Sun direction; [-360, 360].
- `dni`: W/m²; direct sunlight on a surface facing the Sun; at least 0.
- `ghi`: W/m²; all sunlight on a horizontal surface; at least 0.
- `dhi`: W/m²; scattered sunlight on a horizontal surface; at least 0.
- `dni_extra`: W/m²; direct sunlight outside the atmosphere; greater than 0.

**Result:** Sky diffuse irradiance on the panel, in the input irradiance unit. The type is `Result`.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite. The error is in the field `Failure`.

**Example:**

```ada
R : constant Model.Result := Model.Reindl_Sky_Diffuse (Surface_Tilt, Surface_Azimuth, Solar_Zenith, Solar_Azimuth, Dni, Ghi, Dhi, Dni_Extra);
```

### Relative_Air_Mass

**In plain words:** Estimates how much air sunlight passes through. Use it to estimate how strongly the air weakens sunlight.

**Ada call:**

```ada
function Relative_Air_Mass (Zenith : Real) return Result;
```

It is in the package `Ricemath_Solar.Geometry` (`Generic_Models`).

**Inputs and units:**

- `zenith`: degrees from vertical; Sun position; [0, 180].

**Result:** Relative air mass, dimensionless. The type is `Result`.

**It fails when:** Zenith is not finite or outside [0, 180], or the Sun is below the horizon (zenith greater than 90 degrees). The error is in the field `Failure`.

**Example:**

```ada
R : constant Model.Result := Model.Relative_Air_Mass (Zenith);
```

### Ross_Temperature

**In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating with a panel temperature rating.

**Ada call:**

```ada
function Ross_Temperature (Poa, Air, Noct : Real) return Result;
```

It is in the package `Ricemath_Solar.Cell_Temperature` (`Generic_Models`).

**Inputs and units:**

- `poa_global`: W/m²; all sunlight on the panel; at least 0.
- `temp_air`: °C; surrounding air temperature; any finite value.
- `noct`: °C; nominal operating cell temperature; greater than 20, with a finite difference from 20.

**Result:** Temperature in °C. The type is `Result`.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite. The error is in the field `Failure`.

**Example:**

```ada
R : constant Model.Result := Model.Ross_Temperature (Poa, Air, Noct);
```

### Row_Shaded_Fraction

**In plain words:** Estimates what part of a panel row is shaded by the row in front. Use it for long rows on flat ground.

**Ada call:**

```ada
function Row_Shaded_Fraction (Profile_Angle, Surface_Tilt, Gcr : Real) return Result;
```

It is in the package `Ricemath_Solar.Geometry` (`Generic_Models`).

**Inputs and units:**

- `profile_angle`: degrees; Sun height in the row slice; [0, 180].
- `surface_tilt`: degrees; row slope; [0, 90].
- `gcr`: dimensionless; row width divided by row spacing; (0, 1].

**Result:** Shaded fraction, dimensionless, [0, 1]. The type is `Result`.

**It fails when:** An input breaks its stated rule, profile_angle plus surface_tilt is zero or at least 180 degrees, or no front-side light exists. The error is in the field `Failure`.

**Example:**

```ada
R : constant Model.Result := Model.Row_Shaded_Fraction (Profile_Angle, Surface_Tilt, Gcr);
```

### Sandia_Cell_Temperature

**In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating and wind cooling.

**Ada call:**

```ada
function Sandia_Cell_Temperature (Poa, Air, Wind, A, B, Delta_T : Real) return Result;
```

It is in the package `Ricemath_Solar.Cell_Temperature` (`Generic_Models`).

**Inputs and units:**

- `poa_global`: W/m²; all sunlight on the panel; at least 0.
- `temp_air`: °C; surrounding air temperature; any finite value.
- `wind_speed`: m/s; wind speed; at least 0.
- `a`: logarithmic fit coefficient; any finite value; a + b × wind_speed is dimensionless.
- `b`: s/m; wind fit coefficient; any finite value.
- `delta_t`: °C; cell minus module temperature at 1000 W/m²; any finite value.

**Result:** Temperature in °C. The type is `Result`.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite. The error is in the field `Failure`.

**Example:**

```ada
R : constant Model.Result := Model.Sandia_Cell_Temperature (Poa, Air, Wind, A, B, Delta_T);
```

### Sandia_Module_Temperature

**In plain words:** Estimates how hot the panel back will get in sunlight. Use it to account for sunlight heating and wind cooling.

**Ada call:**

```ada
function Sandia_Module_Temperature (Poa, Air, Wind, A, B : Real) return Result;
```

It is in the package `Ricemath_Solar.Cell_Temperature` (`Generic_Models`).

**Inputs and units:**

- `poa_global`: W/m²; all sunlight on the panel; at least 0.
- `temp_air`: °C; surrounding air temperature; any finite value.
- `wind_speed`: m/s; wind speed; at least 0.
- `a`: logarithmic fit coefficient; any finite value; a + b × wind_speed is dimensionless.
- `b`: s/m; wind fit coefficient; any finite value.

**Result:** Temperature in °C. The type is `Result`.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite. The error is in the field `Failure`.

**Example:**

```ada
R : constant Model.Result := Model.Sandia_Module_Temperature (Poa, Air, Wind, A, B);
```

### Sapm_Iam

**In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the Sandia polynomial model to adjust direct light for this loss.

**Ada call:**

```ada
function Sapm_Iam (Aoi : Real; B : Coefficients) return Result;
```

It is in the package `Ricemath_Solar.Iam` (`Generic_Models`).

**Inputs and units:**

- `aoi`: degrees from the surface normal; light entry angle; [0, 180].
- `b`: six coefficients, all finite; coefficient i has units degrees raised to -i.

**Result:** IAM, dimensionless; zero at AOI at least 90 degrees. The type is `Result`.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite. The error is in the field `Failure`.

**Example:**

```ada
R : constant Model.Result := Model.Sapm_Iam (Aoi, B);
```

### Schlick_Iam

**In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the Schlick model to adjust direct light for this loss.

**Ada call:**

```ada
function Schlick_Iam (Aoi : Real) return Result;
```

It is in the package `Ricemath_Solar.Iam` (`Generic_Models`).

**Inputs and units:**

- `aoi`: degrees from the surface normal; light entry angle; [0, 180].

**Result:** IAM, dimensionless; zero at AOI at least 90 degrees. The type is `Result`.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite. The error is in the field `Failure`.

**Example:**

```ada
R : constant Model.Result := Model.Schlick_Iam (Aoi);
```

### Solar_Position

**In plain words:** Finds where the Sun appears in the sky at a place and time. Use it to choose the direction of a panel.

**Ada call:**

```ada
function Solar_Position (Jd, Delta_T : Long_Float; Where : Site) return Spa_Topocentric.Topocentric_Result;
```

It is in the package `Ricemath_Solar.Position` (not generic).

**Inputs and units:**

- `jd`: UT days; Julian day; [990557.5, 3912880.5].
- `delta_t`: seconds; TT minus UT; [-8000, 8000].
- `site`: `Site`, the observer location and air conditions:
  - `latitude`: degrees north; site latitude; [-90, 90].
  - `longitude`: degrees east; site longitude; [-180, 180].
  - `elevation`: m above sea level; site height; at least -6500000.
  - `pressure`: millibar (hPa); local air pressure; (0, 5000].
  - `temperature`: °C; local air temperature; [-273, 6000].
  - `atmospheric_refraction`: degrees; air bending at sunrise and sunset; [-5, 5].

**Result:** `Topocentric`: hour_angle, right_ascension, declination, elevation_uncorrected, elevation, zenith and azimuth in degrees. The type is `Spa_Topocentric.Topocentric_Result`.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite. The error is in the field `Failure`.

**Example:**

```ada
R : constant Result := Solar_Position (Jd, Delta_T, Where);
```

### Spa_Geocentric

**In plain words:** Finds the Sun position as seen from the centre of Earth. Calculate it once when several sites need the position at the same time.

**Ada call:**

```ada
function Spa_Geocentric (Jd, Delta_T : Long_Float) return Geocentric_Result;
```

It is in the package `Ricemath_Solar.Spa_Geocentric` (not generic).

**Inputs and units:**

- `jd`: UT days; Julian day; [990557.5, 3912880.5].
- `delta_t`: seconds; TT minus UT; [-8000, 8000].

**Result:** `Geocentric`: heliocentric_longitude, heliocentric_latitude, nutation_longitude, nutation_obliquity, true_obliquity, apparent_longitude, apparent_sidereal_time, right_ascension and declination in degrees; radius_vector in AU; equation_of_time in minutes. The type is `Geocentric_Result`.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite. The error is in the field `Failure`.

**Example:**

```ada
R : constant Result := Spa_Geocentric (Jd, Delta_T);
```

### Spa_Topocentric

**In plain words:** Finds where the Sun appears in the sky at your site. Use it after you calculate the position from the centre of Earth.

**Ada call:**

```ada
function Spa_Topocentric (Sun : Geocentric; Where : Site) return Topocentric_Result;
```

It is in the package `Ricemath_Solar.Spa_Topocentric` (not generic).

**Inputs and units:**

- `geocentric`: `Geocentric`; right_ascension and apparent_sidereal_time: any finite degrees; declination: [-90, 90] degrees; radius_vector: greater than 0 AU; other fields are unused.
- `site`: `Site`, the observer location and air conditions:
  - `latitude`: degrees north; site latitude; [-90, 90].
  - `longitude`: degrees east; site longitude; [-180, 180].
  - `elevation`: m above sea level; site height; at least -6500000.
  - `pressure`: millibar (hPa); local air pressure; (0, 5000].
  - `temperature`: °C; local air temperature; [-273, 6000].
  - `atmospheric_refraction`: degrees; air bending at sunrise and sunset; [-5, 5].

**Result:** `Topocentric`: hour_angle, right_ascension, declination, elevation_uncorrected, elevation, zenith and azimuth in degrees; azimuth runs eastward from north. The type is `Topocentric_Result`.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite. The error is in the field `Failure`.

**Example:**

```ada
R : constant Result := Spa_Topocentric (Sun, Where);
```

### Sun_Rise_Transit_Set

**In plain words:** Estimates sunrise, local solar noon and sunset for one day. Use it to find the hours with daylight.

**Ada call:**

```ada
function Sun_Rise_Transit_Set (Jd_0h_Ut, Delta_T : Long_Float; Where : Site) return Sun_Times_Result;
```

It is in the package `Ricemath_Solar.Position` (not generic).

**Inputs and units:**

- `jd_0h_ut`: UT days; Julian day at midnight, ending in .5; [990557.5, 3912880.5], with both neighbouring days in that range.
- `delta_t`: seconds; TT minus UT; [-8000, 8000].
- `site`: `Site`, the observer location and air conditions:
  - `latitude`: degrees north; site latitude; [-90, 90].
  - `longitude`: degrees east; site longitude; [-180, 180].
  - `elevation`: m above sea level; site height; at least -6500000.
  - `pressure`: millibar (hPa); local air pressure; (0, 5000].
  - `temperature`: °C; local air temperature; [-273, 6000].
  - `atmospheric_refraction`: degrees; air bending at sunrise and sunset; [-5, 5].

**Result:** `SunTimes`: sunrise, transit and sunset as UT day fractions relative to the supplied midnight; corrections may move events outside [0, 1), and events can cross midnight. The type is `Sun_Times_Result`.

**It fails when:** An input breaks its stated rule, a neighbouring day is outside the SPA range, no sunrise or sunset crossing exists (including polar day, polar night or tangency), or a result is not finite. The error is in the field `Failure`.

**Example:**

```ada
R : constant Result := Sun_Rise_Transit_Set (Jd_0h_Ut, Delta_T, Where);
```

### Sunset_Hour_Angle

**In plain words:** Finds how far after solar noon sunset occurs. Use it to estimate day length without air bending.

**Ada call:**

```ada
function Sunset_Hour_Angle (Latitude, Declination : Real) return Result;
```

It is in the package `Ricemath_Solar.Position` (`Generic_Models`).

**Inputs and units:**

- `latitude`: degrees north; site latitude; [-90, 90].
- `declination`: degrees; Sun angle north of the equator; [-24, 24].

**Result:** Sunset hour angle in degrees; 180 for polar day and 0 for polar night. The type is `Result`.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite. The error is in the field `Failure`.

**Example:**

```ada
R : constant Model.Result := Model.Sunset_Hour_Angle (Latitude, Declination);
```

### Table_Iam

**In plain words:** Finds an angle loss factor from your own measurements. Use it when you have a table for the panel instead of model coefficients.

**Ada call:**

```ada
function Table_Iam (Aoi : Real; Angles, Values : Reals) return Result;
```

It is in the package `Ricemath_Solar.Iam` (`Generic_Models`).

**Inputs and units:**

- `aoi`: degrees from the surface normal; light entry angle; [0, 180].
- `angles`: degrees; at least two strictly increasing table angles in [0, 90].
- `values`: dimensionless; one finite nonnegative loss factor per angle.

**Result:** IAM, dimensionless; uses the first or last value outside the table angle span, including beyond 90 degrees. The type is `Result`.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite. The error is in the field `Failure`.

**Example:**

```ada
R : constant Model.Result := Model.Table_Iam (Aoi, Angles, Values);
```

### Tracker_Ideal_Rotation

**In plain words:** Finds the turn that points a panel toward the Sun around one axis. Use it before you apply movement limits or row shade control.

**Ada call:**

```ada
function Tracker_Ideal_Rotation (Solar_Zenith, Solar_Azimuth, Axis_Tilt, Axis_Azimuth : Real) return Result;
```

It is in the package `Ricemath_Solar.Geometry` (`Generic_Models`).

**Inputs and units:**

- `solar_zenith`: degrees from vertical; Sun position; [0, 180].
- `solar_azimuth`: degrees eastward from north; Sun direction; [-360, 360].
- `axis_tilt`: degrees; axis slope above horizontal; [0, 90).
- `axis_azimuth`: degrees eastward from north; direction in which axis rises; [-360, 360].

**Result:** Rotation in degrees; positive is clockwise when looking along the axis azimuth. The type is `Result`.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite. The error is in the field `Failure`.

**Example:**

```ada
R : constant Model.Result := Model.Tracker_Ideal_Rotation (Solar_Zenith, Solar_Azimuth, Axis_Tilt, Axis_Azimuth);
```

### Tracker_Rotation

**In plain words:** Finds a panel turn within its movement limits. You can also reduce shade between rows.

**Ada call:**

```ada
function Tracker_Rotation (Solar_Zenith, Solar_Azimuth, Axis_Tilt, Axis_Azimuth : Real; Max_Angle, Gcr : Real; Backtrack : Boolean) return Result;
```

It is in the package `Ricemath_Solar.Geometry` (`Generic_Models`).

**Inputs and units:**

- `solar_zenith`: degrees from vertical; Sun position; [0, 180].
- `solar_azimuth`: degrees eastward from north; Sun direction; [-360, 360].
- `axis_tilt`: degrees; axis slope above horizontal; [0, 90).
- `axis_azimuth`: degrees eastward from north; direction in which axis rises; [-360, 360].
- `max_angle`: degrees; maximum movement each way; (0, 90].
- `gcr`: dimensionless; row width divided by row spacing; (0, 1].
- `backtrack`: boolean, no unit; true enables row shade control, false disables it.

**Result:** Rotation in degrees, within ±max_angle. The type is `Result`.

**It fails when:** An input breaks its stated rule, solar_zenith is at least 90 degrees, or a result is not finite. The error is in the field `Failure`.

**Example:**

```ada
R : constant Model.Result := Model.Tracker_Rotation (Solar_Zenith, Solar_Azimuth, Axis_Tilt, Axis_Azimuth, Max_Angle, Gcr, Backtrack);
```

### Tracker_Surface

**In plain words:** Tells you the slope and direction of a panel after a tracker turns it. Use these angles to calculate light on the panel.

**Ada call:**

```ada
function Tracker_Surface (Rotation, Axis_Tilt, Axis_Azimuth : Real) return Surface_Result;
```

It is in the package `Ricemath_Solar.Geometry` (`Generic_Models`).

**Inputs and units:**

- `rotation`: degrees; tracker turn; [-180, 180].
- `axis_tilt`: degrees; axis slope above horizontal; [0, 90).
- `axis_azimuth`: degrees eastward from north; direction in which axis rises; [-360, 360].

**Result:** Pair (tilt, azimuth) in degrees; azimuth [0, 360). The type is `Surface_Result`.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite. The error is in the field `Failure`.

**Example:**

```ada
R : constant Model.Result := Model.Tracker_Surface (Rotation, Axis_Tilt, Axis_Azimuth);
```

### Unix_To_Julian_Day

**In plain words:** Turns a computer time stamp into a continuous day count. Use it when your time is in seconds since 1970.

**Ada call:**

```ada
function Unix_To_Julian_Day (Seconds : Long_Float) return Result;
```

It is in the package `Ricemath_Solar.Time` (not generic).

**Inputs and units:**

- `seconds`: seconds since 1970-01-01 00:00 UTC; any finite value; leap seconds are not counted.

**Result:** Julian day in days. The type is `Result`.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite. The error is in the field `Failure`.

**Example:**

```ada
R : constant Result := Unix_To_Julian_Day (Seconds);
```

Not in this language: abs, acos, asin, atan, atan2, cos, degrees, exp, exp_m1, faiman_temperature_batch, floor, from_f64, is_finite, is_nan, ln, ln_1p, max, min, powf, pvsyst_temperature_batch, radians, ross_temperature_batch, sin, sqrt, tan, to_f64

The Ada library has no call for the number operations above. Use the operators and functions of Ada instead.

### Desoto_Parameters

**In plain words:** Calculates the five circuit values of a solar module at the sunlight and cell temperature you give.

**Ada call:**

```ada
function Desoto_Parameters (S, T_Cell, Alpha_Sc, A_Ref, Il_Ref, I0_Ref, Rsh_Ref, Rs, Eg_Ref, Deg_Dt : Real) return Desoto_Result;
```

It is in the package `Ricemath_Solar.Single_Diode` (`Generic_Models`).

**Inputs and units:**

- `s`: W/m²; effective irradiance; at least 0.
- `t_cell`: °C; cell temperature; above -273.15.
- `alpha_sc`: A/K; short-circuit current temperature coefficient; any finite value.
- `a_ref`: V; ideality factor at 25 °C; greater than 0.
- `il_ref`: A; photocurrent at 1000 W/m² and 25 °C; at least 0.
- `i0_ref`: A; saturation current at reference; greater than 0.
- `rsh_ref`: ohm; shunt resistance at reference; greater than 0, infinite allowed.
- `rs`: ohm; series resistance; at least 0.
- `eg_ref`: eV; band gap at 25 °C; greater than 0.
- `deg_dt`: 1/K; band gap temperature coefficient; any finite value.

**Result:** The type is `Desoto_Result`. Its field `Value` is the record `Desoto_Values` with the fields `Il` (A), `I0` (A), `A` (V), `Rs` (ohm) and `Rsh` (ohm; infinite at zero irradiance).

**It fails when:** An input breaks its stated rule (the first one in argument order gives `Invalid_Input`), or a calculated result is not finite (`No_Value`). The error is in the field `Failure`.

**Example:**

```ada
R : constant Model.Desoto_Result := Model.Desoto_Parameters (1000.0, 25.0, 0.003, 1.8, 6.0, 1.0E-10, 300.0, 0.3, 1.121, -0.0002677);
```

**Method:** Uses the single-diode model and the De Soto equations. The test `Single_Diode` replays `tests/data/single_diode.tsv` and `single_diode_f32.tsv`.

### Current_At_Voltage

**In plain words:** Calculates the current a solar module gives at a terminal voltage.

**Ada call:**

```ada
function Current_At_Voltage (V, Il, I0, A, Rs, Rsh : Real) return Result;
```

It is in the package `Ricemath_Solar.Single_Diode` (`Generic_Models`).

**Inputs and units:**

- `v`: V; terminal voltage; at least 0.
- `il`: A; photocurrent; at least 0.
- `i0`: A; diode saturation current; greater than 0.
- `a`: V; modified ideality factor; greater than 0.
- `rs`: ohm; series resistance; at least 0.
- `rsh`: ohm; shunt resistance; greater than 0, infinite allowed.

**Result:** The type is `Result`. Its field `Value` is the current in A.

**It fails when:** An input breaks its stated rule (the first one in argument order gives `Invalid_Input`), or a calculated result is not finite (`No_Value`). The error is in the field `Failure`.

**Example:**

```ada
R : constant Model.Result := Model.Current_At_Voltage (30.0, 6.0, 1.0E-10, 1.8, 0.3, 300.0);
```

**Method:** Uses the single-diode model and the De Soto equations. The test `Single_Diode` replays `tests/data/single_diode.tsv` and `single_diode_f32.tsv`.

### Voltage_At_Current

**In plain words:** Calculates the voltage a solar module gives at a current.

**Ada call:**

```ada
function Voltage_At_Current (I, Il, I0, A, Rs, Rsh : Real) return Result;
```

It is in the package `Ricemath_Solar.Single_Diode` (`Generic_Models`).

**Inputs and units:**

- `i`: A; current; between 0 and `il`.
- `il`: A; photocurrent; at least 0.
- `i0`: A; diode saturation current; greater than 0.
- `a`: V; modified ideality factor; greater than 0.
- `rs`: ohm; series resistance; at least 0.
- `rsh`: ohm; shunt resistance; greater than 0, infinite allowed.

**Result:** The type is `Result`. Its field `Value` is the voltage in V.

**It fails when:** An input breaks its stated rule (the first one in argument order gives `Invalid_Input`), or a calculated result is not finite (`No_Value`). The error is in the field `Failure`.

**Example:**

```ada
R : constant Model.Result := Model.Voltage_At_Current (3.0, 6.0, 1.0E-10, 1.8, 0.3, 300.0);
```

**Method:** Uses the single-diode model and the De Soto equations. The test `Single_Diode` replays `tests/data/single_diode.tsv` and `single_diode_f32.tsv`.

### Open_Circuit_Voltage

**In plain words:** Calculates the voltage of a solar module with no current.

**Ada call:**

```ada
function Open_Circuit_Voltage (Il, I0, A, Rs, Rsh : Real) return Result;
```

It is in the package `Ricemath_Solar.Single_Diode` (`Generic_Models`).

**Inputs and units:**

- `il`: A; photocurrent; at least 0.
- `i0`: A; diode saturation current; greater than 0.
- `a`: V; modified ideality factor; greater than 0.
- `rs`: ohm; series resistance; at least 0.
- `rsh`: ohm; shunt resistance; greater than 0, infinite allowed.

**Result:** The type is `Result`. Its field `Value` is the voltage in V.

**It fails when:** An input breaks its stated rule (the first one in argument order gives `Invalid_Input`), or a calculated result is not finite (`No_Value`). The error is in the field `Failure`.

**Example:**

```ada
R : constant Model.Result := Model.Open_Circuit_Voltage (6.0, 1.0E-10, 1.8, 0.3, 300.0);
```

**Method:** Uses the single-diode model and the De Soto equations. The test `Single_Diode` replays `tests/data/single_diode.tsv` and `single_diode_f32.tsv`.

### Short_Circuit_Current

**In plain words:** Calculates the current of a solar module with no voltage.

**Ada call:**

```ada
function Short_Circuit_Current (Il, I0, A, Rs, Rsh : Real) return Result;
```

It is in the package `Ricemath_Solar.Single_Diode` (`Generic_Models`).

**Inputs and units:**

- `il`: A; photocurrent; at least 0.
- `i0`: A; diode saturation current; greater than 0.
- `a`: V; modified ideality factor; greater than 0.
- `rs`: ohm; series resistance; at least 0.
- `rsh`: ohm; shunt resistance; greater than 0, infinite allowed.

**Result:** The type is `Result`. Its field `Value` is the current in A.

**It fails when:** An input breaks its stated rule (the first one in argument order gives `Invalid_Input`), or a calculated result is not finite (`No_Value`). The error is in the field `Failure`.

**Example:**

```ada
R : constant Model.Result := Model.Short_Circuit_Current (6.0, 1.0E-10, 1.8, 0.3, 300.0);
```

**Method:** Uses the single-diode model and the De Soto equations. The test `Single_Diode` replays `tests/data/single_diode.tsv` and `single_diode_f32.tsv`.

### Max_Power_Point

**In plain words:** Finds the voltage and current where a solar module gives the most power.

**Ada call:**

```ada
function Max_Power_Point (Il, I0, A, Rs, Rsh : Real) return Max_Power_Result;
```

It is in the package `Ricemath_Solar.Single_Diode` (`Generic_Models`).

**Inputs and units:**

- `il`: A; photocurrent; at least 0.
- `i0`: A; diode saturation current; greater than 0.
- `a`: V; modified ideality factor; greater than 0.
- `rs`: ohm; series resistance; at least 0.
- `rsh`: ohm; shunt resistance; greater than 0, infinite allowed.

**Result:** The type is `Max_Power_Result`. Its field `Value` is the record `Max_Power_Values` with the fields `V_Mp` (V), `I_Mp` (A), `P_Mp` (W), `I_Sc` (A), `V_Oc` (V) and `Fill_Factor` (no unit; 0 when `I_Sc` times `V_Oc` is 0).

**It fails when:** An input breaks its stated rule (the first one in argument order gives `Invalid_Input`), or a calculated result is not finite (`No_Value`). The error is in the field `Failure`.

**Example:**

```ada
R : constant Model.Max_Power_Result := Model.Max_Power_Point (6.0, 1.0E-10, 1.8, 0.3, 300.0);
```

**Method:** Uses the single-diode model and the De Soto equations. The test `Single_Diode` replays `tests/data/single_diode.tsv` and `single_diode_f32.tsv`.


## Example

This program uses two main functions and one error case. A test keeps the code and the output equal to this page.

<!-- example-code -->
```ada
with Ada.Long_Float_Text_IO;
with Ada.Strings.Fixed;
with Ricemath_Solar.Cell_Temperature;
with Ricemath_Solar.Time;

package body Example_Lines is

   package Temperature is new
     Ricemath_Solar.Cell_Temperature.Generic_Models (Long_Float);

   function Image (V : Long_Float) return String;

   function Image (V : Long_Float) return String is
      Buffer : String (1 .. 24);
   begin
      Ada.Long_Float_Text_IO.Put (Buffer, V, Aft => 2, Exp => 0);
      return Ada.Strings.Fixed.Trim (Buffer, Ada.Strings.Both);
   end Image;

   procedure Run (Put : not null access procedure (Line : String)) is
      Module : constant Temperature.Result :=
        Temperature.Sandia_Module_Temperature
          (Poa => 0.0, Air => -20.0, Wind => 0.0, A => -3.47, B => -0.0594);
      Day    : constant Ricemath_Solar.Long_Float_Types.Result :=
        Ricemath_Solar.Time.Julian_Day (Year => 2000, Month => 1, Day => 1.5);
      Bad    : constant Ricemath_Solar.Long_Float_Types.Result :=
        Ricemath_Solar.Time.Julian_Day (Year => 2000, Month => 1, Day => 40.0);
   begin
      if Module.Ok then
         Put ("module temperature: " & Image (Module.Value));
      end if;
      if Day.Ok then
         Put ("julian day: " & Image (Day.Value));
      end if;
      if not Bad.Ok then
         Put (Ricemath_Solar.Display (Bad.Failure));
      end if;
   end Run;

end Example_Lines;
```

Output:

<!-- example-output -->
```text
module temperature: -20.00
julian day: 2451545.00
invalid input day: must be finite and in its stated half-open interval
```

## Numbers with an uncertainty

The plain calls above do not change. For the cell temperature models you can also give each input as a `Measured` number (a `Value` and a `Std_Dev`). The call has the same name and the same argument order:

```ada
Plain : constant Temperature.Result :=
  Temperature.Ross_Temperature (800.0, 25.0, 45.0);
Meas  : constant Temperature.Measured_Result :=
  Temperature.Ross_Temperature
    ((800.0, 10.0), Temperature.M.Exact (25.0), (45.0, 2.0));
```

`Measured_Result` is a value or an error. When `Ok`, `Out_Value` has the nominal value (equal to the plain result), the standard deviation and the gradient. A `Note` tells you about the result: `Note_Of (Out_Value)` gives it and `Image` turns it into text. A near-limit note, such as `near_limit: input poa_global is within two standard deviations of its limit`, names the input; the result is still complete. Reading `Value` or `Std_Dev` of an unavailable output raises `Unavailable_Output`. The standard deviations must be finite and not negative (the error names `std_dev`). An optional `Correlation` matrix is the last argument; by default the inputs are independent. Plain calls do not change: their signatures, errors and result bits stay the same.

<!-- ada-uncertain-functions begin: written by tools/gen_ada_uncertain_docs.py -->

## Functions with an uncertainty form

These 55 functions have a `Measured` overload with the same name and the same argument order. Each `Measured` is a `Value` and a `Std_Dev`; `M.Exact (X)` is a number with no uncertainty. The last argument `R` is an optional correlation matrix. A result that is `Ok` has the value, the standard deviation, the gradient and the note, as described in the section above. In the examples, each argument of the second call is a `Measured` such as `(800.0, 10.0)`.

### Absolute_Air_Mass (uncertainty)

Package `Ricemath_Solar.Geometry`. Plain call, then the call with `Measured` inputs:

```ada
Plain : constant Result := Absolute_Air_Mass (Relative_Air_Mass, Pressure);
Meas  : constant Measured_Result := Absolute_Air_Mass (Relative_Air_Mass, Pressure);
```

### Analytic_Sun_Position (uncertainty)

Package `Ricemath_Solar.Position`. Plain call, then the call with `Measured` inputs:

```ada
Plain : constant Pair_Result := Analytic_Sun_Position (Latitude, Declination, Hour_Angle);
Meas  : constant Measured_Pair := Analytic_Sun_Position (Latitude, Declination, Hour_Angle);
```

### Ashrae_Iam (uncertainty)

Package `Ricemath_Solar.Iam`. Plain call, then the call with `Measured` inputs:

```ada
Plain : constant Result := Ashrae_Iam (Aoi, B0);
Meas  : constant Measured_Result := Ashrae_Iam (Aoi, B0);
```

### Beam_Component (uncertainty)

Package `Ricemath_Solar.Transposition`. Plain call, then the call with `Measured` inputs:

```ada
Plain : constant Result := Beam_Component (Surface_Tilt, Surface_Azimuth, Solar_Zenith, Solar_Azimuth, Dni);
Meas  : constant Measured_Result := Beam_Component (Surface_Tilt, Surface_Azimuth, Solar_Zenith, Solar_Azimuth, Dni);
```

### Boland (uncertainty)

Package `Ricemath_Solar.Decomposition`. Plain call, then the call with `Measured` inputs:

```ada
Plain : constant Components_Result := Boland (Ghi, Zenith, Dni_Extra, A, B);
Meas  : constant Measured_Components := Boland (Ghi, Zenith, Dni_Extra, A, B);
```

### Boland_Diffuse_Fraction (uncertainty)

Package `Ricemath_Solar.Decomposition`. Plain call, then the call with `Measured` inputs:

```ada
Plain : constant Result := Boland_Diffuse_Fraction (Clearness_Index, A, B);
Meas  : constant Measured_Result := Boland_Diffuse_Fraction (Clearness_Index, A, B);
```

### Clearness_Index (uncertainty)

Package `Ricemath_Solar.Decomposition`. Plain call, then the call with `Measured` inputs:

```ada
Plain : constant Result := Clearness_Index (Ghi, Zenith, Dni_Extra);
Meas  : constant Measured_Result := Clearness_Index (Ghi, Zenith, Dni_Extra);
```

### Clearsky_Index (uncertainty)

Package `Ricemath_Solar.Decomposition`. Plain call, then the call with `Measured` inputs:

```ada
Plain : constant Result := Clearsky_Index (Ghi, Clearsky_Ghi, Max_Index);
Meas  : constant Measured_Result := Clearsky_Index (Ghi, Clearsky_Ghi, Max_Index);
```

### Closure_Dhi (uncertainty)

Package `Ricemath_Solar.Decomposition`. Plain call, then the call with `Measured` inputs:

```ada
Plain : constant Result := Closure_Dhi (Ghi, Dni, Zenith);
Meas  : constant Measured_Result := Closure_Dhi (Ghi, Dni, Zenith);
```

### Closure_Dni (uncertainty)

Package `Ricemath_Solar.Decomposition`. Plain call, then the call with `Measured` inputs:

```ada
Plain : constant Result := Closure_Dni (Ghi, Dhi, Zenith);
Meas  : constant Measured_Result := Closure_Dni (Ghi, Dhi, Zenith);
```

### Closure_Ghi (uncertainty)

Package `Ricemath_Solar.Decomposition`. Plain call, then the call with `Measured` inputs:

```ada
Plain : constant Result := Closure_Ghi (Dni, Dhi, Zenith);
Meas  : constant Measured_Result := Closure_Ghi (Dni, Dhi, Zenith);
```

### Cos_Angle_Of_Incidence (uncertainty)

Package `Ricemath_Solar.Geometry`. Plain call, then the call with `Measured` inputs:

```ada
Plain : constant Result := Cos_Angle_Of_Incidence (Surface_Tilt, Surface_Azimuth, Solar_Zenith, Solar_Azimuth);
Meas  : constant Measured_Result := Cos_Angle_Of_Incidence (Surface_Tilt, Surface_Azimuth, Solar_Zenith, Solar_Azimuth);
```

### Daily_Extraterrestrial_Horizontal (uncertainty)

Package `Ricemath_Solar.Position`. Plain call, then the call with `Measured` inputs:

```ada
Plain : constant Result := Daily_Extraterrestrial_Horizontal (Latitude, Declination, Dni_Extra);
Meas  : constant Measured_Result := Daily_Extraterrestrial_Horizontal (Latitude, Declination, Dni_Extra);
```

### Delta_T (uncertainty)

Package `Ricemath_Solar.Delta_T`. Plain call, then the call with `Measured` inputs:

```ada
Plain : constant Result := Delta_T (Year);
Meas  : constant Measured_Result := Delta_T (Year);
```

### Erbs (uncertainty)

Package `Ricemath_Solar.Decomposition`. Plain call, then the call with `Measured` inputs:

```ada
Plain : constant Components_Result := Erbs (Ghi, Zenith, Dni_Extra);
Meas  : constant Measured_Components := Erbs (Ghi, Zenith, Dni_Extra);
```

### Erbs_Diffuse_Fraction (uncertainty)

Package `Ricemath_Solar.Decomposition`. Plain call, then the call with `Measured` inputs:

```ada
Plain : constant Result := Erbs_Diffuse_Fraction (Clearness_Index);
Meas  : constant Measured_Result := Erbs_Diffuse_Fraction (Clearness_Index);
```

### Exact (uncertainty)

Package `Ricemath_Solar.Uncertain`. Plain call, then the call with `Measured` inputs:

```ada
Plain : constant Result := Exact (V, No_Correlation, type Note is record
         Kind, Input, --  position of the named input, 0 for none
         Name, function Image (N);
Meas  : constant String := Exact (V, No_Correlation, type Note is record
         Kind, Input, --  position of the named input, 0 for none
         Name, function Image (N);
```

### Extraterrestrial_Irradiance (uncertainty)

Package `Ricemath_Solar.Geometry`. Plain call, then the call with `Measured` inputs:

```ada
Plain : constant Result := Extraterrestrial_Irradiance (Day_Of_Year, Solar_Constant);
Meas  : constant Measured_Result := Extraterrestrial_Irradiance (Day_Of_Year, Solar_Constant);
```

### Faiman_Temperature (uncertainty)

Package `Ricemath_Solar.Cell_Temperature`. Plain call, then the call with `Measured` inputs:

```ada
Plain : constant Result := Faiman_Temperature (Poa, Air, Wind, U0, U1);
Meas  : constant Measured_Result := Faiman_Temperature (Poa, Air, Wind, U0, U1);
```

### Generic_Linear_Temperature (uncertainty)

Package `Ricemath_Solar.Cell_Temperature`. Plain call, then the call with `Measured` inputs:

```ada
Plain : constant Result := Generic_Linear_Temperature (Poa, Air, Wind, U0, U1, Eff, Absorp);
Meas  : constant Measured_Result := Generic_Linear_Temperature (Poa, Air, Wind, U0, U1, Eff, Absorp);
```

### Ground_Diffuse (uncertainty)

Package `Ricemath_Solar.Transposition`. Plain call, then the call with `Measured` inputs:

```ada
Plain : constant Result := Ground_Diffuse (Surface_Tilt, Ghi, Albedo);
Meas  : constant Measured_Result := Ground_Diffuse (Surface_Tilt, Ghi, Albedo);
```

### Haurwitz_Ghi (uncertainty)

Package `Ricemath_Solar.Clearsky`. Plain call, then the call with `Measured` inputs:

```ada
Plain : constant Result := Haurwitz_Ghi (Zenith);
Meas  : constant Measured_Result := Haurwitz_Ghi (Zenith);
```

### Hay_Davies_Sky_Diffuse (uncertainty)

Package `Ricemath_Solar.Transposition`. Plain call, then the call with `Measured` inputs:

```ada
Plain : constant Result := Hay_Davies_Sky_Diffuse (Surface_Tilt, Surface_Azimuth, Solar_Zenith, Solar_Azimuth, Dni, Dhi, Dni_Extra);
Meas  : constant Measured_Result := Hay_Davies_Sky_Diffuse (Surface_Tilt, Surface_Azimuth, Solar_Zenith, Solar_Azimuth, Dni, Dhi, Dni_Extra);
```

### Hour_Angle (uncertainty)

Package `Ricemath_Solar.Position`. Plain call, then the call with `Measured` inputs:

```ada
Plain : constant Result := Hour_Angle (Hours_Ut, Longitude, Equation_Of_Time);
Meas  : constant Measured_Result := Hour_Angle (Hours_Ut, Longitude, Equation_Of_Time);
```

### Ineichen_Perez (uncertainty)

Package `Ricemath_Solar.Clearsky`. Plain call, then the call with `Measured` inputs:

```ada
Plain : constant Components_Result := Ineichen_Perez (Zenith, Air_Mass, Linke_Turbidity, Altitude, Dni_Extra);
Meas  : constant Measured_Components := Ineichen_Perez (Zenith, Air_Mass, Linke_Turbidity, Altitude, Dni_Extra);
```

### Isotropic_Sky_Diffuse (uncertainty)

Package `Ricemath_Solar.Transposition`. Plain call, then the call with `Measured` inputs:

```ada
Plain : constant Result := Isotropic_Sky_Diffuse (Surface_Tilt, Dhi);
Meas  : constant Measured_Result := Isotropic_Sky_Diffuse (Surface_Tilt, Dhi);
```

### King_Sky_Diffuse (uncertainty)

Package `Ricemath_Solar.Transposition`. Plain call, then the call with `Measured` inputs:

```ada
Plain : constant Result := King_Sky_Diffuse (Surface_Tilt, Solar_Zenith, Ghi, Dhi);
Meas  : constant Measured_Result := King_Sky_Diffuse (Surface_Tilt, Solar_Zenith, Ghi, Dhi);
```

### Klucher_Sky_Diffuse (uncertainty)

Package `Ricemath_Solar.Transposition`. Plain call, then the call with `Measured` inputs:

```ada
Plain : constant Result := Klucher_Sky_Diffuse (Surface_Tilt, Surface_Azimuth, Solar_Zenith, Solar_Azimuth, Ghi, Dhi);
Meas  : constant Measured_Result := Klucher_Sky_Diffuse (Surface_Tilt, Surface_Azimuth, Solar_Zenith, Solar_Azimuth, Ghi, Dhi);
```

### Martin_Ruiz_Iam (uncertainty)

Package `Ricemath_Solar.Iam`. Plain call, then the call with `Measured` inputs:

```ada
Plain : constant Result := Martin_Ruiz_Iam (Aoi, A_R);
Meas  : constant Measured_Result := Martin_Ruiz_Iam (Aoi, A_R);
```

### Masked_Sky_View_Factor (uncertainty)

Package `Ricemath_Solar.Geometry`. Plain call, then the call with `Measured` inputs:

```ada
Plain : constant Result := Masked_Sky_View_Factor (Surface_Tilt, Masking_Angle);
Meas  : constant Measured_Result := Masked_Sky_View_Factor (Surface_Tilt, Masking_Angle);
```

### Masking_Angle (uncertainty)

Package `Ricemath_Solar.Geometry`. Plain call, then the call with `Measured` inputs:

```ada
Plain : constant Result := Masking_Angle (Surface_Tilt, Gcr, Slant_Height);
Meas  : constant Measured_Result := Masking_Angle (Surface_Tilt, Gcr, Slant_Height);
```

### Noct_Simple_Temperature (uncertainty)

Package `Ricemath_Solar.Cell_Temperature`. Plain call, then the call with `Measured` inputs:

```ada
Plain : constant Result := Noct_Simple_Temperature (Poa, Air, Noct, Eff, Tau);
Meas  : constant Measured_Result := Noct_Simple_Temperature (Poa, Air, Noct, Eff, Tau);
```

### Orgill_Hollands (uncertainty)

Package `Ricemath_Solar.Decomposition`. Plain call, then the call with `Measured` inputs:

```ada
Plain : constant Components_Result := Orgill_Hollands (Ghi, Zenith, Dni_Extra);
Meas  : constant Measured_Components := Orgill_Hollands (Ghi, Zenith, Dni_Extra);
```

### Orgill_Hollands_Diffuse_Fraction (uncertainty)

Package `Ricemath_Solar.Decomposition`. Plain call, then the call with `Measured` inputs:

```ada
Plain : constant Result := Orgill_Hollands_Diffuse_Fraction (Clearness_Index);
Meas  : constant Measured_Result := Orgill_Hollands_Diffuse_Fraction (Clearness_Index);
```

### Perez_Components (uncertainty)

Package `Ricemath_Solar.Transposition`. Plain call, then the call with `Measured` inputs:

```ada
Plain : constant Perez_Result := Perez_Components (Surface_Tilt, Surface_Azimuth, Solar_Zenith, Solar_Azimuth, Dni, Dhi, Dni_Extra, Airmass_Absolute);
Meas  : constant Perez_Measured_Result := Perez_Components (Surface_Tilt, Surface_Azimuth, Solar_Zenith, Solar_Azimuth, Dni, Dhi, Dni_Extra, Airmass_Absolute);
```

### Perez_Sky_Diffuse (uncertainty)

Package `Ricemath_Solar.Transposition`. Plain call, then the call with `Measured` inputs:

```ada
Plain : constant Result := Perez_Sky_Diffuse (Surface_Tilt, Surface_Azimuth, Solar_Zenith, Solar_Azimuth, Dni, Dhi, Dni_Extra, Airmass_Absolute);
Meas  : constant Measured_Result := Perez_Sky_Diffuse (Surface_Tilt, Surface_Azimuth, Solar_Zenith, Solar_Azimuth, Dni, Dhi, Dni_Extra, Airmass_Absolute);
```

### Physical_Iam (uncertainty)

Package `Ricemath_Solar.Iam`. Plain call, then the call with `Measured` inputs:

```ada
Plain : constant Result := Physical_Iam (Aoi, N, Extinction, Thickness);
Meas  : constant Measured_Result := Physical_Iam (Aoi, N, Extinction, Thickness);
```

### Profile_Angle (uncertainty)

Package `Ricemath_Solar.Geometry`. Plain call, then the call with `Measured` inputs:

```ada
Plain : constant Result := Profile_Angle (Solar_Zenith, Solar_Azimuth, Surface_Azimuth);
Meas  : constant Measured_Result := Profile_Angle (Solar_Zenith, Solar_Azimuth, Surface_Azimuth);
```

### Pvsyst_Temperature (uncertainty)

Package `Ricemath_Solar.Cell_Temperature`. Plain call, then the call with `Measured` inputs:

```ada
Plain : constant Result := Pvsyst_Temperature (Poa, Air, Wind, U_C, U_V, Eff, Alpha);
Meas  : constant Measured_Result := Pvsyst_Temperature (Poa, Air, Wind, U_C, U_V, Eff, Alpha);
```

### Reindl_Sky_Diffuse (uncertainty)

Package `Ricemath_Solar.Transposition`. Plain call, then the call with `Measured` inputs:

```ada
Plain : constant Result := Reindl_Sky_Diffuse (Surface_Tilt, Surface_Azimuth, Solar_Zenith, Solar_Azimuth, Dni, Ghi, Dhi, Dni_Extra);
Meas  : constant Measured_Result := Reindl_Sky_Diffuse (Surface_Tilt, Surface_Azimuth, Solar_Zenith, Solar_Azimuth, Dni, Ghi, Dhi, Dni_Extra);
```

### Relative_Air_Mass (uncertainty)

Package `Ricemath_Solar.Geometry`. Plain call, then the call with `Measured` inputs:

```ada
Plain : constant Result := Relative_Air_Mass (Zenith);
Meas  : constant Measured_Result := Relative_Air_Mass (Zenith);
```

### Ross_Temperature (uncertainty)

Package `Ricemath_Solar.Cell_Temperature`. Plain call, then the call with `Measured` inputs:

```ada
Plain : constant Result := Ross_Temperature (Poa, Air, Noct);
Meas  : constant Measured_Result := Ross_Temperature (Poa, Air, Noct);
```

### Row_Shaded_Fraction (uncertainty)

Package `Ricemath_Solar.Geometry`. Plain call, then the call with `Measured` inputs:

```ada
Plain : constant Result := Row_Shaded_Fraction (Profile_Angle, Surface_Tilt, Gcr);
Meas  : constant Measured_Result := Row_Shaded_Fraction (Profile_Angle, Surface_Tilt, Gcr);
```

### Sandia_Cell_Temperature (uncertainty)

Package `Ricemath_Solar.Cell_Temperature`. Plain call, then the call with `Measured` inputs:

```ada
Plain : constant Result := Sandia_Cell_Temperature (Poa, Air, Wind, A, B, Delta_T);
Meas  : constant Measured_Result := Sandia_Cell_Temperature (Poa, Air, Wind, A, B, Delta_T);
```

### Sandia_Module_Temperature (uncertainty)

Package `Ricemath_Solar.Cell_Temperature`. Plain call, then the call with `Measured` inputs:

```ada
Plain : constant Result := Sandia_Module_Temperature (Poa, Air, Wind, A, B);
Meas  : constant Measured_Result := Sandia_Module_Temperature (Poa, Air, Wind, A, B);
```

### Schlick_Iam (uncertainty)

Package `Ricemath_Solar.Iam`. Plain call, then the call with `Measured` inputs:

```ada
Plain : constant Result := Schlick_Iam (Aoi);
Meas  : constant Measured_Result := Schlick_Iam (Aoi);
```

### Solar_Position (uncertainty)

Package `Ricemath_Solar.Position`. Plain call, then the call with `Measured` inputs:

```ada
Plain : constant Spa_Topocentric.Topocentric_Result := Solar_Position (Jd, Delta_T, Where);
Meas  : constant Topo.Measured_Topocentric := Solar_Position (Jd, Delta_T, Where);
```

### Spa_Geocentric (uncertainty)

Package `Ricemath_Solar.Spa_Geocentric`. Plain call, then the call with `Measured` inputs:

```ada
Plain : constant Geocentric_Result := Spa_Geocentric (Jd, Delta_T);
Meas  : constant Measured_Geocentric := Spa_Geocentric (Jd, Delta_T);
```

### Spa_Topocentric (uncertainty)

Package `Ricemath_Solar.Spa_Topocentric`. Plain call, then the call with `Measured` inputs:

```ada
Plain : constant Topocentric_Result := Spa_Topocentric (Sun, Where);
Meas  : constant Measured_Topocentric := Spa_Topocentric (Right_Ascension, Declination, Radius_Vector, Apparent_Sidereal_Time, Where);
```

### Sun_Rise_Transit_Set (uncertainty)

Package `Ricemath_Solar.Position`. Plain call, then the call with `Measured` inputs:

```ada
Plain : constant Sun_Times_Result := Sun_Rise_Transit_Set (Jd_0h_Ut, Delta_T, Where);
Meas  : constant Measured_Sun_Times := Sun_Rise_Transit_Set (Jd_0h_Ut, Delta_T, Where);
```

### Sunset_Hour_Angle (uncertainty)

Package `Ricemath_Solar.Position`. Plain call, then the call with `Measured` inputs:

```ada
Plain : constant Result := Sunset_Hour_Angle (Latitude, Declination);
Meas  : constant Measured_Result := Sunset_Hour_Angle (Latitude, Declination);
```

### Tracker_Ideal_Rotation (uncertainty)

Package `Ricemath_Solar.Geometry`. Plain call, then the call with `Measured` inputs:

```ada
Plain : constant Result := Tracker_Ideal_Rotation (Solar_Zenith, Solar_Azimuth, Axis_Tilt, Axis_Azimuth);
Meas  : constant Measured_Result := Tracker_Ideal_Rotation (Solar_Zenith, Solar_Azimuth, Axis_Tilt, Axis_Azimuth);
```

### Tracker_Rotation (uncertainty)

Package `Ricemath_Solar.Geometry`. Plain call, then the call with `Measured` inputs:

```ada
Plain : constant Result := Tracker_Rotation (Solar_Zenith, Solar_Azimuth, Axis_Tilt, Axis_Azimuth, Max_Angle, Gcr, Backtrack);
Meas  : constant Measured_Result := Tracker_Rotation (Solar_Zenith, Solar_Azimuth, Axis_Tilt, Axis_Azimuth, Max_Angle, Gcr, Backtrack);
```

### Tracker_Surface (uncertainty)

Package `Ricemath_Solar.Geometry`. Plain call, then the call with `Measured` inputs:

```ada
Plain : constant Surface_Result := Tracker_Surface (Rotation, Axis_Tilt, Axis_Azimuth);
Meas  : constant Measured_Surface := Tracker_Surface (Rotation, Axis_Tilt, Axis_Azimuth);
```

### Unix_To_Julian_Day (uncertainty)

Package `Ricemath_Solar.Time`. Plain call, then the call with `Measured` inputs:

```ada
Plain : constant Result := Unix_To_Julian_Day (Seconds);
Meas  : constant Measured_Result := Unix_To_Julian_Day (Seconds);
```

<!-- ada-uncertain-functions end -->

### Missing: bulk call

The bulk call (one call for a whole column) is missing in Ada. Rust, C, Python, R, MATLAB, Go, JavaScript, Java, C# and Fortran have it; read the [guide to bulk data](https://github.com/ricemath/ricemath-solar/blob/main/docs/guide/bulk-data.md).

### Missing: bulk statistics

The statistics of the bulk call (summary, limits, histogram, groups and merge) are missing in Ada. Rust, C, Python, R, MATLAB, Go, JavaScript, Java, C# and Fortran have them; read the [guide to bulk data](https://github.com/ricemath/ricemath-solar/blob/main/docs/guide/bulk-data.md).

## Release notes

- 0.1.1: the first Ada release. It has every public function of the Rust crate except the number operations above.

## Help

Report a fault or ask a question at the [issue page](https://github.com/ricemath/ricemath-solar/issues).

## Licence

MIT OR Apache-2.0, at your option.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-solar/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-solar/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
