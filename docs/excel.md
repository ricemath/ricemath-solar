# Excel Office.js add-in

## Status

The `excel/` add-in is private and nothing is published to AppSource or npm. It provides
Office.js custom functions over the Rust WebAssembly module. The XLL chain follows this
Office.js chain; it is a separate C add-in, not part of these sideload instructions.

## Functions

The namespace is `SOLAR`: enter `=SOLAR.<ID>(...)` in a cell. All calculations use double
precision (`f64`) only. Arguments below are positional and required. Square brackets include
endpoints; parentheses exclude them. Numeric arguments must be finite unless stated otherwise.
Angles use degrees; azimuth is eastward from north. Coefficients come from the caller.

Each Excel name maps to the Rust function in the last column. The parameter descriptions
match `excel/generated/functions.json`, generated from the JSDoc in `excel/src/functions.ts`.

| Excel name | Arguments in order, units and ranges | Rust function |
| --- | --- | --- |
| `SOLAR.SANDIA_MODULE_TEMPERATURE` | `poa_global`: Plane-of-array irradiance in W/m², finite and >= 0.<br>`temp_air`: Air temperature in °C, finite.<br>`wind_speed`: Wind speed in m/s, finite and >= 0.<br>`a`: Dimensionless empirical coefficient, finite.<br>`b`: Empirical coefficient in s/m, finite. | `sandia_module_temperature` |
| `SOLAR.SANDIA_CELL_TEMPERATURE` | `poa_global`: Plane-of-array irradiance in W/m², finite and >= 0.<br>`temp_air`: Air temperature in °C, finite.<br>`wind_speed`: Wind speed in m/s, finite and >= 0.<br>`a`: Dimensionless empirical coefficient, finite.<br>`b`: Empirical coefficient in s/m, finite.<br>`delta_t`: Cell-minus-module temperature at 1000 W/m² in °C, finite. | `sandia_cell_temperature` |
| `SOLAR.FAIMAN_TEMPERATURE` | `poa_global`: Plane-of-array irradiance in W/m², finite and >= 0.<br>`temp_air`: Air temperature in °C, finite.<br>`wind_speed`: Wind speed in m/s, finite and >= 0.<br>`u0`: Still-air heat-loss coefficient in W/(m²·K), finite and > 0.<br>`u1`: Wind heat-loss coefficient in W/(m²·K) per m/s, finite and >= 0. | `faiman_temperature` |
| `SOLAR.PVSYST_TEMPERATURE` | `poa_global`: Plane-of-array irradiance in W/m², finite and >= 0.<br>`temp_air`: Air temperature in °C, finite.<br>`wind_speed`: Wind speed in m/s, finite and >= 0.<br>`u_c`: Still-air heat-loss coefficient in W/(m²·K), finite and > 0.<br>`u_v`: Wind heat-loss coefficient in W/(m²·K) per m/s, finite and >= 0.<br>`module_efficiency`: Dimensionless electrical efficiency, finite in [0, 1).<br>`alpha_absorption`: Dimensionless absorption fraction, finite in [0, 1]. | `pvsyst_temperature` |
| `SOLAR.ROSS_TEMPERATURE` | `poa_global`: Irradiance in W/m², finite >= 0.<br>`temp_air`: Air temperature in °C, finite.<br>`noct`: Nominal cell temperature in °C, finite > 20. | `ross_temperature` |
| `SOLAR.NOCT_SIMPLE_TEMPERATURE` | `poa_global`: Irradiance in W/m², finite >= 0.<br>`temp_air`: Air temperature in °C, finite.<br>`noct`: Nominal cell temperature in °C, finite > 20.<br>`module_efficiency`: Efficiency fraction, finite in [0, 1).<br>`transmittance_absorptance`: Optical fraction, finite in [2^-1022, 1]. | `noct_simple_temperature` |
| `SOLAR.GENERIC_LINEAR_TEMPERATURE` | `poa_global`: Irradiance in W/m², finite >= 0.<br>`temp_air`: Air temperature in °C, finite.<br>`wind_speed`: Wind speed in m/s, finite >= 0.<br>`u_const`: Heat loss in W/(m²·K), finite > 0.<br>`du_wind`: Wind heat loss in W/(m²·K) per m/s, finite >= 0.<br>`module_efficiency`: Efficiency fraction, finite in [0, 1).<br>`absorptance`: Absorption fraction, finite in [2^-1022, 1]. | `generic_linear_temperature` |
| `SOLAR.HAURWITZ_GHI` | `zenith`: Zenith in degrees, finite in [0, 180]. | `haurwitz_ghi` |
| `SOLAR.INEICHEN_PEREZ` | `zenith`: Zenith in degrees, finite in [0, 180].<br>`air_mass`: Absolute air mass, dimensionless, finite > 0.<br>`linke_turbidity`: Turbidity, dimensionless, finite >= 1.<br>`altitude`: Altitude in metres, finite in [-1000, 10000].<br>`dni_extra`: Normal irradiance in W/m², finite > 0. | `ineichen_perez` |
| `SOLAR.CLEARNESS_INDEX` | `ghi`: Global irradiance in W/m², finite >= 0.<br>`zenith`: Zenith in degrees, finite in [0, 180].<br>`dni_extra`: Normal irradiance in W/m², finite > 0. | `clearness_index` |
| `SOLAR.ERBS_DIFFUSE_FRACTION` | `clearness_index`: Index, dimensionless, finite in [0, 1]. | `erbs_diffuse_fraction` |
| `SOLAR.ERBS` | `ghi`: Global irradiance in W/m², finite >= 0.<br>`zenith`: Zenith in degrees, finite in [0, 180].<br>`dni_extra`: Normal irradiance in W/m², finite > 0. | `erbs` |
| `SOLAR.BOLAND_DIFFUSE_FRACTION` | `clearness_index`: Index, dimensionless, finite in [0, 1].<br>`a`: Fit coefficient, dimensionless, finite.<br>`b`: Fit coefficient, dimensionless, finite. | `boland_diffuse_fraction` |
| `SOLAR.BOLAND` | `ghi`: Global irradiance in W/m², finite >= 0.<br>`zenith`: Zenith in degrees, finite in [0, 180].<br>`dni_extra`: Normal irradiance in W/m², finite > 0.<br>`a`: Fit coefficient, dimensionless, finite.<br>`b`: Fit coefficient, dimensionless, finite. | `boland` |
| `SOLAR.ORGILL_HOLLANDS_DIFFUSE_FRACTION` | `clearness_index`: Index, dimensionless, finite in [0, 1]. | `orgill_hollands_diffuse_fraction` |
| `SOLAR.ORGILL_HOLLANDS` | `ghi`: Global irradiance in W/m², finite >= 0.<br>`zenith`: Zenith in degrees, finite in [0, 180].<br>`dni_extra`: Normal irradiance in W/m², finite > 0. | `orgill_hollands` |
| `SOLAR.CLOSURE_DNI` | `ghi`: Global irradiance in W/m², finite >= 0.<br>`dhi`: Diffuse irradiance in W/m², finite in [0, ghi].<br>`zenith`: Zenith in degrees, finite in [0, 180]. | `closure_dni` |
| `SOLAR.CLOSURE_GHI` | `dni`: Direct normal irradiance in W/m², finite >= 0.<br>`dhi`: Diffuse irradiance in W/m², finite >= 0.<br>`zenith`: Zenith in degrees, finite in [0, 180]. | `closure_ghi` |
| `SOLAR.CLOSURE_DHI` | `ghi`: Global irradiance in W/m², finite >= 0.<br>`dni`: Direct normal irradiance in W/m², finite >= 0.<br>`zenith`: Zenith in degrees, finite in [0, 180]. | `closure_dhi` |
| `SOLAR.CLEARSKY_INDEX` | `ghi`: Global irradiance in W/m², finite >= 0.<br>`clearsky_ghi`: Clear-sky irradiance in W/m², finite >= 0.<br>`max_index`: Index cap, dimensionless, finite > 0. | `clearsky_index` |
| `SOLAR.COS_ANGLE_OF_INCIDENCE` | `surface_tilt`: Tilt in degrees, finite in [0, 180].<br>`surface_azimuth`: Azimuth in degrees east of north, finite in [-360, 360].<br>`solar_zenith`: Zenith in degrees, finite in [0, 180].<br>`solar_azimuth`: Azimuth in degrees east of north, finite in [-360, 360]. | `cos_angle_of_incidence` |
| `SOLAR.RELATIVE_AIR_MASS` | `zenith`: Zenith in degrees, finite in [0, 180]. | `relative_air_mass` |
| `SOLAR.ABSOLUTE_AIR_MASS` | `relative_air_mass`: Relative air mass, dimensionless, finite > 0.<br>`pressure`: Pressure in Pa, finite > 0. | `absolute_air_mass` |
| `SOLAR.EXTRATERRESTRIAL_IRRADIANCE` | `day_of_year`: Day of year, finite in [1, 367); fractions allowed.<br>`solar_constant`: Solar constant in W/m², finite > 0. | `extraterrestrial_irradiance` |
| `SOLAR.TRACKER_IDEAL_ROTATION` | `solar_zenith`: Zenith in degrees, finite in [0, 180].<br>`solar_azimuth`: Azimuth in degrees east of north, finite in [-360, 360].<br>`axis_tilt`: Axis tilt in degrees, finite in [0, 90).<br>`axis_azimuth`: Axis azimuth in degrees east of north, finite in [-360, 360]. | `tracker_ideal_rotation` |
| `SOLAR.TRACKER_ROTATION` | `solar_zenith`: Zenith in degrees, finite in [0, 180].<br>`solar_azimuth`: Azimuth in degrees east of north, finite in [-360, 360].<br>`axis_tilt`: Axis tilt in degrees, finite in [0, 90).<br>`axis_azimuth`: Axis azimuth in degrees east of north, finite in [-360, 360].<br>`max_angle`: Travel limit in degrees, finite in (0, 90].<br>`gcr`: Ground coverage fraction, finite in (0, 1].<br>`backtrack`: TRUE or nonzero enables backtracking; FALSE or zero disables it. | `tracker_rotation` |
| `SOLAR.TRACKER_SURFACE` | `rotation`: Rotation in degrees, finite in [-180, 180].<br>`axis_tilt`: Axis tilt in degrees, finite in [0, 90).<br>`axis_azimuth`: Axis azimuth in degrees east of north, finite in [-360, 360]. | `tracker_surface` |
| `SOLAR.PROFILE_ANGLE` | `solar_zenith`: Zenith in degrees, finite in [0, 180].<br>`solar_azimuth`: Azimuth in degrees east of north, finite in [-360, 360].<br>`surface_azimuth`: Azimuth in degrees east of north, finite in [-360, 360]. | `profile_angle` |
| `SOLAR.MASKING_ANGLE` | `surface_tilt`: Tilt in degrees, finite in [0, 90].<br>`gcr`: Ground coverage fraction, finite in (0, 1].<br>`slant_height`: Fractional slant height, finite in [0, 1]. | `masking_angle` |
| `SOLAR.ROW_SHADED_FRACTION` | `profile_angle`: Profile angle in degrees, finite in [0, 180].<br>`surface_tilt`: Tilt in degrees, finite in [0, 90].<br>`gcr`: Ground coverage ratio, finite in (0, 1]. | `row_shaded_fraction` |
| `SOLAR.MASKED_SKY_VIEW_FACTOR` | `surface_tilt`: Tilt in degrees, finite in [0, 90].<br>`masking_angle`: Masking angle in degrees, finite in [0, 90]. | `masked_sky_view_factor` |
| `SOLAR.ASHRAE_IAM` | `aoi`: Incidence angle in degrees, finite in [0, 180].<br>`b0`: Dimensionless coefficient, finite >= 0. | `ashrae_iam` |
| `SOLAR.MARTIN_RUIZ_IAM` | `aoi`: Incidence angle in degrees, finite in [0, 180].<br>`a_r`: Dimensionless coefficient, finite > 0. | `martin_ruiz_iam` |
| `SOLAR.PHYSICAL_IAM` | `aoi`: Incidence angle in degrees, finite in [0, 180].<br>`n`: Refractive index, finite >= 1.<br>`extinction`: Extinction in 1/m, finite >= 0.<br>`thickness`: Thickness in metres, finite >= 0. | `physical_iam` |
| `SOLAR.SCHLICK_IAM` | `aoi`: Incidence angle in degrees, finite in [0, 180]. | `schlick_iam` |
| `SOLAR.SAPM_IAM` | `aoi`: Incidence angle in degrees, finite in [0, 180].<br>`b`: Six finite coefficients b0 to b5, row by row, units degree^-i. | `sapm_iam` |
| `SOLAR.TABLE_IAM` | `aoi`: Incidence angle in degrees, finite in [0, 180].<br>`angles`: At least two strictly rising finite degrees in [0, 90], row by row.<br>`values`: Matching finite dimensionless values >= 0, row by row. | `table_iam` |
| `SOLAR.SPA_GEOCENTRIC` | `jd`: UT Julian day in days, finite in [990557.5, 3912880.5].<br>`delta_t`: TT minus UT in seconds, finite in [-8000, 8000]. | `spa_geocentric` |
| `SOLAR.SPA_TOPOCENTRIC` | `geocentric`: Eleven cells in SPA field order: heliocentric_longitude, heliocentric_latitude, radius_vector, nutation_longitude, nutation_obliquity, true_obliquity, apparent_longitude, apparent_sidereal_time, right_ascension, declination, equation_of_time; right_ascension and apparent_sidereal_time finite degrees, declination [-90,90] degrees, radius_vector > 0 AU; other fields unused.<br>`site`: Six finite cells: latitude [-90,90] degrees, longitude [-180,180] degrees, elevation >= -6500000 m, pressure (0,5000] mbar, temperature [-273,6000] °C, atmospheric_refraction [-5,5] degrees. | `spa_topocentric` |
| `SOLAR.SOLAR_POSITION` | `jd`: UT Julian day in days, finite in [990557.5, 3912880.5].<br>`delta_t`: TT minus UT in seconds, finite in [-8000, 8000].<br>`site`: Six finite cells: latitude [-90,90] degrees, longitude [-180,180] degrees, elevation >= -6500000 m, pressure (0,5000] mbar, temperature [-273,6000] °C, atmospheric_refraction [-5,5] degrees. | `solar_position` |
| `SOLAR.SUN_RISE_TRANSIT_SET` | `jd_0h_ut`: Midnight UT Julian day ending in .5; neighbouring TT midnights in SPA range.<br>`delta_t`: TT minus UT in seconds, finite in [-8000, 8000].<br>`site`: Six finite cells: latitude [-90,90] degrees, longitude [-180,180] degrees, elevation >= -6500000 m, pressure (0,5000] mbar, temperature [-273,6000] °C, atmospheric_refraction [-5,5] degrees. | `sun_rise_transit_set` |
| `SOLAR.HOUR_ANGLE` | `hours_ut`: UT hours, finite in [0, 24].<br>`longitude`: East longitude in degrees, finite in [-180, 180].<br>`equation_of_time`: Equation of time in minutes, finite in [-30, 30]. | `hour_angle` |
| `SOLAR.ANALYTIC_SUN_POSITION` | `latitude`: Latitude in degrees, finite in [-90, 90].<br>`declination`: Declination in degrees, finite in [-24, 24].<br>`hour_angle`: Hour angle in degrees, finite in [-180, 180]. | `analytic_sun_position` |
| `SOLAR.SUNSET_HOUR_ANGLE` | `latitude`: Latitude in degrees, finite in [-90, 90].<br>`declination`: Declination in degrees, finite in [-24, 24]. | `sunset_hour_angle` |
| `SOLAR.DAILY_EXTRATERRESTRIAL_HORIZONTAL` | `latitude`: Latitude in degrees, finite in [-90, 90].<br>`declination`: Declination in degrees, finite in [-24, 24].<br>`dni_extra`: Extraterrestrial normal irradiance in W/m², finite >= 0. | `daily_extraterrestrial_horizontal` |
| `SOLAR.JULIAN_DAY` | `year`: Astronomical integer year in [-2000, 6000].<br>`month`: Integer month in [1, 12].<br>`day`: Day of month including fraction, finite in [1, 32). | `julian_day` |
| `SOLAR.UNIX_TO_JULIAN_DAY` | `seconds`: Seconds since Unix epoch UTC, finite. | `unix_to_julian_day` |
| `SOLAR.ISOTROPIC_SKY_DIFFUSE` | `surface_tilt`: Tilt in degrees, finite in [0, 180].<br>`dhi`: Diffuse horizontal irradiance in W/m², finite >= 0. | `isotropic_sky_diffuse` |
| `SOLAR.GROUND_DIFFUSE` | `surface_tilt`: Tilt in degrees, finite in [0, 180].<br>`ghi`: Global horizontal irradiance in W/m², finite >= 0.<br>`albedo`: Dimensionless ground reflectance, finite in [0, 1]. | `ground_diffuse` |
| `SOLAR.BEAM_COMPONENT` | `surface_tilt`: Tilt in degrees, finite in [0, 180].<br>`surface_azimuth`: Azimuth east of north in degrees, finite in [-360, 360].<br>`solar_zenith`: Zenith in degrees, finite in [0, 180].<br>`solar_azimuth`: Azimuth east of north in degrees, finite in [-360, 360].<br>`dni`: Direct normal irradiance in W/m², finite >= 0. | `beam_component` |
| `SOLAR.HAY_DAVIES_SKY_DIFFUSE` | `surface_tilt`: Tilt in degrees, finite in [0, 180].<br>`surface_azimuth`: Azimuth east of north in degrees, finite in [-360, 360].<br>`solar_zenith`: Zenith in degrees, finite in [0, 180].<br>`solar_azimuth`: Azimuth east of north in degrees, finite in [-360, 360].<br>`dni`: Direct normal irradiance in W/m², finite >= 0.<br>`dhi`: Diffuse horizontal irradiance in W/m², finite >= 0.<br>`dni_extra`: Extraterrestrial normal irradiance in W/m², finite > 0. | `hay_davies_sky_diffuse` |
| `SOLAR.REINDL_SKY_DIFFUSE` | `surface_tilt`: Tilt in degrees, finite in [0, 180].<br>`surface_azimuth`: Azimuth east of north in degrees, finite in [-360, 360].<br>`solar_zenith`: Zenith in degrees, finite in [0, 180].<br>`solar_azimuth`: Azimuth east of north in degrees, finite in [-360, 360].<br>`dni`: Direct normal irradiance in W/m², finite >= 0.<br>`ghi`: Global horizontal irradiance in W/m², finite >= 0.<br>`dhi`: Diffuse horizontal irradiance in W/m², finite >= 0.<br>`dni_extra`: Extraterrestrial normal irradiance in W/m², finite > 0. | `reindl_sky_diffuse` |
| `SOLAR.KLUCHER_SKY_DIFFUSE` | `surface_tilt`: Tilt in degrees, finite in [0, 180].<br>`surface_azimuth`: Azimuth east of north in degrees, finite in [-360, 360].<br>`solar_zenith`: Zenith in degrees, finite in [0, 180].<br>`solar_azimuth`: Azimuth east of north in degrees, finite in [-360, 360].<br>`ghi`: Global horizontal irradiance in W/m², finite >= 0.<br>`dhi`: Diffuse horizontal irradiance in W/m², finite >= 0. | `klucher_sky_diffuse` |
| `SOLAR.KING_SKY_DIFFUSE` | `surface_tilt`: Tilt in degrees, finite in [0, 180].<br>`solar_zenith`: Zenith in degrees, finite in [0, 180].<br>`ghi`: Global horizontal irradiance in W/m², finite >= 0.<br>`dhi`: Diffuse horizontal irradiance in W/m², finite >= 0. | `king_sky_diffuse` |

Range arguments are read row by row, whether supplied as a row, column, or rectangle.
`site` contains six cells in this order: latitude, longitude, elevation, pressure,
temperature, atmospheric_refraction. Pressure here is in mbar (hPa); `ABSOLUTE_AIR_MASS`
uses Pa. `geocentric` contains eleven cells in this order: heliocentric_longitude,
heliocentric_latitude, radius_vector, nutation_longitude, nutation_obliquity,
true_obliquity, apparent_longitude, apparent_sidereal_time, right_ascension,
declination, equation_of_time. Their units are degrees, except radius_vector (AU)
and equation_of_time (minutes). Unused geocentric fields are not validated by the core.
`SAPM_IAM` takes six coefficients. `TABLE_IAM` takes equal-length angle and value ranges.

Matrix results spill horizontally into adjacent cells; leave those cells empty:

| Functions | Result columns in order |
| --- | --- |
| `INEICHEN_PEREZ`, `ERBS`, `BOLAND`, `ORGILL_HOLLANDS` | ghi, dni, dhi (W/m²) |
| `SPA_GEOCENTRIC` | The eleven geocentric fields above |
| `SPA_TOPOCENTRIC`, `SOLAR_POSITION` | hour_angle, right_ascension, declination, elevation_uncorrected, elevation, zenith, azimuth (degrees) |
| `TRACKER_SURFACE` | surface tilt, surface azimuth (degrees) |
| `ANALYTIC_SUN_POSITION` | zenith, azimuth (degrees) |
| `SUN_RISE_TRANSIT_SET` | transit, sunrise, sunset (fractions of a UT day) |

Other functions return one number: temperature in °C, irradiance in W/m², angles in degrees,
Julian day in days, or a dimensionless fraction, index, cosine, modifier, or air mass.
`DAILY_EXTRATERRESTRIAL_HORIZONTAL` returns daily irradiation in Wh/m².
`JULIAN_DAY` uses the Julian calendar before 1582-10-15 and Gregorian thereafter, with
astronomical year numbering. Days past a month's end roll forward; this is not civil-date
validation. `UNIX_TO_JULIAN_DAY` counts seconds since 1970-01-01 UTC without leap seconds.
The caller supplies delta-T (TT minus UT); the add-in has no delta-T model.

## Errors

| Failure | Cell | Hover message |
| --- | --- | --- |
| Core `invalid_input` | `#NUM!` | Original wrapper message, including the input name and reason |
| Core `no_value` (valid input with no finite result) | `#NUM!` | Original reason, such as overflow or no horizon crossing |
| Other `SolarError` status, including `bad_call`, a wrong range size, or an ABI failure | `#VALUE!` | Original wrapper message |

Hover over an error cell to see its message. Error details travel with each call; no
error state is retained between worksheet calls. `#N/A` is an available Office error code
in the runtime adapter, but no current status maps to it. Exceptions that are not
`SolarError` pass through unchanged; the mapping does not turn arbitrary JavaScript
exceptions into numeric errors. An uninitialized engine is one such exception.

For example, `RELATIVE_AIR_MASS` accepts zenith in [0, 180] degrees but returns `#NUM!`
above 90 degrees because the model has no value below the horizon. Haurwitz irradiance
is zero at night. Valid angles can therefore have different outcomes for different models.

## How it works

Excel opens the shared runtime page `excel/src/functions.html`. It loads Office.js and
`register.js`. After `Office.onReady`, the runtime fetches `solar.wasm`, passes its bytes
to the local wrapper `wasm/js/solar.js`, calls `setEngine`, installs an Office error factory,
and associates each uppercase id with its exported TypeScript function.

The generated `excel/generated/functions.json` describes function names, arguments and
matrix results for Excel. `excel/tools/addin.mjs functions-json --check` compares it with
the JSDoc without changing the file. Do not edit generated metadata by hand.

The manifest requests CustomFunctionsRuntime 1.1 and SharedRuntime 1.1, a long-lived shared
runtime and namespace `SOLAR`. The wrappers call the `f64` Rust functions through the wasm
ABI. Rust performs the numeric checks and all transcendental math uses `libm`, preserving
the Rust result bits in JavaScript. Worksheet display formatting can show fewer digits.

## Build and sideload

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

   The output includes `excel/manifest.xml`, `excel/src/functions.html`, compiled
   `register.js`, `functions.js`, `engine.js`, `excel/src/solar.wasm`, the generated
   metadata and the JavaScript wasm wrapper. The build checks local manifest resources;
   it does not start a server or contact Office.

3. Serve `target/excel/dist` as the web root over HTTPS on `localhost:3000`, using a
   certificate trusted by the Excel host. The manifest URLs are sideload placeholders,
   for example `https://localhost:3000/excel/src/functions.html`. Preserve the output
   directory structure so that relative imports and the wasm request resolve. Any change
   of host or port must also update the manifest URLs.
4. In an Excel host that supports these runtime requirements and sideloading, use
   Insert > Add-ins > Upload My Add-in and select
   `target/excel/dist/excel/manifest.xml`. Tenant policy and host UI can restrict upload.
   Enter a formula from the example after the runtime loads.
5. The online `office-addin-manifest validate target/excel/dist/excel/manifest.xml` check
   is an owner check with the separately installed validator and network access. The gate
   uses the repository's offline manifest check; it does not run online validation.

No sideload, publication, AppSource submission or npm publication is performed by the gate.

## Lint and tests

Install the JavaScript tools on the host, outside the repository, when needed (owner step):

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
```

`RICEMATH_JS_TOOLS` can select another existing prefix; its default is
`~/.local/share/ricemath-js-tools`. The gate adds the prefix's `node_modules/.bin` to PATH.
The add-in has no runtime npm dependency. The gate never runs `npm install`.

Run the project gate from the repository root:

```sh
nice -n 10 tools/gate.sh
```

The Excel steps are:

- `functions-json --check`: generated metadata equals the JSDoc.
- `tsc --strict --noEmit`: check the source and, when `@types/node` is present, test types.
- ESLint with typescript-eslint strict type rules and `--max-warnings 0`, plus
  `prettier --config excel/package.json --check excel`.
- `node excel/tools/addin.mjs check-manifest`: offline XML, namespace and resource checks.
- `node --experimental-strip-types --test excel/tests/*.test.ts`: dispatch, error mapping,
  native fixture replay, runtime associations, build checks and this document's checks.
- `node excel/tools/addin.mjs build target/excel/dist`: compile and copy the add-in assets.

The gate first builds `target/wasm/solar.wasm` and native fixture results. It sets
`RICEMATH_SOLAR_WASM` and `RICEMATH_SOLAR_RESULTS` for the Excel tests. No Excel host is needed.
Node checks finish in less than one minute. Missing optional tools or the wasm target produce
`SKIPPED:` messages; a successful full gate ends with `GATE GREEN`.

Lint exceptions, if needed, use exactly
`// eslint-disable-next-line <rule> -- <reason>` on the smallest applicable line.
Keep TypeScript erasable and every file under `excel/` prettier clean.

## Example

Run this example from the repository root with the wasm module as its first argument:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/solar.wasm
```

It prints five successful worksheet formulas from different modules at 12 significant
digits and two error cells with their hover messages. The array constant `{1,0}` intentionally
has too few SAPM coefficients. Formula separators shown here use the English Excel locale.
`excel/tests/docs.test.ts` checks this output line by line, naming the document line on a
mismatch. It also checks that the TypeScript block equals the source, that the function table
contains every generated id, and that the required guide sections and README link exist.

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
