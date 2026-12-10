# @ricemath/solar

This package calculates the position of the sun, clear-sky irradiance, irradiance on a tilted surface,
the incidence angle modifier, tracker angles and PV module temperature. It is the Rust crate
`ricemath-solar`, compiled to one WebAssembly module with a small ES module wrapper. The wrapper
computes nothing. Every number comes from the packaged `.wasm` file.

## Install

```sh
npm install @ricemath/solar
```

Use Node 22 or later. The package is an ES module only. It has no dependencies.

## Example (Node)

```js
import {load} from "@ricemath/solar";

const solar = await load();
console.log(solar.f64.julianDay(2000, 1, 1.5)); // 2451545
console.log(solar.f64.relativeAirMass(30)); // 1.1539922333636758
console.log(solar.f64.haurwitzGhi(30)); // 888.2713352911506
```

## Example (browser)

`load()` with no argument finds `solar.wasm` next to `solar.js`. It uses `fetch` in a browser.

A bundler can move the `.wasm` file. Then load the bytes yourself and pass them to `load`:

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

## Functions

`load` returns `version`, `exports`, `functionNames`, `f64` and `f32`. Both `f64` and `f32` have the
same functions. The `f32` object rounds each argument to `f32`.

| Function or group | Use |
| --- | --- |
| `julianDay`, `unixToJulianDay` | Convert a date or a Unix time to a Julian day. |
| `spaGeocentric`, `spaTopocentric`, `solarPosition` | Solar position algorithm (SPA). |
| `sunRiseTransitSet` | Sunrise, transit and sunset. |
| `hourAngle`, `analyticSunPosition`, `sunsetHourAngle` | Analytic sun geometry. |
| `relativeAirMass`, `absoluteAirMass` | Air mass. |
| `extraterrestrialIrradiance`, `dailyExtraterrestrialHorizontal` | Irradiance outside the atmosphere. |
| `haurwitzGhi`, `ineichenPerez` | Clear-sky irradiance. |
| `clearnessIndex`, `clearskyIndex` | Clearness indices. |
| `erbs`, `erbsDiffuseFraction`, `boland`, `bolandDiffuseFraction`, `orgillHollands`, `orgillHollandsDiffuseFraction` | Split global irradiance into direct and diffuse parts. |
| `closureDni`, `closureGhi`, `closureDhi` | Solve the closure equation for one component. |
| `cosAngleOfIncidence`, `beamComponent` | Incidence angle and beam irradiance on a surface. |
| `isotropicSkyDiffuse`, `hayDaviesSkyDiffuse`, `reindlSkyDiffuse`, `klucherSkyDiffuse`, `kingSkyDiffuse`, `groundDiffuse` | Diffuse irradiance on a tilted surface. |
| `ashraeIam`, `martinRuizIam`, `physicalIam`, `schlickIam`, `sapmIam`, `tableIam` | Incidence angle modifier. |
| `sandiaModuleTemperature`, `sandiaCellTemperature`, `faimanTemperature`, `pvsystTemperature`, `rossTemperature`, `noctSimpleTemperature`, `genericLinearTemperature` | PV module and cell temperature. |
| `trackerIdealRotation`, `trackerRotation`, `trackerSurface` | Single-axis tracker. |
| `profileAngle`, `maskingAngle`, `rowShadedFraction`, `maskedSkyViewFactor` | Row shading and sky view. |
| `call(name, args)` | Call a module function by its name with a flat list of numbers. |

The types are in `solar.d.ts`: `Site`, `Geocentric`, `Topocentric`, `Components` and `SunTimes`.

## Errors

A failed call throws `SolarError`. It extends `Error` and has these members:

- `status`: the full encoded C status.
- `code`: the status name, for example `invalid_input` or `bad_call`.
- `input`: the name of the input field that failed.
- `reason`: the text of the reason.

The low byte of `status` is the kind. The exported `STATUS` object lists the kinds: `OK` 0,
`INVALID_INPUT` 1, `NO_VALUE` 2, `NULL_POINTER` 3, `PANIC` 4, `UNKNOWN_ERROR` 5 and `BAD_CALL` 100.
A wrong argument count or an unknown function name gives `BAD_CALL`. A panic in the module traps as a
`WebAssembly.RuntimeError`.

## Numbers and accuracy

All arguments and results are JavaScript numbers (`f64`). Angles, units and argument order follow the
table in the documentation. A struct result is a frozen object with the Rust field names. Use one module
instance for each thread.

The `f64` results have the same bits as the native Rust results on the recorded fixture rows. The
replay in the repository checks 11,101 rows. A call accepts at most 16,777,216 argument values.

## Documentation

Read the full documentation at https://github.com/ricemath/ricemath-solar/blob/HEAD/docs/wasm.md

## Licence

MIT OR Apache-2.0, at your option. See `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
