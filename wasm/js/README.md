# @ricemath/solar, for JavaScript and TypeScript
**Languages:** [Rust](https://github.com/ricemath/ricemath-solar/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-solar/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-solar/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-solar/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-solar/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-solar/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-solar/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-solar/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-solar/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-solar/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-solar/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-solar/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-solar/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-solar/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-solar/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-solar/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-solar/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-solar/blob/main/vb/README.md)

This library helps you estimate sunlight on a solar panel.
It tells you where the Sun will be for a place and time.
It estimates how much sunlight reaches the panel.
It also estimates how hot the panel will get.
Engineers and programmers can use these results to plan a solar energy system.
For example, you can compare a flat panel with one that slopes toward the south.

`@ricemath/solar` is the Rust crate `ricemath-solar`, compiled to one WebAssembly module (a compact program that runs in Node and in browsers). A small ES module wrapper loads it. The package has TypeScript types.

## Install

```sh
npm install @ricemath/solar
```

- Use Node 22 or later, or a browser that supports WebAssembly and ES modules.
- The package is an ES module only. It has no dependencies.
- It runs on every platform that has Node 22 or a modern browser. The package has no native code.
- Import line:

```js
import {load} from "@ricemath/solar";
```

## Quick start

### Node: get a result

```js
import {load} from "@ricemath/solar";

const solar = await load();
console.log(solar.f64.julianDay(2000, 1, 1.5)); // 2451545
console.log(solar.f64.relativeAirMass(30)); // 1.1539922333636758
console.log(solar.f64.haurwitzGhi(30)); // 888.2713352911506
```

### Browser: load the module

`load()` with no argument finds `solar.wasm` next to `solar.js`. It uses `fetch` in a browser.

A bundler (a tool that packs web files) can move the `.wasm` file. Then load the bytes yourself and pass them to `load`:

```js
import {load} from "@ricemath/solar";

const bytes = await (await fetch("/assets/solar.wasm")).arrayBuffer();
const solar = await load(bytes);
```

You can also pass a compiled `WebAssembly.Module`:

```js
const module = await WebAssembly.compileStreaming(fetch("/assets/solar.wasm"));
const solar = await load(module);
```

`load` also accepts a typed array. Only the viewed bytes are used.

### Node: show an error

```js
import {load, SolarError} from "@ricemath/solar";

const solar = await load();
try {
  solar.f64.relativeAirMass(-1);
} catch (error) {
  if (!(error instanceof SolarError)) throw error;
  console.log(error.code); // invalid_input
  console.log(error.input); // zenith
  console.log(error.reason); // must be finite and in its stated interval
}
```

## Number types

The plain methods take JavaScript `number` values (double precision).
Append `F32` to round inputs and outputs to single precision, or append `Ratio`
to supply signed 64-bit integers as `bigint` or fractions as `{ num, den }` with
`bigint` parts. Integers and fractions can be mixed in one call. A denominator
must be nonzero. Out-of-range parts throw `SolarError`.

```js
console.log(solar.f64.absoluteAirMass(2, 101325)); // 2
console.log(solar.f64.absoluteAirMassF32(2, 101325)); // 2
console.log(solar.f64.absoluteAirMassRatio(2n, 101325n)); // { num: 2n, den: 1n }
console.log(solar.f64.absoluteAirMassRatio({num: 3n, den: 2n}, 101325n)); // { num: 3n, den: 2n }
```

Exact results are reduced fractions with a positive denominator. Intermediate
arithmetic uses `bigint`, so even `2n ** 53n + 1n` keeps every bit. Exact outputs
can exceed 64 bits. Both precision objects expose the same suffix methods;
`Ratio` always uses exact arithmetic. A value beyond the finite single-precision
range throws `SolarError` in an `F32` method.

The shared [number-form register](https://github.com/ricemath/ricemath-solar/blob/main/docs/number-forms.tsv)
decides which suffixes exist. A dash means that form is unavailable: in
particular, SPA and structured day-energy inputs have no suffix forms, and
transcendental models generally have no ratio form. The register gives each
reason. The only rounded ratio entries are `faiman_temperature_batch`,
`pvsyst_temperature_batch`, and `ross_temperature_batch`: the present binding
has no typed batch entry point and their borrowed input/output slices need
caller workspace. They therefore have neither suffix here. See the generated
[number-form exclusions](./number-form-exclusions.md). A rounded ratio interface
must reject integer parts above `2^53` rather than lose their low bits; no such
rounded interface is exposed here. Existing array inputs of `sapmIamF32` and
`tableIamF32` are rounded element by element in JavaScript.

## Functions

`load` returns `version`, `exports`, `functionNames`, `f64` and `f32`. Both `f64` and `f32` have the same functions. The `f32` object rounds each argument to single precision (`f32`, a 32-bit number) first. Every section below shows `solar.f64`. Each example assumes `const solar = await load();` before it.

`solar.f64.call(name, args)` calls a function by its name, with a flat list of numbers. It is for tools that build calls at run time.

The batch functions are in the Rust library only.

Not in this language: abs, acos, asin, atan, atan2, cos, degrees, exp, exp_m1, floor, from_f64, is_finite, is_nan, ln, ln_1p, max, min, powf, radians, sin, sqrt, tan, to_f64., faiman_temperature_batch, pvsyst_temperature_batch, ross_temperature_batch

| Group | Functions |
| --- | --- |
| Dates and time | [`julianDay`](#julianday), [`unixToJulianDay`](#unixtojulianday) |
| Sun position | [`spaGeocentric`](#spageocentric), [`spaTopocentric`](#spatopocentric), [`solarPosition`](#solarposition) |
| Daylight and sun geometry | [`sunRiseTransitSet`](#sunrisetransitset), [`hourAngle`](#hourangle), [`analyticSunPosition`](#analyticsunposition), [`sunsetHourAngle`](#sunsethourangle), [`dailyExtraterrestrialHorizontal`](#dailyextraterrestrialhorizontal) |
| Air mass and sunlight outside the air | [`relativeAirMass`](#relativeairmass), [`absoluteAirMass`](#absoluteairmass), [`extraterrestrialIrradiance`](#extraterrestrialirradiance), [`airmassKasten1966`](#airmasskasten1966), [`discKn`](#disckn), [`disc`](#disc) |
| Clear-sky sunlight and indices | [`haurwitzGhi`](#haurwitzghi), [`ineichenPerez`](#ineichenperez), [`clearnessIndex`](#clearnessindex), [`clearskyIndex`](#clearskyindex) |
| Split global light into direct and scattered parts | [`erbs`](#erbs), [`erbsDiffuseFraction`](#erbsdiffusefraction), [`boland`](#boland), [`bolandDiffuseFraction`](#bolanddiffusefraction), [`orgillHollands`](#orgillhollands), [`orgillHollandsDiffuseFraction`](#orgillhollandsdiffusefraction), [`closureDni`](#closuredni), [`closureGhi`](#closureghi), [`closureDhi`](#closuredhi) |
| Light on a tilted surface | [`cosAngleOfIncidence`](#cosangleofincidence), [`beamComponent`](#beamcomponent), [`isotropicSkyDiffuse`](#isotropicskydiffuse), [`hayDaviesSkyDiffuse`](#haydaviesskydiffuse), [`reindlSkyDiffuse`](#reindlskydiffuse), [`klucherSkyDiffuse`](#klucherskydiffuse), [`kingSkyDiffuse`](#kingskydiffuse), [`groundDiffuse`](#grounddiffuse) |
| Incidence angle modifier | [`ashraeIam`](#ashraeiam), [`martinRuizIam`](#martinruiziam), [`physicalIam`](#physicaliam), [`schlickIam`](#schlickiam), [`sapmIam`](#sapmiam), [`tableIam`](#tableiam) |
| Module and cell temperature | [`sandiaModuleTemperature`](#sandiamoduletemperature), [`sandiaCellTemperature`](#sandiacelltemperature), [`faimanTemperature`](#faimantemperature), [`pvsystTemperature`](#pvsysttemperature), [`rossTemperature`](#rosstemperature), [`noctSimpleTemperature`](#noctsimpletemperature), [`genericLinearTemperature`](#genericlineartemperature) |
| Single-diode module current and voltage | [`desotoParameters`](#desotoparameters), [`currentAtVoltage`](#currentatvoltage), [`voltageAtCurrent`](#voltageatcurrent), [`openCircuitVoltage`](#opencircuitvoltage), [`shortCircuitCurrent`](#shortcircuitcurrent), [`maxPowerPoint`](#maxpowerpoint) |
| Whole task: clear-sky energy of a panel in one day | [`panelEnergyDay`](#panelenergyday) |
| Trackers and row shade | [`trackerIdealRotation`](#trackeridealrotation), [`trackerRotation`](#trackerrotation), [`trackerSurface`](#trackersurface), [`profileAngle`](#profileangle), [`maskingAngle`](#maskingangle), [`rowShadedFraction`](#rowshadedfraction), [`maskedSkyViewFactor`](#maskedskyviewfactor) |

Words used on this page:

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
- A floating-point number stores an approximate number as `f32` or `f64`.
- Finite means neither infinite nor NaN, the marker for an undefined number.

All model inputs must be finite.
`T::MIN_POSITIVE` is the smallest positive normal value of the selected number type.
A normal value uses the full precision of that type.
The smaller positive values have less precision.
Ranges written as [a, b] include both ends; (a, b) excludes both ends.
A mixed bracket excludes only the end next to the parenthesis.
Use `f64` for time and SPA, the solar position algorithm of Reda and Andreas.
Other model functions accept `f32` or `f64`.
A model returns `Ok(value)` on success.
`InvalidInput` identifies the first invalid argument or field.
`NoValue` means that valid inputs cannot give a finite result.
Use W/m² consistently for irradiance; decomposition and surface projection also preserve a shared input unit.
Each group below gives the Rust module path.
The 25 functions also available at the crate root use the same names.

### deltaT

**Call:** `solar.f64.deltaT(year)`. Use `solar.f32.deltaT(year)` for single precision.

**In plain words:** Gives the difference between terrestrial time and universal time, in seconds, for a decimal year. Pass the result as `delta_t` to the Sun position functions.

**Inputs:** `year` is a decimal year, finite and in `[-2000, 6000]`.

**Result:** TT minus UT in seconds. Future values are predictions.

**It fails when:** Invalid years throw `SolarError` with `input` equal to `year`.
A nonfinite result reports `no_value`.

**Method:** Uses the polynomial expressions by year range of Espenak and Meeus.

**Example:** `solar.f64.deltaT(2000)` returns `63.86`. The Node delta-T test checks this output.

### `julianDay`

**In plain words:** Turns a calendar date into a continuous day count. Use it to supply a time to a Sun position calculation.

**Call:** `solar.f64.julianDay(year, month, day)`. TypeScript signature: `julianDay(year: number, month: number, day: number): number`. Single precision: `solar.f32.julianDay` takes the same arguments and rounds each one to `f32` first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `year` | number | year number | calendar year | integer [-2000, 6000] |
| `month` | number | month number | January is 1 | integer [1, 12] |
| `day` | number | days | day of month with a fraction for time | [1, 32) |

**Result:** Julian day in days. Year 0 means 1 BCE. Days after the end of a month roll into the next month. Type: `number`.

**Errors:**

- `invalid_input`: an input breaks a rule in the Inputs table. The `input` member names the field. Give a value inside the limits.
- `no_value`: the inputs are valid, but the call cannot give a finite result (cause: a calculated result is not finite). Change the inputs.

**Example:**

```js
console.log(solar.f64.julianDay(2026, 6, 21.5));
```

```text
2461213
```

**Method:** Uses the Julian calendar before 1582-10-15 and the Gregorian calendar from that date.

### `unixToJulianDay`

**In plain words:** Turns a computer time stamp into a continuous day count. Use it when your time is in seconds since 1970.

**Call:** `solar.f64.unixToJulianDay(seconds)`. TypeScript signature: `unixToJulianDay(seconds: number): number`. Single precision: `solar.f32.unixToJulianDay` takes the same arguments and rounds each one to `f32` first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `seconds` | number | seconds since 1970-01-01 00:00 UTC | any finite value | leap seconds are not counted |

**Result:** Julian day in days. Type: `number`.

**Errors:**

- `invalid_input`: an input breaks a rule in the Inputs table. The `input` member names the field. Give a value inside the limits.
- `no_value`: the inputs are valid, but the call cannot give a finite result (cause: a calculated result is not finite). Change the inputs.

**Example:**

```js
console.log(solar.f64.unixToJulianDay(1781000000));
```

```text
2461200.925925926
```

**Method:** Converts Unix seconds to days and adds the epoch offset.

### `spaGeocentric`

**In plain words:** Finds the Sun position as seen from the centre of Earth. Calculate it once when several sites need the position at the same time.

**Call:** `solar.f64.spaGeocentric(jd, delta_t)`. TypeScript signature: `spaGeocentric(jd: number, delta_t: number): Geocentric`. Single precision: `solar.f32.spaGeocentric` takes the same arguments and rounds each one to `f32` first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `jd` | number | UT days | Julian day | [990557.5, 3912880.5] |
| `delta_t` | number | seconds | TT minus UT | [-8000, 8000] |

**Result:** `Geocentric`: heliocentric_longitude, heliocentric_latitude, nutation_longitude, nutation_obliquity, true_obliquity, apparent_longitude, apparent_sidereal_time, right_ascension and declination in degrees; radius_vector in AU; equation_of_time in minutes. Type: `Geocentric`.

**Errors:**

- `invalid_input`: an input breaks a rule in the Inputs table. The `input` member names the field. Give a value inside the limits.
- `no_value`: the inputs are valid, but the call cannot give a finite result (cause: a calculated result is not finite). Change the inputs.

**Example:**

```js
console.log(JSON.stringify(solar.f64.spaGeocentric(2461213, 69)));
```

```text
{"heliocentric_longitude":270.1463037856229,"heliocentric_latitude":0.00003278041270674323,"radius_vector":1.016203295228698,"nutation_longitude":0.0021640796796605958,"nutation_obliquity":0.0021403641018759947,"true_obliquity":23.437989758030774,"apparent_longitude":90.14286700655917,"apparent_sidereal_time":89.70136836542528,"right_ascension":90.15571477044188,"declination":23.437879758287895,"equation_of_time":-1.8140198830918237}
```

**Method:** Uses the geocentric part of the Reda and Andreas solar position algorithm.

### `spaTopocentric`

**In plain words:** Finds where the Sun appears in the sky at your site. Use it after you calculate the position from the centre of Earth.

**Call:** `solar.f64.spaTopocentric(geocentric, site)`. TypeScript signature: `spaTopocentric(geocentric: Geocentric, site: Site): Topocentric`. Single precision: `solar.f32.spaTopocentric` takes the same arguments and rounds each one to `f32` first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `geocentric` | Geocentric | - | `Geocentric`; right_ascension and apparent_sidereal_time: any finite degrees; declination: [-90, 90] degrees; radius_vector: greater than 0 AU; other fields are unused. | - |
| `site` | Site | - | `Site`, the observer location and air conditions: | - |
| `site.latitude` | number | degrees north | site latitude | [-90, 90] |
| `site.longitude` | number | degrees east | site longitude | [-180, 180] |
| `site.elevation` | number | m above sea level | site height | at least -6500000 |
| `site.pressure` | number | millibar (hPa) | local air pressure | (0, 5000] |
| `site.temperature` | number | °C | local air temperature | [-273, 6000] |
| `site.atmospheric_refraction` | number | degrees | air bending at sunrise and sunset | [-5, 5] |

**Result:** `Topocentric`: hour_angle, right_ascension, declination, elevation_uncorrected, elevation, zenith and azimuth in degrees; azimuth runs eastward from north. Type: `Topocentric`.

**Errors:**

- `invalid_input`: an input breaks a rule in the Inputs table. The `input` member names the field. Give a value inside the limits.
- `no_value`: the inputs are valid, but the call cannot give a finite result (cause: a calculated result is not finite). Change the inputs.

**Example:**

```js
const geocentric = solar.f64.spaGeocentric(2461213, 69);
console.log(JSON.stringify(solar.f64.spaTopocentric(
  geocentric,
  {latitude: 40, longitude: -105, elevation: 1650, pressure: 840, temperature: 15, atmospheric_refraction: 0.5667},
)));
```

```text
{"hour_angle":254.5437159642457,"right_ascension":90.15765240117958,"declination":23.43627375590495,"elevation_uncorrected":3.9188778454922573,"elevation":4.075795187487647,"zenith":85.92420481251236,"azimuth":62.423461137695526}
```

**Method:** Applies SPA parallax and air refraction corrections.

### `solarPosition`

**In plain words:** Finds where the Sun appears in the sky at a place and time. Use it to choose the direction of a panel.

**Call:** `solar.f64.solarPosition(jd, delta_t, site)`. TypeScript signature: `solarPosition(jd: number, delta_t: number, site: Site): Topocentric`. Single precision: `solar.f32.solarPosition` takes the same arguments and rounds each one to `f32` first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `jd` | number | UT days | Julian day | [990557.5, 3912880.5] |
| `delta_t` | number | seconds | TT minus UT | [-8000, 8000] |
| `site` | Site | - | `Site`, the observer location and air conditions: | - |
| `site.latitude` | number | degrees north | site latitude | [-90, 90] |
| `site.longitude` | number | degrees east | site longitude | [-180, 180] |
| `site.elevation` | number | m above sea level | site height | at least -6500000 |
| `site.pressure` | number | millibar (hPa) | local air pressure | (0, 5000] |
| `site.temperature` | number | °C | local air temperature | [-273, 6000] |
| `site.atmospheric_refraction` | number | degrees | air bending at sunrise and sunset | [-5, 5] |

**Result:** `Topocentric`: hour_angle, right_ascension, declination, elevation_uncorrected, elevation, zenith and azimuth in degrees. Type: `Topocentric`.

**Errors:**

- `invalid_input`: an input breaks a rule in the Inputs table. The `input` member names the field. Give a value inside the limits.
- `no_value`: the inputs are valid, but the call cannot give a finite result (cause: a calculated result is not finite). Change the inputs.

**Example:**

```js
console.log(JSON.stringify(solar.f64.solarPosition(
  2461213,
  69,
  {latitude: 40, longitude: -105, elevation: 1650, pressure: 840, temperature: 15, atmospheric_refraction: 0.5667},
)));
```

```text
{"hour_angle":254.5437159642457,"right_ascension":90.15765240117958,"declination":23.43627375590495,"elevation_uncorrected":3.9188778454922573,"elevation":4.075795187487647,"zenith":85.92420481251236,"azimuth":62.423461137695526}
```

**Method:** Runs both parts of the Reda and Andreas solar position algorithm.

### `sunRiseTransitSet`

**In plain words:** Estimates sunrise, local solar noon and sunset for one day. Use it to find the hours with daylight.

**Call:** `solar.f64.sunRiseTransitSet(jd_0h_ut, delta_t, site)`. TypeScript signature: `sunRiseTransitSet(jd_0h_ut: number, delta_t: number, site: Site): SunTimes`. Single precision: `solar.f32.sunRiseTransitSet` takes the same arguments and rounds each one to `f32` first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `jd_0h_ut` | number | UT days | Julian day at midnight, ending in .5 | [990557.5, 3912880.5], with both neighbouring days in that range |
| `delta_t` | number | seconds | TT minus UT | [-8000, 8000] |
| `site` | Site | - | `Site`, the observer location and air conditions: | - |
| `site.latitude` | number | degrees north | site latitude | [-90, 90] |
| `site.longitude` | number | degrees east | site longitude | [-180, 180] |
| `site.elevation` | number | m above sea level | site height | at least -6500000 |
| `site.pressure` | number | millibar (hPa) | local air pressure | (0, 5000] |
| `site.temperature` | number | °C | local air temperature | [-273, 6000] |
| `site.atmospheric_refraction` | number | degrees | air bending at sunrise and sunset | [-5, 5] |

**Result:** `SunTimes`: sunrise, transit and sunset as UT day fractions relative to the supplied midnight; corrections may move events outside [0, 1), and events can cross midnight. Type: `SunTimes`.

**Errors:**

- `invalid_input`: an input breaks a rule in the Inputs table. The `input` member names the field. Give a value inside the limits.
- `no_value`: the inputs are valid, but the call cannot give a finite result (cause: a neighbouring day is outside the SPA range, no sunrise or sunset crossing exists (including polar day, polar night or tangency), or a result is not finite). Change the inputs.

**Example:**

```js
console.log(JSON.stringify(solar.f64.sunRiseTransitSet(
  2461212.5,
  69,
  {latitude: 40, longitude: -105, elevation: 1650, pressure: 840, temperature: 15, atmospheric_refraction: 0.5667},
)));
```

```text
{"transit":0.79297306395825,"sunrise":0.48011913789482535,"sunset":0.10567503927078885}
```

**Method:** Interpolates three SPA days and applies one event correction at a fixed -0.8333 degree horizon.

### `hourAngle`

**In plain words:** Tells you how far the Sun is from local solar noon. Use it before a simple Sun direction calculation.

**Call:** `solar.f64.hourAngle(hours_ut, longitude, equation_of_time)`. TypeScript signature: `hourAngle(hours_ut: number, longitude: number, equation_of_time: number): number`. Single precision: `solar.f32.hourAngle` takes the same arguments and rounds each one to `f32` first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `hours_ut` | number | UT hours since midnight | [0, 24] | - |
| `longitude` | number | degrees east | site longitude | [-180, 180] |
| `equation_of_time` | number | minutes | apparent minus mean solar time | [-30, 30] |

**Result:** Hour angle in degrees, [-180, 180). Type: `number`.

**Errors:**

- `invalid_input`: an input breaks a rule in the Inputs table. The `input` member names the field. Give a value inside the limits.
- `no_value`: the inputs are valid, but the call cannot give a finite result (cause: a calculated result is not finite). Change the inputs.

**Example:**

```js
console.log(solar.f64.hourAngle(18, -105, -1.5));
```

```text
-15.375
```

**Method:** Adjusts UT for longitude and the equation of time.

### `analyticSunPosition`

**In plain words:** Finds a simple Sun direction from its seasonal position and time of day. Use it when you do not need air bending or observer-distance corrections.

**Call:** `solar.f64.analyticSunPosition(latitude, declination, hour_angle)`. TypeScript signature: `analyticSunPosition(latitude: number, declination: number, hour_angle: number): [number, number]`. Single precision: `solar.f32.analyticSunPosition` takes the same arguments and rounds each one to `f32` first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `latitude` | number | degrees north | site latitude | [-90, 90] |
| `declination` | number | degrees | Sun angle north of the equator | [-24, 24] |
| `hour_angle` | number | degrees | Sun angle relative to local noon | [-180, 180] |

**Result:** Pair (zenith, azimuth) in degrees; azimuth [0, 360), using the SPA direction convention at straight up or straight down. Type: `[number, number]`.

**Errors:**

- `invalid_input`: an input breaks a rule in the Inputs table. The `input` member names the field. Give a value inside the limits.
- `no_value`: the inputs are valid, but the call cannot give a finite result (cause: a calculated result is not finite). Change the inputs.

**Example:**

```js
console.log(JSON.stringify(solar.f64.analyticSunPosition(40, 23, 15)));
```

```text
[21.207345332316187,221.19308883720356]
```

**Method:** Rotates equatorial coordinates into the local sky.

### `sunsetHourAngle`

**In plain words:** Finds how far after solar noon sunset occurs. Use it to estimate day length without air bending.

**Call:** `solar.f64.sunsetHourAngle(latitude, declination)`. TypeScript signature: `sunsetHourAngle(latitude: number, declination: number): number`. Single precision: `solar.f32.sunsetHourAngle` takes the same arguments and rounds each one to `f32` first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `latitude` | number | degrees north | site latitude | [-90, 90] |
| `declination` | number | degrees | Sun angle north of the equator | [-24, 24] |

**Result:** Sunset hour angle in degrees; 180 for polar day and 0 for polar night. Type: `number`.

**Errors:**

- `invalid_input`: an input breaks a rule in the Inputs table. The `input` member names the field. Give a value inside the limits.
- `no_value`: the inputs are valid, but the call cannot give a finite result (cause: a calculated result is not finite). Change the inputs.

**Example:**

```js
console.log(solar.f64.sunsetHourAngle(40, 23));
```

```text
110.86557649972936
```

**Method:** Uses the geometric horizon with polar limits.

### `dailyExtraterrestrialHorizontal`

**In plain words:** Estimates the sunlight energy for a whole day before air weakens it. Use it as a reference for daily sunlight on level ground.

**Call:** `solar.f64.dailyExtraterrestrialHorizontal(latitude, declination, dni_extra)`. TypeScript signature: `dailyExtraterrestrialHorizontal(latitude: number, declination: number, dni_extra: number): number`. Single precision: `solar.f32.dailyExtraterrestrialHorizontal` takes the same arguments and rounds each one to `f32` first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `latitude` | number | degrees north | site latitude | [-90, 90] |
| `declination` | number | degrees | Sun angle north of the equator | [-24, 24] |
| `dni_extra` | number | W/m² | sunlight outside the atmosphere, held constant for the day | at least 0 |

**Result:** Daily horizontal irradiation in Wh/m². Type: `number`.

**Errors:**

- `invalid_input`: an input breaks a rule in the Inputs table. The `input` member names the field. Give a value inside the limits.
- `no_value`: the inputs are valid, but the call cannot give a finite result (cause: a calculated result is not finite). Change the inputs.

**Example:**

```js
console.log(solar.f64.dailyExtraterrestrialHorizontal(40, 23, 1361));
```

```text
11903.677211781654
```

**Method:** Integrates geometric sunlight from sunrise to sunset.

### `cosAngleOfIncidence`

**In plain words:** Tells you how directly sunlight strikes a surface. Use it to compare panel directions.

**Call:** `solar.f64.cosAngleOfIncidence(surface_tilt, surface_azimuth, solar_zenith, solar_azimuth)`. TypeScript signature: `cosAngleOfIncidence(surface_tilt: number, surface_azimuth: number, solar_zenith: number, solar_azimuth: number): number`. Single precision: `solar.f32.cosAngleOfIncidence` takes the same arguments and rounds each one to `f32` first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `surface_tilt` | number | degrees | surface slope | [0, 180] |
| `surface_azimuth` | number | degrees eastward from north | surface direction | [-360, 360] |
| `solar_zenith` | number | degrees from vertical | Sun position | [0, 180] |
| `solar_azimuth` | number | degrees eastward from north | Sun direction | [-360, 360] |

**Result:** Dimensionless cosine in [-1, 1]; negative means the Sun is behind the surface. Type: `number`.

**Errors:**

- `invalid_input`: an input breaks a rule in the Inputs table. The `input` member names the field. Give a value inside the limits.
- `no_value`: the inputs are valid, but the call cannot give a finite result (cause: a calculated result is not finite). Change the inputs.

**Example:**

```js
console.log(solar.f64.cosAngleOfIncidence(30, 180, 40, 180));
```

```text
0.9848077530122079
```

**Method:** Takes the dot product of the Sun direction and the surface normal.

### `relativeAirMass`

**In plain words:** Estimates how much air sunlight passes through. Use it to estimate how strongly the air weakens sunlight.

**Call:** `solar.f64.relativeAirMass(zenith)`. TypeScript signature: `relativeAirMass(zenith: number): number`. Single precision: `solar.f32.relativeAirMass` takes the same arguments and rounds each one to `f32` first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `zenith` | number | degrees from vertical | Sun position | [0, 180] |

**Result:** Relative air mass, dimensionless. Type: `number`.

**Errors:**

- The function throws no `SolarError`. Zenith is not finite or outside [0, 180], or the Sun is below the horizon (zenith greater than 90 degrees). Check the input before the call.

**Example:**

```js
console.log(solar.f64.relativeAirMass(40));
```

```text
1.304223540913535
```

**Method:** Uses the Kasten and Young model.

### `absoluteAirMass`

**In plain words:** Adjusts the sunlight path through air for local pressure. Use it at a site above or below sea level.

**Call:** `solar.f64.absoluteAirMass(relative_air_mass, pressure)`. TypeScript signature: `absoluteAirMass(relative_air_mass: number, pressure: number): number`. Single precision: `solar.f32.absoluteAirMass` takes the same arguments and rounds each one to `f32` first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `relative_air_mass` | number | dimensionless | uncorrected air mass | greater than 0 |
| `pressure` | number | Pa | local air pressure | greater than 0 |

**Result:** Pressure-corrected air mass, dimensionless. Type: `number`.

**Errors:**

- `invalid_input`: an input breaks a rule in the Inputs table. The `input` member names the field. Give a value inside the limits.
- `no_value`: the inputs are valid, but the call cannot give a finite result (cause: a calculated result is not finite). Change the inputs.

**Example:**

```js
console.log(solar.f64.absoluteAirMass(1.3, 84000));
```

```text
1.077720207253886
```

**Method:** Scales relative air mass by pressure relative to 101325 Pa.

### `airmassKasten1966`

**In plain words:** Estimates how much air the sunlight crosses compared with a Sun straight overhead. Use it as the air mass input of the DISC model.

**Call:** `solar.f64.airmassKasten1966(zenith)`. TypeScript signature: `airmassKasten1966(zenith: number): number`. Single precision: `solar.f32.airmassKasten1966` takes the same arguments and rounds each one to `f32` first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `zenith` | number | degrees | apparent zenith angle of the Sun | [0, 90) |

**Result:** The relative air mass, dimensionless, at least 1. Type: `number`.

**Errors:**

- It throws a `SolarError` when an input is outside its limits, or the result has no finite value. The message names the input. Change that input to a value in its limits.

**Example:**

```js
console.log(solar.f64.airmassKasten1966(60).toFixed(6));
```

```text
1.992764
```

**Method:** Kasten 1966 formula, as in Maxwell (1987), SERI/TR-215-3087.

### `discKn`

**In plain words:** Gives the share of outside-air direct sunlight that reaches the ground in the DISC model. Use it when you already have the clearness index and the air mass.

**Call:** `solar.f64.discKn(kt, airmass)`. TypeScript signature: `discKn(kt: number, airmass: number): number`. Single precision: `solar.f32.discKn` takes the same arguments and rounds each one to `f32` first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `kt` | number | no unit | clearness index | [0, 1] |
| `airmass` | number | no unit | absolute air mass | above 0 (above 12 is set to 12) |

**Result:** The direct beam transmittance Kn, dimensionless, at least 0. Type: `number`.

**Errors:**

- It throws a `SolarError` when an input is outside its limits, or the result has no finite value. The message names the input. Change that input to a value in its limits.

**Example:**

```js
console.log(solar.f64.discKn(0.5, 1.5).toFixed(6));
```

```text
0.160475
```

**Method:** Kn = Knc - dKn, equations (3-3) and (3-8) to (3-17) of Maxwell (1987). The coefficients change at `kt` 0.60.

### `disc`

**In plain words:** Splits measured sunlight on level ground into its direct beam part with the DISC model. Use it with hourly data when you want direct normal irradiance.

**Call:** `solar.f64.disc(ghi, zenith, i0_normal, airmass_absolute)`. TypeScript signature: `disc(ghi: number, zenith: number, i0_normal: number, airmass_absolute: number): number`. Single precision: `solar.f32.disc` takes the same arguments and rounds each one to `f32` first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `ghi` | number | W/m² | all sunlight on a horizontal surface | at least 0 |
| `zenith` | number | degrees | apparent zenith angle of the Sun | [0, 90) |
| `i0_normal` | number | W/m² | direct sunlight outside the atmosphere on a surface facing the Sun | above 0 |
| `airmass_absolute` | number | no unit | absolute air mass | above 0 (above 12 is set to 12) |

**Result:** The direct normal irradiance in W/m², at least 0; zero when `ghi` is zero. Type: `number`.

**Errors:**

- It throws a `SolarError` when an input is outside its limits, or the result has no finite value. The message names the input. Change that input to a value in its limits.

**Example:**

```js
console.log(solar.f64.disc(600, 40, 1361, 1.3).toFixed(3));
```

```text
333.365
```

**Method:** DISC model of Maxwell (1987): direct normal irradiance is `i0_normal` times Kn, with the clearness index capped at 1.

### `extraterrestrialIrradiance`

**In plain words:** Estimates sunlight power outside the air around Earth for a day of the year. Use it as the starting light level for a sunlight model.

**Call:** `solar.f64.extraterrestrialIrradiance(day_of_year, solar_constant)`. TypeScript signature: `extraterrestrialIrradiance(day_of_year: number, solar_constant: number): number`. Single precision: `solar.f32.extraterrestrialIrradiance` takes the same arguments and rounds each one to `f32` first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `day_of_year` | number | days | January 1 at midnight is 1 | [1, 367) |
| `solar_constant` | number | W/m² | reference sunlight power | greater than 0 |

**Result:** Direct normal irradiance in W/m². Type: `number`.

**Errors:**

- `invalid_input`: an input breaks a rule in the Inputs table. The `input` member names the field. Give a value inside the limits.
- `no_value`: the inputs are valid, but the call cannot give a finite result (cause: a calculated result is not finite). Change the inputs.

**Example:**

```js
console.log(solar.f64.extraterrestrialIrradiance(172, 1361));
```

```text
1316.6896343530445
```

**Method:** Uses the Spencer seasonal series.

### `trackerIdealRotation`

**In plain words:** Finds the turn that points a panel toward the Sun around one axis. Use it before you apply movement limits or row shade control.

**Call:** `solar.f64.trackerIdealRotation(solar_zenith, solar_azimuth, axis_tilt, axis_azimuth)`. TypeScript signature: `trackerIdealRotation(solar_zenith: number, solar_azimuth: number, axis_tilt: number, axis_azimuth: number): number`. Single precision: `solar.f32.trackerIdealRotation` takes the same arguments and rounds each one to `f32` first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `solar_zenith` | number | degrees from vertical | Sun position | [0, 180] |
| `solar_azimuth` | number | degrees eastward from north | Sun direction | [-360, 360] |
| `axis_tilt` | number | degrees | axis slope above horizontal | [0, 90) |
| `axis_azimuth` | number | degrees eastward from north | direction in which axis rises | [-360, 360] |

**Result:** Rotation in degrees; positive is clockwise when looking along the axis azimuth. Type: `number`.

**Errors:**

- `invalid_input`: an input breaks a rule in the Inputs table. The `input` member names the field. Give a value inside the limits.
- `no_value`: the inputs are valid, but the call cannot give a finite result (cause: a calculated result is not finite). Change the inputs.

**Example:**

```js
console.log(solar.f64.trackerIdealRotation(40, 180, 0, 180));
```

```text
0
```

**Method:** Projects the Sun direction into the tracker frame.

### `trackerRotation`

**In plain words:** Finds a panel turn within its movement limits. You can also reduce shade between rows.

**Call:** `solar.f64.trackerRotation(solar_zenith, solar_azimuth, axis_tilt, axis_azimuth, max_angle, gcr, backtrack)`. TypeScript signature: `trackerRotation(solar_zenith: number, solar_azimuth: number, axis_tilt: number, axis_azimuth: number, max_angle: number, gcr: number, backtrack: boolean or number): number`. Single precision: `solar.f32.trackerRotation` takes the same arguments and rounds each one to `f32` first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `solar_zenith` | number | degrees from vertical | Sun position | [0, 180] |
| `solar_azimuth` | number | degrees eastward from north | Sun direction | [-360, 360] |
| `axis_tilt` | number | degrees | axis slope above horizontal | [0, 90) |
| `axis_azimuth` | number | degrees eastward from north | direction in which axis rises | [-360, 360] |
| `max_angle` | number | degrees | maximum movement each way | (0, 90] |
| `gcr` | number | dimensionless | row width divided by row spacing | (0, 1] |
| `backtrack` | boolean or number | boolean, no unit | true enables row shade control, false disables it | - |

**Result:** Rotation in degrees, within ±max_angle. Type: `number`.

**Errors:**

- `invalid_input`: an input breaks a rule in the Inputs table. The `input` member names the field. Give a value inside the limits.
- `no_value`: the inputs are valid, but the call cannot give a finite result (cause: solar_zenith is at least 90 degrees, or a result is not finite). Change the inputs.

**Example:**

```js
console.log(solar.f64.trackerRotation(40, 180, 0, 180, 60, 0.4, true));
```

```text
0
```

**Method:** Applies optional backtracking to the ideal turn, then limits the movement.

### `trackerSurface`

**In plain words:** Tells you the slope and direction of a panel after a tracker turns it. Use these angles to calculate light on the panel.

**Call:** `solar.f64.trackerSurface(rotation, axis_tilt, axis_azimuth)`. TypeScript signature: `trackerSurface(rotation: number, axis_tilt: number, axis_azimuth: number): [number, number]`. Single precision: `solar.f32.trackerSurface` takes the same arguments and rounds each one to `f32` first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `rotation` | number | degrees | tracker turn | [-180, 180] |
| `axis_tilt` | number | degrees | axis slope above horizontal | [0, 90) |
| `axis_azimuth` | number | degrees eastward from north | direction in which axis rises | [-360, 360] |

**Result:** Pair (tilt, azimuth) in degrees; azimuth [0, 360). Type: `[number, number]`.

**Errors:**

- `invalid_input`: an input breaks a rule in the Inputs table. The `input` member names the field. Give a value inside the limits.
- `no_value`: the inputs are valid, but the call cannot give a finite result (cause: a calculated result is not finite). Change the inputs.

**Example:**

```js
console.log(JSON.stringify(solar.f64.trackerSurface(20, 0, 180)));
```

```text
[20,270]
```

**Method:** Rotates the panel normal around the tracker axis.

### `profileAngle`

**In plain words:** Finds the Sun height in a vertical slice across a panel row. Use it to calculate shade from the row in front.

**Call:** `solar.f64.profileAngle(solar_zenith, solar_azimuth, surface_azimuth)`. TypeScript signature: `profileAngle(solar_zenith: number, solar_azimuth: number, surface_azimuth: number): number`. Single precision: `solar.f32.profileAngle` takes the same arguments and rounds each one to `f32` first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `solar_zenith` | number | degrees from vertical | Sun position | [0, 180] |
| `solar_azimuth` | number | degrees eastward from north | Sun direction | [-360, 360] |
| `surface_azimuth` | number | degrees eastward from north | surface direction | [-360, 360] |

**Result:** Profile angle in degrees. Type: `number`.

**Errors:**

- `invalid_input`: an input breaks a rule in the Inputs table. The `input` member names the field. Give a value inside the limits.
- `no_value`: the inputs are valid, but the call cannot give a finite result (cause: zenith is greater than 90 degrees, or a result is not finite). Change the inputs.

**Example:**

```js
console.log(solar.f64.profileAngle(40, 180, 180));
```

```text
50
```

**Method:** Projects the Sun direction onto the vertical plane across the row.

### `maskingAngle`

**In plain words:** Finds how high the next row blocks the sky from a point on a panel. Use it to estimate lost sky light.

**Call:** `solar.f64.maskingAngle(surface_tilt, gcr, slant_height)`. TypeScript signature: `maskingAngle(surface_tilt: number, gcr: number, slant_height: number): number`. Single precision: `solar.f32.maskingAngle` takes the same arguments and rounds each one to `f32` first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `surface_tilt` | number | degrees | row slope | [0, 90] |
| `gcr` | number | dimensionless | row width divided by row spacing | (0, 1] |
| `slant_height` | number | dimensionless | point height along the panel, 0 at bottom and 1 at top | [0, 1] |

**Result:** Masking angle in degrees. Type: `number`.

**Errors:**

- `invalid_input`: an input breaks a rule in the Inputs table. The `input` member names the field. Give a value inside the limits.
- `no_value`: the inputs are valid, but the call cannot give a finite result (cause: a calculated result is not finite). Change the inputs.

**Example:**

```js
console.log(solar.f64.maskingAngle(30, 0.4, 0.5));
```

```text
6.896367932228822
```

**Method:** Uses the line from the panel point to the neighbouring row edge.

### `rowShadedFraction`

**In plain words:** Estimates what part of a panel row is shaded by the row in front. Use it for long rows on flat ground.

**Call:** `solar.f64.rowShadedFraction(profile_angle, surface_tilt, gcr)`. TypeScript signature: `rowShadedFraction(profile_angle: number, surface_tilt: number, gcr: number): number`. Single precision: `solar.f32.rowShadedFraction` takes the same arguments and rounds each one to `f32` first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `profile_angle` | number | degrees | Sun height in the row slice | [0, 180] |
| `surface_tilt` | number | degrees | row slope | [0, 90] |
| `gcr` | number | dimensionless | row width divided by row spacing | (0, 1] |

**Result:** Shaded fraction, dimensionless, [0, 1]. Type: `number`.

**Errors:**

- `invalid_input`: an input breaks a rule in the Inputs table. The `input` member names the field. Give a value inside the limits.
- `no_value`: the inputs are valid, but the call cannot give a finite result (cause: profile_angle plus surface_tilt is zero or at least 180 degrees, or no front-side light exists). Change the inputs.

**Example:**

```js
console.log(solar.f64.rowShadedFraction(30, 30, 0.4));
```

```text
0
```

**Method:** Intersects the Sun ray with the next row in a vertical slice.

### `maskedSkyViewFactor`

**In plain words:** Estimates how much sky light remains after another row blocks part of the view. Use it to reduce sky light on a fixed row.

**Call:** `solar.f64.maskedSkyViewFactor(surface_tilt, masking_angle)`. TypeScript signature: `maskedSkyViewFactor(surface_tilt: number, masking_angle: number): number`. Single precision: `solar.f32.maskedSkyViewFactor` takes the same arguments and rounds each one to `f32` first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `surface_tilt` | number | degrees | row slope | [0, 90] |
| `masking_angle` | number | degrees | obstruction height | [0, 90] |

**Result:** Sky view factor, dimensionless. Type: `number`.

**Errors:**

- `invalid_input`: an input breaks a rule in the Inputs table. The `input` member names the field. Give a value inside the limits.
- `no_value`: the inputs are valid, but the call cannot give a finite result (cause: a calculated result is not finite). Change the inputs.

**Example:**

```js
console.log(solar.f64.maskedSkyViewFactor(30, 10));
```

```text
0.8830222215594891
```

**Method:** Uses the cosine half-angle form for the visible sky.

### `haurwitzGhi`

**In plain words:** Estimates sunlight on level ground when the sky is clear. Use it when only the Sun height is available.

**Call:** `solar.f64.haurwitzGhi(zenith)`. TypeScript signature: `haurwitzGhi(zenith: number): number`. Single precision: `solar.f32.haurwitzGhi` takes the same arguments and rounds each one to `f32` first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `zenith` | number | degrees from vertical | Sun position | [0, 180] |

**Result:** GHI in W/m²; zero at zenith at least 90 degrees. Type: `number`.

**Errors:**

- `invalid_input`: an input breaks a rule in the Inputs table. The `input` member names the field. Give a value inside the limits.
- `no_value`: the inputs are valid, but the call cannot give a finite result (cause: a calculated result is not finite). Change the inputs.

**Example:**

```js
console.log(solar.f64.haurwitzGhi(40));
```

```text
778.7666893443626
```

**Method:** Uses the Haurwitz clear-sky model.

### `ineichenPerez`

**In plain words:** Estimates direct and scattered sunlight under a clear sky. Use it when you know the site height and air clarity.

**Call:** `solar.f64.ineichenPerez(zenith, air_mass, linke_turbidity, altitude, dni_extra)`. TypeScript signature: `ineichenPerez(zenith: number, air_mass: number, linke_turbidity: number, altitude: number, dni_extra: number): Components`. Single precision: `solar.f32.ineichenPerez` takes the same arguments and rounds each one to `f32` first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `zenith` | number | degrees from vertical | Sun position | [0, 180] |
| `air_mass` | number | dimensionless | pressure-corrected air mass | greater than 0 |
| `linke_turbidity` | number | dimensionless | air weakening factor | at least 1 |
| `altitude` | number | m above sea level | site height | [-1000, 10000] |
| `dni_extra` | number | W/m² | direct sunlight outside the atmosphere | greater than 0 |

**Result:** `Components` with ghi, dni and dhi in W/m²; all zero at zenith at least 90 degrees. Type: `Components`.

**Errors:**

- `invalid_input`: an input breaks a rule in the Inputs table. The `input` member names the field. Give a value inside the limits.
- `no_value`: the inputs are valid, but the call cannot give a finite result (cause: a calculated result is not finite). Change the inputs.

**Example:**

```js
console.log(JSON.stringify(solar.f64.ineichenPerez(40, 1.5, 3, 1650, 1361)));
```

```text
{"ghi":805.3162194569121,"dni":898.0109746252144,"dhi":117.39990248540903}
```

**Method:** Uses Ineichen and Perez without the Perez enhancement factor.

### `clearnessIndex`

**In plain words:** Compares sunlight on level ground with sunlight before it enters the air. Use it to estimate the share of scattered light.

**Call:** `solar.f64.clearnessIndex(ghi, zenith, dni_extra)`. TypeScript signature: `clearnessIndex(ghi: number, zenith: number, dni_extra: number): number`. Single precision: `solar.f32.clearnessIndex` takes the same arguments and rounds each one to `f32` first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `ghi` | number | W/m² | all sunlight on a horizontal surface | at least 0 |
| `zenith` | number | degrees from vertical | Sun position | [0, 180] |
| `dni_extra` | number | W/m² | direct sunlight outside the atmosphere | greater than 0 |

**Result:** Clearness index, dimensionless, capped at 1. Type: `number`.

**Errors:**

- `invalid_input`: an input breaks a rule in the Inputs table. The `input` member names the field. Give a value inside the limits.
- `no_value`: the inputs are valid, but the call cannot give a finite result (cause: a calculated result is not finite). Change the inputs.

**Example:**

```js
console.log(solar.f64.clearnessIndex(600, 40, 1361));
```

```text
0.5754918248342153
```

**Method:** Uses a zenith cosine floor of 0.065 and caps the ratio.

### `erbsDiffuseFraction`

**In plain words:** Estimates the share of sunlight that comes from the sky rather than straight from the Sun. Use it with an existing clearness index and the Erbs model.

**Call:** `solar.f64.erbsDiffuseFraction(clearness_index)`. TypeScript signature: `erbsDiffuseFraction(clearness_index: number): number`. Single precision: `solar.f32.erbsDiffuseFraction` takes the same arguments and rounds each one to `f32` first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `clearness_index` | number | dimensionless | sunlight fraction relative to outside the atmosphere | [0, 1] |

**Result:** Diffuse fraction, dimensionless. Type: `number`.

**Errors:**

- `invalid_input`: an input breaks a rule in the Inputs table. The `input` member names the field. Give a value inside the limits.
- `no_value`: the inputs are valid, but the call cannot give a finite result (cause: a calculated result is not finite). Change the inputs.

**Example:**

```js
console.log(solar.f64.erbsDiffuseFraction(0.5));
```

```text
0.6591499999999997
```

**Method:** Uses the Erbs diffuse-fraction fit.

### `erbs`

**In plain words:** Splits measured sunlight on level ground into direct and scattered parts. Use it when you have total sunlight but need both parts with the Erbs model.

**Call:** `solar.f64.erbs(ghi, zenith, dni_extra)`. TypeScript signature: `erbs(ghi: number, zenith: number, dni_extra: number): Components`. Single precision: `solar.f32.erbs` takes the same arguments and rounds each one to `f32` first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `ghi` | number | W/m² | all sunlight on a horizontal surface | at least 0 |
| `zenith` | number | degrees from vertical | Sun position | [0, 180] |
| `dni_extra` | number | W/m² | direct sunlight outside the atmosphere | greater than 0 |

**Result:** `Components` with ghi, dni and dhi in the input irradiance unit; at zenith at least 87 degrees dni is zero and dhi equals ghi. Type: `Components`.

**Errors:**

- `invalid_input`: an input breaks a rule in the Inputs table. The `input` member names the field. Give a value inside the limits.
- `no_value`: the inputs are valid, but the call cannot give a finite result (cause: a calculated result is not finite). Change the inputs.

**Example:**

```js
console.log(JSON.stringify(solar.f64.erbs(600, 40, 1361)));
```

```text
{"ghi":600,"dni":396.32421462614025,"dhi":296.3980377121521}
```

**Method:** Applies the Erbs diffuse fraction and the 87-degree direct-light cutoff.

### `bolandDiffuseFraction`

**In plain words:** Estimates the share of sunlight that comes from the sky rather than straight from the Sun. Use it with an existing clearness index and the Boland model.

**Call:** `solar.f64.bolandDiffuseFraction(clearness_index, a, b)`. TypeScript signature: `bolandDiffuseFraction(clearness_index: number, a: number, b: number): number`. Single precision: `solar.f32.bolandDiffuseFraction` takes the same arguments and rounds each one to `f32` first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `clearness_index` | number | dimensionless | sunlight fraction relative to outside the atmosphere | [0, 1] |
| `a` | number | dimensionless | model fit coefficient | any finite value |
| `b` | number | dimensionless | model fit coefficient | any finite value |

**Result:** Diffuse fraction, dimensionless. Type: `number`.

**Errors:**

- `invalid_input`: an input breaks a rule in the Inputs table. The `input` member names the field. Give a value inside the limits.
- `no_value`: the inputs are valid, but the call cannot give a finite result (cause: a calculated result is not finite). Change the inputs.

**Example:**

```js
console.log(solar.f64.bolandDiffuseFraction(0.5, 0.1, 8));
```

```text
0.679178699175393
```

**Method:** Uses the Boland diffuse-fraction fit.

### `boland`

**In plain words:** Splits measured sunlight on level ground into direct and scattered parts. Use it when you have total sunlight but need both parts with the Boland model.

**Call:** `solar.f64.boland(ghi, zenith, dni_extra, a, b)`. TypeScript signature: `boland(ghi: number, zenith: number, dni_extra: number, a: number, b: number): Components`. Single precision: `solar.f32.boland` takes the same arguments and rounds each one to `f32` first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `ghi` | number | W/m² | all sunlight on a horizontal surface | at least 0 |
| `zenith` | number | degrees from vertical | Sun position | [0, 180] |
| `dni_extra` | number | W/m² | direct sunlight outside the atmosphere | greater than 0 |
| `a` | number | dimensionless | model fit coefficient | any finite value |
| `b` | number | dimensionless | model fit coefficient | any finite value |

**Result:** `Components` with ghi, dni and dhi in the input irradiance unit; at zenith at least 87 degrees dni is zero and dhi equals ghi. Type: `Components`.

**Errors:**

- `invalid_input`: an input breaks a rule in the Inputs table. The `input` member names the field. Give a value inside the limits.
- `no_value`: the inputs are valid, but the call cannot give a finite result (cause: a calculated result is not finite). Change the inputs.

**Example:**

```js
console.log(JSON.stringify(solar.f64.boland(600, 40, 1361, 0.1, 8)));
```

```text
{"ghi":600,"dni":252.57159919868124,"dhi":406.51892994417653}
```

**Method:** Applies the Boland diffuse fraction and the 87-degree direct-light cutoff.

### `orgillHollandsDiffuseFraction`

**In plain words:** Estimates the share of sunlight that comes from the sky rather than straight from the Sun. Use it with an existing clearness index and the Orgill and Hollands model.

**Call:** `solar.f64.orgillHollandsDiffuseFraction(clearness_index)`. TypeScript signature: `orgillHollandsDiffuseFraction(clearness_index: number): number`. Single precision: `solar.f32.orgillHollandsDiffuseFraction` takes the same arguments and rounds each one to `f32` first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `clearness_index` | number | dimensionless | sunlight fraction relative to outside the atmosphere | [0, 1] |

**Result:** Diffuse fraction, dimensionless. Type: `number`.

**Errors:**

- `invalid_input`: an input breaks a rule in the Inputs table. The `input` member names the field. Give a value inside the limits.
- `no_value`: the inputs are valid, but the call cannot give a finite result (cause: a calculated result is not finite). Change the inputs.

**Example:**

```js
console.log(solar.f64.orgillHollandsDiffuseFraction(0.5));
```

```text
0.6369999999999999
```

**Method:** Uses the Orgill and Hollands diffuse-fraction fit.

### `orgillHollands`

**In plain words:** Splits measured sunlight on level ground into direct and scattered parts. Use it when you have total sunlight but need both parts with the Orgill and Hollands model.

**Call:** `solar.f64.orgillHollands(ghi, zenith, dni_extra)`. TypeScript signature: `orgillHollands(ghi: number, zenith: number, dni_extra: number): Components`. Single precision: `solar.f32.orgillHollands` takes the same arguments and rounds each one to `f32` first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `ghi` | number | W/m² | all sunlight on a horizontal surface | at least 0 |
| `zenith` | number | degrees from vertical | Sun position | [0, 180] |
| `dni_extra` | number | W/m² | direct sunlight outside the atmosphere | greater than 0 |

**Result:** `Components` with ghi, dni and dhi in the input irradiance unit; at zenith at least 87 degrees dni is zero and dhi equals ghi. Type: `Components`.

**Errors:**

- `invalid_input`: an input breaks a rule in the Inputs table. The `input` member names the field. Give a value inside the limits.
- `no_value`: the inputs are valid, but the call cannot give a finite result (cause: a calculated result is not finite). Change the inputs.

**Example:**

```js
console.log(JSON.stringify(solar.f64.orgillHollands(600, 40, 1361)));
```

```text
{"ghi":600,"dni":393.114234196203,"dhi":298.8570253830262}
```

**Method:** Applies the Orgill and Hollands diffuse fraction and the 87-degree direct-light cutoff.

### `closureDni`

**In plain words:** Finds direct sunlight when total and scattered sunlight are known. Use it to fill a missing measurement.

**Call:** `solar.f64.closureDni(ghi, dhi, zenith)`. TypeScript signature: `closureDni(ghi: number, dhi: number, zenith: number): number`. Single precision: `solar.f32.closureDni` takes the same arguments and rounds each one to `f32` first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `ghi` | number | W/m² | all sunlight on a horizontal surface | at least 0 |
| `dhi` | number | W/m² | scattered horizontal sunlight | [0, ghi] |
| `zenith` | number | degrees from vertical | Sun position | [0, 180] |

**Result:** DNI in the input irradiance unit. Type: `number`.

**Errors:**

- `invalid_input`: an input breaks a rule in the Inputs table. The `input` member names the field. Give a value inside the limits.
- `no_value`: the inputs are valid, but the call cannot give a finite result (cause: zenith is at least 90 degrees, or the result is not finite). Change the inputs.

**Example:**

```js
console.log(solar.f64.closureDni(600, 100, 40));
```

```text
652.7036446661393
```

**Method:** Solves the horizontal light balance for direct normal light.

### `closureGhi`

**In plain words:** Finds total sunlight on level ground from direct and scattered light. Use it to combine the two measured parts.

**Call:** `solar.f64.closureGhi(dni, dhi, zenith)`. TypeScript signature: `closureGhi(dni: number, dhi: number, zenith: number): number`. Single precision: `solar.f32.closureGhi` takes the same arguments and rounds each one to `f32` first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `dni` | number | W/m² | direct sunlight on a surface facing the Sun | at least 0 |
| `dhi` | number | W/m² | scattered sunlight on a horizontal surface | at least 0 |
| `zenith` | number | degrees from vertical | Sun position | [0, 180] |

**Result:** GHI in the input irradiance unit. Type: `number`.

**Errors:**

- `invalid_input`: an input breaks a rule in the Inputs table. The `input` member names the field. Give a value inside the limits.
- `no_value`: the inputs are valid, but the call cannot give a finite result (cause: a calculated result is not finite). Change the inputs.

**Example:**

```js
console.log(solar.f64.closureGhi(700, 100, 40));
```

```text
636.2311101832846
```

**Method:** Adds scattered light to the nonnegative horizontal projection of direct light.

### `closureDhi`

**In plain words:** Finds scattered sunlight when total and direct sunlight are known. Use it to fill a missing measurement.

**Call:** `solar.f64.closureDhi(ghi, dni, zenith)`. TypeScript signature: `closureDhi(ghi: number, dni: number, zenith: number): number`. Single precision: `solar.f32.closureDhi` takes the same arguments and rounds each one to `f32` first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `ghi` | number | W/m² | all sunlight on a horizontal surface | at least 0 |
| `dni` | number | W/m² | direct sunlight on a surface facing the Sun | at least 0 |
| `zenith` | number | degrees from vertical | Sun position | [0, 180] |

**Result:** DHI in the input irradiance unit. Type: `number`.

**Errors:**

- `invalid_input`: an input breaks a rule in the Inputs table. The `input` member names the field. Give a value inside the limits.
- `no_value`: the inputs are valid, but the call cannot give a finite result (cause: the calculated scattered light is negative, or the result is not finite). Change the inputs.

**Example:**

```js
console.log(solar.f64.closureDhi(600, 700, 40));
```

```text
63.76888981671539
```

**Method:** Subtracts the nonnegative horizontal projection of direct light from total light.

### `clearskyIndex`

**In plain words:** Compares measured sunlight with a clear-sky estimate. Use it to see how much clouds reduce sunlight.

**Call:** `solar.f64.clearskyIndex(ghi, clearsky_ghi, max_index)`. TypeScript signature: `clearskyIndex(ghi: number, clearsky_ghi: number, max_index: number): number`. Single precision: `solar.f32.clearskyIndex` takes the same arguments and rounds each one to `f32` first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `ghi` | number | W/m² | all sunlight on a horizontal surface | at least 0 |
| `clearsky_ghi` | number | W/m² | modelled clear-sky horizontal sunlight | at least 0 |
| `max_index` | number | dimensionless | upper limit for the returned ratio | greater than 0 |

**Result:** Dimensionless ratio capped at max_index; zero if clearsky_ghi is zero. Type: `number`.

**Errors:**

- `invalid_input`: an input breaks a rule in the Inputs table. The `input` member names the field. Give a value inside the limits.
- `no_value`: the inputs are valid, but the call cannot give a finite result (cause: a calculated result is not finite). Change the inputs.

**Example:**

```js
console.log(solar.f64.clearskyIndex(600, 800, 2));
```

```text
0.75
```

**Method:** Divides measured GHI by clear-sky GHI and caps the ratio.

### `isotropicSkyDiffuse`

**In plain words:** Estimates scattered sky light on a sloped panel. Use it when you assume the sky is equally bright in every direction.

**Call:** `solar.f64.isotropicSkyDiffuse(surface_tilt, dhi)`. TypeScript signature: `isotropicSkyDiffuse(surface_tilt: number, dhi: number): number`. Single precision: `solar.f32.isotropicSkyDiffuse` takes the same arguments and rounds each one to `f32` first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `surface_tilt` | number | degrees | surface slope | [0, 180] |
| `dhi` | number | W/m² | scattered sunlight on a horizontal surface | at least 0 |

**Result:** Sky diffuse irradiance on the panel, in the input irradiance unit. Type: `number`.

**Errors:**

- `invalid_input`: an input breaks a rule in the Inputs table. The `input` member names the field. Give a value inside the limits.
- `no_value`: the inputs are valid, but the call cannot give a finite result (cause: a calculated result is not finite). Change the inputs.

**Example:**

```js
console.log(solar.f64.isotropicSkyDiffuse(30, 100));
```

```text
93.30127018922194
```

**Method:** Uses the visible-sky share of a uniformly bright sky.

### `groundDiffuse`

**In plain words:** Estimates light that reflects from the ground onto a panel. Add it to the direct and sky light on the panel.

**Call:** `solar.f64.groundDiffuse(surface_tilt, ghi, albedo)`. TypeScript signature: `groundDiffuse(surface_tilt: number, ghi: number, albedo: number): number`. Single precision: `solar.f32.groundDiffuse` takes the same arguments and rounds each one to `f32` first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `surface_tilt` | number | degrees | surface slope | [0, 180] |
| `ghi` | number | W/m² | all sunlight on a horizontal surface | at least 0 |
| `albedo` | number | dimensionless | fraction reflected by the ground | [0, 1] |

**Result:** Ground-reflected irradiance on the panel, in the input irradiance unit. Type: `number`.

**Errors:**

- `invalid_input`: an input breaks a rule in the Inputs table. The `input` member names the field. Give a value inside the limits.
- `no_value`: the inputs are valid, but the call cannot give a finite result (cause: a calculated result is not finite). Change the inputs.

**Example:**

```js
console.log(solar.f64.groundDiffuse(30, 600, 0.25));
```

```text
10.0480947161671
```

**Method:** Uses ground reflection and the surface view of the ground.

### `beamComponent`

**In plain words:** Finds direct sunlight power on a panel with a given slope and direction. Use it to account for light that strikes at an angle.

**Call:** `solar.f64.beamComponent(surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni)`. TypeScript signature: `beamComponent(surface_tilt: number, surface_azimuth: number, solar_zenith: number, solar_azimuth: number, dni: number): number`. Single precision: `solar.f32.beamComponent` takes the same arguments and rounds each one to `f32` first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `surface_tilt` | number | degrees | surface slope | [0, 180] |
| `surface_azimuth` | number | degrees eastward from north | surface direction | [-360, 360] |
| `solar_zenith` | number | degrees from vertical | Sun position | [0, 180] |
| `solar_azimuth` | number | degrees eastward from north | Sun direction | [-360, 360] |
| `dni` | number | W/m² | direct sunlight on a surface facing the Sun | at least 0 |

**Result:** Beam irradiance on the panel, in the input irradiance unit; zero for light from behind. Type: `number`.

**Errors:**

- `invalid_input`: an input breaks a rule in the Inputs table. The `input` member names the field. Give a value inside the limits.
- `no_value`: the inputs are valid, but the call cannot give a finite result (cause: a calculated result is not finite). Change the inputs.

**Example:**

```js
console.log(solar.f64.beamComponent(30, 180, 40, 180, 700));
```

```text
689.3654271085455
```

**Method:** Projects direct normal light onto the front of the panel.

### `hayDaviesSkyDiffuse`

**In plain words:** Estimates scattered sky light on a sloped panel with extra brightness around the Sun. Use it as the Hay and Davies alternative to a uniformly bright sky.

**Call:** `solar.f64.hayDaviesSkyDiffuse(surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni, dhi, dni_extra)`. TypeScript signature: `hayDaviesSkyDiffuse(surface_tilt: number, surface_azimuth: number, solar_zenith: number, solar_azimuth: number, dni: number, dhi: number, dni_extra: number): number`. Single precision: `solar.f32.hayDaviesSkyDiffuse` takes the same arguments and rounds each one to `f32` first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `surface_tilt` | number | degrees | surface slope | [0, 180] |
| `surface_azimuth` | number | degrees eastward from north | surface direction | [-360, 360] |
| `solar_zenith` | number | degrees from vertical | Sun position | [0, 180] |
| `solar_azimuth` | number | degrees eastward from north | Sun direction | [-360, 360] |
| `dni` | number | W/m² | direct sunlight on a surface facing the Sun | at least 0 |
| `dhi` | number | W/m² | scattered sunlight on a horizontal surface | at least 0 |
| `dni_extra` | number | W/m² | direct sunlight outside the atmosphere | greater than 0 |

**Result:** Sky diffuse irradiance on the panel, in the input irradiance unit. Type: `number`.

**Errors:**

- `invalid_input`: an input breaks a rule in the Inputs table. The `input` member names the field. Give a value inside the limits.
- `no_value`: the inputs are valid, but the call cannot give a finite result (cause: a calculated result is not finite). Change the inputs.

**Example:**

```js
console.log(solar.f64.hayDaviesSkyDiffuse(30, 180, 40, 180, 700, 100, 1361));
```

```text
111.43453706920734
```

**Method:** Uses the Hay and Davies sky-light model.

### `reindlSkyDiffuse`

**In plain words:** Estimates scattered sky light on a sloped panel with extra brightness near the Sun and horizon. Use it as the Reindl alternative to a uniformly bright sky.

**Call:** `solar.f64.reindlSkyDiffuse(surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni, ghi, dhi, dni_extra)`. TypeScript signature: `reindlSkyDiffuse(surface_tilt: number, surface_azimuth: number, solar_zenith: number, solar_azimuth: number, dni: number, ghi: number, dhi: number, dni_extra: number): number`. Single precision: `solar.f32.reindlSkyDiffuse` takes the same arguments and rounds each one to `f32` first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `surface_tilt` | number | degrees | surface slope | [0, 180] |
| `surface_azimuth` | number | degrees eastward from north | surface direction | [-360, 360] |
| `solar_zenith` | number | degrees from vertical | Sun position | [0, 180] |
| `solar_azimuth` | number | degrees eastward from north | Sun direction | [-360, 360] |
| `dni` | number | W/m² | direct sunlight on a surface facing the Sun | at least 0 |
| `ghi` | number | W/m² | all sunlight on a horizontal surface | at least 0 |
| `dhi` | number | W/m² | scattered sunlight on a horizontal surface | at least 0 |
| `dni_extra` | number | W/m² | direct sunlight outside the atmosphere | greater than 0 |

**Result:** Sky diffuse irradiance on the panel, in the input irradiance unit. Type: `number`.

**Errors:**

- `invalid_input`: an input breaks a rule in the Inputs table. The `input` member names the field. Give a value inside the limits.
- `no_value`: the inputs are valid, but the call cannot give a finite result (cause: a calculated result is not finite). Change the inputs.

**Example:**

```js
console.log(solar.f64.reindlSkyDiffuse(30, 180, 40, 180, 700, 600, 100, 1361));
```

```text
112.1772482473373
```

**Method:** Uses the Reindl sky-light model.

### `klucherSkyDiffuse`

**In plain words:** Estimates scattered sky light on a sloped panel with uneven sky brightness. Use it as the Klucher alternative to a uniformly bright sky.

**Call:** `solar.f64.klucherSkyDiffuse(surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, ghi, dhi)`. TypeScript signature: `klucherSkyDiffuse(surface_tilt: number, surface_azimuth: number, solar_zenith: number, solar_azimuth: number, ghi: number, dhi: number): number`. Single precision: `solar.f32.klucherSkyDiffuse` takes the same arguments and rounds each one to `f32` first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `surface_tilt` | number | degrees | surface slope | [0, 180] |
| `surface_azimuth` | number | degrees eastward from north | surface direction | [-360, 360] |
| `solar_zenith` | number | degrees from vertical | Sun position | [0, 180] |
| `solar_azimuth` | number | degrees eastward from north | Sun direction | [-360, 360] |
| `ghi` | number | W/m² | all sunlight on a horizontal surface | at least 0 |
| `dhi` | number | W/m² | scattered sunlight on a horizontal surface | at least 0 |

**Result:** Sky diffuse irradiance on the panel, in the input irradiance unit. Type: `number`.

**Errors:**

- `invalid_input`: an input breaks a rule in the Inputs table. The `input` member names the field. Give a value inside the limits.
- `no_value`: the inputs are valid, but the call cannot give a finite result (cause: a calculated result is not finite). Change the inputs.

**Example:**

```js
console.log(solar.f64.klucherSkyDiffuse(30, 180, 40, 180, 600, 100));
```

```text
118.63239742037369
```

**Method:** Uses the Klucher sky-light model.

### `kingSkyDiffuse`

**In plain words:** Estimates scattered sky light on a sloped panel with a correction based on Sun height. Use it as the King alternative to a uniformly bright sky.

**Call:** `solar.f64.kingSkyDiffuse(surface_tilt, solar_zenith, ghi, dhi)`. TypeScript signature: `kingSkyDiffuse(surface_tilt: number, solar_zenith: number, ghi: number, dhi: number): number`. Single precision: `solar.f32.kingSkyDiffuse` takes the same arguments and rounds each one to `f32` first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `surface_tilt` | number | degrees | surface slope | [0, 180] |
| `solar_zenith` | number | degrees from vertical | Sun position | [0, 180] |
| `ghi` | number | W/m² | all sunlight on a horizontal surface | at least 0 |
| `dhi` | number | W/m² | scattered sunlight on a horizontal surface | at least 0 |

**Result:** Sky diffuse irradiance on the panel, in the input irradiance unit. Type: `number`.

**Errors:**

- `invalid_input`: an input breaks a rule in the Inputs table. The `input` member names the field. Give a value inside the limits.
- `no_value`: the inputs are valid, but the call cannot give a finite result (cause: a calculated result is not finite). Change the inputs.

**Example:**

```js
console.log(solar.f64.kingSkyDiffuse(30, 40, 600, 100));
```

```text
110.98591688967603
```

**Method:** Uses the King sky-light model.

### `ashraeIam`

**In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the ASHRAE model to adjust direct light for this loss.

**Call:** `solar.f64.ashraeIam(aoi, b0)`. TypeScript signature: `ashraeIam(aoi: number, b0: number): number`. Single precision: `solar.f32.ashraeIam` takes the same arguments and rounds each one to `f32` first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `aoi` | number | degrees from the surface normal | light entry angle | [0, 180] |
| `b0` | number | dimensionless | angle-loss coefficient | at least 0 |

**Result:** IAM, dimensionless; zero at AOI at least 90 degrees. Type: `number`.

**Errors:**

- `invalid_input`: an input breaks a rule in the Inputs table. The `input` member names the field. Give a value inside the limits.
- `no_value`: the inputs are valid, but the call cannot give a finite result (cause: a calculated result is not finite). Change the inputs.

**Example:**

```js
console.log(solar.f64.ashraeIam(30, 0.05));
```

```text
0.9922649730810374
```

**Method:** Uses the ASHRAE light-entry fit based on the incidence angle cosine.

### `martinRuizIam`

**In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the Martin and Ruiz model to adjust direct light for this loss.

**Call:** `solar.f64.martinRuizIam(aoi, a_r)`. TypeScript signature: `martinRuizIam(aoi: number, a_r: number): number`. Single precision: `solar.f32.martinRuizIam` takes the same arguments and rounds each one to `f32` first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `aoi` | number | degrees from the surface normal | light entry angle | [0, 180] |
| `a_r` | number | dimensionless | angle-loss coefficient | greater than 0 |

**Result:** IAM, dimensionless; zero at AOI at least 90 degrees. Type: `number`.

**Errors:**

- `invalid_input`: an input breaks a rule in the Inputs table. The `input` member names the field. Give a value inside the limits.
- `no_value`: the inputs are valid, but the call cannot give a finite result (cause: a calculated result is not finite). Change the inputs.

**Example:**

```js
console.log(solar.f64.martinRuizIam(30, 0.16));
```

```text
0.9974657950464362
```

**Method:** Uses the Martin and Ruiz angle-loss model.

### `physicalIam`

**In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the physical glass model to adjust direct light for this loss.

**Call:** `solar.f64.physicalIam(aoi, n, extinction, thickness)`. TypeScript signature: `physicalIam(aoi: number, n: number, extinction: number, thickness: number): number`. Single precision: `solar.f32.physicalIam` takes the same arguments and rounds each one to `f32` first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `aoi` | number | degrees from the surface normal | light entry angle | [0, 180] |
| `n` | number | dimensionless | glass refractive index | at least 1 |
| `extinction` | number | 1/m | glass light absorption rate | at least 0 |
| `thickness` | number | m | glass thickness | at least 0 |

**Result:** IAM, dimensionless; zero at AOI at least 90 degrees. Type: `number`.

**Errors:**

- `invalid_input`: an input breaks a rule in the Inputs table. The `input` member names the field. Give a value inside the limits.
- `no_value`: the inputs are valid, but the call cannot give a finite result (cause: a calculated result is not finite). Change the inputs.

**Example:**

```js
console.log(solar.f64.physicalIam(30, 1.526, 4, 0.002));
```

```text
0.9978868630200604
```

**Method:** Combines Fresnel reflection at glass surfaces with Beer–Lambert absorption within the glass.

### `schlickIam`

**In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the Schlick model to adjust direct light for this loss.

**Call:** `solar.f64.schlickIam(aoi)`. TypeScript signature: `schlickIam(aoi: number): number`. Single precision: `solar.f32.schlickIam` takes the same arguments and rounds each one to `f32` first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `aoi` | number | degrees from the surface normal | light entry angle | [0, 180] |

**Result:** IAM, dimensionless; zero at AOI at least 90 degrees. Type: `number`.

**Errors:**

- `invalid_input`: an input breaks a rule in the Inputs table. The `input` member names the field. Give a value inside the limits.
- `no_value`: the inputs are valid, but the call cannot give a finite result (cause: a calculated result is not finite). Change the inputs.

**Example:**

```js
console.log(solar.f64.schlickIam(30));
```

```text
0.9999568369342299
```

**Method:** Uses the Schlick angle-loss model.

### `sapmIam`

**In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the Sandia polynomial model to adjust direct light for this loss.

**Call:** `solar.f64.sapmIam(aoi, b)`. TypeScript signature: `sapmIam(aoi: number, b: [number, number, number, number, number, number]): number`. Single precision: `solar.f32.sapmIam` takes the same arguments and rounds each one to `f32` first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `aoi` | number | degrees from the surface normal | light entry angle | [0, 180] |
| `b` | [number, number, number, number, number, number] | six coefficients, all finite | coefficient i has units degrees raised to -i | - |

**Result:** IAM, dimensionless; zero at AOI at least 90 degrees. Type: `number`.

**Errors:**

- `invalid_input`: an input breaks a rule in the Inputs table. The `input` member names the field. Give a value inside the limits.
- `no_value`: the inputs are valid, but the call cannot give a finite result (cause: a calculated result is not finite). Change the inputs.

**Example:**

```js
console.log(solar.f64.sapmIam(30, [1, -0.002438, 0.0003103, -0.00001246, 2.112e-7, -1.359e-9]));
```

```text
1.0077583
```

**Method:** Evaluates the six supplied Sandia coefficients as a polynomial in the incidence angle.

### `tableIam`

**In plain words:** Finds an angle loss factor from your own measurements. Use it when you have a table for the panel instead of model coefficients.

**Call:** `solar.f64.tableIam(aoi, angles, values)`. TypeScript signature: `tableIam(aoi: number, angles: array of numbers, values: array of numbers): number`. Single precision: `solar.f32.tableIam` takes the same arguments and rounds each one to `f32` first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `aoi` | number | degrees from the surface normal | light entry angle | [0, 180] |
| `angles` | array of numbers | degrees | at least two strictly increasing table angles in [0, 90] | - |
| `values` | array of numbers | dimensionless | one finite nonnegative loss factor per angle | - |

**Result:** IAM, dimensionless; uses the first or last value outside the table angle span, including beyond 90 degrees. Type: `number`.

**Errors:**

- `invalid_input`: an input breaks a rule in the Inputs table. The `input` member names the field. Give a value inside the limits.
- `no_value`: the inputs are valid, but the call cannot give a finite result (cause: a calculated result is not finite). Change the inputs.

**Example:**

```js
console.log(solar.f64.tableIam(30, [0, 30, 60, 90], [1, 0.98, 0.9, 0]));
```

```text
0.98
```

**Method:** Uses straight-line interpolation between adjacent table points.

### `sandiaModuleTemperature`

**In plain words:** Estimates how hot the panel back will get in sunlight. Use it to account for sunlight heating and wind cooling.

**Call:** `solar.f64.sandiaModuleTemperature(poa_global, temp_air, wind_speed, a, b)`. TypeScript signature: `sandiaModuleTemperature(poa_global: number, temp_air: number, wind_speed: number, a: number, b: number): number`. Single precision: `solar.f32.sandiaModuleTemperature` takes the same arguments and rounds each one to `f32` first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `poa_global` | number | W/m² | all sunlight on the panel | at least 0 |
| `temp_air` | number | °C | surrounding air temperature | any finite value |
| `wind_speed` | number | m/s | wind speed | at least 0 |
| `a` | number | logarithmic fit coefficient | any finite value | a + b × wind_speed is dimensionless |
| `b` | number | s/m | wind fit coefficient | any finite value |

**Result:** Temperature in °C. Type: `number`.

**Errors:**

- `invalid_input`: an input breaks a rule in the Inputs table. The `input` member names the field. Give a value inside the limits.
- `no_value`: the inputs are valid, but the call cannot give a finite result (cause: a calculated result is not finite). Change the inputs.

**Example:**

```js
console.log(solar.f64.sandiaModuleTemperature(800, 20, 1, -3.47, -0.0594));
```

```text
43.458003274000774
```

**Method:** Uses the Sandia module model.

### `sandiaCellTemperature`

**In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating and wind cooling.

**Call:** `solar.f64.sandiaCellTemperature(poa_global, temp_air, wind_speed, a, b, delta_t)`. TypeScript signature: `sandiaCellTemperature(poa_global: number, temp_air: number, wind_speed: number, a: number, b: number, delta_t: number): number`. Single precision: `solar.f32.sandiaCellTemperature` takes the same arguments and rounds each one to `f32` first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `poa_global` | number | W/m² | all sunlight on the panel | at least 0 |
| `temp_air` | number | °C | surrounding air temperature | any finite value |
| `wind_speed` | number | m/s | wind speed | at least 0 |
| `a` | number | logarithmic fit coefficient | any finite value | a + b × wind_speed is dimensionless |
| `b` | number | s/m | wind fit coefficient | any finite value |
| `delta_t` | number | °C | cell minus module temperature at 1000 W/m² | any finite value |

**Result:** Temperature in °C. Type: `number`.

**Errors:**

- `invalid_input`: an input breaks a rule in the Inputs table. The `input` member names the field. Give a value inside the limits.
- `no_value`: the inputs are valid, but the call cannot give a finite result (cause: a calculated result is not finite). Change the inputs.

**Example:**

```js
console.log(solar.f64.sandiaCellTemperature(800, 20, 1, -3.47, -0.0594, 3));
```

```text
45.85800327400077
```

**Method:** Uses the Sandia module model with the cell temperature offset.

### `faimanTemperature`

**In plain words:** Estimates how hot the panel will get in sunlight. Use it to account for sunlight heating and wind cooling.

**Call:** `solar.f64.faimanTemperature(poa_global, temp_air, wind_speed, u0, u1)`. TypeScript signature: `faimanTemperature(poa_global: number, temp_air: number, wind_speed: number, u0: number, u1: number): number`. Single precision: `solar.f32.faimanTemperature` takes the same arguments and rounds each one to `f32` first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `poa_global` | number | W/m² | all sunlight on the panel | at least 0 |
| `temp_air` | number | °C | surrounding air temperature | any finite value |
| `wind_speed` | number | m/s | wind speed | at least 0 |
| `u0` | number | W/(m²·K) | heat loss without wind | greater than 0 |
| `u1` | number | W/(m²·K) per m/s | added heat loss from wind | at least 0 |

**Result:** Temperature in °C. Type: `number`.

**Errors:**

- `invalid_input`: an input breaks a rule in the Inputs table. The `input` member names the field. Give a value inside the limits.
- `no_value`: the inputs are valid, but the call cannot give a finite result (cause: a calculated result is not finite). Change the inputs.

**Example:**

```js
console.log(solar.f64.faimanTemperature(800, 20, 1, 25, 6.84));
```

```text
45.12562814070352
```

**Method:** Uses the Faiman heat-loss model.

### `pvsystTemperature`

**In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating and wind cooling.

**Call:** `solar.f64.pvsystTemperature(poa_global, temp_air, wind_speed, u_c, u_v, module_efficiency, alpha_absorption)`. TypeScript signature: `pvsystTemperature(poa_global: number, temp_air: number, wind_speed: number, u_c: number, u_v: number, module_efficiency: number, alpha_absorption: number): number`. Single precision: `solar.f32.pvsystTemperature` takes the same arguments and rounds each one to `f32` first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `poa_global` | number | W/m² | all sunlight on the panel | at least 0 |
| `temp_air` | number | °C | surrounding air temperature | any finite value |
| `wind_speed` | number | m/s | wind speed | at least 0 |
| `u_c` | number | W/(m²·K) | heat loss without wind | greater than 0 |
| `u_v` | number | W/(m²·K) per m/s | added heat loss from wind | at least 0 |
| `module_efficiency` | number | dimensionless | fraction converted to electricity | [0, 1) |
| `alpha_absorption` | number | dimensionless | fraction of light absorbed | [0, 1] |

**Result:** Temperature in °C. Type: `number`.

**Errors:**

- `invalid_input`: an input breaks a rule in the Inputs table. The `input` member names the field. Give a value inside the limits.
- `no_value`: the inputs are valid, but the call cannot give a finite result (cause: a calculated result is not finite). Change the inputs.

**Example:**

```js
console.log(solar.f64.pvsystTemperature(800, 20, 1, 29, 0, 0.15, 0.9));
```

```text
41.103448275862064
```

**Method:** Uses the PVsyst heat balance.

### `rossTemperature`

**In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating with a panel temperature rating.

**Call:** `solar.f64.rossTemperature(poa_global, temp_air, noct)`. TypeScript signature: `rossTemperature(poa_global: number, temp_air: number, noct: number): number`. Single precision: `solar.f32.rossTemperature` takes the same arguments and rounds each one to `f32` first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `poa_global` | number | W/m² | all sunlight on the panel | at least 0 |
| `temp_air` | number | °C | surrounding air temperature | any finite value |
| `noct` | number | °C | nominal operating cell temperature | greater than 20, with a finite difference from 20 |

**Result:** Temperature in °C. Type: `number`.

**Errors:**

- `invalid_input`: an input breaks a rule in the Inputs table. The `input` member names the field. Give a value inside the limits.
- `no_value`: the inputs are valid, but the call cannot give a finite result (cause: a calculated result is not finite). Change the inputs.

**Example:**

```js
console.log(solar.f64.rossTemperature(800, 20, 45));
```

```text
45
```

**Method:** Uses the Ross NOCT model.

### `noctSimpleTemperature`

**In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating with a panel temperature rating.

**Call:** `solar.f64.noctSimpleTemperature(poa_global, temp_air, noct, module_efficiency, transmittance_absorptance)`. TypeScript signature: `noctSimpleTemperature(poa_global: number, temp_air: number, noct: number, module_efficiency: number, transmittance_absorptance: number): number`. Single precision: `solar.f32.noctSimpleTemperature` takes the same arguments and rounds each one to `f32` first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `poa_global` | number | W/m² | all sunlight on the panel | at least 0 |
| `temp_air` | number | °C | surrounding air temperature | any finite value |
| `noct` | number | °C | nominal operating cell temperature | greater than 20, with a finite difference from 20 |
| `module_efficiency` | number | dimensionless | fraction converted to electricity | [0, 1) |
| `transmittance_absorptance` | number | dimensionless | combined glass transmission and cell absorption | [T::MIN_POSITIVE, 1] |

**Result:** Temperature in °C. Type: `number`.

**Errors:**

- `invalid_input`: an input breaks a rule in the Inputs table. The `input` member names the field. Give a value inside the limits.
- `no_value`: the inputs are valid, but the call cannot give a finite result (cause: a calculated result is not finite). Change the inputs.

**Example:**

```js
console.log(solar.f64.noctSimpleTemperature(800, 20, 45, 0.15, 0.9));
```

```text
40.833333333333336
```

**Method:** Uses the simple NOCT heat balance.

### `genericLinearTemperature`

**In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating and wind cooling.

**Call:** `solar.f64.genericLinearTemperature(poa_global, temp_air, wind_speed, u_const, du_wind, module_efficiency, absorptance)`. TypeScript signature: `genericLinearTemperature(poa_global: number, temp_air: number, wind_speed: number, u_const: number, du_wind: number, module_efficiency: number, absorptance: number): number`. Single precision: `solar.f32.genericLinearTemperature` takes the same arguments and rounds each one to `f32` first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `poa_global` | number | W/m² | all sunlight on the panel | at least 0 |
| `temp_air` | number | °C | surrounding air temperature | any finite value |
| `wind_speed` | number | m/s | wind speed | at least 0 |
| `u_const` | number | W/(m²·K) | heat loss without wind | greater than 0 |
| `du_wind` | number | W/(m²·K) per m/s | added heat loss from wind | at least 0 |
| `module_efficiency` | number | dimensionless | fraction converted to electricity | [0, 1) |
| `absorptance` | number | dimensionless | fraction absorbed | [T::MIN_POSITIVE, 1] |

**Result:** Temperature in °C. Type: `number`.

**Errors:**

- `invalid_input`: an input breaks a rule in the Inputs table. The `input` member names the field. Give a value inside the limits.
- `no_value`: the inputs are valid, but the call cannot give a finite result (cause: a calculated result is not finite). Change the inputs.

**Example:**

```js
console.log(solar.f64.genericLinearTemperature(800, 20, 1, 25, 6.84, 0.15, 0.9));
```

```text
38.84422110552764
```

**Method:** Uses the linear absorbed-power heat balance.

### `desotoParameters`

**In plain words:** Calculates the five circuit values of a solar module at the sunlight and cell temperature you give.

**Call:** `solar.f64.desotoParameters(s, t_cell, alpha_sc, a_ref, il_ref, i0_ref, rsh_ref, rs, eg_ref, deg_dt)`. TypeScript signature: `desotoParameters(s: number, t_cell: number, alpha_sc: number, a_ref: number, il_ref: number, i0_ref: number, rsh_ref: number, rs: number, eg_ref: number, deg_dt: number): DesotoParameters`. Single precision: `solar.f32.desotoParameters` takes the same arguments. It has no measured form.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `s` | number | W/m² | effective irradiance | at least 0 |
| `t_cell` | number | °C | cell temperature | above -273.15 |
| `alpha_sc` | number | A/K | short-circuit current temperature coefficient | any finite value |
| `a_ref` | number | V | ideality factor at 25 °C | greater than 0 |
| `il_ref` | number | A | photocurrent at 1000 W/m² and 25 °C | at least 0 |
| `i0_ref` | number | A | saturation current at reference | greater than 0 |
| `rsh_ref` | number | ohm | shunt resistance at reference | greater than 0, infinite allowed |
| `rs` | number | ohm | series resistance | at least 0 |
| `eg_ref` | number | eV | band gap at 25 °C | greater than 0 |
| `deg_dt` | number | 1/K | band gap temperature coefficient | any finite value |

**Result:** An object with il (A), i0 (A), a (V), rs (ohm) and rsh (ohm; infinite at zero irradiance). Type: `DesotoParameters`.

**Errors:**

- `invalid_input`: an input breaks a rule in the Inputs table. The `input` member names the field. Give a value inside the limits.
- `no_value`: the inputs are valid, but the call cannot give a finite result. Change the inputs.

**Example:**

```js
const p = solar.f64.desotoParameters(1000, 25, 0.003, 1.8, 6, 1e-10, 300, 0.3, 1.121, -0.0002677);
console.log(p.il, p.i0, p.a, p.rs, p.rsh);
```

```text
6 1e-10 1.8 0.3 300
```

**Method:** Uses the single-diode model and the De Soto equations.

### `currentAtVoltage`

**In plain words:** Calculates the current a solar module gives at a terminal voltage.

**Call:** `solar.f64.currentAtVoltage(v, il, i0, a, rs, rsh)`. TypeScript signature: `currentAtVoltage(v: number, il: number, i0: number, a: number, rs: number, rsh: number): number`. Single precision: `solar.f32.currentAtVoltage` takes the same arguments. It has no measured form.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `v` | number | V | terminal voltage | at least 0 |
| `il` | number | A | photocurrent | at least 0 |
| `i0` | number | A | diode saturation current | greater than 0 |
| `a` | number | V | modified ideality factor | greater than 0 |
| `rs` | number | ohm | series resistance | at least 0 |
| `rsh` | number | ohm | shunt resistance | greater than 0, infinite allowed |

**Result:** the current in A. Type: `number`.

**Errors:**

- `invalid_input`: an input breaks a rule in the Inputs table. The `input` member names the field. Give a value inside the limits.
- `no_value`: the inputs are valid, but the call cannot give a finite result. Change the inputs.

**Example:**

```js
console.log(solar.f64.currentAtVoltage(30, 6, 1e-10, 1.8, 0.3, 300));
```

```text
5.889491625233302
```

**Method:** Uses the single-diode model and the De Soto equations.

### `voltageAtCurrent`

**In plain words:** Calculates the voltage a solar module gives at a current.

**Call:** `solar.f64.voltageAtCurrent(i, il, i0, a, rs, rsh)`. TypeScript signature: `voltageAtCurrent(i: number, il: number, i0: number, a: number, rs: number, rsh: number): number`. Single precision: `solar.f32.voltageAtCurrent` takes the same arguments. It has no measured form.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `i` | number | A | current | between 0 and `il` |
| `il` | number | A | photocurrent | at least 0 |
| `i0` | number | A | diode saturation current | greater than 0 |
| `a` | number | V | modified ideality factor | greater than 0 |
| `rs` | number | ohm | series resistance | at least 0 |
| `rsh` | number | ohm | shunt resistance | greater than 0, infinite allowed |

**Result:** the voltage in V. Type: `number`.

**Errors:**

- `invalid_input`: an input breaks a rule in the Inputs table. The `input` member names the field. Give a value inside the limits.
- `no_value`: the inputs are valid, but the call cannot give a finite result. Change the inputs.

**Example:**

```js
console.log(solar.f64.voltageAtCurrent(3, 6, 1e-10, 1.8, 0.3, 300));
```

```text
42.43520728268734
```

**Method:** Uses the single-diode model and the De Soto equations.

### `openCircuitVoltage`

**In plain words:** Calculates the voltage of a solar module with no current.

**Call:** `solar.f64.openCircuitVoltage(il, i0, a, rs, rsh)`. TypeScript signature: `openCircuitVoltage(il: number, i0: number, a: number, rs: number, rsh: number): number`. Single precision: `solar.f32.openCircuitVoltage` takes the same arguments. It has no measured form.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `il` | number | A | photocurrent | at least 0 |
| `i0` | number | A | diode saturation current | greater than 0 |
| `a` | number | V | modified ideality factor | greater than 0 |
| `rs` | number | ohm | series resistance | at least 0 |
| `rsh` | number | ohm | shunt resistance | greater than 0, infinite allowed |

**Result:** the voltage in V. Type: `number`.

**Errors:**

- `invalid_input`: an input breaks a rule in the Inputs table. The `input` member names the field. Give a value inside the limits.
- `no_value`: the inputs are valid, but the call cannot give a finite result. Change the inputs.

**Example:**

```js
console.log(solar.f64.openCircuitVoltage(6, 1e-10, 1.8, 0.3, 300));
```

```text
44.62650969039116
```

**Method:** Uses the single-diode model and the De Soto equations.

### `shortCircuitCurrent`

**In plain words:** Calculates the current of a solar module with no voltage.

**Call:** `solar.f64.shortCircuitCurrent(il, i0, a, rs, rsh)`. TypeScript signature: `shortCircuitCurrent(il: number, i0: number, a: number, rs: number, rsh: number): number`. Single precision: `solar.f32.shortCircuitCurrent` takes the same arguments. It has no measured form.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `il` | number | A | photocurrent | at least 0 |
| `i0` | number | A | diode saturation current | greater than 0 |
| `a` | number | V | modified ideality factor | greater than 0 |
| `rs` | number | ohm | series resistance | at least 0 |
| `rsh` | number | ohm | shunt resistance | greater than 0, infinite allowed |

**Result:** the current in A. Type: `number`.

**Errors:**

- `invalid_input`: an input breaks a rule in the Inputs table. The `input` member names the field. Give a value inside the limits.
- `no_value`: the inputs are valid, but the call cannot give a finite result. Change the inputs.

**Example:**

```js
console.log(solar.f64.shortCircuitCurrent(6, 1e-10, 1.8, 0.3, 300));
```

```text
5.994005993834608
```

**Method:** Uses the single-diode model and the De Soto equations.

### `maxPowerPoint`

**In plain words:** Finds the voltage and current where a solar module gives the most power.

**Call:** `solar.f64.maxPowerPoint(il, i0, a, rs, rsh)`. TypeScript signature: `maxPowerPoint(il: number, i0: number, a: number, rs: number, rsh: number): MaxPowerPoint`. Single precision: `solar.f32.maxPowerPoint` takes the same arguments. It has no measured form.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `il` | number | A | photocurrent | at least 0 |
| `i0` | number | A | diode saturation current | greater than 0 |
| `a` | number | V | modified ideality factor | greater than 0 |
| `rs` | number | ohm | series resistance | at least 0 |
| `rsh` | number | ohm | shunt resistance | greater than 0, infinite allowed |

**Result:** An object with v_mp (V), i_mp (A), p_mp (W), i_sc (A), v_oc (V) and fill_factor (no unit; 0 when i_sc times v_oc is 0). Type: `MaxPowerPoint`.

**Errors:**

- `invalid_input`: an input breaks a rule in the Inputs table. The `input` member names the field. Give a value inside the limits.
- `no_value`: the inputs are valid, but the call cannot give a finite result. Change the inputs.

**Example:**

```js
const m = solar.f64.maxPowerPoint(6, 1e-10, 1.8, 0.3, 300);
console.log(m.v_mp, m.p_mp, m.fill_factor);
```

```text
37.44784158265114 209.48601848704465 0.7831499930062066
```

**Method:** Uses the single-diode model and the De Soto equations.

### `panelEnergyDay`

**In plain words:** Gives the clear-sky energy that one panel receives in one day, in one record. Use it when you want the answer for a whole task and not the small functions one by one.

**Call:** `solar.f64.panelEnergyDay(input)`. TypeScript signature: `panelEnergyDay(input: PanelEnergyDayInput): PanelEnergyDay`. Single precision: `solar.f32.panelEnergyDay` takes the same argument and rounds the inputs to single precision. It has no measured form: to see the effect of the least known input, call two times, with `linke_turbidity` plus and minus its standard deviation.

**Inputs:** one object with these names.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `year`, `month`, `day` | number | no unit | a real calendar date | year in -2000 to 6000, month 1 to 12 |
| `utc_offset_hours` | number | hours | local time minus UTC | -14 to 14 |
| `site` | object | see `solarPosition` | latitude, longitude, elevation, pressure, temperature, atmospheric_refraction | as for `solarPosition` |
| `panel` | object | degrees, m2, fraction | `tilt` 0 to 180, `azimuth` 0 to 360, `area_m2` greater than 0, `efficiency` greater than 0 and at most 1 | see the unit |
| `sky` | object | see the field | `linke_turbidity` at least 1, `albedo` 0 to 1, `solar_constant` (W/m2) greater than 0, `delta_t` (s) | see the field |
| `steps` | number | no unit | steps in the day | 24 to 86400 (1440 is one minute) |

**Result:** An object with beam, sky_diffuse, ground_reflected, plane_energy and horizontal_energy (Wh/m2), peak_irradiance (W/m2), peak_hour (local hour 0 to 24, or `null` when no step has sun), sun_hours (h) and output_kwh (kWh). Type: `PanelEnergyDay`.

**Errors:**

- `invalid_input`: an input breaks a rule in the Inputs table. The `input` member names the field (for example `steps`, `month` or `linke_turbidity`). Give a value inside the limits.
- `bad_call`: an input is missing or is not a number.

**Example:**

```js
const site = {latitude: 48, longitude: 11, elevation: 500, pressure: 954.6, temperature: 12, atmospheric_refraction: 0.5667};
const day = solar.f64.panelEnergyDay({
  year: 2026, month: 6, day: 21, utc_offset_hours: 1, site,
  panel: {tilt: 30, azimuth: 180, area_m2: 10, efficiency: 0.2},
  sky: {linke_turbidity: 3, albedo: 0.2, solar_constant: 1361, delta_t: 69.2}, steps: 1440,
});
console.log(day.plane_energy.toFixed(1), day.output_kwh.toFixed(2));
```

```text
8262.2 16.52
```

**Method:** For each step of the day it calls the plain functions of this package (`solarPosition`, `relativeAirMass`, `absoluteAirMass`, `ineichenPerez`, `beamComponent`, `hayDaviesSkyDiffuse`, `groundDiffuse`) and adds the irradiances over the day. Clear sky only: no clouds, no temperature, wiring or inverter loss. The method page is `docs/methods/whole_task.md`.

### Bulk calls

Use `module.bulk(name, inputs)` for a table with many rows: one call into the WebAssembly module
runs the function on the whole column. `inputs` is one `Float64Array` for each input; an array of
length 1 is used for every row. It returns `{values, status}`. A bad row has `NaN` in `values` and a
code that is not 0 in `status`. Each row is the plain function of the same name, so its sources are those
of that function. The [guide to bulk data](https://github.com/ricemath/ricemath-solar/blob/main/docs/guide/bulk-data.md) has the rules for every language.

Example call: `module.bulk("ross_temperature", [Float64Array.of(800, -1, 400), [20], [45]])`.

For statistics of the results, give an options object as the third argument:
`module.bulk(name, inputs, {summary, limits, histogram, groups, groupIds, firstRow})`. The result has a
field `stats` with the named fields `summary`, `limits`, `histogram` and `groups`. The WebAssembly module
calculates them in the same pass. `module.mergeStats(first, second)` joins the statistics of two parts, and
`module.freeStats(stats)` frees the module memory of a result. A call with no options object is as before.
The statistics describe the results of the formula, not the uncertainty of the inputs. Example:
`module.bulk("ross_temperature", [ghi, [20], [45]], {summary: true, limits: [40]}).stats.summary.mean`.

## Errors

A failed call throws `SolarError`. It extends `Error`. It has these members:

- `status`: the full encoded C status.
- `code`: the status name, for example `invalid_input` or `bad_call`.
- `input`: the name of the input field that failed.
- `reason`: the text of the reason.

The low byte of `status` is the kind. The exported `STATUS` object lists the kinds:

| Name | Value | When |
| --- | --- | --- |
| `OK` | 0 | The call worked. |
| `INVALID_INPUT` | 1 | An input is outside its limits. Correct the input named in `input`. |
| `NO_VALUE` | 2 | The inputs are valid, but no finite result exists. Change the inputs. |
| `NULL_POINTER` | 3 | A null reference reached the module. Report it as a fault. |
| `PANIC` | 4 | The module stopped on an internal error. Report it as a fault. |
| `UNKNOWN_ERROR` | 5 | The kind is not known. Report it as a fault. |
| `BAD_CALL` | 100 | The argument count is wrong, or the function name is not known. Correct the call. |

A panic in the module traps as a `WebAssembly.RuntimeError`. The module cannot run after it.

## Number types

- All arguments and results are JavaScript numbers (`f64`, a 64-bit float). A boolean argument is allowed for `backtrack`.
- Arrays (`angles`, `values`, `b`) are arrays of numbers.
- A struct result is a frozen object with the Rust field names, for example `Components` with `ghi`, `dni` and `dhi`. The types `Site`, `Geocentric`, `Topocentric`, `Components` and `SunTimes` are in `solar.d.ts`.
- `solar.f32` rounds each argument to `f32`, and calls the same code.
- Angles are in degrees unless a table says other units. Use one module instance for each thread.
- A call accepts at most 16,777,216 argument values.

### Numbers with an uncertainty

This section is optional. The calls above do not change and need nothing more. See the [guide on numbers with an uncertainty](https://github.com/ricemath/ricemath-solar/blob/main/docs/guide/numbers-with-an-uncertainty.md).

## Accuracy

The team compared the `f64` results of the WebAssembly module with the results of the native Rust code on the recorded test rows. The replay in the repository checks 11,101 rows. The largest difference is zero: the results have the same bits.

The model formulas and their limits are the same as in the Rust crate. The Example blocks on this page are run by a test, and the printed values come from that run.

## Release notes

Newest first. The full list is in the [CHANGELOG](https://github.com/ricemath/ricemath-solar/blob/main/CHANGELOG.md).

### Unreleased

- More functions calculate sunrise and sunset, simple Sun directions, daily sunlight energy, tracker movement and shade between panel rows.
- More models split sunlight into direct and scattered parts. Helpers combine measured parts or calculate a missing part.
- More models estimate scattered light on sloped panels, light entry losses and cell temperature.

### JavaScript 0.1.1, 2026-12-10

- Install `@ricemath/solar` from npm to use the solar models in JavaScript or TypeScript.
- The package includes WebAssembly calculations and TypeScript declarations.

## Measured inputs

Use a measured call when an input has a standard deviation. The call keeps the name and the argument order of the plain call. Each real input is a number or a record `{value, stdDev}`.

```js
const plain = solar.f64.sandiaModuleTemperature(800, 25, 2, -3.56, -0.075);
// 44.582018617322134
const measured = solar.f64.sandiaModuleTemperature(
  {value: 800, stdDev: 8.05}, {value: 25, stdDev: 0.55}, 2, -3.56, -0.075);
console.log(measured.value, measured.stdDev, measured.gradient);
```

- A plain call does not change: same signature, same errors, same result bits.
- The result has `value`, `stdDev`, `gradient` (one partial derivative for each real input, in order) and `warnings`.
- A function with several outputs gives one such object for each output.
- The inputs are independent. To use correlated inputs, take `gradient` and calculate the variance as `g^T C g` with your own covariance matrix `C`.
- `{value, stdDev: 0}` is an exact input. A negative, infinite or NaN `stdDev` throws a `SolarError` for `std_dev`.
- An input that is near a limit gives `{kind: "near_limit", input}` in `warnings` and a `console.warn` line.
- A result near a seam is `null` with a reason in `unavailable`. If no output remains, the call throws.
- A RiceMath `Uncertain` object is refused: its correlation with other inputs would be lost.

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-solar/issues).

## Technical notes

- The wrapper computes nothing. Every number comes from the packaged `.wasm` file.
- The wrapper and the module follow the layers in the [WebAssembly guide](https://github.com/ricemath/ricemath-solar/blob/main/docs/wasm.md).
- The build checks of the repository compare the `f64` results with the native results on 11,101 fixture rows.
- `solar.d.ts` holds the types. `solar.js` holds the loader and `SolarError`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-solar/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-solar/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
