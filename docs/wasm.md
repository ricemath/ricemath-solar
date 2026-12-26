# WebAssembly module and JavaScript wrapper

The workspace member `wasm/` (crate `ricemath-solar-wasm`, not published) builds a WebAssembly
module with a plain C ABI: no wasm-bindgen and no import. It uses the code and detail record of
the C library `capi/`. All argument and result values are `f64`; the `f32` call rounds each
argument to `f32` and widens each result.

## Status

| Part | Content | State |
| --- | --- | --- |
| 1 | Crate, call exports, calls of 31 functions (cell temperature, clear sky, decomposition, geometry) | done |
| 2 | The other calls | done |
| 3 | JavaScript wrapper | done |
| 4 | Gate step with the types check and the fixture replay | done |
| 5 | This document in full and the example | done |
| 6 | Single-diode functions 57 to 62 (`desotoParameters`, `currentAtVoltage`, `voltageAtCurrent`, `openCircuitVoltage`, `shortCircuitCurrent`, `maxPowerPoint`); the replay test `wasm/tests/single_diode.mjs` reads `tests/data/single_diode.tsv` and `single_diode_f32.tsv`. They have no measured form. | done |

## Tests and proof of equal bits

`tools/gate.sh` builds the release module as `target/wasm/solar.wasm`, checks its
declarations with `wasm/tests/check-types.mjs`, and runs `wasm/tests/replay.mjs`
under Node. The step prints `SKIPPED:` if Node or `wasm32-unknown-unknown` is absent.
The scripts use only the Node standard library and finish in less than one minute.

`wasm/examples/fixture_results.rs` includes all 19 fixture files from
`tests/fixtures/` and `tests/data/`. It checks each row's expected success or error
before writing the native result. It preserves the argument conversions of the Rust
fixture tests, including calendar variants and the topocentric input struct.
The current replay covers 11,101 rows: 6,121 f64 and 4,980 f32, with 9,894
successful calls and 1,207 expected errors.
Each tab-separated record is `R`, precision, function number, case identifier,
arguments, results, status, and detail field (`-` when empty). Numeric lists use
comma-separated, 16-digit hexadecimal f64 bit patterns; an empty list is `-`.
The final line is `END <count>`. This format can also serve other language replays.

The replay rejects imports, missing function coverage, a missing or wrong `END`,
and different result bits, status codes or error fields. It compares NaNs by their
bits, prints at most 20 differences, and checks named scalar, record and tuple
members against `call`. The types check compares JavaScript value exports with
runtime exports and declarations, compares `Functions` with both precision
objects, and verifies that the package is publishable and has no dependencies.

Run these checks independently after building the module:

```sh
cargo run --offline --locked -j 2 --quiet -p ricemath-solar-wasm --example fixture_results > target/wasm/fixture_results.tsv
node wasm/tests/check-types.mjs target/wasm/solar.wasm
node wasm/tests/replay.mjs target/wasm/solar.wasm target/wasm/fixture_results.tsv
```

## Module ABI

An address is a 32-bit number in the module memory.

| Export | Meaning |
| --- | --- |
| `rm_solar_wasm_args(count) -> u32` | Set the argument list to `count` `f64` values; gives the address of the first (0 above 16777216). |
| `rm_solar_wasm_call(function) -> i32` | Call function number `function` with the list as `f64`; gives the status. |
| `rm_solar_wasm_call_f32(function) -> i32` | The same, each argument rounded to `f32`. |
| `rm_solar_wasm_result_ptr() -> u32`, `rm_solar_wasm_result_len() -> u32` | Address and count of the `f64` result values. |
| `rm_solar_wasm_error_ptr() -> u32` | Address of the detail record of the last call. |
| `rm_solar_wasm_function_count() -> u32`, `rm_solar_wasm_function_name(function) -> u32` | Number of functions; address of a NUL-terminated name (0 if unknown). |
| `rm_solar_wasm_status_name(status) -> u32` | Address of the NUL-terminated name of a status. |
| `rm_solar_wasm_version() -> u32` | Address of the NUL-terminated core version. |

Call order: `args`, write the values at the returned address (call `args` again after any other
call that can grow memory, and read the address again), `call` or `call_f32`, check the status,
then read the results or the record. A result struct gives its fields in field order.

Record layout: the C `RmSolarErrorDetail` of `docs/c-api.md` (`code`, `set`, `expected`,
`found`, `index`, `expected_value`, `found_value`, `field`, `reason`), as `repr(C)` on
`wasm32`.

Status: 0 is success. A core error gives its C code (kind in the low 8 bits: 1 `invalid_input`,
2 `no_value`; the position of the named input plus 1, times 256, above). 100 (`bad_call`) is a
wrong argument count, an unknown function number, or more than 16777216 values; the result list is then empty.

### Function numbers

Numbers 0 to 24 are the C exports in the order of `capi/src/lib.rs`; 25 to 53 are the core
functions with no C export (owner decision 2026-12-03). All numbers below are callable.

| No. | Function | Call | Arguments (in order) | Results |
| --- | --- | --- | --- | --- |
| 0 | `julian_day` | yes | year, month, day | 1 |
| 1 | `unix_to_julian_day` | yes | seconds | 1 |
| 2 | `spa_geocentric` | yes | jd, delta_t | Geocentric (11 fields) |
| 3 | `spa_topocentric` | yes | Geocentric (11 fields), Site (6 fields) | Topocentric (7 fields) |
| 4 | `solar_position` | yes | jd, delta_t, Site (6 fields) | Topocentric (7 fields) |
| 5 | `cos_angle_of_incidence` | yes | surface_tilt, surface_azimuth, solar_zenith, solar_azimuth | 1 |
| 6 | `relative_air_mass` | yes | zenith | 1 |
| 7 | `absolute_air_mass` | yes | relative_air_mass, pressure | 1 |
| 8 | `extraterrestrial_irradiance` | yes | day_of_year, solar_constant | 1 |
| 9 | `haurwitz_ghi` | yes | zenith | 1 |
| 10 | `ineichen_perez` | yes | zenith, air_mass, linke_turbidity, altitude, dni_extra | ghi, dni, dhi |
| 11 | `clearness_index` | yes | ghi, zenith, dni_extra | 1 |
| 12 | `erbs_diffuse_fraction` | yes | clearness_index | 1 |
| 13 | `erbs` | yes | ghi, zenith, dni_extra | ghi, dni, dhi |
| 14 | `isotropic_sky_diffuse` | yes | surface_tilt, dhi | 1 |
| 15 | `ground_diffuse` | yes | surface_tilt, ghi, albedo | 1 |
| 16 | `beam_component` | yes | surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni | 1 |
| 17 | `hay_davies_sky_diffuse` | yes | surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni, dhi, dni_extra | 1 |
| 18 | `ashrae_iam` | yes | aoi, b0 | 1 |
| 19 | `martin_ruiz_iam` | yes | aoi, a_r | 1 |
| 20 | `physical_iam` | yes | aoi, n, extinction, thickness | 1 |
| 21 | `sandia_module_temperature` | yes | poa_global, temp_air, wind_speed, a, b | 1 |
| 22 | `sandia_cell_temperature` | yes | poa_global, temp_air, wind_speed, a, b, delta_t | 1 |
| 23 | `faiman_temperature` | yes | poa_global, temp_air, wind_speed, u0, u1 | 1 |
| 24 | `pvsyst_temperature` | yes | poa_global, temp_air, wind_speed, u_c, u_v, module_efficiency, alpha_absorption | 1 |
| 25 | `ross_temperature` | yes | poa_global, temp_air, noct | 1 |
| 26 | `noct_simple_temperature` | yes | poa_global, temp_air, noct, module_efficiency, transmittance_absorptance | 1 |
| 27 | `generic_linear_temperature` | yes | poa_global, temp_air, wind_speed, u_const, du_wind, module_efficiency, absorptance | 1 |
| 28 | `boland_diffuse_fraction` | yes | clearness_index, a, b | 1 |
| 29 | `boland` | yes | ghi, zenith, dni_extra, a, b | ghi, dni, dhi |
| 30 | `orgill_hollands_diffuse_fraction` | yes | clearness_index | 1 |
| 31 | `orgill_hollands` | yes | ghi, zenith, dni_extra | ghi, dni, dhi |
| 32 | `closure_dni` | yes | ghi, dhi, zenith | 1 |
| 33 | `closure_ghi` | yes | dni, dhi, zenith | 1 |
| 34 | `closure_dhi` | yes | ghi, dni, zenith | 1 |
| 35 | `clearsky_index` | yes | ghi, clearsky_ghi, max_index | 1 |
| 36 | `tracker_ideal_rotation` | yes | solar_zenith, solar_azimuth, axis_tilt, axis_azimuth | 1 |
| 37 | `tracker_rotation` | yes | solar_zenith, solar_azimuth, axis_tilt, axis_azimuth, max_angle, gcr, backtrack (0 is false) | 1 |
| 38 | `tracker_surface` | yes | rotation, axis_tilt, axis_azimuth | 2 (the core tuple, in order) |
| 39 | `profile_angle` | yes | solar_zenith, solar_azimuth, surface_azimuth | 1 |
| 40 | `masking_angle` | yes | surface_tilt, gcr, slant_height | 1 |
| 41 | `row_shaded_fraction` | yes | profile_angle, surface_tilt, gcr | 1 |
| 42 | `masked_sky_view_factor` | yes | surface_tilt, masking_angle | 1 |
| 43 | `schlick_iam` | yes | aoi | 1 |
| 44 | `sapm_iam` | yes | aoi, b (6 coefficients) | 1 |
| 45 | `table_iam` | yes | aoi, angles (N), values (N) | 1 |
| 54 | `delta_t` | yes | year | 1 |
| 46 | `sun_rise_transit_set` | yes | jd_0h_ut, delta_t, Site (6 fields) | transit, sunrise, sunset |
| 47 | `hour_angle` | yes | hours_ut, longitude, equation_of_time | 1 |
| 48 | `analytic_sun_position` | yes | latitude, declination, hour_angle | zenith, azimuth |
| 49 | `sunset_hour_angle` | yes | latitude, declination | 1 |
| 50 | `daily_extraterrestrial_horizontal` | yes | latitude, declination, dni_extra | 1 |
| 51 | `reindl_sky_diffuse` | yes | surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni, ghi, dhi, dni_extra | 1 |
| 52 | `klucher_sky_diffuse` | yes | surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, ghi, dhi | 1 |
| 53 | `king_sky_diffuse` | yes | surface_tilt, solar_zenith, ghi, dhi | 1 |
| 55 | `perez_sky_diffuse` | yes | surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni, dhi, dni_extra, airmass_absolute | 1 |
| 56 | `perez_components` | yes | surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni, dhi, dni_extra, airmass_absolute | isotropic, circumsolar, horizon |
| 57 | `desoto_parameters` | yes | s, t_cell, alpha_sc, a_ref, il_ref, i0_ref, rsh_ref, rs, eg_ref, deg_dt | il, i0, a, rs, rsh |
| 58 | `current_at_voltage` | yes | v, il, i0, a, rs, rsh | 1 |
| 59 | `voltage_at_current` | yes | i, il, i0, a, rs, rsh | 1 |
| 60 | `open_circuit_voltage` | yes | il, i0, a, rs, rsh | 1 |
| 61 | `short_circuit_current` | yes | il, i0, a, rs, rsh | 1 |
| 62 | `max_power_point` | yes | il, i0, a, rs, rsh | v_mp, i_mp, p_mp, i_sc, v_oc, fill_factor |

Struct arguments follow core field order. `Site`: latitude, longitude, elevation, pressure, temperature, atmospheric_refraction.
`Geocentric`: heliocentric_longitude, heliocentric_latitude, radius_vector, nutation_longitude, nutation_obliquity, true_obliquity, apparent_longitude, apparent_sidereal_time, right_ascension, declination, equation_of_time.
`Topocentric`: hour_angle, right_ascension, declination, elevation_uncorrected, elevation, zenith, azimuth.
Time and SPA use the f64 core through `call_f32`: inputs round to f32 and widen; outputs retain f64 core bits.
Calendar year and month must be integers representable as i32 and u32; conversion errors name that input.
For `table_iam`, N is half the remaining count: an odd remainder gives 100; fewer than two knots gives a core error.

## JavaScript wrapper

`wasm/js/solar.js` is an ES module for Node 22 and browsers. Its exports are `STATUS`
(the frozen C status kinds and `BAD_CALL: 100`), `SolarError`, and `load`.
`wasm/js/solar.d.ts` provides hand-written declarations and type-only result interfaces:
`Components`, `Geocentric`, `Topocentric`, and `SunTimes`, plus the input `Site`.
The npm package `@ricemath/solar` (`npm install @ricemath/solar`) has no dependencies. It ships
`solar.wasm` next to `solar.js`; `wasm/build-npm.sh` builds and copies it (with the licence files),
and `.github/workflows/npm.yml` publishes the package with npm trusted publishing on a tag `npm-v*`.

`await load()` with no argument loads the packaged `solar.wasm` (from the file system in Node,
with `fetch` in a browser). `await load(source)` accepts an `ArrayBuffer`, a typed array (only its
viewed bytes), or a compiled `WebAssembly.Module`. It instantiates without imports or network access and returns
exactly `version`, `exports` (the raw module exports), `functionNames` (in module order),
`f64`, and `f32`. Each precision object has the same members. Function numbers are resolved
from `functionNames`, never from a second numeric table.

Each named member takes positional arguments in the order below. Argument names and units
are those of the core and of the ABI table above. `site` and `geocentric` are objects with
Rust field names; `b`, `angles`, and `values` are ordinary numeric arrays. `b` has six entries;
the two interpolation arrays have equal lengths. `backtrack` accepts a boolean or a number
(zero is false). A scalar result is a number; a struct result is a frozen object with Rust
field names. `trackerSurface` and `analyticSunPosition` return frozen two-element tuples in
core order. The latter tuple holds zenith and azimuth.

| Member | Module function | Arguments |
| --- | --- | --- |
| `julianDay` | `julian_day` | year, month, day |
| `unixToJulianDay` | `unix_to_julian_day` | seconds |
| `spaGeocentric` | `spa_geocentric` | jd, delta_t |
| `spaTopocentric` | `spa_topocentric` | geocentric, site |
| `solarPosition` | `solar_position` | jd, delta_t, site |
| `cosAngleOfIncidence` | `cos_angle_of_incidence` | surface_tilt, surface_azimuth, solar_zenith, solar_azimuth |
| `relativeAirMass` | `relative_air_mass` | zenith |
| `absoluteAirMass` | `absolute_air_mass` | relative_air_mass, pressure |
| `extraterrestrialIrradiance` | `extraterrestrial_irradiance` | day_of_year, solar_constant |
| `haurwitzGhi` | `haurwitz_ghi` | zenith |
| `ineichenPerez` | `ineichen_perez` | zenith, air_mass, linke_turbidity, altitude, dni_extra |
| `clearnessIndex` | `clearness_index` | ghi, zenith, dni_extra |
| `erbsDiffuseFraction` | `erbs_diffuse_fraction` | clearness_index |
| `erbs` | `erbs` | ghi, zenith, dni_extra |
| `isotropicSkyDiffuse` | `isotropic_sky_diffuse` | surface_tilt, dhi |
| `groundDiffuse` | `ground_diffuse` | surface_tilt, ghi, albedo |
| `beamComponent` | `beam_component` | surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni |
| `hayDaviesSkyDiffuse` | `hay_davies_sky_diffuse` | surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni, dhi, dni_extra |
| `ashraeIam` | `ashrae_iam` | aoi, b0 |
| `martinRuizIam` | `martin_ruiz_iam` | aoi, a_r |
| `physicalIam` | `physical_iam` | aoi, n, extinction, thickness |
| `sandiaModuleTemperature` | `sandia_module_temperature` | poa_global, temp_air, wind_speed, a, b |
| `sandiaCellTemperature` | `sandia_cell_temperature` | poa_global, temp_air, wind_speed, a, b, delta_t |
| `faimanTemperature` | `faiman_temperature` | poa_global, temp_air, wind_speed, u0, u1 |
| `pvsystTemperature` | `pvsyst_temperature` | poa_global, temp_air, wind_speed, u_c, u_v, module_efficiency, alpha_absorption |
| `rossTemperature` | `ross_temperature` | poa_global, temp_air, noct |
| `noctSimpleTemperature` | `noct_simple_temperature` | poa_global, temp_air, noct, module_efficiency, transmittance_absorptance |
| `genericLinearTemperature` | `generic_linear_temperature` | poa_global, temp_air, wind_speed, u_const, du_wind, module_efficiency, absorptance |
| `bolandDiffuseFraction` | `boland_diffuse_fraction` | clearness_index, a, b |
| `boland` | `boland` | ghi, zenith, dni_extra, a, b |
| `orgillHollandsDiffuseFraction` | `orgill_hollands_diffuse_fraction` | clearness_index |
| `orgillHollands` | `orgill_hollands` | ghi, zenith, dni_extra |
| `closureDni` | `closure_dni` | ghi, dhi, zenith |
| `closureGhi` | `closure_ghi` | dni, dhi, zenith |
| `closureDhi` | `closure_dhi` | ghi, dni, zenith |
| `clearskyIndex` | `clearsky_index` | ghi, clearsky_ghi, max_index |
| `trackerIdealRotation` | `tracker_ideal_rotation` | solar_zenith, solar_azimuth, axis_tilt, axis_azimuth |
| `trackerRotation` | `tracker_rotation` | solar_zenith, solar_azimuth, axis_tilt, axis_azimuth, max_angle, gcr, backtrack |
| `trackerSurface` | `tracker_surface` | rotation, axis_tilt, axis_azimuth |
| `profileAngle` | `profile_angle` | solar_zenith, solar_azimuth, surface_azimuth |
| `maskingAngle` | `masking_angle` | surface_tilt, gcr, slant_height |
| `rowShadedFraction` | `row_shaded_fraction` | profile_angle, surface_tilt, gcr |
| `maskedSkyViewFactor` | `masked_sky_view_factor` | surface_tilt, masking_angle |
| `schlickIam` | `schlick_iam` | aoi |
| `sapmIam` | `sapm_iam` | aoi, b |
| `tableIam` | `table_iam` | aoi, angles, values |
| `deltaT` | `delta_t` | year |
| `sunRiseTransitSet` | `sun_rise_transit_set` | jd_0h_ut, delta_t, site |
| `hourAngle` | `hour_angle` | hours_ut, longitude, equation_of_time |
| `analyticSunPosition` | `analytic_sun_position` | latitude, declination, hour_angle |
| `sunsetHourAngle` | `sunset_hour_angle` | latitude, declination |
| `dailyExtraterrestrialHorizontal` | `daily_extraterrestrial_horizontal` | latitude, declination, dni_extra |
| `reindlSkyDiffuse` | `reindl_sky_diffuse` | surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni, ghi, dhi, dni_extra |
| `klucherSkyDiffuse` | `klucher_sky_diffuse` | surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, ghi, dhi |
| `kingSkyDiffuse` | `king_sky_diffuse` | surface_tilt, solar_zenith, ghi, dhi |
| `perezSkyDiffuse` | `perez_sky_diffuse` | surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni, dhi, dni_extra, airmass_absolute |
| `perezComponents` | `perez_components` | surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni, dhi, dni_extra, airmass_absolute |
| `desotoParameters` | `desoto_parameters` | s, t_cell, alpha_sc, a_ref, il_ref, i0_ref, rsh_ref, rs, eg_ref, deg_dt |
| `currentAtVoltage` | `current_at_voltage` | v, il, i0, a, rs, rsh |
| `voltageAtCurrent` | `voltage_at_current` | i, il, i0, a, rs, rsh |
| `openCircuitVoltage` | `open_circuit_voltage` | il, i0, a, rs, rsh |
| `shortCircuitCurrent` | `short_circuit_current` | il, i0, a, rs, rsh |
| `maxPowerPoint` | `max_power_point` | il, i0, a, rs, rsh |

`call(name, args)` takes a module function name and a flat array-like list of numbers in
ABI order. It returns the same result shape as its named member. Unknown names throw
`SolarError` with status 100 before any module call. Views are recreated after export calls,
so later calls remain valid after memory growth; returned objects contain copied values.

`SolarError extends Error` exposes `status` (the full encoded C status), `code` (the module's
status name, such as `invalid_input` or `bad_call`), `input` (the detail record's field),
and `reason` (its text). An encoded status such as 257 has kind `STATUS.INVALID_INPUT`
in its low byte. Wrong argument counts and unknown names have status `STATUS.BAD_CALL`.
Core errors retain the field name, including a field inside a struct argument.

## Measured calls and uncertainty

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

The module has one more numbered export, `rm_solar_wasm_call_p(function, flags)`. The argument list holds the real inputs, then their standard deviations, then (flag bit 0) a row-major correlation matrix, then the non-real arguments. Each output in the result list is `value`, `std_dev`, `note` and one gradient value for each input. The export calls the `_propagate` functions of the C layer, so the JavaScript wrapper has no calculation of its own.

## Install from npm

The package `@ricemath/solar` is on npm. Install it with this command:

```sh
npm install @ricemath/solar
```

Use Node 22 or later. The package is an ES module only. Read the npm page at
https://www.npmjs.com/package/@ricemath/solar. The source is at https://github.com/ricemath/ricemath-solar.

## Build

The owner installs the target once with `rustup target add wasm32-unknown-unknown`.
From the repository root, build the release module:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-solar-wasm --target wasm32-unknown-unknown
```

The output is `target/wasm32-unknown-unknown/release/ricemath_solar_wasm.wasm`.
The gate copies it to `target/wasm/solar.wasm` for the Node checks.

## Use from Node

Use Node 22 or later. Read the module bytes and pass them to `load`:

```js
import {readFileSync} from "node:fs";
import {load} from "./wasm/js/solar.js";

const solar = await load(readFileSync(
  "target/wasm32-unknown-unknown/release/ricemath_solar_wasm.wasm",
));
console.log(solar.f64.julianDay(2000, 1, 1.5));
```

Run the complete example from the repository root:

```sh
node wasm/js/example.mjs target/wasm32-unknown-unknown/release/ricemath_solar_wasm.wasm
```

## Rules

- Use one module instance per thread. Its argument, result and error buffers are shared
  by calls on that instance; finish reading a call before starting another.
- The import list is empty. The host supplies module bytes; the wrapper performs no fetch.
- `f32` rounds each input to f32 and widens each result to a JavaScript number. Time
  and SPA use the f64 core after input rounding, as described above.
- A call accepts at most 16,777,216 argument values. More values give status 100
  (`bad_call`); this limit also applies to the flat arrays used by `tableIam`.
- A panic traps as a `WebAssembly.RuntimeError`. Input and domain errors are
  `SolarError` values with `status`, `code`, `input`, and `reason`.
- The package `@ricemath/solar` is on npm. To use the wrapper from this repository, build the
  module as shown in the Build section.

## Delta-T by year

Call `solar.f64.deltaT(year)` for TT minus UT in seconds. The decimal year must be
finite and in `[-2000, 6000]`. `solar.f32.deltaT(year)` rounds the input and computes
in single precision. Future values are predictions. Invalid years throw `SolarError`
with `input` equal to `year`; a nonfinite result reports `no_value`.
`solar.f64.deltaT(2000)` returns `63.86`, checked by the Node delta-T test.

## Example

`wasm/js/example.mjs` prints results from time, geometry, clear sky, decomposition and
cell temperature, then an invalid-input error. All printed numbers come from the module.
The gate runs it and compares its output with the block below; a changed number fails
that comparison. The check is skipped if Node or the WebAssembly target is absent.

<!-- expected output of wasm/js/example.mjs -->
```text
julianDay 2451545
relativeAirMass 1.1539922333636758
haurwitzGhi 888.2713352911506
erbs_f32 ghi 500 dni 192.58834838867188 dhi 352.46875
faimanTemperature 45.12562814070352
error status 257 code invalid_input input zenith reason must be finite and in its stated interval
```

## Bulk call

`module.bulk(name, inputs)` runs one function on a whole column. `inputs` has one `Float64Array` (or
array of numbers) for each input; a column of length 1 is used for every row. The result is
`{values: Float64Array, status: Int32Array}`: a bad row has `NaN` and a status that is not 0 (1 invalid
input, 2 no value). The function table, the codes and the rule for a constant input are those of the
Rust, C and Python bulk calls; read the [guide to bulk data](guide/bulk-data.md).

The module exports `rm_solar_wasm_bulk_id`, `rm_solar_wasm_bulk_input_count`,
`rm_solar_wasm_bulk_alloc`, `rm_solar_wasm_bulk_call`, `rm_solar_wasm_bulk_result_ptr` and
`rm_solar_wasm_bulk_status_ptr`. The wrapper writes the columns into the module memory, then crosses the
boundary one time with `rm_solar_wasm_bulk_call` for the whole column. `wasm/tests/bulk.mjs` checks this
under Node.

With an options object (`module.bulk(name, inputs, {summary, limits, histogram, groups, groupIds, firstRow})`)
the module also calculates statistics of the results in the same pass, with the exports
`rm_solar_wasm_stats_cfg_alloc`, `rm_solar_wasm_bulk_call_stats`, `rm_solar_wasm_stats_wire`,
`rm_solar_wasm_stats_wire_ptr`, `rm_solar_wasm_stats_merge` and `rm_solar_wasm_stats_free`. The result has
the field `stats`; `module.mergeStats` joins two parts and `module.freeStats` frees the module memory.
