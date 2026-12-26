# ricemath-solar, for Go

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/solar.svg)](https://pkg.go.dev/ricemath.com/solar)

**Languages:** [Rust](https://github.com/ricemath/ricemath-solar/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-solar/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-solar/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-solar/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-solar/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-solar/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-solar/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-solar/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-solar/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-solar/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-solar/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-solar/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-solar/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-solar/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-solar/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-solar/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-solar/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-solar/blob/main/docs/pages/under-construction.md#vb)

This library helps you estimate sunlight on a solar panel.
It tells you where the Sun will be for a place and time.
It estimates how much sunlight reaches the panel.
It also estimates how hot the panel will get.
Engineers and programmers can use these results to plan a solar energy system.
For example, you can compare a flat panel with one that slopes toward the south.

The Go package is `solar`. It is a port of the Rust crate in this repository. It is written in Go and uses only the standard library. It has one function for each model of the library. Each function returns the result and an `error`.

## Install

Run this command in your Go project:

```sh
go get ricemath.com/solar@latest
```

You need Go 1.24 or newer. The package needs no cgo, C compiler or other module.
It builds on platforms that Go supports, including Linux, macOS, Windows and WebAssembly.
Read [INSTALL.md](INSTALL.md) for fixed versions, direct downloads and offline builds.

Import line:

```go
import solar "ricemath.com/solar"
```

## Quick start

This program calculates module temperature:

```go
package main

import (
	"fmt"

	solar "ricemath.com/solar"
)

func main() {
	t, err := solar.SandiaModuleTemperature(0.0, -20.0, 0.0, -3.47, -0.0594)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("module temperature: %.10g\n", t)
}
```

Output:

```text
module temperature: -20
```

This program finds the Sun position for a site and a time, then estimates the clear-sky sunlight:

```go
package main

import (
	"fmt"

	solar "ricemath.com/solar"
)

func main() {
	site := solar.Site{
		Latitude: 39.74, Longitude: -105.18, Elevation: 1829,
		Pressure: 835, Temperature: 11, AtmosphericRefraction: 0.5667,
	}
	jd, err := solar.JulianDay(2026, 6, 21.5)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	sun, err := solar.Position(jd, 69.0, &site)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("zenith %.2f degrees, azimuth %.2f degrees\n", sun.Zenith, sun.Azimuth)

	ghi, err := solar.HaurwitzGhi(sun.Zenith)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("clear-sky GHI %.1f W/m2\n", ghi)
}
```

Output:

```text
zenith 86.16 degrees, azimuth 62.30 degrees
clear-sky GHI 30.5 W/m2
```

This program shows an error. It gives a date that is not a number, then tests the kind of the error:

```go
package main

import (
	"errors"
	"fmt"
	"math"

	solar "ricemath.com/solar"
)

func main() {
	_, err := solar.JulianDay(2000, 1, math.NaN())
	var bad *solar.InvalidInputError
	fmt.Println(errors.Is(err, solar.ErrInvalidInput), errors.Is(err, solar.ErrNoValue))
	if errors.As(err, &bad) {
		fmt.Printf("name %s: %s\n", bad.Name, bad.Reason)
	}
}
```

Output:

```text
true false
name day: must be finite and in its stated half-open interval
```

## Functions

Angles are in degrees, irradiance is in W/m², temperature is in °C, wind speed is in m/s and a Julian day is in days. Read the unit of each input in its table: the `Site` type uses millibar for pressure. The Go name can differ from the name in other languages, so the table shows both.

| Go function | Name in other languages | What it does |
| --- | --- | --- |
| [`SandiaModuleTemperature`](#sandiamoduletemperature) | `sandia_module_temperature` | Estimates how hot the panel back will get in sunlight. |
| [`SandiaCellTemperature`](#sandiacelltemperature) | `sandia_cell_temperature` | Estimates how hot the cells inside a panel will get in sunlight. |
| [`FaimanTemperature`](#faimantemperature) | `faiman_temperature` | Estimates how hot the panel will get in sunlight. |
| [`PvsystTemperature`](#pvsysttemperature) | `pvsyst_temperature` | Estimates how hot the cells inside a panel will get in sunlight. |
| [`RossTemperature`](#rosstemperature) | `ross_temperature` | Estimates how hot the cells inside a panel will get in sunlight. |
| [`NoctSimpleTemperature`](#noctsimpletemperature) | `noct_simple_temperature` | Estimates how hot the cells inside a panel will get in sunlight. |
| [`GenericLinearTemperature`](#genericlineartemperature) | `generic_linear_temperature` | Estimates how hot the cells inside a panel will get in sunlight. |
| [`HaurwitzGhi`](#haurwitzghi) | `haurwitz_ghi` | Estimates sunlight on level ground when the sky is clear. |
| [`IneichenPerez`](#ineichenperez) | `ineichen_perez` | Estimates direct and scattered sunlight under a clear sky. |
| [`ClearnessIndex`](#clearnessindex) | `clearness_index` | Compares sunlight on level ground with sunlight before it enters the air. |
| [`ErbsDiffuseFraction`](#erbsdiffusefraction) | `erbs_diffuse_fraction` | Estimates the share of sunlight that comes from the sky rather than straight from the Sun. |
| [`Erbs`](#erbs) | `erbs` | Splits measured sunlight on level ground into direct and scattered parts. |
| [`BolandDiffuseFraction`](#bolanddiffusefraction) | `boland_diffuse_fraction` | Estimates the share of sunlight that comes from the sky rather than straight from the Sun. |
| [`Boland`](#boland) | `boland` | Splits measured sunlight on level ground into direct and scattered parts. |
| [`OrgillHollandsDiffuseFraction`](#orgillhollandsdiffusefraction) | `orgill_hollands_diffuse_fraction` | Estimates the share of sunlight that comes from the sky rather than straight from the Sun. |
| [`OrgillHollands`](#orgillhollands) | `orgill_hollands` | Splits measured sunlight on level ground into direct and scattered parts. |
| [`ClosureDni`](#closuredni) | `closure_dni` | Finds direct sunlight when total and scattered sunlight are known. |
| [`ClosureGhi`](#closureghi) | `closure_ghi` | Finds total sunlight on level ground from direct and scattered light. |
| [`ClosureDhi`](#closuredhi) | `closure_dhi` | Finds scattered sunlight when total and direct sunlight are known. |
| [`ClearskyIndex`](#clearskyindex) | `clearsky_index` | Compares measured sunlight with a clear-sky estimate. |
| [`CosAngleOfIncidence`](#cosangleofincidence) | `cos_angle_of_incidence` | Tells you how directly sunlight strikes a surface. |
| [`RelativeAirMass`](#relativeairmass) | `relative_air_mass` | Estimates how much air sunlight passes through. |
| [`AbsoluteAirMass`](#absoluteairmass) | `absolute_air_mass` | Adjusts the sunlight path through air for local pressure. |
| [`ExtraterrestrialIrradiance`](#extraterrestrialirradiance) | `extraterrestrial_irradiance` | Estimates sunlight power outside the air around Earth for a day of the year. |
| [`TrackerIdealRotation`](#trackeridealrotation) | `tracker_ideal_rotation` | Finds the turn that points a panel toward the Sun around one axis. |
| [`TrackerRotation`](#trackerrotation) | `tracker_rotation` | Finds a panel turn within its movement limits. |
| [`TrackerSurface`](#trackersurface) | `tracker_surface` | Tells you the slope and direction of a panel after a tracker turns it. |
| [`ProfileAngle`](#profileangle) | `profile_angle` | Finds the Sun height in a vertical slice across a panel row. |
| [`MaskingAngle`](#maskingangle) | `masking_angle` | Finds how high the next row blocks the sky from a point on a panel. |
| [`RowShadedFraction`](#rowshadedfraction) | `row_shaded_fraction` | Estimates what part of a panel row is shaded by the row in front. |
| [`MaskedSkyViewFactor`](#maskedskyviewfactor) | `masked_sky_view_factor` | Estimates how much sky light remains after another row blocks part of the view. |
| [`AshraeIam`](#ashraeiam) | `ashrae_iam` | Estimates how much light enters a panel when sunlight strikes at an angle. |
| [`MartinRuizIam`](#martinruiziam) | `martin_ruiz_iam` | Estimates how much light enters a panel when sunlight strikes at an angle. |
| [`PhysicalIam`](#physicaliam) | `physical_iam` | Estimates how much light enters a panel when sunlight strikes at an angle. |
| [`SchlickIam`](#schlickiam) | `schlick_iam` | Estimates how much light enters a panel when sunlight strikes at an angle. |
| [`SapmIam`](#sapmiam) | `sapm_iam` | Estimates how much light enters a panel when sunlight strikes at an angle. |
| [`TableIam`](#tableiam) | `table_iam` | Finds an angle loss factor from your own measurements. |
| [`Position`](#position) | `solar_position` | Finds where the Sun appears in the sky at a place and time. |
| [`SunRiseTransitSet`](#sunrisetransitset) | `sun_rise_transit_set` | Estimates sunrise, local solar noon and sunset for one day. |
| [`HourAngle`](#hourangle) | `hour_angle` | Tells you how far the Sun is from local solar noon. |
| [`AnalyticSunPosition`](#analyticsunposition) | `analytic_sun_position` | Finds a simple Sun direction from its seasonal position and time of day. |
| [`SunsetHourAngle`](#sunsethourangle) | `sunset_hour_angle` | Finds how far after solar noon sunset occurs. |
| [`DailyExtraterrestrialHorizontal`](#dailyextraterrestrialhorizontal) | `daily_extraterrestrial_horizontal` | Estimates the sunlight energy for a whole day before air weakens it. |
| [`SpaGeocentric`](#spageocentric) | `spa_geocentric` | Finds the Sun position as seen from the centre of Earth. |
| [`SpaTopocentric`](#spatopocentric) | `spa_topocentric` | Finds where the Sun appears in the sky at your site. |
| [`JulianDay`](#julianday) | `julian_day` | Turns a calendar date into a continuous day count. |
| [`UnixToJulianDay`](#unixtojulianday) | `unix_to_julian_day` | Turns a computer time stamp into a continuous day count. |
| [`IsotropicSkyDiffuse`](#isotropicskydiffuse) | `isotropic_sky_diffuse` | Estimates scattered sky light on a sloped panel. |
| [`GroundDiffuse`](#grounddiffuse) | `ground_diffuse` | Estimates light that reflects from the ground onto a panel. |
| [`BeamComponent`](#beamcomponent) | `beam_component` | Finds direct sunlight power on a panel with a given slope and direction. |
| [`HayDaviesSkyDiffuse`](#haydaviesskydiffuse) | `hay_davies_sky_diffuse` | Estimates scattered sky light on a sloped panel with extra brightness around the Sun. |
| [`ReindlSkyDiffuse`](#reindlskydiffuse) | `reindl_sky_diffuse` | Estimates scattered sky light on a sloped panel with extra brightness near the Sun and horizon. |
| [`KlucherSkyDiffuse`](#klucherskydiffuse) | `klucher_sky_diffuse` | Estimates scattered sky light on a sloped panel with uneven sky brightness. |
| [`KingSkyDiffuse`](#kingskydiffuse) | `king_sky_diffuse` | Estimates scattered sky light on a sloped panel with a correction based on Sun height. |
| [`PerezSkyDiffuse`](#perezskydiffuse) | `perez_sky_diffuse` | Estimates scattered sky light on a sloped panel with the Perez 1990 model. |
| [`PerezComponents`](#perezcomponents) | `perez_components` | Gives the isotropic, circumsolar and horizon parts of the Perez sky light. |
| [`AirmassKasten1966`](#airmasskasten1966) | `airmass_kasten1966` | Estimates how much air the sunlight crosses compared with a Sun straight overhead. |
| [`DiscKn`](#disckn) | `disc_kn` | Gives the share of outside-air direct sunlight that reaches the ground in the DISC model. |
| [`Disc`](#disc) | `disc` | Splits measured sunlight on level ground into its direct beam part with the DISC model. |

The batch functions are in the Rust library only.

Not in this language: from_f64, to_f64, abs, min, max, floor, sqrt, powf, exp, exp_m1, ln, ln_1p, sin, cos, tan, asin, acos, atan, atan2, radians, degrees, is_nan, is_finite, faiman_temperature_batch, pvsyst_temperature_batch, ross_temperature_batch

Use the Go `math` package for these number operations.

The exported types hold inputs, results and error details:

| Type | Purpose |
| --- | --- |
| `Float` | Permits types with underlying type `float32` or `float64`. |
| `Site` | Holds observer location and atmospheric inputs. |
| `Geocentric` | Holds Sun coordinates for one instant. |
| `Topocentric` | Holds Sun coordinates for one observer. |
| `Components[T]` | Holds global, direct and diffuse irradiance. |
| `SunTimes` | Holds sunrise, transit and sunset Julian days. |
| `InvalidInputError` | Names the input and the rule it breaks. |
| `NoValueError` | Gives the reason no finite result exists. |

### `SandiaModuleTemperature`

- **In plain words:** Estimates how hot the panel back will get in sunlight. Use it to account for sunlight heating and wind cooling.

- **Call:**

  ```go
  func SandiaModuleTemperature[T Float](poaGlobal, tempAir, windSpeed, a, b T) (T, error)
  ```

  Use `float64` arguments for double precision, or `float32` arguments for single precision. All floating-point arguments must have the same type, and the result has that type.

- **Inputs:**

  `T` means `float32` or `float64`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `poaGlobal` | `T` | W/m² | all sunlight on the panel | at least 0 |
  | `tempAir` | `T` | °C | surrounding air temperature | any finite value |
  | `windSpeed` | `T` | m/s | wind speed | at least 0 |
  | `a` | `T` | logarithmic fit coefficient | any finite value | a + b × wind_speed is dimensionless |
  | `b` | `T` | s/m | wind fit coefficient | any finite value |

- **Result:** Go return type `(T, error)`. Temperature in °C.

- **Errors:** An input breaks its stated rule, or a calculated result is not finite.
  - An input breaks its rule: the function returns a `*solar.InvalidInputError`. Test it with `errors.Is(err, solar.ErrInvalidInput)`. The `Name` field is the input to correct, and `Reason` tells the rule.
  - A calculated result is not finite: the function returns a `*solar.NoValueError`. Test it with `errors.Is(err, solar.ErrNoValue)`. Change the inputs so that the result stays in the range of the type.

- **Example:**

  ```go
  v, err := solar.SandiaModuleTemperature(800.0, 25.0, 2.0, -3.47, -0.0594)
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("%.10g\n", v)
  ```

  Printed result:

  ```text
  47.10517464
  ```

- **Method:** Uses the Sandia module model.

### `SandiaCellTemperature`

- **In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating and wind cooling.

- **Call:**

  ```go
  func SandiaCellTemperature[T Float](poaGlobal, tempAir, windSpeed, a, b, deltaT T) (T, error)
  ```

  Use `float64` arguments for double precision, or `float32` arguments for single precision. All floating-point arguments must have the same type, and the result has that type.

- **Inputs:**

  `T` means `float32` or `float64`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `poaGlobal` | `T` | W/m² | all sunlight on the panel | at least 0 |
  | `tempAir` | `T` | °C | surrounding air temperature | any finite value |
  | `windSpeed` | `T` | m/s | wind speed | at least 0 |
  | `a` | `T` | logarithmic fit coefficient | any finite value | a + b × wind_speed is dimensionless |
  | `b` | `T` | s/m | wind fit coefficient | any finite value |
  | `deltaT` | `T` | °C | cell minus module temperature at 1000 W/m² | any finite value |

- **Result:** Go return type `(T, error)`. Temperature in °C.

- **Errors:** An input breaks its stated rule, or a calculated result is not finite.
  - An input breaks its rule: the function returns a `*solar.InvalidInputError`. Test it with `errors.Is(err, solar.ErrInvalidInput)`. The `Name` field is the input to correct, and `Reason` tells the rule.
  - A calculated result is not finite: the function returns a `*solar.NoValueError`. Test it with `errors.Is(err, solar.ErrNoValue)`. Change the inputs so that the result stays in the range of the type.

- **Example:**

  ```go
  v, err := solar.SandiaCellTemperature(800.0, 25.0, 2.0, -3.47, -0.0594, 3.0)
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("%.10g\n", v)
  ```

  Printed result:

  ```text
  49.50517464
  ```

- **Method:** Uses the Sandia module model with the cell temperature offset.

### `FaimanTemperature`

- **In plain words:** Estimates how hot the panel will get in sunlight. Use it to account for sunlight heating and wind cooling.

- **Call:**

  ```go
  func FaimanTemperature[T Float](poaGlobal, tempAir, windSpeed, u0, u1 T) (T, error)
  ```

  Use `float64` arguments for double precision, or `float32` arguments for single precision. All floating-point arguments must have the same type, and the result has that type.

- **Inputs:**

  `T` means `float32` or `float64`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `poaGlobal` | `T` | W/m² | all sunlight on the panel | at least 0 |
  | `tempAir` | `T` | °C | surrounding air temperature | any finite value |
  | `windSpeed` | `T` | m/s | wind speed | at least 0 |
  | `u0` | `T` | W/(m²·K) | heat loss without wind | greater than 0 |
  | `u1` | `T` | W/(m²·K) per m/s | added heat loss from wind | at least 0 |

- **Result:** Go return type `(T, error)`. Temperature in °C.

- **Errors:** An input breaks its stated rule, or a calculated result is not finite.
  - An input breaks its rule: the function returns a `*solar.InvalidInputError`. Test it with `errors.Is(err, solar.ErrInvalidInput)`. The `Name` field is the input to correct, and `Reason` tells the rule.
  - A calculated result is not finite: the function returns a `*solar.NoValueError`. Test it with `errors.Is(err, solar.ErrNoValue)`. Change the inputs so that the result stays in the range of the type.

- **Example:**

  ```go
  v, err := solar.FaimanTemperature(800.0, 25.0, 2.0, 25.0, 6.84)
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("%.10g\n", v)
  ```

  Printed result:

  ```text
  45.68252327
  ```

- **Method:** Uses the Faiman heat-loss model.

### `PvsystTemperature`

- **In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating and wind cooling.

- **Call:**

  ```go
  func PvsystTemperature[T Float](poaGlobal, tempAir, windSpeed, uc, uv, moduleEfficiency, alphaAbsorption T) (T, error)
  ```

  Use `float64` arguments for double precision, or `float32` arguments for single precision. All floating-point arguments must have the same type, and the result has that type.

- **Inputs:**

  `T` means `float32` or `float64`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `poaGlobal` | `T` | W/m² | all sunlight on the panel | at least 0 |
  | `tempAir` | `T` | °C | surrounding air temperature | any finite value |
  | `windSpeed` | `T` | m/s | wind speed | at least 0 |
  | `uc` | `T` | W/(m²·K) | heat loss without wind | greater than 0 |
  | `uv` | `T` | W/(m²·K) per m/s | added heat loss from wind | at least 0 |
  | `moduleEfficiency` | `T` | dimensionless | fraction converted to electricity | [0, 1) |
  | `alphaAbsorption` | `T` | dimensionless | fraction of light absorbed | [0, 1] |

- **Result:** Go return type `(T, error)`. Temperature in °C.

- **Errors:** An input breaks its stated rule, or a calculated result is not finite.
  - An input breaks its rule: the function returns a `*solar.InvalidInputError`. Test it with `errors.Is(err, solar.ErrInvalidInput)`. The `Name` field is the input to correct, and `Reason` tells the rule.
  - A calculated result is not finite: the function returns a `*solar.NoValueError`. Test it with `errors.Is(err, solar.ErrNoValue)`. Change the inputs so that the result stays in the range of the type.

- **Example:**

  ```go
  v, err := solar.PvsystTemperature(800.0, 25.0, 2.0, 29.0, 0.0, 0.15, 0.9)
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("%.10g\n", v)
  ```

  Printed result:

  ```text
  46.10344828
  ```

- **Method:** Uses the PVsyst heat balance.

### `RossTemperature`

- **In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating with a panel temperature rating.

- **Call:**

  ```go
  func RossTemperature[T Float](poaGlobal, tempAir, noct T) (T, error)
  ```

  Use `float64` arguments for double precision, or `float32` arguments for single precision. All floating-point arguments must have the same type, and the result has that type.

- **Inputs:**

  `T` means `float32` or `float64`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `poaGlobal` | `T` | W/m² | all sunlight on the panel | at least 0 |
  | `tempAir` | `T` | °C | surrounding air temperature | any finite value |
  | `noct` | `T` | °C | nominal operating cell temperature | greater than 20, with a finite difference from 20 |

- **Result:** Go return type `(T, error)`. Temperature in °C.

- **Errors:** An input breaks its stated rule, or a calculated result is not finite.
  - An input breaks its rule: the function returns a `*solar.InvalidInputError`. Test it with `errors.Is(err, solar.ErrInvalidInput)`. The `Name` field is the input to correct, and `Reason` tells the rule.
  - A calculated result is not finite: the function returns a `*solar.NoValueError`. Test it with `errors.Is(err, solar.ErrNoValue)`. Change the inputs so that the result stays in the range of the type.

- **Example:**

  ```go
  v, err := solar.RossTemperature(800.0, 25.0, 45.0)
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("%.10g\n", v)
  ```

  Printed result:

  ```text
  50
  ```

- **Method:** Uses the Ross NOCT model.

### `NoctSimpleTemperature`

- **In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating with a panel temperature rating.

- **Call:**

  ```go
  func NoctSimpleTemperature[T Float](poaGlobal, tempAir, noct, moduleEfficiency, transmittanceAbsorptance T) (T, error)
  ```

  Use `float64` arguments for double precision, or `float32` arguments for single precision. All floating-point arguments must have the same type, and the result has that type.

- **Inputs:**

  `T` means `float32` or `float64`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `poaGlobal` | `T` | W/m² | all sunlight on the panel | at least 0 |
  | `tempAir` | `T` | °C | surrounding air temperature | any finite value |
  | `noct` | `T` | °C | nominal operating cell temperature | greater than 20, with a finite difference from 20 |
  | `moduleEfficiency` | `T` | dimensionless | fraction converted to electricity | [0, 1) |
  | `transmittanceAbsorptance` | `T` | dimensionless | combined glass transmission and cell absorption | [T::MIN_POSITIVE, 1] |

- **Result:** Go return type `(T, error)`. Temperature in °C.

- **Errors:** An input breaks its stated rule, or a calculated result is not finite.
  - An input breaks its rule: the function returns a `*solar.InvalidInputError`. Test it with `errors.Is(err, solar.ErrInvalidInput)`. The `Name` field is the input to correct, and `Reason` tells the rule.
  - A calculated result is not finite: the function returns a `*solar.NoValueError`. Test it with `errors.Is(err, solar.ErrNoValue)`. Change the inputs so that the result stays in the range of the type.

- **Example:**

  ```go
  v, err := solar.NoctSimpleTemperature(800.0, 25.0, 45.0, 0.15, 0.9)
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("%.10g\n", v)
  ```

  Printed result:

  ```text
  45.83333333
  ```

- **Method:** Uses the simple NOCT heat balance.

### `GenericLinearTemperature`

- **In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating and wind cooling.

- **Call:**

  ```go
  func GenericLinearTemperature[T Float](poaGlobal, tempAir, windSpeed, uConst, duWind, moduleEfficiency, absorptance T) (T, error)
  ```

  Use `float64` arguments for double precision, or `float32` arguments for single precision. All floating-point arguments must have the same type, and the result has that type.

- **Inputs:**

  `T` means `float32` or `float64`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `poaGlobal` | `T` | W/m² | all sunlight on the panel | at least 0 |
  | `tempAir` | `T` | °C | surrounding air temperature | any finite value |
  | `windSpeed` | `T` | m/s | wind speed | at least 0 |
  | `uConst` | `T` | W/(m²·K) | heat loss without wind | greater than 0 |
  | `duWind` | `T` | W/(m²·K) per m/s | added heat loss from wind | at least 0 |
  | `moduleEfficiency` | `T` | dimensionless | fraction converted to electricity | [0, 1) |
  | `absorptance` | `T` | dimensionless | fraction absorbed | [T::MIN_POSITIVE, 1] |

- **Result:** Go return type `(T, error)`. Temperature in °C.

- **Errors:** An input breaks its stated rule, or a calculated result is not finite.
  - An input breaks its rule: the function returns a `*solar.InvalidInputError`. Test it with `errors.Is(err, solar.ErrInvalidInput)`. The `Name` field is the input to correct, and `Reason` tells the rule.
  - A calculated result is not finite: the function returns a `*solar.NoValueError`. Test it with `errors.Is(err, solar.ErrNoValue)`. Change the inputs so that the result stays in the range of the type.

- **Example:**

  ```go
  v, err := solar.GenericLinearTemperature(800.0, 25.0, 2.0, 25.0, 6.84, 0.15, 0.9)
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("%.10g\n", v)
  ```

  Printed result:

  ```text
  40.51189245
  ```

- **Method:** Uses the linear absorbed-power heat balance.

### `HaurwitzGhi`

- **In plain words:** Estimates sunlight on level ground when the sky is clear. Use it when only the Sun height is available.

- **Call:**

  ```go
  func HaurwitzGhi[T Float](zenith T) (T, error)
  ```

  Use `float64` arguments for double precision, or `float32` arguments for single precision. All floating-point arguments must have the same type, and the result has that type.

- **Inputs:**

  `T` means `float32` or `float64`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `zenith` | `T` | degrees from vertical | Sun position | [0, 180] |

- **Result:** Go return type `(T, error)`. GHI in W/m²; zero at zenith at least 90 degrees.

- **Errors:** An input breaks its stated rule, or a calculated result is not finite.
  - An input breaks its rule: the function returns a `*solar.InvalidInputError`. Test it with `errors.Is(err, solar.ErrInvalidInput)`. The `Name` field is the input to correct, and `Reason` tells the rule.
  - A calculated result is not finite: the function returns a `*solar.NoValueError`. Test it with `errors.Is(err, solar.ErrNoValue)`. Change the inputs so that the result stays in the range of the type.

- **Example:**

  ```go
  v, err := solar.HaurwitzGhi(30.0)
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("%.10g\n", v)
  ```

  Printed result:

  ```text
  888.2713353
  ```

- **Method:** Uses the Haurwitz clear-sky model.

### `IneichenPerez`

- **In plain words:** Estimates direct and scattered sunlight under a clear sky. Use it when you know the site height and air clarity.

- **Call:**

  ```go
  func IneichenPerez[T Float](zenith, airMass, linkeTurbidity, altitude, dniExtra T) (Components[T], error)
  ```

  Use `float64` arguments for double precision, or `float32` arguments for single precision. All floating-point arguments must have the same type, and the result has that type.

- **Inputs:**

  `T` means `float32` or `float64`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `zenith` | `T` | degrees from vertical | Sun position | [0, 180] |
  | `airMass` | `T` | dimensionless | pressure-corrected air mass | greater than 0 |
  | `linkeTurbidity` | `T` | dimensionless | air weakening factor | at least 1 |
  | `altitude` | `T` | m above sea level | site height | [-1000, 10000] |
  | `dniExtra` | `T` | W/m² | direct sunlight outside the atmosphere | greater than 0 |

- **Result:** Go return type `(Components[T], error)`. `Components` with ghi, dni and dhi in W/m²; all zero at zenith at least 90 degrees.

  | Field | Unit | Meaning |
  | --- | --- | --- |
  | `Ghi` | W/m² | global horizontal irradiance |
  | `Dni` | W/m² | direct normal irradiance |
  | `Dhi` | W/m² | diffuse horizontal irradiance |

- **Errors:** An input breaks its stated rule, or a calculated result is not finite.
  - An input breaks its rule: the function returns a `*solar.InvalidInputError`. Test it with `errors.Is(err, solar.ErrInvalidInput)`. The `Name` field is the input to correct, and `Reason` tells the rule.
  - A calculated result is not finite: the function returns a `*solar.NoValueError`. Test it with `errors.Is(err, solar.ErrNoValue)`. Change the inputs so that the result stays in the range of the type.

- **Example:**

  ```go
  v, err := solar.IneichenPerez(30.0, 1.15, 3.0, 0.0, 1360.0)
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("%+v\n", v)
  ```

  Printed result:

  ```text
  {Ghi:894.5496239729348 Dni:914.419460734021 Dhi:102.63914126240559}
  ```

- **Method:** Uses Ineichen and Perez without the Perez enhancement factor.

### `ClearnessIndex`

- **In plain words:** Compares sunlight on level ground with sunlight before it enters the air. Use it to estimate the share of scattered light.

- **Call:**

  ```go
  func ClearnessIndex[T Float](ghi, zenith, dniExtra T) (T, error)
  ```

  Use `float64` arguments for double precision, or `float32` arguments for single precision. All floating-point arguments must have the same type, and the result has that type.

- **Inputs:**

  `T` means `float32` or `float64`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `ghi` | `T` | W/m² | all sunlight on a horizontal surface | at least 0 |
  | `zenith` | `T` | degrees from vertical | Sun position | [0, 180] |
  | `dniExtra` | `T` | W/m² | direct sunlight outside the atmosphere | greater than 0 |

- **Result:** Go return type `(T, error)`. Clearness index, dimensionless, capped at 1.

- **Errors:** An input breaks its stated rule, or a calculated result is not finite.
  - An input breaks its rule: the function returns a `*solar.InvalidInputError`. Test it with `errors.Is(err, solar.ErrInvalidInput)`. The `Name` field is the input to correct, and `Reason` tells the rule.
  - A calculated result is not finite: the function returns a `*solar.NoValueError`. Test it with `errors.Is(err, solar.ErrNoValue)`. Change the inputs so that the result stays in the range of the type.

- **Example:**

  ```go
  v, err := solar.ClearnessIndex(600.0, 40.0, 1360.0)
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("%.10g\n", v)
  ```

  Printed result:

  ```text
  0.5759149806
  ```

- **Method:** Uses a zenith cosine floor of 0.065 and caps the ratio.

### `ErbsDiffuseFraction`

- **In plain words:** Estimates the share of sunlight that comes from the sky rather than straight from the Sun. Use it with an existing clearness index and the Erbs model.

- **Call:**

  ```go
  func ErbsDiffuseFraction[T Float](clearnessIndex T) (T, error)
  ```

  Use `float64` arguments for double precision, or `float32` arguments for single precision. All floating-point arguments must have the same type, and the result has that type.

- **Inputs:**

  `T` means `float32` or `float64`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `clearnessIndex` | `T` | dimensionless | sunlight fraction relative to outside the atmosphere | [0, 1] |

- **Result:** Go return type `(T, error)`. Diffuse fraction, dimensionless.

- **Errors:** An input breaks its stated rule, or a calculated result is not finite.
  - An input breaks its rule: the function returns a `*solar.InvalidInputError`. Test it with `errors.Is(err, solar.ErrInvalidInput)`. The `Name` field is the input to correct, and `Reason` tells the rule.
  - A calculated result is not finite: the function returns a `*solar.NoValueError`. Test it with `errors.Is(err, solar.ErrNoValue)`. Change the inputs so that the result stays in the range of the type.

- **Example:**

  ```go
  v, err := solar.ErbsDiffuseFraction(0.5)
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("%.10g\n", v)
  ```

  Printed result:

  ```text
  0.65915
  ```

- **Method:** Uses the Erbs diffuse-fraction fit.

### `Erbs`

- **In plain words:** Splits measured sunlight on level ground into direct and scattered parts. Use it when you have total sunlight but need both parts with the Erbs model.

- **Call:**

  ```go
  func Erbs[T Float](ghi, zenith, dniExtra T) (Components[T], error)
  ```

  Use `float64` arguments for double precision, or `float32` arguments for single precision. All floating-point arguments must have the same type, and the result has that type.

- **Inputs:**

  `T` means `float32` or `float64`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `ghi` | `T` | W/m² | all sunlight on a horizontal surface | at least 0 |
  | `zenith` | `T` | degrees from vertical | Sun position | [0, 180] |
  | `dniExtra` | `T` | W/m² | direct sunlight outside the atmosphere | greater than 0 |

- **Result:** Go return type `(Components[T], error)`. `Components` with ghi, dni and dhi in the input irradiance unit; at zenith at least 87 degrees dni is zero and dhi equals ghi.

  | Field | Unit | Meaning |
  | --- | --- | --- |
  | `Ghi` | W/m² | global horizontal irradiance |
  | `Dni` | W/m² | direct normal irradiance |
  | `Dhi` | W/m² | diffuse horizontal irradiance |

- **Errors:** An input breaks its stated rule, or a calculated result is not finite.
  - An input breaks its rule: the function returns a `*solar.InvalidInputError`. Test it with `errors.Is(err, solar.ErrInvalidInput)`. The `Name` field is the input to correct, and `Reason` tells the rule.
  - A calculated result is not finite: the function returns a `*solar.NoValueError`. Test it with `errors.Is(err, solar.ErrNoValue)`. Change the inputs so that the result stays in the range of the type.

- **Example:**

  ```go
  v, err := solar.Erbs(600.0, 40.0, 1360.0)
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("%+v\n", v)
  ```

  Printed result:

  ```text
  {Ghi:600 Dni:397.06530770186725 Dhi:295.8303274796574}
  ```

- **Method:** Applies the Erbs diffuse fraction and the 87-degree direct-light cutoff.

### `BolandDiffuseFraction`

- **In plain words:** Estimates the share of sunlight that comes from the sky rather than straight from the Sun. Use it with an existing clearness index and the Boland model.

- **Call:**

  ```go
  func BolandDiffuseFraction[T Float](clearnessIndex, a, b T) (T, error)
  ```

  Use `float64` arguments for double precision, or `float32` arguments for single precision. All floating-point arguments must have the same type, and the result has that type.

- **Inputs:**

  `T` means `float32` or `float64`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `clearnessIndex` | `T` | dimensionless | sunlight fraction relative to outside the atmosphere | [0, 1] |
  | `a` | `T` | dimensionless | model fit coefficient | any finite value |
  | `b` | `T` | dimensionless | model fit coefficient | any finite value |

- **Result:** Go return type `(T, error)`. Diffuse fraction, dimensionless.

- **Errors:** An input breaks its stated rule, or a calculated result is not finite.
  - An input breaks its rule: the function returns a `*solar.InvalidInputError`. Test it with `errors.Is(err, solar.ErrInvalidInput)`. The `Name` field is the input to correct, and `Reason` tells the rule.
  - A calculated result is not finite: the function returns a `*solar.NoValueError`. Test it with `errors.Is(err, solar.ErrNoValue)`. Change the inputs so that the result stays in the range of the type.

- **Example:**

  ```go
  v, err := solar.BolandDiffuseFraction(0.5, 8.645, 0.613)
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("%.10g\n", v)
  ```

  Printed result:

  ```text
  0.7264896952
  ```

- **Method:** Uses the Boland diffuse-fraction fit.

### `Boland`

- **In plain words:** Splits measured sunlight on level ground into direct and scattered parts. Use it when you have total sunlight but need both parts with the Boland model.

- **Call:**

  ```go
  func Boland[T Float](ghi, zenith, dniExtra, a, b T) (Components[T], error)
  ```

  Use `float64` arguments for double precision, or `float32` arguments for single precision. All floating-point arguments must have the same type, and the result has that type.

- **Inputs:**

  `T` means `float32` or `float64`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `ghi` | `T` | W/m² | all sunlight on a horizontal surface | at least 0 |
  | `zenith` | `T` | degrees from vertical | Sun position | [0, 180] |
  | `dniExtra` | `T` | W/m² | direct sunlight outside the atmosphere | greater than 0 |
  | `a` | `T` | dimensionless | model fit coefficient | any finite value |
  | `b` | `T` | dimensionless | model fit coefficient | any finite value |

- **Result:** Go return type `(Components[T], error)`. `Components` with ghi, dni and dhi in the input irradiance unit; at zenith at least 87 degrees dni is zero and dhi equals ghi.

  | Field | Unit | Meaning |
  | --- | --- | --- |
  | `Ghi` | W/m² | global horizontal irradiance |
  | `Dni` | W/m² | direct normal irradiance |
  | `Dhi` | W/m² | diffuse horizontal irradiance |

- **Errors:** An input breaks its stated rule, or a calculated result is not finite.
  - An input breaks its rule: the function returns a `*solar.InvalidInputError`. Test it with `errors.Is(err, solar.ErrInvalidInput)`. The `Name` field is the input to correct, and `Reason` tells the rule.
  - A calculated result is not finite: the function returns a `*solar.NoValueError`. Test it with `errors.Is(err, solar.ErrNoValue)`. Change the inputs so that the result stays in the range of the type.

- **Example:**

  ```go
  v, err := solar.Boland(600.0, 40.0, 1360.0, 8.645, 0.613)
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("%+v\n", v)
  ```

  Printed result:

  ```text
  {Ghi:600 Dni:329.3773898454895 Dhi:347.68228081982943}
  ```

- **Method:** Applies the Boland diffuse fraction and the 87-degree direct-light cutoff.

### `OrgillHollandsDiffuseFraction`

- **In plain words:** Estimates the share of sunlight that comes from the sky rather than straight from the Sun. Use it with an existing clearness index and the Orgill and Hollands model.

- **Call:**

  ```go
  func OrgillHollandsDiffuseFraction[T Float](clearnessIndex T) (T, error)
  ```

  Use `float64` arguments for double precision, or `float32` arguments for single precision. All floating-point arguments must have the same type, and the result has that type.

- **Inputs:**

  `T` means `float32` or `float64`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `clearnessIndex` | `T` | dimensionless | sunlight fraction relative to outside the atmosphere | [0, 1] |

- **Result:** Go return type `(T, error)`. Diffuse fraction, dimensionless.

- **Errors:** An input breaks its stated rule, or a calculated result is not finite.
  - An input breaks its rule: the function returns a `*solar.InvalidInputError`. Test it with `errors.Is(err, solar.ErrInvalidInput)`. The `Name` field is the input to correct, and `Reason` tells the rule.
  - A calculated result is not finite: the function returns a `*solar.NoValueError`. Test it with `errors.Is(err, solar.ErrNoValue)`. Change the inputs so that the result stays in the range of the type.

- **Example:**

  ```go
  v, err := solar.OrgillHollandsDiffuseFraction(0.5)
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("%.10g\n", v)
  ```

  Printed result:

  ```text
  0.637
  ```

- **Method:** Uses the Orgill and Hollands diffuse-fraction fit.

### `OrgillHollands`

- **In plain words:** Splits measured sunlight on level ground into direct and scattered parts. Use it when you have total sunlight but need both parts with the Orgill and Hollands model.

- **Call:**

  ```go
  func OrgillHollands[T Float](ghi, zenith, dniExtra T) (Components[T], error)
  ```

  Use `float64` arguments for double precision, or `float32` arguments for single precision. All floating-point arguments must have the same type, and the result has that type.

- **Inputs:**

  `T` means `float32` or `float64`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `ghi` | `T` | W/m² | all sunlight on a horizontal surface | at least 0 |
  | `zenith` | `T` | degrees from vertical | Sun position | [0, 180] |
  | `dniExtra` | `T` | W/m² | direct sunlight outside the atmosphere | greater than 0 |

- **Result:** Go return type `(Components[T], error)`. `Components` with ghi, dni and dhi in the input irradiance unit; at zenith at least 87 degrees dni is zero and dhi equals ghi.

  | Field | Unit | Meaning |
  | --- | --- | --- |
  | `Ghi` | W/m² | global horizontal irradiance |
  | `Dni` | W/m² | direct normal irradiance |
  | `Dhi` | W/m² | diffuse horizontal irradiance |

- **Errors:** An input breaks its stated rule, or a calculated result is not finite.
  - An input breaks its rule: the function returns a `*solar.InvalidInputError`. Test it with `errors.Is(err, solar.ErrInvalidInput)`. The `Name` field is the input to correct, and `Reason` tells the rule.
  - A calculated result is not finite: the function returns a `*solar.NoValueError`. Test it with `errors.Is(err, solar.ErrNoValue)`. Change the inputs so that the result stays in the range of the type.

- **Example:**

  ```go
  v, err := solar.OrgillHollands(600.0, 40.0, 1360.0)
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("%+v\n", v)
  ```

  Printed result:

  ```text
  {Ghi:600 Dni:393.724073424358 Dhi:298.389861431102}
  ```

- **Method:** Applies the Orgill and Hollands diffuse fraction and the 87-degree direct-light cutoff.

### `ClosureDni`

- **In plain words:** Finds direct sunlight when total and scattered sunlight are known. Use it to fill a missing measurement.

- **Call:**

  ```go
  func ClosureDni[T Float](ghi, dhi, zenith T) (T, error)
  ```

  Use `float64` arguments for double precision, or `float32` arguments for single precision. All floating-point arguments must have the same type, and the result has that type.

- **Inputs:**

  `T` means `float32` or `float64`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `ghi` | `T` | W/m² | all sunlight on a horizontal surface | at least 0 |
  | `dhi` | `T` | W/m² | scattered horizontal sunlight | [0, ghi] |
  | `zenith` | `T` | degrees from vertical | Sun position | [0, 180] |

- **Result:** Go return type `(T, error)`. DNI in the input irradiance unit.

- **Errors:** An input breaks its stated rule, zenith is at least 90 degrees, or the result is not finite.
  - An input breaks its rule: the function returns a `*solar.InvalidInputError`. Test it with `errors.Is(err, solar.ErrInvalidInput)`. The `Name` field is the input to correct, and `Reason` tells the rule.
  - A calculated result is not finite: the function returns a `*solar.NoValueError`. Test it with `errors.Is(err, solar.ErrNoValue)`. Change the inputs so that the result stays in the range of the type.

- **Example:**

  ```go
  v, err := solar.ClosureDni(600.0, 100.0, 40.0)
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("%.10g\n", v)
  ```

  Printed result:

  ```text
  652.7036447
  ```

- **Method:** Solves the horizontal light balance for direct normal light.

### `ClosureGhi`

- **In plain words:** Finds total sunlight on level ground from direct and scattered light. Use it to combine the two measured parts.

- **Call:**

  ```go
  func ClosureGhi[T Float](dni, dhi, zenith T) (T, error)
  ```

  Use `float64` arguments for double precision, or `float32` arguments for single precision. All floating-point arguments must have the same type, and the result has that type.

- **Inputs:**

  `T` means `float32` or `float64`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `dni` | `T` | W/m² | direct sunlight on a surface facing the Sun | at least 0 |
  | `dhi` | `T` | W/m² | scattered sunlight on a horizontal surface | at least 0 |
  | `zenith` | `T` | degrees from vertical | Sun position | [0, 180] |

- **Result:** Go return type `(T, error)`. GHI in the input irradiance unit.

- **Errors:** An input breaks its stated rule, or a calculated result is not finite.
  - An input breaks its rule: the function returns a `*solar.InvalidInputError`. Test it with `errors.Is(err, solar.ErrInvalidInput)`. The `Name` field is the input to correct, and `Reason` tells the rule.
  - A calculated result is not finite: the function returns a `*solar.NoValueError`. Test it with `errors.Is(err, solar.ErrNoValue)`. Change the inputs so that the result stays in the range of the type.

- **Example:**

  ```go
  v, err := solar.ClosureGhi(500.0, 100.0, 40.0)
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("%.10g\n", v)
  ```

  Printed result:

  ```text
  483.0222216
  ```

- **Method:** Adds scattered light to the nonnegative horizontal projection of direct light.

### `ClosureDhi`

- **In plain words:** Finds scattered sunlight when total and direct sunlight are known. Use it to fill a missing measurement.

- **Call:**

  ```go
  func ClosureDhi[T Float](ghi, dni, zenith T) (T, error)
  ```

  Use `float64` arguments for double precision, or `float32` arguments for single precision. All floating-point arguments must have the same type, and the result has that type.

- **Inputs:**

  `T` means `float32` or `float64`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `ghi` | `T` | W/m² | all sunlight on a horizontal surface | at least 0 |
  | `dni` | `T` | W/m² | direct sunlight on a surface facing the Sun | at least 0 |
  | `zenith` | `T` | degrees from vertical | Sun position | [0, 180] |

- **Result:** Go return type `(T, error)`. DHI in the input irradiance unit.

- **Errors:** An input breaks its stated rule, the calculated scattered light is negative, or the result is not finite.
  - An input breaks its rule: the function returns a `*solar.InvalidInputError`. Test it with `errors.Is(err, solar.ErrInvalidInput)`. The `Name` field is the input to correct, and `Reason` tells the rule.
  - A calculated result is not finite: the function returns a `*solar.NoValueError`. Test it with `errors.Is(err, solar.ErrNoValue)`. Change the inputs so that the result stays in the range of the type.

- **Example:**

  ```go
  v, err := solar.ClosureDhi(600.0, 700.0, 40.0)
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("%.10g\n", v)
  ```

  Printed result:

  ```text
  63.76888982
  ```

- **Method:** Subtracts the nonnegative horizontal projection of direct light from total light.

### `ClearskyIndex`

- **In plain words:** Compares measured sunlight with a clear-sky estimate. Use it to see how much clouds reduce sunlight.

- **Call:**

  ```go
  func ClearskyIndex[T Float](ghi, clearskyGhi, maxIndex T) (T, error)
  ```

  Use `float64` arguments for double precision, or `float32` arguments for single precision. All floating-point arguments must have the same type, and the result has that type.

- **Inputs:**

  `T` means `float32` or `float64`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `ghi` | `T` | W/m² | all sunlight on a horizontal surface | at least 0 |
  | `clearskyGhi` | `T` | W/m² | modelled clear-sky horizontal sunlight | at least 0 |
  | `maxIndex` | `T` | dimensionless | upper limit for the returned ratio | greater than 0 |

- **Result:** Go return type `(T, error)`. Dimensionless ratio capped at MaxIndex; zero if ClearskyGhi is zero.

- **Errors:** An input breaks its stated rule, or a calculated result is not finite.
  - An input breaks its rule: the function returns a `*solar.InvalidInputError`. Test it with `errors.Is(err, solar.ErrInvalidInput)`. The `Name` field is the input to correct, and `Reason` tells the rule.
  - A calculated result is not finite: the function returns a `*solar.NoValueError`. Test it with `errors.Is(err, solar.ErrNoValue)`. Change the inputs so that the result stays in the range of the type.

- **Example:**

  ```go
  v, err := solar.ClearskyIndex(600.0, 800.0, 2.0)
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("%.10g\n", v)
  ```

  Printed result:

  ```text
  0.75
  ```

- **Method:** Divides measured GHI by clear-sky GHI and caps the ratio.

### `CosAngleOfIncidence`

- **In plain words:** Tells you how directly sunlight strikes a surface. Use it to compare panel directions.

- **Call:**

  ```go
  func CosAngleOfIncidence[T Float](surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth T) (T, error)
  ```

  Use `float64` arguments for double precision, or `float32` arguments for single precision. All floating-point arguments must have the same type, and the result has that type.

- **Inputs:**

  `T` means `float32` or `float64`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `surfaceTilt` | `T` | degrees | surface slope | [0, 180] |
  | `surfaceAzimuth` | `T` | degrees eastward from north | surface direction | [-360, 360] |
  | `solarZenith` | `T` | degrees from vertical | Sun position | [0, 180] |
  | `solarAzimuth` | `T` | degrees eastward from north | Sun direction | [-360, 360] |

- **Result:** Go return type `(T, error)`. Dimensionless cosine in [-1, 1]; negative means the Sun is behind the surface.

- **Errors:** An input breaks its stated rule, or a calculated result is not finite.
  - An input breaks its rule: the function returns a `*solar.InvalidInputError`. Test it with `errors.Is(err, solar.ErrInvalidInput)`. The `Name` field is the input to correct, and `Reason` tells the rule.
  - A calculated result is not finite: the function returns a `*solar.NoValueError`. Test it with `errors.Is(err, solar.ErrNoValue)`. Change the inputs so that the result stays in the range of the type.

- **Example:**

  ```go
  v, err := solar.CosAngleOfIncidence(30.0, 180.0, 40.0, 170.0)
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("%.10g\n", v)
  ```

  Printed result:

  ```text
  0.9799250589
  ```

- **Method:** Takes the dot product of the Sun direction and the surface normal.

### `RelativeAirMass`

- **In plain words:** Estimates how much air sunlight passes through. Use it to estimate how strongly the air weakens sunlight.

- **Call:**

  ```go
  func RelativeAirMass[T Float](zenith T) (T, error)
  ```

  Use `float64` arguments for double precision, or `float32` arguments for single precision. All floating-point arguments must have the same type, and the result has that type.

- **Inputs:**

  `T` means `float32` or `float64`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `zenith` | `T` | degrees from vertical | Sun position | [0, 180] |

- **Result:** Go return type `(T, error)`. Relative air mass, dimensionless.

- **Errors:** Zenith is not finite or outside [0, 180], or the Sun is below the horizon (zenith greater than 90 degrees).
  - An input breaks its rule: the function returns a `*solar.InvalidInputError`. Test it with `errors.Is(err, solar.ErrInvalidInput)`. The `Name` field is the input to correct, and `Reason` tells the rule.
  - A calculated result is not finite: the function returns a `*solar.NoValueError`. Test it with `errors.Is(err, solar.ErrNoValue)`. Change the inputs so that the result stays in the range of the type.

- **Example:**

  ```go
  v, err := solar.RelativeAirMass(40.0)
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("%.10g\n", v)
  ```

  Printed result:

  ```text
  1.304223541
  ```

- **Method:** Uses the Kasten and Young model.

### `AbsoluteAirMass`

- **In plain words:** Adjusts the sunlight path through air for local pressure. Use it at a site above or below sea level.

- **Call:**

  ```go
  func AbsoluteAirMass[T Float](relativeAirMass, pressure T) (T, error)
  ```

  Use `float64` arguments for double precision, or `float32` arguments for single precision. All floating-point arguments must have the same type, and the result has that type.

- **Inputs:**

  `T` means `float32` or `float64`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `relativeAirMass` | `T` | dimensionless | uncorrected air mass | greater than 0 |
  | `pressure` | `T` | Pa | local air pressure | greater than 0 |

- **Result:** Go return type `(T, error)`. Pressure-corrected air mass, dimensionless.

- **Errors:** An input breaks its stated rule, or a calculated result is not finite.
  - An input breaks its rule: the function returns a `*solar.InvalidInputError`. Test it with `errors.Is(err, solar.ErrInvalidInput)`. The `Name` field is the input to correct, and `Reason` tells the rule.
  - A calculated result is not finite: the function returns a `*solar.NoValueError`. Test it with `errors.Is(err, solar.ErrNoValue)`. Change the inputs so that the result stays in the range of the type.

- **Example:**

  ```go
  v, err := solar.AbsoluteAirMass(1.3, 101325.0)
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("%.10g\n", v)
  ```

  Printed result:

  ```text
  1.3
  ```

- **Method:** Scales relative air mass by pressure relative to 101325 Pa.

### `ExtraterrestrialIrradiance`

- **In plain words:** Estimates sunlight power outside the air around Earth for a day of the year. Use it as the starting light level for a sunlight model.

- **Call:**

  ```go
  func ExtraterrestrialIrradiance[T Float](dayOfYear, solarConstant T) (T, error)
  ```

  Use `float64` arguments for double precision, or `float32` arguments for single precision. All floating-point arguments must have the same type, and the result has that type.

- **Inputs:**

  `T` means `float32` or `float64`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `dayOfYear` | `T` | days | January 1 at midnight is 1 | [1, 367) |
  | `solarConstant` | `T` | W/m² | reference sunlight power | greater than 0 |

- **Result:** Go return type `(T, error)`. Direct normal irradiance in W/m².

- **Errors:** An input breaks its stated rule, or a calculated result is not finite.
  - An input breaks its rule: the function returns a `*solar.InvalidInputError`. Test it with `errors.Is(err, solar.ErrInvalidInput)`. The `Name` field is the input to correct, and `Reason` tells the rule.
  - A calculated result is not finite: the function returns a `*solar.NoValueError`. Test it with `errors.Is(err, solar.ErrNoValue)`. Change the inputs so that the result stays in the range of the type.

- **Example:**

  ```go
  v, err := solar.ExtraterrestrialIrradiance(172.0, 1361.0)
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("%.10g\n", v)
  ```

  Printed result:

  ```text
  1316.689634
  ```

- **Method:** Uses the Spencer seasonal series.

### `TrackerIdealRotation`

- **In plain words:** Finds the turn that points a panel toward the Sun around one axis. Use it before you apply movement limits or row shade control.

- **Call:**

  ```go
  func TrackerIdealRotation[T Float](solarZenith, solarAzimuth, axisTilt, axisAzimuth T) (T, error)
  ```

  Use `float64` arguments for double precision, or `float32` arguments for single precision. All floating-point arguments must have the same type, and the result has that type.

- **Inputs:**

  `T` means `float32` or `float64`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `solarZenith` | `T` | degrees from vertical | Sun position | [0, 180] |
  | `solarAzimuth` | `T` | degrees eastward from north | Sun direction | [-360, 360] |
  | `axisTilt` | `T` | degrees | axis slope above horizontal | [0, 90) |
  | `axisAzimuth` | `T` | degrees eastward from north | direction in which axis rises | [-360, 360] |

- **Result:** Go return type `(T, error)`. Rotation in degrees; positive is clockwise when looking along the axis azimuth.

- **Errors:** An input breaks its stated rule, or a calculated result is not finite.
  - An input breaks its rule: the function returns a `*solar.InvalidInputError`. Test it with `errors.Is(err, solar.ErrInvalidInput)`. The `Name` field is the input to correct, and `Reason` tells the rule.
  - A calculated result is not finite: the function returns a `*solar.NoValueError`. Test it with `errors.Is(err, solar.ErrNoValue)`. Change the inputs so that the result stays in the range of the type.

- **Example:**

  ```go
  v, err := solar.TrackerIdealRotation(40.0, 100.0, 0.0, 180.0)
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("%.10g\n", v)
  ```

  Printed result:

  ```text
  -39.56868696
  ```

- **Method:** Projects the Sun direction into the tracker frame.

### `TrackerRotation`

- **In plain words:** Finds a panel turn within its movement limits. You can also reduce shade between rows.

- **Call:**

  ```go
  func TrackerRotation[T Float](solarZenith, solarAzimuth, axisTilt, axisAzimuth, maxAngle, gcr T, backtrack bool) (T, error)
  ```

  Use `float64` arguments for double precision, or `float32` arguments for single precision. All floating-point arguments must have the same type, and the result has that type.

- **Inputs:**

  `T` means `float32` or `float64`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `solarZenith` | `T` | degrees from vertical | Sun position | [0, 180] |
  | `solarAzimuth` | `T` | degrees eastward from north | Sun direction | [-360, 360] |
  | `axisTilt` | `T` | degrees | axis slope above horizontal | [0, 90) |
  | `axisAzimuth` | `T` | degrees eastward from north | direction in which axis rises | [-360, 360] |
  | `maxAngle` | `T` | degrees | maximum movement each way | (0, 90] |
  | `gcr` | `T` | dimensionless | row width divided by row spacing | (0, 1] |
  | `backtrack` | `bool` | none | boolean, no unit | true enables row shade control, false disables it |

- **Result:** Go return type `(T, error)`. Rotation in degrees, within ±MaxAngle.

- **Errors:** An input breaks its stated rule, solar_zenith is at least 90 degrees, or a result is not finite.
  - An input breaks its rule: the function returns a `*solar.InvalidInputError`. Test it with `errors.Is(err, solar.ErrInvalidInput)`. The `Name` field is the input to correct, and `Reason` tells the rule.
  - A calculated result is not finite: the function returns a `*solar.NoValueError`. Test it with `errors.Is(err, solar.ErrNoValue)`. Change the inputs so that the result stays in the range of the type.

- **Example:**

  ```go
  v, err := solar.TrackerRotation(40.0, 100.0, 0.0, 180.0, 60.0, 0.4, true)
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("%.10g\n", v)
  ```

  Printed result:

  ```text
  -39.56868696
  ```

- **Method:** Applies optional backtracking to the ideal turn, then limits the movement.

### `TrackerSurface`

- **In plain words:** Tells you the slope and direction of a panel after a tracker turns it. Use these angles to calculate light on the panel.

- **Call:**

  ```go
  func TrackerSurface[T Float](rotation, axisTilt, axisAzimuth T) (outTilt, outAzimuth T, err error)
  ```

  Use `float64` arguments for double precision, or `float32` arguments for single precision. All floating-point arguments must have the same type, and the result has that type.

- **Inputs:**

  `T` means `float32` or `float64`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `rotation` | `T` | degrees | tracker turn | [-180, 180] |
  | `axisTilt` | `T` | degrees | axis slope above horizontal | [0, 90) |
  | `axisAzimuth` | `T` | degrees eastward from north | direction in which axis rises | [-360, 360] |

- **Result:** Go return type `(outTilt, outAzimuth T, err error)`. Pair (tilt, azimuth) in degrees; azimuth [0, 360).

- **Errors:** An input breaks its stated rule, or a calculated result is not finite.
  - An input breaks its rule: the function returns a `*solar.InvalidInputError`. Test it with `errors.Is(err, solar.ErrInvalidInput)`. The `Name` field is the input to correct, and `Reason` tells the rule.
  - A calculated result is not finite: the function returns a `*solar.NoValueError`. Test it with `errors.Is(err, solar.ErrNoValue)`. Change the inputs so that the result stays in the range of the type.

- **Example:**

  ```go
  a, b, err := solar.TrackerSurface(20.0, 0.0, 180.0)
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("%.10g %.10g\n", a, b)
  ```

  Printed result:

  ```text
  20 270
  ```

- **Method:** Rotates the panel normal around the tracker axis.

### `ProfileAngle`

- **In plain words:** Finds the Sun height in a vertical slice across a panel row. Use it to calculate shade from the row in front.

- **Call:**

  ```go
  func ProfileAngle[T Float](solarZenith, solarAzimuth, surfaceAzimuth T) (T, error)
  ```

  Use `float64` arguments for double precision, or `float32` arguments for single precision. All floating-point arguments must have the same type, and the result has that type.

- **Inputs:**

  `T` means `float32` or `float64`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `solarZenith` | `T` | degrees from vertical | Sun position | [0, 180] |
  | `solarAzimuth` | `T` | degrees eastward from north | Sun direction | [-360, 360] |
  | `surfaceAzimuth` | `T` | degrees eastward from north | surface direction | [-360, 360] |

- **Result:** Go return type `(T, error)`. Profile angle in degrees.

- **Errors:** An input breaks its stated rule, zenith is greater than 90 degrees, or a result is not finite.
  - An input breaks its rule: the function returns a `*solar.InvalidInputError`. Test it with `errors.Is(err, solar.ErrInvalidInput)`. The `Name` field is the input to correct, and `Reason` tells the rule.
  - A calculated result is not finite: the function returns a `*solar.NoValueError`. Test it with `errors.Is(err, solar.ErrNoValue)`. Change the inputs so that the result stays in the range of the type.

- **Example:**

  ```go
  v, err := solar.ProfileAngle(40.0, 100.0, 180.0)
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("%.10g\n", v)
  ```

  Printed result:

  ```text
  81.70987985
  ```

- **Method:** Projects the Sun direction onto the vertical plane across the row.

### `MaskingAngle`

- **In plain words:** Finds how high the next row blocks the sky from a point on a panel. Use it to estimate lost sky light.

- **Call:**

  ```go
  func MaskingAngle[T Float](surfaceTilt, gcr, slantHeight T) (T, error)
  ```

  Use `float64` arguments for double precision, or `float32` arguments for single precision. All floating-point arguments must have the same type, and the result has that type.

- **Inputs:**

  `T` means `float32` or `float64`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `surfaceTilt` | `T` | degrees | row slope | [0, 90] |
  | `gcr` | `T` | dimensionless | row width divided by row spacing | (0, 1] |
  | `slantHeight` | `T` | dimensionless | point height along the panel, 0 at bottom and 1 at top | [0, 1] |

- **Result:** Go return type `(T, error)`. Masking angle in degrees.

- **Errors:** An input breaks its stated rule, or a calculated result is not finite.
  - An input breaks its rule: the function returns a `*solar.InvalidInputError`. Test it with `errors.Is(err, solar.ErrInvalidInput)`. The `Name` field is the input to correct, and `Reason` tells the rule.
  - A calculated result is not finite: the function returns a `*solar.NoValueError`. Test it with `errors.Is(err, solar.ErrNoValue)`. Change the inputs so that the result stays in the range of the type.

- **Example:**

  ```go
  v, err := solar.MaskingAngle(20.0, 0.4, 1.0)
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("%.10g\n", v)
  ```

  Printed result:

  ```text
  0
  ```

- **Method:** Uses the line from the panel point to the neighbouring row edge.

### `RowShadedFraction`

- **In plain words:** Estimates what part of a panel row is shaded by the row in front. Use it for long rows on flat ground.

- **Call:**

  ```go
  func RowShadedFraction[T Float](profileAngle, surfaceTilt, gcr T) (T, error)
  ```

  Use `float64` arguments for double precision, or `float32` arguments for single precision. All floating-point arguments must have the same type, and the result has that type.

- **Inputs:**

  `T` means `float32` or `float64`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `profileAngle` | `T` | degrees | Sun height in the row slice | [0, 180] |
  | `surfaceTilt` | `T` | degrees | row slope | [0, 90] |
  | `gcr` | `T` | dimensionless | row width divided by row spacing | (0, 1] |

- **Result:** Go return type `(T, error)`. Shaded fraction, dimensionless, [0, 1].

- **Errors:** An input breaks its stated rule, profile_angle plus surface_tilt is zero or at least 180 degrees, or no front-side light exists.
  - An input breaks its rule: the function returns a `*solar.InvalidInputError`. Test it with `errors.Is(err, solar.ErrInvalidInput)`. The `Name` field is the input to correct, and `Reason` tells the rule.

- **Example:**

  ```go
  v, err := solar.RowShadedFraction(30.0, 20.0, 0.4)
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("%.10g\n", v)
  ```

  Printed result:

  ```text
  0
  ```

- **Method:** Intersects the Sun ray with the next row in a vertical slice.

### `MaskedSkyViewFactor`

- **In plain words:** Estimates how much sky light remains after another row blocks part of the view. Use it to reduce sky light on a fixed row.

- **Call:**

  ```go
  func MaskedSkyViewFactor[T Float](surfaceTilt, maskingAngle T) (T, error)
  ```

  Use `float64` arguments for double precision, or `float32` arguments for single precision. All floating-point arguments must have the same type, and the result has that type.

- **Inputs:**

  `T` means `float32` or `float64`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `surfaceTilt` | `T` | degrees | row slope | [0, 90] |
  | `maskingAngle` | `T` | degrees | obstruction height | [0, 90] |

- **Result:** Go return type `(T, error)`. Sky view factor, dimensionless.

- **Errors:** An input breaks its stated rule, or a calculated result is not finite.
  - An input breaks its rule: the function returns a `*solar.InvalidInputError`. Test it with `errors.Is(err, solar.ErrInvalidInput)`. The `Name` field is the input to correct, and `Reason` tells the rule.
  - A calculated result is not finite: the function returns a `*solar.NoValueError`. Test it with `errors.Is(err, solar.ErrNoValue)`. Change the inputs so that the result stays in the range of the type.

- **Example:**

  ```go
  v, err := solar.MaskedSkyViewFactor(20.0, 15.0)
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("%.10g\n", v)
  ```

  Printed result:

  ```text
  0.9095760221
  ```

- **Method:** Uses the cosine half-angle form for the visible sky.

### `AshraeIam`

- **In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the ASHRAE model to adjust direct light for this loss.

- **Call:**

  ```go
  func AshraeIam[T Float](aoi, b0 T) (T, error)
  ```

  Use `float64` arguments for double precision, or `float32` arguments for single precision. All floating-point arguments must have the same type, and the result has that type.

- **Inputs:**

  `T` means `float32` or `float64`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `aoi` | `T` | none | degrees from the surface normal | light entry angle; [0, 180] |
  | `b0` | `T` | dimensionless | angle-loss coefficient | at least 0 |

- **Result:** Go return type `(T, error)`. IAM, dimensionless; zero at AOI at least 90 degrees.

- **Errors:** An input breaks its stated rule, or a calculated result is not finite.
  - An input breaks its rule: the function returns a `*solar.InvalidInputError`. Test it with `errors.Is(err, solar.ErrInvalidInput)`. The `Name` field is the input to correct, and `Reason` tells the rule.
  - A calculated result is not finite: the function returns a `*solar.NoValueError`. Test it with `errors.Is(err, solar.ErrNoValue)`. Change the inputs so that the result stays in the range of the type.

- **Example:**

  ```go
  v, err := solar.AshraeIam(40.0, 0.05)
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("%.10g\n", v)
  ```

  Printed result:

  ```text
  0.9847296355
  ```

- **Method:** Uses the ASHRAE light-entry fit based on the incidence angle cosine.

### `MartinRuizIam`

- **In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the Martin and Ruiz model to adjust direct light for this loss.

- **Call:**

  ```go
  func MartinRuizIam[T Float](aoi, ar T) (T, error)
  ```

  Use `float64` arguments for double precision, or `float32` arguments for single precision. All floating-point arguments must have the same type, and the result has that type.

- **Inputs:**

  `T` means `float32` or `float64`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `aoi` | `T` | none | degrees from the surface normal | light entry angle; [0, 180] |
  | `ar` | `T` | dimensionless | angle-loss coefficient | greater than 0 |

- **Result:** Go return type `(T, error)`. IAM, dimensionless; zero at AOI at least 90 degrees.

- **Errors:** An input breaks its stated rule, or a calculated result is not finite.
  - An input breaks its rule: the function returns a `*solar.InvalidInputError`. Test it with `errors.Is(err, solar.ErrInvalidInput)`. The `Name` field is the input to correct, and `Reason` tells the rule.
  - A calculated result is not finite: the function returns a `*solar.NoValueError`. Test it with `errors.Is(err, solar.ErrNoValue)`. Change the inputs so that the result stays in the range of the type.

- **Example:**

  ```go
  v, err := solar.MartinRuizIam(40.0, 0.16)
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("%.10g\n", v)
  ```

  Printed result:

  ```text
  0.9935871243
  ```

- **Method:** Uses the Martin and Ruiz angle-loss model.

### `PhysicalIam`

- **In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the physical glass model to adjust direct light for this loss.

- **Call:**

  ```go
  func PhysicalIam[T Float](aoi, n, extinction, thickness T) (T, error)
  ```

  Use `float64` arguments for double precision, or `float32` arguments for single precision. All floating-point arguments must have the same type, and the result has that type.

- **Inputs:**

  `T` means `float32` or `float64`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `aoi` | `T` | none | degrees from the surface normal | light entry angle; [0, 180] |
  | `n` | `T` | dimensionless | glass refractive index | at least 1 |
  | `extinction` | `T` | 1/m | glass light absorption rate | at least 0 |
  | `thickness` | `T` | m | glass thickness | at least 0 |

- **Result:** Go return type `(T, error)`. IAM, dimensionless; zero at AOI at least 90 degrees.

- **Errors:** An input breaks its stated rule, or a calculated result is not finite.
  - An input breaks its rule: the function returns a `*solar.InvalidInputError`. Test it with `errors.Is(err, solar.ErrInvalidInput)`. The `Name` field is the input to correct, and `Reason` tells the rule.
  - A calculated result is not finite: the function returns a `*solar.NoValueError`. Test it with `errors.Is(err, solar.ErrNoValue)`. Change the inputs so that the result stays in the range of the type.

- **Example:**

  ```go
  v, err := solar.PhysicalIam(40.0, 1.526, 4.0, 0.002)
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("%.10g\n", v)
  ```

  Printed result:

  ```text
  0.9930072429
  ```

- **Method:** Combines Fresnel reflection at glass surfaces with Beer–Lambert absorption within the glass.

### `SchlickIam`

- **In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the Schlick model to adjust direct light for this loss.

- **Call:**

  ```go
  func SchlickIam[T Float](aoi T) (T, error)
  ```

  Use `float64` arguments for double precision, or `float32` arguments for single precision. All floating-point arguments must have the same type, and the result has that type.

- **Inputs:**

  `T` means `float32` or `float64`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `aoi` | `T` | none | degrees from the surface normal | light entry angle; [0, 180] |

- **Result:** Go return type `(T, error)`. IAM, dimensionless; zero at AOI at least 90 degrees.

- **Errors:** An input breaks its stated rule, or a calculated result is not finite.
  - An input breaks its rule: the function returns a `*solar.InvalidInputError`. Test it with `errors.Is(err, solar.ErrInvalidInput)`. The `Name` field is the input to correct, and `Reason` tells the rule.
  - A calculated result is not finite: the function returns a `*solar.NoValueError`. Test it with `errors.Is(err, solar.ErrNoValue)`. Change the inputs so that the result stays in the range of the type.

- **Example:**

  ```go
  v, err := solar.SchlickIam(40.0)
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("%.10g\n", v)
  ```

  Printed result:

  ```text
  0.9992990826
  ```

- **Method:** Uses the Schlick angle-loss model.

### `SapmIam`

- **In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the Sandia polynomial model to adjust direct light for this loss.

- **Call:**

  ```go
  func SapmIam[T Float](aoi T, b [6]T) (T, error)
  ```

  Use `float64` arguments for double precision, or `float32` arguments for single precision. All floating-point arguments must have the same type, and the result has that type.

- **Inputs:**

  `T` means `float32` or `float64`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `aoi` | `T` | none | degrees from the surface normal | light entry angle; [0, 180] |
  | `b` | `[6]T` | none | six coefficients, all finite | coefficient i has units degrees raised to -i |

- **Result:** Go return type `(T, error)`. IAM, dimensionless; zero at AOI at least 90 degrees.

- **Errors:** An input breaks its stated rule, or a calculated result is not finite.
  - An input breaks its rule: the function returns a `*solar.InvalidInputError`. Test it with `errors.Is(err, solar.ErrInvalidInput)`. The `Name` field is the input to correct, and `Reason` tells the rule.
  - A calculated result is not finite: the function returns a `*solar.NoValueError`. Test it with `errors.Is(err, solar.ErrNoValue)`. Change the inputs so that the result stays in the range of the type.

- **Example:**

  ```go
  v, err := solar.SapmIam(40.0, [6]float64{1.0, -0.002438, 0.0003103, -0.00001246, 0.0000002111, -0.000000001359})
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("%.10g\n", v)
  ```

  Printed result:

  ```text
  1.0027744
  ```

- **Method:** Evaluates the six supplied Sandia coefficients as a polynomial in the incidence angle.

### `TableIam`

- **In plain words:** Finds an angle loss factor from your own measurements. Use it when you have a table for the panel instead of model coefficients.

- **Call:**

  ```go
  func TableIam[T Float](aoi T, angles, values []T) (T, error)
  ```

  Use `float64` arguments for double precision, or `float32` arguments for single precision. All floating-point arguments must have the same type, and the result has that type.

- **Inputs:**

  `T` means `float32` or `float64`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `aoi` | `T` | none | degrees from the surface normal | light entry angle; [0, 180] |
  | `angles` | `[]T` | none | degrees | at least two strictly increasing table angles in [0, 90] |
  | `values` | `[]T` | none | dimensionless | one finite nonnegative loss factor per angle |

- **Result:** Go return type `(T, error)`. IAM, dimensionless; uses the first or last value outside the table angle span, including beyond 90 degrees.

- **Errors:** An input breaks its stated rule, or a calculated result is not finite.
  - An input breaks its rule: the function returns a `*solar.InvalidInputError`. Test it with `errors.Is(err, solar.ErrInvalidInput)`. The `Name` field is the input to correct, and `Reason` tells the rule.
  - A calculated result is not finite: the function returns a `*solar.NoValueError`. Test it with `errors.Is(err, solar.ErrNoValue)`. Change the inputs so that the result stays in the range of the type.

- **Example:**

  ```go
  v, err := solar.TableIam(40.0, []float64{0, 30, 60, 90}, []float64{1.0, 0.98, 0.9, 0.5})
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("%.10g\n", v)
  ```

  Printed result:

  ```text
  0.9533333333
  ```

- **Method:** Uses straight-line interpolation between adjacent table points.

### `Position`

- **In plain words:** Finds where the Sun appears in the sky at a place and time. Use it to choose the direction of a panel.

- **Call:**

  ```go
  func Position(jd, deltaT float64, site *Site) (Topocentric, error)
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `jd` | `float64` | UT days | Julian day | [990557.5, 3912880.5] |
  | `deltaT` | `float64` | seconds | TT minus UT | [-8000, 8000] |
  | `site` | `*Site` | none | Site, the observer location and air conditions | see the fields below |
  | `site.Latitude` | `float64` | degrees north | site latitude | [-90, 90] |
  | `site.Longitude` | `float64` | degrees east | site longitude | [-180, 180] |
  | `site.Elevation` | `float64` | m above sea level | site height | at least -6500000 |
  | `site.Pressure` | `float64` | millibar (hPa) | local air pressure | (0, 5000] |
  | `site.Temperature` | `float64` | °C | local air temperature | [-273, 6000] |
  | `site.AtmosphericRefraction` | `float64` | degrees | air bending at sunrise and sunset | [-5, 5] |

- **Result:** Go return type `(Topocentric, error)`. `Topocentric`: HourAngle, RightAscension, declination, ElevationUncorrected, elevation, zenith and azimuth in degrees.

  | Field | Unit | Meaning |
  | --- | --- | --- |
  | `HourAngle` | degrees | local hour angle |
  | `RightAscension` | degrees | right ascension at the site |
  | `Declination` | degrees | declination at the site |
  | `ElevationUncorrected` | degrees | elevation before air refraction |
  | `Elevation` | degrees | elevation after air refraction |
  | `Zenith` | degrees | 90 minus Elevation |
  | `Azimuth` | degrees | direction eastward from north |

- **Errors:** An input breaks its stated rule, or a calculated result is not finite.
  - An input breaks its rule: the function returns a `*solar.InvalidInputError`. Test it with `errors.Is(err, solar.ErrInvalidInput)`. The `Name` field is the input to correct, and `Reason` tells the rule.
  - A calculated result is not finite: the function returns a `*solar.NoValueError`. Test it with `errors.Is(err, solar.ErrNoValue)`. Change the inputs so that the result stays in the range of the type.

- **Example:**

  ```go
  site := solar.Site{Latitude: 39.74, Longitude: -105.18, Elevation: 1829, Pressure: 835, Temperature: 11, AtmosphericRefraction: 0.5667}
  v, err := solar.Position(2461213.0, 69.0, &site)
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("%+v\n", v)
  ```

  Printed result:

  ```text
  {HourAngle:254.36371028013062 RightAscension:90.15765808529468 Declination:23.43627840611857 ElevationUncorrected:3.6758754266545344 Elevation:3.8409898139733545 Zenith:86.15901018602665 Azimuth:62.29703120136887}
  ```

- **Method:** Runs both parts of the Reda and Andreas solar position algorithm.

### `SunRiseTransitSet`

- **In plain words:** Estimates sunrise, local solar noon and sunset for one day. Use it to find the hours with daylight.

- **Call:**

  ```go
  func SunRiseTransitSet(jd0hUt, deltaT float64, site *Site) (SunTimes, error)
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `jd0hUt` | `float64` | UT days | Julian day at midnight, ending in .5 | [990557.5, 3912880.5], with both neighbouring days in that range |
  | `deltaT` | `float64` | seconds | TT minus UT | [-8000, 8000] |
  | `site` | `*Site` | none | Site, the observer location and air conditions | see the fields below |
  | `site.Latitude` | `float64` | degrees north | site latitude | [-90, 90] |
  | `site.Longitude` | `float64` | degrees east | site longitude | [-180, 180] |
  | `site.Elevation` | `float64` | m above sea level | site height | at least -6500000 |
  | `site.Pressure` | `float64` | millibar (hPa) | local air pressure | (0, 5000] |
  | `site.Temperature` | `float64` | °C | local air temperature | [-273, 6000] |
  | `site.AtmosphericRefraction` | `float64` | degrees | air bending at sunrise and sunset | [-5, 5] |

- **Result:** Go return type `(SunTimes, error)`. `SunTimes`: sunrise, transit and sunset as UT day fractions relative to the supplied midnight; corrections may move events outside [0, 1), and events can cross midnight.

  | Field | Unit | Meaning |
  | --- | --- | --- |
  | `Transit` | see Result | local solar noon |
  | `Sunrise` | see Result | sunrise |
  | `Sunset` | see Result | sunset |

- **Errors:** An input breaks its stated rule, a neighbouring day is outside the SPA range, no sunrise or sunset crossing exists (including polar day, polar night or tangency), or a result is not finite.
  - An input breaks its rule: the function returns a `*solar.InvalidInputError`. Test it with `errors.Is(err, solar.ErrInvalidInput)`. The `Name` field is the input to correct, and `Reason` tells the rule.
  - A calculated result is not finite: the function returns a `*solar.NoValueError`. Test it with `errors.Is(err, solar.ErrNoValue)`. Change the inputs so that the result stays in the range of the type.

- **Example:**

  ```go
  site := solar.Site{Latitude: 39.74, Longitude: -105.18, Elevation: 1829, Pressure: 835, Temperature: 11, AtmosphericRefraction: 0.5667}
  v, err := solar.SunRiseTransitSet(2461212.5, 69.0, &site)
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("%+v\n", v)
  ```

  Printed result:

  ```text
  {Transit:0.7934731396603366 Sunrise:0.4812081351247395 Sunset:0.10558620054636982}
  ```

- **Method:** Interpolates three SPA days and applies one event correction at a fixed -0.8333 degree horizon.

### `HourAngle`

- **In plain words:** Tells you how far the Sun is from local solar noon. Use it before a simple Sun direction calculation.

- **Call:**

  ```go
  func HourAngle[T Float](hoursUt, longitude, equationOfTime T) (T, error)
  ```

  Use `float64` arguments for double precision, or `float32` arguments for single precision. All floating-point arguments must have the same type, and the result has that type.

- **Inputs:**

  `T` means `float32` or `float64`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `hoursUt` | `T` | none | UT hours since midnight | [0, 24] |
  | `longitude` | `T` | degrees east | site longitude | [-180, 180] |
  | `equationOfTime` | `T` | minutes | apparent minus mean solar time | [-30, 30] |

- **Result:** Go return type `(T, error)`. Hour angle in degrees, [-180, 180).

- **Errors:** An input breaks its stated rule, or a calculated result is not finite.
  - An input breaks its rule: the function returns a `*solar.InvalidInputError`. Test it with `errors.Is(err, solar.ErrInvalidInput)`. The `Name` field is the input to correct, and `Reason` tells the rule.
  - A calculated result is not finite: the function returns a `*solar.NoValueError`. Test it with `errors.Is(err, solar.ErrNoValue)`. Change the inputs so that the result stays in the range of the type.

- **Example:**

  ```go
  v, err := solar.HourAngle(12.0, -105.18, -1.5)
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("%.10g\n", v)
  ```

  Printed result:

  ```text
  -105.555
  ```

- **Method:** Adjusts UT for longitude and the equation of time.

### `AnalyticSunPosition`

- **In plain words:** Finds a simple Sun direction from its seasonal position and time of day. Use it when you do not need air bending or observer-distance corrections.

- **Call:**

  ```go
  func AnalyticSunPosition[T Float](latitude, declination, hourAngle T) (zenith, azimuth T, err error)
  ```

  Use `float64` arguments for double precision, or `float32` arguments for single precision. All floating-point arguments must have the same type, and the result has that type.

- **Inputs:**

  `T` means `float32` or `float64`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `latitude` | `T` | degrees north | site latitude | [-90, 90] |
  | `declination` | `T` | degrees | Sun angle north of the equator | [-24, 24] |
  | `hourAngle` | `T` | degrees | Sun angle relative to local noon | [-180, 180] |

- **Result:** Go return type `(zenith, azimuth T, err error)`. Pair (zenith, azimuth) in degrees; azimuth [0, 360), using the SPA direction convention at straight up or straight down.

- **Errors:** An input breaks its stated rule, or a calculated result is not finite.
  - An input breaks its rule: the function returns a `*solar.InvalidInputError`. Test it with `errors.Is(err, solar.ErrInvalidInput)`. The `Name` field is the input to correct, and `Reason` tells the rule.
  - A calculated result is not finite: the function returns a `*solar.NoValueError`. Test it with `errors.Is(err, solar.ErrNoValue)`. Change the inputs so that the result stays in the range of the type.

- **Example:**

  ```go
  a, b, err := solar.AnalyticSunPosition(39.74, 23.4, 15.0)
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("%.10g %.10g\n", a, b)
  ```

  Printed result:

  ```text
  20.68077037 222.2672578
  ```

- **Method:** Rotates equatorial coordinates into the local sky.

### `SunsetHourAngle`

- **In plain words:** Finds how far after solar noon sunset occurs. Use it to estimate day length without air bending.

- **Call:**

  ```go
  func SunsetHourAngle[T Float](latitude, declination T) (T, error)
  ```

  Use `float64` arguments for double precision, or `float32` arguments for single precision. All floating-point arguments must have the same type, and the result has that type.

- **Inputs:**

  `T` means `float32` or `float64`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `latitude` | `T` | degrees north | site latitude | [-90, 90] |
  | `declination` | `T` | degrees | Sun angle north of the equator | [-24, 24] |

- **Result:** Go return type `(T, error)`. Sunset hour angle in degrees; 180 for polar day and 0 for polar night.

- **Errors:** An input breaks its stated rule, or a calculated result is not finite.
  - An input breaks its rule: the function returns a `*solar.InvalidInputError`. Test it with `errors.Is(err, solar.ErrInvalidInput)`. The `Name` field is the input to correct, and `Reason` tells the rule.
  - A calculated result is not finite: the function returns a `*solar.NoValueError`. Test it with `errors.Is(err, solar.ErrNoValue)`. Change the inputs so that the result stays in the range of the type.

- **Example:**

  ```go
  v, err := solar.SunsetHourAngle(39.74, 23.4)
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("%.10g\n", v)
  ```

  Printed result:

  ```text
  111.0865124
  ```

- **Method:** Uses the geometric horizon with polar limits.

### `DailyExtraterrestrialHorizontal`

- **In plain words:** Estimates the sunlight energy for a whole day before air weakens it. Use it as a reference for daily sunlight on level ground.

- **Call:**

  ```go
  func DailyExtraterrestrialHorizontal[T Float](latitude, declination, dniExtra T) (T, error)
  ```

  Use `float64` arguments for double precision, or `float32` arguments for single precision. All floating-point arguments must have the same type, and the result has that type.

- **Inputs:**

  `T` means `float32` or `float64`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `latitude` | `T` | degrees north | site latitude | [-90, 90] |
  | `declination` | `T` | degrees | Sun angle north of the equator | [-24, 24] |
  | `dniExtra` | `T` | W/m² | sunlight outside the atmosphere, held constant for the day | at least 0 |

- **Result:** Go return type `(T, error)`. Daily horizontal irradiation in Wh/m².

- **Errors:** An input breaks its stated rule, or a calculated result is not finite.
  - An input breaks its rule: the function returns a `*solar.InvalidInputError`. Test it with `errors.Is(err, solar.ErrInvalidInput)`. The `Name` field is the input to correct, and `Reason` tells the rule.
  - A calculated result is not finite: the function returns a `*solar.NoValueError`. Test it with `errors.Is(err, solar.ErrNoValue)`. Change the inputs so that the result stays in the range of the type.

- **Example:**

  ```go
  v, err := solar.DailyExtraterrestrialHorizontal(39.74, 23.4, 1361.0)
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("%.10g\n", v)
  ```

  Printed result:

  ```text
  11964.35039
  ```

- **Method:** Integrates geometric sunlight from sunrise to sunset.

### `SpaGeocentric`

- **In plain words:** Finds the Sun position as seen from the centre of Earth. Calculate it once when several sites need the position at the same time.

- **Call:**

  ```go
  func SpaGeocentric(jd, deltaT float64) (Geocentric, error)
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `jd` | `float64` | UT days | Julian day | [990557.5, 3912880.5] |
  | `deltaT` | `float64` | seconds | TT minus UT | [-8000, 8000] |

- **Result:** Go return type `(Geocentric, error)`. `Geocentric`: HeliocentricLongitude, HeliocentricLatitude, NutationLongitude, NutationObliquity, TrueObliquity, ApparentLongitude, ApparentSiderealTime, RightAscension and declination in degrees; RadiusVector in AU; EquationOfTime in minutes.

  | Field | Unit | Meaning |
  | --- | --- | --- |
  | `HeliocentricLongitude` | degrees | Earth longitude about the Sun |
  | `HeliocentricLatitude` | degrees | Earth latitude about the Sun |
  | `RadiusVector` | AU | Earth-Sun distance |
  | `NutationLongitude` | degrees | nutation in longitude |
  | `NutationObliquity` | degrees | nutation in obliquity |
  | `TrueObliquity` | degrees | tilt of the ecliptic |
  | `ApparentLongitude` | degrees | apparent longitude of the Sun |
  | `ApparentSiderealTime` | degrees | apparent sidereal time at Greenwich |
  | `RightAscension` | degrees | right ascension of the Sun |
  | `Declination` | degrees | declination of the Sun |
  | `EquationOfTime` | minutes | apparent minus mean solar time |

- **Errors:** An input breaks its stated rule, or a calculated result is not finite.
  - An input breaks its rule: the function returns a `*solar.InvalidInputError`. Test it with `errors.Is(err, solar.ErrInvalidInput)`. The `Name` field is the input to correct, and `Reason` tells the rule.
  - A calculated result is not finite: the function returns a `*solar.NoValueError`. Test it with `errors.Is(err, solar.ErrNoValue)`. Change the inputs so that the result stays in the range of the type.

- **Example:**

  ```go
  v, err := solar.SpaGeocentric(2461213.0, 69.0)
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("%+v\n", v)
  ```

  Printed result:

  ```text
  {HeliocentricLongitude:270.1463037856229 HeliocentricLatitude:3.278041270674323e-05 RadiusVector:1.016203295228698 NutationLongitude:0.0021640796796605958 NutationObliquity:0.002140364101875995 TrueObliquity:23.437989758030774 ApparentLongitude:90.14286700655917 ApparentSiderealTime:89.70136836542528 RightAscension:90.15571477044186 Declination:23.437879758287895 EquationOfTime:-1.8140198830917669}
  ```

- **Method:** Uses the geocentric part of the Reda and Andreas solar position algorithm.

### `SpaTopocentric`

- **In plain words:** Finds where the Sun appears in the sky at your site. Use it after you calculate the position from the centre of Earth.

- **Call:**

  ```go
  func SpaTopocentric(geocentric *Geocentric, site *Site) (Topocentric, error)
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `geocentric` | `*Geocentric` | none | Geocentric | right_ascension and apparent_sidereal_time; right_ascension and apparent_sidereal_time: any finite degrees; declination: [-90, 90] degrees; radius_vector: greater than 0 AU; other fields are unused |
  | `site` | `*Site` | none | Site, the observer location and air conditions | see the fields below |
  | `site.Latitude` | `float64` | degrees north | site latitude | [-90, 90] |
  | `site.Longitude` | `float64` | degrees east | site longitude | [-180, 180] |
  | `site.Elevation` | `float64` | m above sea level | site height | at least -6500000 |
  | `site.Pressure` | `float64` | millibar (hPa) | local air pressure | (0, 5000] |
  | `site.Temperature` | `float64` | °C | local air temperature | [-273, 6000] |
  | `site.AtmosphericRefraction` | `float64` | degrees | air bending at sunrise and sunset | [-5, 5] |

- **Result:** Go return type `(Topocentric, error)`. `Topocentric`: HourAngle, RightAscension, declination, ElevationUncorrected, elevation, zenith and azimuth in degrees; azimuth runs eastward from north.

  | Field | Unit | Meaning |
  | --- | --- | --- |
  | `HourAngle` | degrees | local hour angle |
  | `RightAscension` | degrees | right ascension at the site |
  | `Declination` | degrees | declination at the site |
  | `ElevationUncorrected` | degrees | elevation before air refraction |
  | `Elevation` | degrees | elevation after air refraction |
  | `Zenith` | degrees | 90 minus Elevation |
  | `Azimuth` | degrees | direction eastward from north |

- **Errors:** An input breaks its stated rule, or a calculated result is not finite.
  - An input breaks its rule: the function returns a `*solar.InvalidInputError`. Test it with `errors.Is(err, solar.ErrInvalidInput)`. The `Name` field is the input to correct, and `Reason` tells the rule.
  - A calculated result is not finite: the function returns a `*solar.NoValueError`. Test it with `errors.Is(err, solar.ErrNoValue)`. Change the inputs so that the result stays in the range of the type.

- **Example:**

  ```go
  site := solar.Site{Latitude: 39.74, Longitude: -105.18, Elevation: 1829, Pressure: 835, Temperature: 11, AtmosphericRefraction: 0.5667}
  geo, err := solar.SpaGeocentric(2461213.0, 69.0)
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  v, err := solar.SpaTopocentric(&geo, &site)
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("%+v\n", v)
  ```

  Printed result:

  ```text
  {HourAngle:254.36371028013062 RightAscension:90.15765808529468 Declination:23.43627840611857 ElevationUncorrected:3.6758754266545344 Elevation:3.8409898139733545 Zenith:86.15901018602665 Azimuth:62.29703120136887}
  ```

- **Method:** Applies SPA parallax and air refraction corrections.

### `JulianDay`

- **In plain words:** Turns a calendar date into a continuous day count. Use it to supply a time to a Sun position calculation.

- **Call:**

  ```go
  func JulianDay(year int32, month uint32, day float64) (float64, error)
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `year` | `int32` | year number | calendar year | integer [-2000, 6000] |
  | `month` | `uint32` | month number | January is 1 | integer [1, 12] |
  | `day` | `float64` | days | day of month with a fraction for time | [1, 32) |

- **Result:** Go return type `(float64, error)`. Julian day in days. Year 0 means 1 BCE. Days after the end of a month roll into the next month.

- **Errors:** An input breaks its stated rule, or a calculated result is not finite.
  - An input breaks its rule: the function returns a `*solar.InvalidInputError`. Test it with `errors.Is(err, solar.ErrInvalidInput)`. The `Name` field is the input to correct, and `Reason` tells the rule.
  - A calculated result is not finite: the function returns a `*solar.NoValueError`. Test it with `errors.Is(err, solar.ErrNoValue)`. Change the inputs so that the result stays in the range of the type.

- **Example:**

  ```go
  v, err := solar.JulianDay(2026, 6, 21.5)
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("%.10g\n", v)
  ```

  Printed result:

  ```text
  2461213
  ```

- **Method:** Uses the Julian calendar before 1582-10-15 and the Gregorian calendar from that date.

### `UnixToJulianDay`

- **In plain words:** Turns a computer time stamp into a continuous day count. Use it when your time is in seconds since 1970.

- **Call:**

  ```go
  func UnixToJulianDay(seconds float64) (float64, error)
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `seconds` | `float64` | none | seconds since 1970-01-01 00:00 UTC | any finite value; leap seconds are not counted |

- **Result:** Go return type `(float64, error)`. Julian day in days.

- **Errors:** An input breaks its stated rule, or a calculated result is not finite.
  - An input breaks its rule: the function returns a `*solar.InvalidInputError`. Test it with `errors.Is(err, solar.ErrInvalidInput)`. The `Name` field is the input to correct, and `Reason` tells the rule.
  - A calculated result is not finite: the function returns a `*solar.NoValueError`. Test it with `errors.Is(err, solar.ErrNoValue)`. Change the inputs so that the result stays in the range of the type.

- **Example:**

  ```go
  v, err := solar.UnixToJulianDay(1782043200.0)
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("%.10g\n", v)
  ```

  Printed result:

  ```text
  2461213
  ```

- **Method:** Converts Unix seconds to days and adds the epoch offset.

### `IsotropicSkyDiffuse`

- **In plain words:** Estimates scattered sky light on a sloped panel. Use it when you assume the sky is equally bright in every direction.

- **Call:**

  ```go
  func IsotropicSkyDiffuse[T Float](surfaceTilt, dhi T) (T, error)
  ```

  Use `float64` arguments for double precision, or `float32` arguments for single precision. All floating-point arguments must have the same type, and the result has that type.

- **Inputs:**

  `T` means `float32` or `float64`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `surfaceTilt` | `T` | degrees | surface slope | [0, 180] |
  | `dhi` | `T` | W/m² | scattered sunlight on a horizontal surface | at least 0 |

- **Result:** Go return type `(T, error)`. Sky diffuse irradiance on the panel, in the input irradiance unit.

- **Errors:** An input breaks its stated rule, or a calculated result is not finite.
  - An input breaks its rule: the function returns a `*solar.InvalidInputError`. Test it with `errors.Is(err, solar.ErrInvalidInput)`. The `Name` field is the input to correct, and `Reason` tells the rule.
  - A calculated result is not finite: the function returns a `*solar.NoValueError`. Test it with `errors.Is(err, solar.ErrNoValue)`. Change the inputs so that the result stays in the range of the type.

- **Example:**

  ```go
  v, err := solar.IsotropicSkyDiffuse(30.0, 100.0)
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("%.10g\n", v)
  ```

  Printed result:

  ```text
  93.30127019
  ```

- **Method:** Uses the visible-sky share of a uniformly bright sky.

### `GroundDiffuse`

- **In plain words:** Estimates light that reflects from the ground onto a panel. Add it to the direct and sky light on the panel.

- **Call:**

  ```go
  func GroundDiffuse[T Float](surfaceTilt, ghi, albedo T) (T, error)
  ```

  Use `float64` arguments for double precision, or `float32` arguments for single precision. All floating-point arguments must have the same type, and the result has that type.

- **Inputs:**

  `T` means `float32` or `float64`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `surfaceTilt` | `T` | degrees | surface slope | [0, 180] |
  | `ghi` | `T` | W/m² | all sunlight on a horizontal surface | at least 0 |
  | `albedo` | `T` | dimensionless | fraction reflected by the ground | [0, 1] |

- **Result:** Go return type `(T, error)`. Ground-reflected irradiance on the panel, in the input irradiance unit.

- **Errors:** An input breaks its stated rule, or a calculated result is not finite.
  - An input breaks its rule: the function returns a `*solar.InvalidInputError`. Test it with `errors.Is(err, solar.ErrInvalidInput)`. The `Name` field is the input to correct, and `Reason` tells the rule.
  - A calculated result is not finite: the function returns a `*solar.NoValueError`. Test it with `errors.Is(err, solar.ErrNoValue)`. Change the inputs so that the result stays in the range of the type.

- **Example:**

  ```go
  v, err := solar.GroundDiffuse(30.0, 700.0, 0.2)
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("%.10g\n", v)
  ```

  Printed result:

  ```text
  9.378221735
  ```

- **Method:** Uses ground reflection and the surface view of the ground.

### `BeamComponent`

- **In plain words:** Finds direct sunlight power on a panel with a given slope and direction. Use it to account for light that strikes at an angle.

- **Call:**

  ```go
  func BeamComponent[T Float](surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, dni T) (T, error)
  ```

  Use `float64` arguments for double precision, or `float32` arguments for single precision. All floating-point arguments must have the same type, and the result has that type.

- **Inputs:**

  `T` means `float32` or `float64`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `surfaceTilt` | `T` | degrees | surface slope | [0, 180] |
  | `surfaceAzimuth` | `T` | degrees eastward from north | surface direction | [-360, 360] |
  | `solarZenith` | `T` | degrees from vertical | Sun position | [0, 180] |
  | `solarAzimuth` | `T` | degrees eastward from north | Sun direction | [-360, 360] |
  | `dni` | `T` | W/m² | direct sunlight on a surface facing the Sun | at least 0 |

- **Result:** Go return type `(T, error)`. Beam irradiance on the panel, in the input irradiance unit; zero for light from behind.

- **Errors:** An input breaks its stated rule, or a calculated result is not finite.
  - An input breaks its rule: the function returns a `*solar.InvalidInputError`. Test it with `errors.Is(err, solar.ErrInvalidInput)`. The `Name` field is the input to correct, and `Reason` tells the rule.
  - A calculated result is not finite: the function returns a `*solar.NoValueError`. Test it with `errors.Is(err, solar.ErrNoValue)`. Change the inputs so that the result stays in the range of the type.

- **Example:**

  ```go
  v, err := solar.BeamComponent(30.0, 180.0, 40.0, 170.0, 600.0)
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("%.10g\n", v)
  ```

  Printed result:

  ```text
  587.9550354
  ```

- **Method:** Projects direct normal light onto the front of the panel.

### `HayDaviesSkyDiffuse`

- **In plain words:** Estimates scattered sky light on a sloped panel with extra brightness around the Sun. Use it as the Hay and Davies alternative to a uniformly bright sky.

- **Call:**

  ```go
  func HayDaviesSkyDiffuse[T Float](surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, dni, dhi, dniExtra T) (T, error)
  ```

  Use `float64` arguments for double precision, or `float32` arguments for single precision. All floating-point arguments must have the same type, and the result has that type.

- **Inputs:**

  `T` means `float32` or `float64`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `surfaceTilt` | `T` | degrees | surface slope | [0, 180] |
  | `surfaceAzimuth` | `T` | degrees eastward from north | surface direction | [-360, 360] |
  | `solarZenith` | `T` | degrees from vertical | Sun position | [0, 180] |
  | `solarAzimuth` | `T` | degrees eastward from north | Sun direction | [-360, 360] |
  | `dni` | `T` | W/m² | direct sunlight on a surface facing the Sun | at least 0 |
  | `dhi` | `T` | W/m² | scattered sunlight on a horizontal surface | at least 0 |
  | `dniExtra` | `T` | W/m² | direct sunlight outside the atmosphere | greater than 0 |

- **Result:** Go return type `(T, error)`. Sky diffuse irradiance on the panel, in the input irradiance unit.

- **Errors:** An input breaks its stated rule, or a calculated result is not finite.
  - An input breaks its rule: the function returns a `*solar.InvalidInputError`. Test it with `errors.Is(err, solar.ErrInvalidInput)`. The `Name` field is the input to correct, and `Reason` tells the rule.
  - A calculated result is not finite: the function returns a `*solar.NoValueError`. Test it with `errors.Is(err, solar.ErrNoValue)`. Change the inputs so that the result stays in the range of the type.

- **Example:**

  ```go
  v, err := solar.HayDaviesSkyDiffuse(30.0, 180.0, 40.0, 170.0, 600.0, 100.0, 1360.0)
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("%.10g\n", v)
  ```

  Printed result:

  ```text
  108.5742972
  ```

- **Method:** Uses the Hay and Davies sky-light model.

### `ReindlSkyDiffuse`

- **In plain words:** Estimates scattered sky light on a sloped panel with extra brightness near the Sun and horizon. Use it as the Reindl alternative to a uniformly bright sky.

- **Call:**

  ```go
  func ReindlSkyDiffuse[T Float](surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, dni, ghi, dhi, dniExtra T) (T, error)
  ```

  Use `float64` arguments for double precision, or `float32` arguments for single precision. All floating-point arguments must have the same type, and the result has that type.

- **Inputs:**

  `T` means `float32` or `float64`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `surfaceTilt` | `T` | degrees | surface slope | [0, 180] |
  | `surfaceAzimuth` | `T` | degrees eastward from north | surface direction | [-360, 360] |
  | `solarZenith` | `T` | degrees from vertical | Sun position | [0, 180] |
  | `solarAzimuth` | `T` | degrees eastward from north | Sun direction | [-360, 360] |
  | `dni` | `T` | W/m² | direct sunlight on a surface facing the Sun | at least 0 |
  | `ghi` | `T` | W/m² | all sunlight on a horizontal surface | at least 0 |
  | `dhi` | `T` | W/m² | scattered sunlight on a horizontal surface | at least 0 |
  | `dniExtra` | `T` | W/m² | direct sunlight outside the atmosphere | greater than 0 |

- **Result:** Go return type `(T, error)`. Sky diffuse irradiance on the panel, in the input irradiance unit.

- **Errors:** An input breaks its stated rule, or a calculated result is not finite.
  - An input breaks its rule: the function returns a `*solar.InvalidInputError`. Test it with `errors.Is(err, solar.ErrInvalidInput)`. The `Name` field is the input to correct, and `Reason` tells the rule.
  - A calculated result is not finite: the function returns a `*solar.NoValueError`. Test it with `errors.Is(err, solar.ErrNoValue)`. Change the inputs so that the result stays in the range of the type.

- **Example:**

  ```go
  v, err := solar.ReindlSkyDiffuse(30.0, 180.0, 40.0, 170.0, 600.0, 700.0, 100.0, 1360.0)
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("%.10g\n", v)
  ```

  Printed result:

  ```text
  109.306792
  ```

- **Method:** Uses the Reindl sky-light model.

### `KlucherSkyDiffuse`

- **In plain words:** Estimates scattered sky light on a sloped panel with uneven sky brightness. Use it as the Klucher alternative to a uniformly bright sky.

- **Call:**

  ```go
  func KlucherSkyDiffuse[T Float](surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, ghi, dhi T) (T, error)
  ```

  Use `float64` arguments for double precision, or `float32` arguments for single precision. All floating-point arguments must have the same type, and the result has that type.

- **Inputs:**

  `T` means `float32` or `float64`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `surfaceTilt` | `T` | degrees | surface slope | [0, 180] |
  | `surfaceAzimuth` | `T` | degrees eastward from north | surface direction | [-360, 360] |
  | `solarZenith` | `T` | degrees from vertical | Sun position | [0, 180] |
  | `solarAzimuth` | `T` | degrees eastward from north | Sun direction | [-360, 360] |
  | `ghi` | `T` | W/m² | all sunlight on a horizontal surface | at least 0 |
  | `dhi` | `T` | W/m² | scattered sunlight on a horizontal surface | at least 0 |

- **Result:** Go return type `(T, error)`. Sky diffuse irradiance on the panel, in the input irradiance unit.

- **Errors:** An input breaks its stated rule, or a calculated result is not finite.
  - An input breaks its rule: the function returns a `*solar.InvalidInputError`. Test it with `errors.Is(err, solar.ErrInvalidInput)`. The `Name` field is the input to correct, and `Reason` tells the rule.
  - A calculated result is not finite: the function returns a `*solar.NoValueError`. Test it with `errors.Is(err, solar.ErrNoValue)`. Change the inputs so that the result stays in the range of the type.

- **Example:**

  ```go
  v, err := solar.KlucherSkyDiffuse(30.0, 180.0, 40.0, 170.0, 700.0, 100.0)
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("%.10g\n", v)
  ```

  Printed result:

  ```text
  118.5906031
  ```

- **Method:** Uses the Klucher sky-light model.

### `KingSkyDiffuse`

- **In plain words:** Estimates scattered sky light on a sloped panel with a correction based on Sun height. Use it as the King alternative to a uniformly bright sky.

- **Call:**

  ```go
  func KingSkyDiffuse[T Float](surfaceTilt, solarZenith, ghi, dhi T) (T, error)
  ```

  Use `float64` arguments for double precision, or `float32` arguments for single precision. All floating-point arguments must have the same type, and the result has that type.

- **Inputs:**

  `T` means `float32` or `float64`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `surfaceTilt` | `T` | degrees | surface slope | [0, 180] |
  | `solarZenith` | `T` | degrees from vertical | Sun position | [0, 180] |
  | `ghi` | `T` | W/m² | all sunlight on a horizontal surface | at least 0 |
  | `dhi` | `T` | W/m² | scattered sunlight on a horizontal surface | at least 0 |

- **Result:** Go return type `(T, error)`. Sky diffuse irradiance on the panel, in the input irradiance unit.

- **Errors:** An input breaks its stated rule, or a calculated result is not finite.
  - An input breaks its rule: the function returns a `*solar.InvalidInputError`. Test it with `errors.Is(err, solar.ErrInvalidInput)`. The `Name` field is the input to correct, and `Reason` tells the rule.
  - A calculated result is not finite: the function returns a `*solar.NoValueError`. Test it with `errors.Is(err, solar.ErrNoValue)`. Change the inputs so that the result stays in the range of the type.

- **Example:**

  ```go
  v, err := solar.KingSkyDiffuse(30.0, 40.0, 700.0, 100.0)
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("%.10g\n", v)
  ```

  Printed result:

  ```text
  113.933358
  ```

- **Method:** Uses the King sky-light model.

### `PerezSkyDiffuse`

- **In plain words:** Estimates scattered sky light on a sloped panel with the Perez 1990 model. Use it when you want the model that most solar energy programs use as the standard.

- **Call:**

  ```go
  func PerezSkyDiffuse[T Float](surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, dni, dhi, dniExtra, airmassAbsolute T) (T, error)
  ```

- **Inputs:** Angles are in degrees: `surfaceTilt` and `solarZenith` in [0, 180], azimuths in [-360, 360]. `dni`, `dhi` and `dniExtra` are in W/m²; `dni` and `dhi` are at least 0, `dniExtra` is above 0. `airmassAbsolute` has no unit and is at least 0.

- **Result:** Sky diffuse irradiance on the panel, in W/m².

- **Errors:** `*solar.InvalidInputError` for the first input, in argument order, that breaks its rule. `*solar.NoValueError` when the result is not finite.

- **Example:**

  ```go
  v, err := solar.PerezSkyDiffuse(30.0, 180.0, 40.0, 180.0, 800.0, 100.0, 1361.0, 1.3)
  ```

  Printed result (`%.10g`, checked by `ExamplePerezSkyDiffuse`):

  ```text
  119.9355632
  ```

### `PerezComponents`

- **In plain words:** Gives the three parts of the Perez sky light on a sloped panel: even, around the Sun and at the horizon.

- **Call:**

  ```go
  func PerezComponents[T Float](surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, dni, dhi, dniExtra, airmassAbsolute T) (PerezComponentsResult[T], error)
  ```

  The result is a struct with the fields `Isotropic`, `Circumsolar` and `Horizon`.

- **Inputs and errors:** As `PerezSkyDiffuse`.

- **Example:**

  ```go
  p, err := solar.PerezComponents(30.0, 180.0, 40.0, 180.0, 800.0, 100.0, 1361.0, 1.3)
  ```

  Printed parts (`Isotropic Circumsolar Horizon`, checked by `ExamplePerezComponents`):

  ```text
  49.24136054 60.70906419 9.985138444
  ```

### `AirmassKasten1966`

- **In plain words:** Estimates how much air the sunlight crosses compared with a Sun straight overhead. Use it as the air mass input of the DISC model.

- **Call:**

  ```go
  func AirmassKasten1966[T Float](zenith T) (T, error)
  ```

  Use `float64` arguments for double precision, or `float32` arguments for single precision. All floating-point arguments must have the same type, and the result has that type.

- **Inputs:**

  `T` means `float32` or `float64`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `zenith` | `T` | degrees from vertical | Sun position | [0, 90) |

- **Result:** Go return type `(T, error)`. Relative air mass, dimensionless, at least 1.

- **Errors:** The zenith is not finite or is outside [0, 90), or the result is not finite.
  - An input breaks its rule: the function returns a `*solar.InvalidInputError`. Test it with `errors.Is(err, solar.ErrInvalidInput)`. The `Name` field is the input to correct, and `Reason` tells the rule.
  - A calculated result is not finite: the function returns a `*solar.NoValueError`. Test it with `errors.Is(err, solar.ErrNoValue)`. Change the inputs so that the result stays in the range of the type.

- **Example:**

  ```go
  v, err := solar.AirmassKasten1966(0.0)
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("%.10g\n", v)
  ```

  Printed result:

  ```text
  0.9994939326
  ```

- **Method:** Computes 1 / (cos z + 0.15 (93.885 - z)^-1.253) in float64 and rounds once to `T`.

### `DiscKn`

- **In plain words:** Gives the share of outside-air direct sunlight that reaches the ground in the DISC model. Use it when you already have the clearness index and the air mass.

- **Call:**

  ```go
  func DiscKn[T Float](kt, airmass T) (T, error)
  ```

  Use `float64` arguments for double precision, or `float32` arguments for single precision. All floating-point arguments must have the same type, and the result has that type.

- **Inputs:**

  `T` means `float32` or `float64`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `kt` | `T` | dimensionless | clearness index GHI / (I0n cos Z) | [0, 1] |
  | `airmass` | `T` | dimensionless | absolute air mass | greater than 0 (above 12 it is set to 12) |

- **Result:** Go return type `(T, error)`. Direct beam transmittance `Kn`, dimensionless, at least 0.

- **Errors:** An input breaks its stated rule, or the result is not finite.
  - An input breaks its rule: the function returns a `*solar.InvalidInputError`. Test it with `errors.Is(err, solar.ErrInvalidInput)`. The `Name` field is the input to correct, and `Reason` tells the rule.
  - A calculated result is not finite: the function returns a `*solar.NoValueError`. Test it with `errors.Is(err, solar.ErrNoValue)`. Change the inputs so that the result stays in the range of the type.

- **Example:**

  ```go
  v, err := solar.DiscKn(0.5, 1.5)
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("%.10g\n", v)
  ```

  Printed result:

  ```text
  0.1604753327
  ```

- **Method:** Kn = Knc - dKn, with the coefficient set that changes at kt = 0.60 (kt <= 0.60 uses the low set).

### `Disc`

- **In plain words:** Splits measured sunlight on level ground into its direct beam part with the DISC model. Use it with hourly data when you want direct normal irradiance.

- **Call:**

  ```go
  func Disc[T Float](ghi, zenith, i0Normal, airmassAbsolute T) (T, error)
  ```

  Use `float64` arguments for double precision, or `float32` arguments for single precision. All floating-point arguments must have the same type, and the result has that type.

- **Inputs:**

  `T` means `float32` or `float64`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `ghi` | `T` | W/m² | all sunlight on a horizontal surface | at least 0 |
  | `zenith` | `T` | degrees from vertical | Sun position | [0, 90) |
  | `i0Normal` | `T` | W/m² | direct sunlight outside the atmosphere on a surface facing the Sun | greater than 0 |
  | `airmassAbsolute` | `T` | dimensionless | absolute air mass | greater than 0 (above 12 it is set to 12) |

- **Result:** Go return type `(T, error)`. Direct normal irradiance in W/m², at least 0; zero when `ghi` is zero.

- **Errors:** An input breaks its stated rule, or the result is not finite.
  - An input breaks its rule: the function returns a `*solar.InvalidInputError`. Test it with `errors.Is(err, solar.ErrInvalidInput)`. The `Name` field is the input to correct, and `Reason` tells the rule.
  - A calculated result is not finite: the function returns a `*solar.NoValueError`. Test it with `errors.Is(err, solar.ErrNoValue)`. Change the inputs so that the result stays in the range of the type.

- **Example:**

  ```go
  v, err := solar.Disc(600.0, 40.0, 1361.0, 1.3)
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("%.10g\n", v)
  ```

  Printed result:

  ```text
  333.3651227
  ```

- **Method:** In = I0n Kn with Kt = GHI / (I0n cos Z) capped at 1.

## Errors

Every function returns an `error` as its last value. It is `nil` when the call worked. A non-nil error is one of two kinds:

| Kind | Sentinel (use with `errors.Is`) | Type (use with `errors.As`) | Fields | Text |
| --- | --- | --- | --- | --- |
| An input breaks its rule | `solar.ErrInvalidInput` | `*solar.InvalidInputError` | `Name`, `Reason` | `invalid input <name>: <reason>` |
| A result is not finite | `solar.ErrNoValue` | `*solar.NoValueError` | `Reason` | `no value: <reason>` |

```go
var bad *solar.InvalidInputError
if errors.As(err, &bad) {
	fmt.Println(bad.Name, bad.Reason)
}
```

`Name` is the name of the input that you must correct. Read the limits in the table of that function.

## Number types

- Most functions are generic. Their type parameter is `T`, with the type set `Float`, which is `~float32 | ~float64`. Use `float32` for single precision and `float64` for double precision.
- Go infers `T` from the arguments. Write `1.0` and Go uses `float64`. Write `float32(1.0)` and Go uses `float32`.
- Single precision is a number with about 7 digits. Double precision has about 15 digits. The Go package computes `float32` steps in `float64` and rounds the result.
- Six functions take `float64` only: `JulianDay`, `UnixToJulianDay`, `SpaGeocentric`, `SpaTopocentric`, `Position` and `SunRiseTransitSet`. `JulianDay` also takes an `int32` year and a `uint32` month.
- The result structs `Geocentric`, `Topocentric`, `Site` and `SunTimes` hold `float64`. `Components[T]` holds the type of the call.

## Numbers with an uncertainty

This section is optional. The calls above do not change and need nothing more. See the [guide on numbers with an uncertainty](https://github.com/ricemath/ricemath-solar/blob/main/docs/guide/numbers-with-an-uncertainty.md).

## Accuracy

The tests of the Go package replay a set of reference values. A reference value is a result that was calculated with a different method, for example at 70 digits of precision. The Go package must stay within the limit of each row, the same limit as the Rust library.

- The Go results are not always equal to the Rust results in the last bits, because Go's `math` functions use other algorithms.
- The validation report of the library covers 45 groups of results. Its largest value is 82.17 for `erbs` with `float64`. The report gives the error divided by (machine epsilon × the size of the value). So 82.17 means about 82 times the smallest step of the type. It is not a number of degrees.
- The Go tests compare each result with the reference value, row by row, with the limit of that row.

## Bulk calls

Use `BulkCall(name, inputs, out, status)` for a table with many rows: one call runs the plain function `name` on every row, and the loop is in the library. `inputs` is a slice of columns (`[][]float64`), one for each input of the function. A column of length 1 is used for every row; any other column has `len(out)` values. `out` and `status` have one element for each row. A bad row has NaN in `out` and a code that is not 0 in `status`: 1 invalid input, 2 no value, 3 other (the constants `BulkOK`, `BulkInvalidInput`, `BulkNoValue` and `BulkOther`). The other rows are computed. An unknown name or a wrong length gives an error that wraps `ErrBulkCall`, and nothing is written. `BulkFunctions()` is the number of functions; the pure Go package has 40 of the 48 functions of the table, and does not have `airmass_kasten1966`, `disc_kn`, `disc`, `delta_t`, `current_at_voltage`, `voltage_at_current`, `open_circuit_voltage` and `short_circuit_current`.

The subpackage `solarcgo` has `BulkCall` with the same arguments. It makes one call of the C function `rm_solar_bulk_call` for the whole column and has all 48 functions; `BulkCalls()` counts the C calls.

Each row is the plain function of the same name, so its sources are those of that function. The [guide to bulk data](https://github.com/ricemath/ricemath-solar/blob/main/docs/guide/bulk-data.md) has the rules for every language.

## Release notes

The version is the version of the Rust crate, available as `solar.Version`.
Each Go release uses a git tag of the form `go/vX.Y.Z`, for example `go/v0.1.2`.
Version v0 makes no stability promise.
Read the Go [CHANGELOG.md](CHANGELOG.md) for release changes.
These are the changes that a Go user can see, newest first.

### Unreleased

- You can install the pure Go package with `go get ricemath.com/solar@latest`, or build it from a checkout.
- More functions calculate sunrise and sunset, simple Sun directions, daily sunlight energy, tracker movement and shade between panel rows.
- More models split sunlight into direct and scattered parts. New helpers combine measured sunlight parts or calculate a missing part.
- More models estimate scattered light on sloped panels, light entry losses and cell temperature.

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-solar/blob/main/CHANGELOG.md).

## Help

Read the [Go reference](https://pkg.go.dev/ricemath.com/solar) and the
[Go technical guide](https://github.com/ricemath/ricemath-solar/blob/HEAD/docs/go.md).
Read [CONTRIBUTING.md](CONTRIBUTING.md) before you change the package.
The licence is MIT OR Apache-2.0. Choose [LICENSE-MIT](LICENSE-MIT) or
[LICENSE-APACHE](LICENSE-APACHE) in this folder.

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-solar/issues).

## Technical notes

These notes are for people who work on the Go package.

### Results and bits

The Go functions take the steps of the Rust code. But the transcendental functions of Go's `math` are not
the libm algorithms, and Go computes the `float32` ones in `float64`. So a Go result can differ from the
Rust result in the last bits. The Go results are within the tolerance of each fixture row, the same bounds
as the Rust tests; they are not bit-identical to the Rust results. A product that feeds a sum is written
`T(x*y) + z`, so that no architecture fuses it into an FMA (fused multiply-add).

### Tests

The Go tests replay the fixture files of `tests/fixtures`. The Go steps of `tools/gate.sh` run, in `go/`:

```sh
gofumpt -l .
goimports -l .
go vet ./...
staticcheck ./...
golangci-lint run ./...   # uses go/.golangci.yml
go test -race -count=1 ./...
```

and the cross builds `CGO_ENABLED=0 GOOS=<os> GOARCH=<arch> go build ./...` for linux/arm64, darwin/arm64,
windows/amd64, js/wasm and big-endian linux/s390x. `go/docs_test.go` keeps the example below equal to
`go/example_test.go`.

### cgo package

The optional package `solarcgo` has import path
`ricemath.com/solar/cgo`. It returns the Rust results through the C
library. Build the static library before building or testing the Go package:

```sh
cargo build --release -p ricemath-solar-capi
cd go
go test -tags ricemath_capi -race ./cgo/
go test -tags ricemath_capi -run '^$' -bench . -benchtime 1x ./cgo/
```

It needs cgo and a C compiler. Its linker flags link the static library in `target/release`
with `dl`, `pthread`, and `m`, following the C library's Linux link command. It wraps the
25 numerical C functions, including their 20 float32 variants. Names match `solar`; the
float32 variants have an `F32` suffix. It accepts and returns the types of `solar`, including
`Site`, `Geocentric`, `Topocentric`, and `Components[float64]` or `Components[float32]`.
The callable exports are function values bound at package initialization with the same signatures as
`solar`; keep these bindings unchanged. Errors support the same `errors.Is` and `errors.As` checks. Each call owns its C error record;
struct fields and error strings are copied into Go values. C boundary failures report the
status name and code. The package comment lists the models available only in pure Go.

One run of the four benchmarks above on an Intel Xeon E5-2699 v4 @ 2.20GHz:

| Benchmark | ns/op |
| --- | ---: |
| `BenchmarkSolarPositionGo` | 31528 |
| `BenchmarkSolarPositionCgo` | 60062 |
| `BenchmarkSandiaModuleTemperatureGo` | 1992 |
| `BenchmarkSandiaModuleTemperatureCgo` | 5529 |

These single-iteration measurements include first-call overhead and vary between runs;
they are not steady-state estimates. Each benchmark takes the first successful fixture row.
Choose the pure Go package by default for its complete API, simple builds, and cross compilation.
Choose `solarcgo` when the exact Rust results are required for the functions exposed by the C
library. With `CGO_ENABLED=0`, this subpackage builds its documentation alone and exports no
wrappers; the pure Go package remains available.

The test `go/readme_test.go` runs every example of this page and compares the output with the page.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-solar/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-solar/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
