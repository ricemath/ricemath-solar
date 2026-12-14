# ricemath-solar, for Excel
**Languages:** [Rust](https://github.com/ricemath/ricemath-solar/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-solar/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-solar/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-solar/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-solar/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-solar/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-solar/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-solar/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-solar/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-solar/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-solar/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-solar/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-solar/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-solar/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-solar/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-solar/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-solar/blob/main/docs/pages/under-construction.md#vb)

This library helps you estimate sunlight on a solar panel.
It tells you where the Sun will be for a place and time.
It estimates how much sunlight reaches the panel.
It also estimates how hot the panel will get.
Engineers and programmers can use these results to plan a solar energy system.
For example, you can compare a flat panel with one that slopes toward the south.

This page is for people who type formulas in Excel cells. Each function is a formula such as `=SOLAR.JULIAN_DAY(2000,1,1.5)`.
There are two add-ins. Both give the same formulas.

- The **Office add-in** (this page) runs in Excel on the web, on Mac and on Windows. It uses Office.js, a web technology that Excel hosts.
- The **XLL add-in** is a native file for Excel on 64-bit Windows. It needs no web server. Read the [XLL page](https://github.com/ricemath/ricemath-solar/blob/main/docs/excel-xll.md) for its steps.

Choose the XLL add-in for Windows desktop Excel with large sheets. Choose the Office add-in for any other Excel. Load only one of them in a workbook session.
Neither add-in is in a store or a package registry. You build it from a checkout of the repository.

## Install

1. Install Rust with the `wasm32-unknown-unknown` target, and Node 22 or later. Get a checkout of the repository.
2. From the repository root, build the WebAssembly module (the library compiled to run in a browser engine):

   ```sh
   cargo build --offline --locked --release -p ricemath-solar-wasm --target wasm32-unknown-unknown
   mkdir -p target/wasm
   cp target/wasm32-unknown-unknown/release/ricemath_solar_wasm.wasm target/wasm/solar.wasm
   ```

3. Build the add-in files. Install the JavaScript tools once, outside the checkout:

   ```sh
   npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
   export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
   node excel/tools/addin.mjs build target/excel/dist
   ```

4. Serve `target/excel/dist` as the web root over HTTPS on `localhost:3000`. Use a certificate that your Excel trusts. Keep the folder structure.
5. In Excel choose Insert > Add-ins > Upload My Add-in. Select `target/excel/dist/excel/manifest.xml`. Your organisation can block this upload.
6. Type a formula from the examples below in a cell.

Supported: Excel hosts that support Office.js custom functions with a shared runtime (CustomFunctionsRuntime 1.1 and SharedRuntime 1.1), on the web, Mac and Windows.
There is no import line. The functions are in the namespace `SOLAR`.
For the XLL add-in (64-bit Windows only), see [the XLL page](https://github.com/ricemath/ricemath-solar/blob/main/docs/excel-xll.md).

## Quick start

A formula that gets a result. The first line is the cell formula. The second line is the cell value.

```text
=SOLAR.RELATIVE_AIR_MASS(30)
-> 1.15399223336
```

A formula that shows an error. The cell shows `#NUM!`. Hover over the cell to read the message.

```text
=SOLAR.RELATIVE_AIR_MASS(-1)
-> #NUM! | invalid_input (zenith): must be finite and in its stated interval
```

A formula with a wrong coefficient range shows `#VALUE!`:

```text
=SOLAR.SAPM_IAM(30,{1,0})
-> #VALUE! | bad_call
```

## Words to know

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

## Functions

All inputs are plain numbers or cell ranges. Angles use degrees. Azimuth is the direction east of north. Square brackets include the end values; round brackets exclude them.
Enter `=SOLAR.<NAME>(...)` in a cell. Arguments are positional and all are required.
Range arguments are read row by row, whether you give a row, a column or a rectangle.
Pressure in `site` is in mbar (hPa). `ABSOLUTE_AIR_MASS` uses Pa.
A function with several results fills adjacent cells to the right. Leave those cells empty.
`site` has six cells: latitude, longitude, elevation, pressure, temperature, atmospheric_refraction.
`geocentric` has eleven cells: heliocentric_longitude, heliocentric_latitude, radius_vector, nutation_longitude, nutation_obliquity, true_obliquity, apparent_longitude, apparent_sidereal_time, right_ascension, declination, equation_of_time.
The unit of each is degrees, except radius_vector (AU) and equation_of_time (minutes).
The caller gives delta-T (TT minus UT, in seconds). The add-in has no delta-T model.
`JULIAN_DAY` uses the Julian calendar before 1582-10-15 and the Gregorian calendar after. Days past the end of a month roll into the next month.
`UNIX_TO_JULIAN_DAY` counts seconds since 1970-01-01 UTC, without leap seconds.
`DAILY_EXTRATERRESTRIAL_HORIZONTAL` gives daily energy in Wh/m².

Not in this language: abs, acos, asin, atan, atan2, cos, degrees, exp, expm1, floor, fromf64, isfinite, isnan, ln, ln1p, max, min, powf, radians, sin, sqrt, tan, tof64

Excel has its own versions of these basic math helpers, so this add-in does not repeat them.

Each example is two lines: the formula, then `->` and the cell values at 12 significant digits.

| Excel name | Details | What it does |
| --- | --- | --- |



## Errors

| Failure | Cell | Hover message |
| --- | --- | --- |
| An input is outside its limits (`invalid_input`) | `#NUM!` | The input name and the reason |
| The input is valid but the result has no finite value (`no_value`), for example overflow or no sunrise | `#NUM!` | The reason |
| Any other failure, such as a wrong range size (`bad_call`) | `#VALUE!` | The message of the library |

Hover over an error cell to read its message. Each call is separate: the add-in keeps no error state. No failure gives `#N/A`.
`RELATIVE_AIR_MASS` accepts a zenith in [0, 180] degrees but gives `#NUM!` above 90 degrees, because the Sun is below the horizon.
`HAURWITZ_GHI` gives zero at night.

## Number types

All calculations use double precision (64-bit floating point, `f64`). The add-in has no single-precision functions.
Excel may show fewer digits than the cell holds. Widen the cell or use a number format with more decimals to see more digits.
`backtrack` accepts `TRUE` or `FALSE`. Every other argument is a number or a range of numbers.

## Accuracy

The Rust core does all the calculations. The add-in calls it through WebAssembly and keeps the bits of its results.
The tests replay the results of the core through the add-in code and compare the bits.
The core is compared with independent references, for example a high-precision calculation (mpmath at 70 digits).
The largest error is in the `worst` value of the [validation report](https://github.com/ricemath/ricemath-solar/blob/main/docs/validation-report.json). It is the error divided by the machine precision times a scale. It is not a size in degrees.

## Release notes

Newest first. The Excel add-ins have no registry release. You build them from a checkout.

### Unreleased

- Excel users can build the Office add-in and the XLL add-in from a checkout. See this page and the [XLL page](https://github.com/ricemath/ricemath-solar/blob/main/docs/excel-xll.md).
- More functions are available: sunrise and sunset, simple Sun directions, daily sunlight energy, tracker movement, row shade, more models to split sunlight into direct and scattered parts, more models for scattered light on sloped panels, light entry losses and cell temperature.

Read the full [CHANGELOG.md](https://github.com/ricemath/ricemath-solar/blob/main/CHANGELOG.md).

## Help

Ask a question or report a problem on the [issues page](https://github.com/ricemath/ricemath-solar/issues).

## Technical notes

These notes are for people who maintain the add-in.

### How it works

Excel opens the shared runtime page `excel/src/functions.html`. It loads Office.js and
`register.js`. After `Office.onReady`, the runtime fetches `solar.wasm`, passes its bytes
to the local wrapper `wasm/js/solar.js`, calls `setEngine`, installs an Office error factory,
and associates each uppercase id with its exported TypeScript function.

`excel/generated/functions.json` describes names, arguments and matrix results.
`excel/tools/addin.mjs functions-json --check` checks it against JSDoc; never edit it by hand.

The manifest requests CustomFunctionsRuntime 1.1, SharedRuntime 1.1 and a long-lived runtime.
Wrappers call Rust `f64` through the wasm ABI. Rust checks inputs and uses `libm`, preserving
result bits in JavaScript; worksheet formatting can show fewer digits.

### Build and sideload (owner steps) (owner steps)

Owner steps (not run by the gate):

1. Use Node 22 or later with TypeScript stripping support, Rust, the
   `wasm32-unknown-unknown` target, and the host tools below. From the repository root,
   build the module and copy it to the location expected by the add-in build:

   ```sh
   nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-solar-wasm --target wasm32-unknown-unknown
   mkdir -p target/wasm
   cp target/wasm32-unknown-unknown/release/ricemath_solar_wasm.wasm target/wasm/solar.wasm
   ```

2. Put the host tools on PATH and build the add-in:

   ```sh
   export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
   node excel/tools/addin.mjs build target/excel/dist
   ```

   Output includes the manifest, runtime page, compiled scripts, wasm, metadata and wrapper.
   The build checks local resources without starting a server or contacting Office.

3. Serve `target/excel/dist` as the web root over HTTPS on `localhost:3000`, using a
   certificate trusted by the Excel host. The manifest URLs are sideload placeholders,
   for example `https://localhost:3000/excel/src/functions.html`. Preserve the output
   directory structure so that relative imports and the wasm request resolve. Any change
   of host or port must also update the manifest URLs.
4. In an Excel host that supports these runtime requirements and sideloading, use
   Insert > Add-ins > Upload My Add-in and select
   `target/excel/dist/excel/manifest.xml`. Tenant policy and host UI can restrict upload.
   Enter a formula from the example after the runtime loads.
5. Online `office-addin-manifest validate target/excel/dist/excel/manifest.xml` is an owner
   check requiring a separately installed validator and network access. The gate only
   checks the manifest offline; it performs no sideload or publication.

### Lint and tests

Install the JavaScript tools on the host, outside the repository, when needed (owner step):

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
```

`RICEMATH_JS_TOOLS` overrides that default prefix; the gate adds its `node_modules/.bin`
to PATH. No runtime npm dependency is needed; the gate never runs `npm install`.

Run `nice -n 10 tools/gate.sh` from the repository root. Its Excel steps are:

- `functions-json --check`: generated metadata equals the JSDoc.
- `tsc --strict --noEmit`: check the source and, when `@types/node` is present, test types.
- ESLint with typescript-eslint strict type rules and `--max-warnings 0`, plus
  `prettier --config excel/package.json --check excel`.
- `node excel/tools/addin.mjs check-manifest`: offline XML, namespace and resource checks.
- `node --experimental-strip-types --test excel/tests/*.test.ts`: dispatch, error mapping,
  native fixture replay, runtime associations, build checks and this document's checks.
- `node excel/tools/addin.mjs build target/excel/dist`: compile and copy the add-in assets.

The gate builds wasm and native fixture results, setting `RICEMATH_SOLAR_WASM` and
`RICEMATH_SOLAR_RESULTS`. Node checks need no Excel and finish in under one minute.
Absent optional tools or wasm target print `SKIPPED:`; success ends with `GATE GREEN`.

Lint exceptions, if needed, use exactly
`// eslint-disable-next-line <rule> -- <reason>` on the smallest applicable line.
Keep TypeScript erasable and every file under `excel/` prettier clean.

### Example

Run this example from the repository root with the wasm module as its first argument:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/solar.wasm
```

It prints five successful worksheet formulas from different modules at 12 significant
digits and two error cells with their hover messages. The array constant `{1,0}` intentionally
has too few SAPM coefficients. Formula separators shown here use the English Excel locale.
`excel/tests/docs.test.ts` checks output with line diagnostics, source equality, every
generated id, required sections and the README link.

<!-- expected output of excel/examples/example.ts -->
```text
Formula | Value | Hover message (errors only)
=SOLAR.JULIAN_DAY(2000,1,1.5) | 2451545.00000
=SOLAR.RELATIVE_AIR_MASS(30) | 1.15399223336
=SOLAR.HAURWITZ_GHI(30) | 888.271335291
=SOLAR.ERBS_DIFFUSE_FRACTION(0.5) | 0.659150000000
=SOLAR.FAIMAN_TEMPERATURE(800,25,2,25,6.84) | 45.6825232678
=SOLAR.RELATIVE_AIR_MASS(-1) | #NUM! | invalid_input (zenith): must be finite and in its stated interval
=SOLAR.SAPM_IAM(30,{1,0}) | #VALUE! | bad_call
```

The complete source of `excel/examples/example.ts`:

```ts
import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/solar.js";
import { setEngine } from "../src/engine.ts";
import * as solar from "../src/functions.ts";

const path = process.argv[2];
if (!path) throw new Error("Usage: node excel/examples/example.ts <solar.wasm>");
setEngine(await load(await readFile(path)));

function cell(formula: string, evaluate: () => number): void {
  try {
    console.log(`${formula} | ${evaluate().toPrecision(12)}`);
  } catch (error: unknown) {
    if (!(error instanceof Error) || !("code" in error) || typeof error.code !== "string") {
      throw error;
    }
    console.log(`${formula} | ${error.code} | ${error.message}`);
  }
}

console.log("Formula | Value | Hover message (errors only)");
cell("=SOLAR.JULIAN_DAY(2000,1,1.5)", (): number => solar.julian_day(2000, 1, 1.5));
cell("=SOLAR.RELATIVE_AIR_MASS(30)", (): number => solar.relative_air_mass(30));
cell("=SOLAR.HAURWITZ_GHI(30)", (): number => solar.haurwitz_ghi(30));
cell("=SOLAR.ERBS_DIFFUSE_FRACTION(0.5)", (): number => solar.erbs_diffuse_fraction(0.5));
cell("=SOLAR.FAIMAN_TEMPERATURE(800,25,2,25,6.84)", (): number =>
  solar.faiman_temperature(800, 25, 2, 25, 6.84),
);
cell("=SOLAR.RELATIVE_AIR_MASS(-1)", (): number => solar.relative_air_mass(-1));
cell("=SOLAR.SAPM_IAM(30,{1,0})", (): number => solar.sapm_iam(30, [[1, 0]]));
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-solar/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-solar/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-solar/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-solar/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
