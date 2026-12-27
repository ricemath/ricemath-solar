# ricemath-solar, for Excel
**Languages:** [Rust](https://github.com/ricemath/ricemath-solar/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-solar/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-solar/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-solar/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-solar/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-solar/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-solar/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-solar/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-solar/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-solar/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-solar/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-solar/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-solar/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-solar/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-solar/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-solar/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-solar/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-solar/blob/main/docs/pages/under-construction.md#vb)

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

The batch functions are in the Rust library only.

Not in this language: abs, acos, asin, atan, atan2, cos, degrees, exp, expm1, floor, fromf64, isfinite, isnan, ln, ln1p, max, min, powf, radians, sin, sqrt, tan, tof64, faiman_temperature_batch, pvsyst_temperature_batch, ross_temperature_batch

Excel has its own versions of these basic math helpers, so this add-in does not repeat them.

Each example is two lines: the formula, then `->` and the cell values at 12 significant digits.

| Excel name | Details | What it does |
| --- | --- | --- |
| `SOLAR.SANDIA_MODULE_TEMPERATURE` | [details](#sandia_module_temperature) | Estimates how hot the panel back will get in sunlight. |
| `SOLAR.DELTA_T` | `year` | TT minus UT in seconds |
| `SOLAR.SANDIA_CELL_TEMPERATURE` | [details](#sandia_cell_temperature) | Estimates how hot the cells inside a panel will get in sunlight. |
| `SOLAR.FAIMAN_TEMPERATURE` | [details](#faiman_temperature) | Estimates how hot the panel will get in sunlight. |
| `SOLAR.PVSYST_TEMPERATURE` | [details](#pvsyst_temperature) | Estimates how hot the cells inside a panel will get in sunlight. |
| `SOLAR.ROSS_TEMPERATURE` | [details](#ross_temperature) | Estimates how hot the cells inside a panel will get in sunlight. |
| `SOLAR.NOCT_SIMPLE_TEMPERATURE` | [details](#noct_simple_temperature) | Estimates how hot the cells inside a panel will get in sunlight. |
| `SOLAR.GENERIC_LINEAR_TEMPERATURE` | [details](#generic_linear_temperature) | Estimates how hot the cells inside a panel will get in sunlight. |
| `SOLAR.HAURWITZ_GHI` | [details](#haurwitz_ghi) | Estimates sunlight on level ground when the sky is clear. |
| `SOLAR.INEICHEN_PEREZ` | [details](#ineichen_perez) | Estimates direct and scattered sunlight under a clear sky. |
| `SOLAR.CLEARNESS_INDEX` | [details](#clearness_index) | Compares sunlight on level ground with sunlight before it enters the air. |
| `SOLAR.ERBS_DIFFUSE_FRACTION` | [details](#erbs_diffuse_fraction) | Estimates the share of sunlight that comes from the sky rather than straight from the Sun. |
| `SOLAR.ERBS` | [details](#erbs) | Splits measured sunlight on level ground into direct and scattered parts. |
| `SOLAR.BOLAND_DIFFUSE_FRACTION` | [details](#boland_diffuse_fraction) | Estimates the share of sunlight that comes from the sky rather than straight from the Sun. |
| `SOLAR.BOLAND` | [details](#boland) | Splits measured sunlight on level ground into direct and scattered parts. |
| `SOLAR.ORGILL_HOLLANDS_DIFFUSE_FRACTION` | [details](#orgill_hollands_diffuse_fraction) | Estimates the share of sunlight that comes from the sky rather than straight from the Sun. |
| `SOLAR.ORGILL_HOLLANDS` | [details](#orgill_hollands) | Splits measured sunlight on level ground into direct and scattered parts. |
| `SOLAR.CLOSURE_DNI` | [details](#closure_dni) | Finds direct sunlight when total and scattered sunlight are known. |
| `SOLAR.CLOSURE_GHI` | [details](#closure_ghi) | Finds total sunlight on level ground from direct and scattered light. |
| `SOLAR.CLOSURE_DHI` | [details](#closure_dhi) | Finds scattered sunlight when total and direct sunlight are known. |
| `SOLAR.CLEARSKY_INDEX` | [details](#clearsky_index) | Compares measured sunlight with a clear-sky estimate. |
| `SOLAR.COS_ANGLE_OF_INCIDENCE` | [details](#cos_angle_of_incidence) | Tells you how directly sunlight strikes a surface. |
| `SOLAR.RELATIVE_AIR_MASS` | [details](#relative_air_mass) | Estimates how much air sunlight passes through. |
| `SOLAR.ABSOLUTE_AIR_MASS` | [details](#absolute_air_mass) | Adjusts the sunlight path through air for local pressure. |
| `SOLAR.EXTRATERRESTRIAL_IRRADIANCE` | [details](#extraterrestrial_irradiance) | Estimates sunlight power outside the air around Earth for a day of the year. |
| `SOLAR.TRACKER_IDEAL_ROTATION` | [details](#tracker_ideal_rotation) | Finds the turn that points a panel toward the Sun around one axis. |
| `SOLAR.TRACKER_ROTATION` | [details](#tracker_rotation) | Finds a panel turn within its movement limits. |
| `SOLAR.TRACKER_SURFACE` | [details](#tracker_surface) | Tells you the slope and direction of a panel after a tracker turns it. |
| `SOLAR.PROFILE_ANGLE` | [details](#profile_angle) | Finds the Sun height in a vertical slice across a panel row. |
| `SOLAR.MASKING_ANGLE` | [details](#masking_angle) | Finds how high the next row blocks the sky from a point on a panel. |
| `SOLAR.ROW_SHADED_FRACTION` | [details](#row_shaded_fraction) | Estimates what part of a panel row is shaded by the row in front. |
| `SOLAR.MASKED_SKY_VIEW_FACTOR` | [details](#masked_sky_view_factor) | Estimates how much sky light remains after another row blocks part of the view. |
| `SOLAR.ASHRAE_IAM` | [details](#ashrae_iam) | Estimates how much light enters a panel when sunlight strikes at an angle. |
| `SOLAR.MARTIN_RUIZ_IAM` | [details](#martin_ruiz_iam) | Estimates how much light enters a panel when sunlight strikes at an angle. |
| `SOLAR.PHYSICAL_IAM` | [details](#physical_iam) | Estimates how much light enters a panel when sunlight strikes at an angle. |
| `SOLAR.SCHLICK_IAM` | [details](#schlick_iam) | Estimates how much light enters a panel when sunlight strikes at an angle. |
| `SOLAR.SAPM_IAM` | [details](#sapm_iam) | Estimates how much light enters a panel when sunlight strikes at an angle. |
| `SOLAR.TABLE_IAM` | [details](#table_iam) | Finds an angle loss factor from your own measurements. |
| `SOLAR.SPA_GEOCENTRIC` | [details](#spa_geocentric) | Finds the Sun position as seen from the centre of Earth. |
| `SOLAR.SPA_TOPOCENTRIC` | [details](#spa_topocentric) | Finds where the Sun appears in the sky at your site. |
| `SOLAR.SOLAR_POSITION` | [details](#solar_position) | Finds where the Sun appears in the sky at a place and time. |
| `SOLAR.SUN_RISE_TRANSIT_SET` | [details](#sun_rise_transit_set) | Estimates sunrise, local solar noon and sunset for one day. |
| `SOLAR.HOUR_ANGLE` | [details](#hour_angle) | Tells you how far the Sun is from local solar noon. |
| `SOLAR.ANALYTIC_SUN_POSITION` | [details](#analytic_sun_position) | Finds a simple Sun direction from its seasonal position and time of day. |
| `SOLAR.SUNSET_HOUR_ANGLE` | [details](#sunset_hour_angle) | Finds how far after solar noon sunset occurs. |
| `SOLAR.DAILY_EXTRATERRESTRIAL_HORIZONTAL` | [details](#daily_extraterrestrial_horizontal) | Estimates the sunlight energy for a whole day before air weakens it. |
| `SOLAR.JULIAN_DAY` | [details](#julian_day) | Turns a calendar date into a continuous day count. |
| `SOLAR.UNIX_TO_JULIAN_DAY` | [details](#unix_to_julian_day) | Turns a computer time stamp into a continuous day count. |
| `SOLAR.ISOTROPIC_SKY_DIFFUSE` | [details](#isotropic_sky_diffuse) | Estimates scattered sky light on a sloped panel. |
| `SOLAR.GROUND_DIFFUSE` | [details](#ground_diffuse) | Estimates light that reflects from the ground onto a panel. |
| `SOLAR.BEAM_COMPONENT` | [details](#beam_component) | Finds direct sunlight power on a panel with a given slope and direction. |
| `SOLAR.HAY_DAVIES_SKY_DIFFUSE` | [details](#hay_davies_sky_diffuse) | Estimates scattered sky light on a sloped panel with extra brightness around the Sun. |
| `SOLAR.REINDL_SKY_DIFFUSE` | [details](#reindl_sky_diffuse) | Estimates scattered sky light on a sloped panel with extra brightness near the Sun and horizon. |
| `SOLAR.PEREZ_SKY_DIFFUSE` | [details](#perez_sky_diffuse) | Estimates scattered sky light on a sloped panel with the Perez 1990 model. |
| `SOLAR.PEREZ_COMPONENTS` | [details](#perez_components) | Gives the even, Sun-side and horizon parts of the Perez sky light. |
| `SOLAR.DESOTO_PARAMETERS` | [details](#desoto_parameters) | Calculates the five circuit values of a solar module at the sunlight and cell temperature you give. |
| `SOLAR.CURRENT_AT_VOLTAGE` | [details](#current_at_voltage) | Calculates the current a solar module gives at a terminal voltage. |
| `SOLAR.VOLTAGE_AT_CURRENT` | [details](#voltage_at_current) | Calculates the voltage a solar module gives at a current. |
| `SOLAR.OPEN_CIRCUIT_VOLTAGE` | [details](#open_circuit_voltage) | Calculates the voltage of a solar module with no current. |
| `SOLAR.SHORT_CIRCUIT_CURRENT` | [details](#short_circuit_current) | Calculates the current of a solar module with no voltage. |
| `SOLAR.MAX_POWER_POINT` | [details](#max_power_point) | Finds the voltage and current where a solar module gives the most power. |
| `SOLAR.KLUCHER_SKY_DIFFUSE` | [details](#klucher_sky_diffuse) | Estimates scattered sky light on a sloped panel with uneven sky brightness. |
| `SOLAR.KING_SKY_DIFFUSE` | [details](#king_sky_diffuse) | Estimates scattered sky light on a sloped panel with a correction based on Sun height. |
| `SOLAR.AIRMASS_KASTEN1966` | [details](#airmass_kasten1966) | Estimates how much air the sunlight crosses compared with a Sun straight overhead. Use it as the air mass input of the DISC model. |
| `SOLAR.DISC_KN` | [details](#disc_kn) | Gives the share of outside-air direct sunlight that reaches the ground in the DISC model. |
| `SOLAR.DISC` | [details](#disc) | Splits measured sunlight on level ground into its direct beam part with the DISC model. |
| `SOLAR.PANEL_ENERGY_DAY` | [details](#panel_energy_day) | Gives clear-sky panel energy for one local day in one row. |

### panel_energy_day

**In plain words:** Gives the clear-sky energy that one panel receives in one day, in one record. Use it when you want the answer for a whole task and not the small functions one by one.

**Call:** `=SOLAR.PANEL_ENERGY_DAY(year,month,day,utc_offset_hours,site,panel,sky,steps)`

**Inputs:** `year`, `month` and `day` give a valid calendar date in the SPA range, years -2000 through 6000. `utc_offset_hours` is local time minus UTC, in [-14, 14]. Ranges are read row by row:

- `site`: six cells, latitude and longitude in degrees, elevation in metres, pressure in hPa, temperature in °C, atmospheric refraction in degrees.
- `panel`: four cells, tilt and azimuth in degrees, area in m², efficiency as a fraction greater than 0 and at most 1.
- `sky`: four cells, Linke turbidity (at least 1), albedo in [0, 1], positive solar constant in W/m², delta_t in seconds.
- `steps`: integer in [24, 86400]. Use 1440 for one-minute steps.

**Result:** One row of nine cells, in this order: beam, sky diffuse, ground reflected, total plane energy, horizontal energy (all Wh/m²), peak irradiance (W/m²), peak local hour, sun hours (h), electrical output (kWh). With no sunlight, peak hour is 0 and sun hours is 0. The 0 sentinel also permits a real peak at hour 0; sun hours distinguishes polar night.

**It fails when:** An input is nonfinite or outside its limits (`#NUM!`, with the argument name), or a range has the wrong cell count (`#VALUE!`).

**Example:** A south-facing 10 m² panel near Munich, at 20% efficiency:

```text
=SOLAR.PANEL_ENERGY_DAY(2026,6,21,1,{48,11,500,954.6,12,0.5667},{30,180,10,0.2},{3,0.2,1361,69.2},1440)
```

The fourth cell is about 8262.164 Wh/m² and the ninth about 16.52433 kWh.

**Method:** Calls the Rust whole-day calculation: solar position, clear sky, Hay-Davies sky light, beam and ground reflection, summed at the middle of each step. It models clear sky throughout the day. There is no measured form. To inspect the effect of uncertain turbidity, call twice with Linke turbidity plus and minus its standard deviation.

### delta_t

**Call:** `=SOLAR.DELTA_T(2000)` returns `63.86`.

**In plain words:** Gives the difference between terrestrial time and universal time, in seconds, for a decimal year. Pass the result as `delta_t` to the Sun position functions.

**Inputs:** `year` is a decimal year, finite and in `[-2000, 6000]`.

**Result:** TT minus UT in seconds. Future values are predictions.

**It fails when:** Invalid years return `#NUM!`, with a message naming `year`.
A nonfinite result also returns `#NUM!`.

**Method:** Uses the polynomial expressions by year range of Espenak and Meeus.

The Node acceptance test checks the displayed example and replays every reference year.

### `SANDIA_MODULE_TEMPERATURE`

- **In plain words:** Estimates how hot the panel back will get in sunlight. Use it to account for sunlight heating and wind cooling.

- **Call:** `=SOLAR.SANDIA_MODULE_TEMPERATURE(poa_global, temp_air, wind_speed, a, b)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `poa_global` | number | W/m² | all sunlight on the panel | at least 0. |
  | `temp_air` | number | °C | surrounding air temperature | any finite value. |
  | `wind_speed` | number | m/s | wind speed | at least 0. |
  | `a` | number | logarithmic fit coefficient | any finite value | a + b × wind_speed is dimensionless. |
  | `b` | range of 6 cells | see meaning | Empirical coefficient in s/m, finite. | see meaning |

- **Result:** Temperature in °C. In Excel the result is one number.
- **Errors:**
  - `#NUM!`: an input is outside its limits, or the result has no finite value. The hover message names the input. Change that input to a value in its limits.
  - `#VALUE!`: a range has the wrong number of cells. Give the range the cell count in the Inputs table.
- **Example:**

  ```text
  =SOLAR.SANDIA_MODULE_TEMPERATURE(800,25,2,-3.47,-0.0594)
  -> 47.1051746388
  ```

- **Method:** Uses the Sandia module model.

### `SANDIA_CELL_TEMPERATURE`

- **In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating and wind cooling.

- **Call:** `=SOLAR.SANDIA_CELL_TEMPERATURE(poa_global, temp_air, wind_speed, a, b, delta_t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `poa_global` | number | W/m² | all sunlight on the panel | at least 0. |
  | `temp_air` | number | °C | surrounding air temperature | any finite value. |
  | `wind_speed` | number | m/s | wind speed | at least 0. |
  | `a` | number | logarithmic fit coefficient | any finite value | a + b × wind_speed is dimensionless. |
  | `b` | range of 6 cells | see meaning | Empirical coefficient in s/m, finite. | see meaning |
  | `delta_t` | number | °C | cell minus module temperature at 1000 W/m² | any finite value. |

- **Result:** Temperature in °C. In Excel the result is one number.
- **Errors:**
  - `#NUM!`: an input is outside its limits, or the result has no finite value. The hover message names the input. Change that input to a value in its limits.
  - `#VALUE!`: a range has the wrong number of cells. Give the range the cell count in the Inputs table.
- **Example:**

  ```text
  =SOLAR.SANDIA_CELL_TEMPERATURE(800,25,2,-3.47,-0.0594,3)
  -> 49.5051746388
  ```

- **Method:** Uses the Sandia module model with the cell temperature offset.

### `FAIMAN_TEMPERATURE`

- **In plain words:** Estimates how hot the panel will get in sunlight. Use it to account for sunlight heating and wind cooling.

- **Call:** `=SOLAR.FAIMAN_TEMPERATURE(poa_global, temp_air, wind_speed, u0, u1)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `poa_global` | number | W/m² | all sunlight on the panel | at least 0. |
  | `temp_air` | number | °C | surrounding air temperature | any finite value. |
  | `wind_speed` | number | m/s | wind speed | at least 0. |
  | `u0` | number | W/(m²·K) | heat loss without wind | greater than 0. |
  | `u1` | number | W/(m²·K) per m/s | added heat loss from wind | at least 0. |

- **Result:** Temperature in °C. In Excel the result is one number.
- **Errors:**
  - `#NUM!`: an input is outside its limits, or the result has no finite value. The hover message names the input. Change that input to a value in its limits.
- **Example:**

  ```text
  =SOLAR.FAIMAN_TEMPERATURE(800,25,2,25,6.84)
  -> 45.6825232678
  ```

- **Method:** Uses the Faiman heat-loss model.

### `PVSYST_TEMPERATURE`

- **In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating and wind cooling.

- **Call:** `=SOLAR.PVSYST_TEMPERATURE(poa_global, temp_air, wind_speed, u_c, u_v, module_efficiency, alpha_absorption)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `poa_global` | number | W/m² | all sunlight on the panel | at least 0. |
  | `temp_air` | number | °C | surrounding air temperature | any finite value. |
  | `wind_speed` | number | m/s | wind speed | at least 0. |
  | `u_c` | number | W/(m²·K) | heat loss without wind | greater than 0. |
  | `u_v` | number | W/(m²·K) per m/s | added heat loss from wind | at least 0. |
  | `module_efficiency` | number | dimensionless | fraction converted to electricity | [0, 1). |
  | `alpha_absorption` | number | dimensionless | fraction of light absorbed | [0, 1]. |

- **Result:** Temperature in °C. In Excel the result is one number.
- **Errors:**
  - `#NUM!`: an input is outside its limits, or the result has no finite value. The hover message names the input. Change that input to a value in its limits.
- **Example:**

  ```text
  =SOLAR.PVSYST_TEMPERATURE(800,25,2,29,0,0.1,0.9)
  -> 47.3448275862
  ```

- **Method:** Uses the PVsyst heat balance.

### `ROSS_TEMPERATURE`

- **In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating with a panel temperature rating.

- **Call:** `=SOLAR.ROSS_TEMPERATURE(poa_global, temp_air, noct)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `poa_global` | number | W/m² | all sunlight on the panel | at least 0. |
  | `temp_air` | number | °C | surrounding air temperature | any finite value. |
  | `noct` | number | °C | nominal operating cell temperature | greater than 20, with a finite difference from 20. |

- **Result:** Temperature in °C. In Excel the result is one number.
- **Errors:**
  - `#NUM!`: an input is outside its limits, or the result has no finite value. The hover message names the input. Change that input to a value in its limits.
- **Example:**

  ```text
  =SOLAR.ROSS_TEMPERATURE(800,25,45)
  -> 50.0000000000
  ```

- **Method:** Uses the Ross NOCT model.

### `NOCT_SIMPLE_TEMPERATURE`

- **In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating with a panel temperature rating.

- **Call:** `=SOLAR.NOCT_SIMPLE_TEMPERATURE(poa_global, temp_air, noct, module_efficiency, transmittance_absorptance)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `poa_global` | number | W/m² | all sunlight on the panel | at least 0. |
  | `temp_air` | number | °C | surrounding air temperature | any finite value. |
  | `noct` | number | °C | nominal operating cell temperature | greater than 20, with a finite difference from 20. |
  | `module_efficiency` | number | dimensionless | fraction converted to electricity | [0, 1). |
  | `transmittance_absorptance` | number | dimensionless | combined glass transmission and cell absorption | [T::MIN_POSITIVE, 1]. |

- **Result:** Temperature in °C. In Excel the result is one number.
- **Errors:**
  - `#NUM!`: an input is outside its limits, or the result has no finite value. The hover message names the input. Change that input to a value in its limits.
- **Example:**

  ```text
  =SOLAR.NOCT_SIMPLE_TEMPERATURE(800,25,45,0.15,0.9)
  -> 45.8333333333
  ```

- **Method:** Uses the simple NOCT heat balance.

### `GENERIC_LINEAR_TEMPERATURE`

- **In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating and wind cooling.

- **Call:** `=SOLAR.GENERIC_LINEAR_TEMPERATURE(poa_global, temp_air, wind_speed, u_const, du_wind, module_efficiency, absorptance)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `poa_global` | number | W/m² | all sunlight on the panel | at least 0. |
  | `temp_air` | number | °C | surrounding air temperature | any finite value. |
  | `wind_speed` | number | m/s | wind speed | at least 0. |
  | `u_const` | number | W/(m²·K) | heat loss without wind | greater than 0. |
  | `du_wind` | number | W/(m²·K) per m/s | added heat loss from wind | at least 0. |
  | `module_efficiency` | number | dimensionless | fraction converted to electricity | [0, 1). |
  | `absorptance` | number | dimensionless | fraction absorbed | [T::MIN_POSITIVE, 1]. |

- **Result:** Temperature in °C. In Excel the result is one number.
- **Errors:**
  - `#NUM!`: an input is outside its limits, or the result has no finite value. The hover message names the input. Change that input to a value in its limits.
- **Example:**

  ```text
  =SOLAR.GENERIC_LINEAR_TEMPERATURE(800,25,2,25,6.84,0.15,0.9)
  -> 40.5118924509
  ```

- **Method:** Uses the linear absorbed-power heat balance.

### `HAURWITZ_GHI`

- **In plain words:** Estimates sunlight on level ground when the sky is clear. Use it when only the Sun height is available.

- **Call:** `=SOLAR.HAURWITZ_GHI(zenith)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `zenith` | number | degrees from vertical | Sun position | [0, 180]. |

- **Result:** GHI in W/m²; zero at zenith at least 90 degrees. In Excel the result is one number.
- **Errors:**
  - `#NUM!`: an input is outside its limits, or the result has no finite value. The hover message names the input. Change that input to a value in its limits.
- **Example:**

  ```text
  =SOLAR.HAURWITZ_GHI(30)
  -> 888.271335291
  ```

- **Method:** Uses the Haurwitz clear-sky model.

### `INEICHEN_PEREZ`

- **In plain words:** Estimates direct and scattered sunlight under a clear sky. Use it when you know the site height and air clarity.

- **Call:** `=SOLAR.INEICHEN_PEREZ(zenith, air_mass, linke_turbidity, altitude, dni_extra)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `zenith` | number | degrees from vertical | Sun position | [0, 180]. |
  | `air_mass` | number | dimensionless | pressure-corrected air mass | greater than 0. |
  | `linke_turbidity` | number | dimensionless | air weakening factor | at least 1. |
  | `altitude` | number | m above sea level | site height | [-1000, 10000]. |
  | `dni_extra` | number | W/m² | direct sunlight outside the atmosphere | greater than 0. |

- **Result:** `Components` with ghi, dni and dhi in W/m²; all zero at zenith at least 90 degrees. In Excel the result fills a row of adjacent cells: ghi, dni, dhi (W/m²). Leave the cells to the right empty.
- **Errors:**
  - `#NUM!`: an input is outside its limits, or the result has no finite value. The hover message names the input. Change that input to a value in its limits.
- **Example:**

  ```text
  =SOLAR.INEICHEN_PEREZ(30,1.15,3,100,1361)
  -> 895.626771963, 917.360511695, 101.169264407
  ```

- **Method:** Uses Ineichen and Perez without the Perez enhancement factor.

### `CLEARNESS_INDEX`

- **In plain words:** Compares sunlight on level ground with sunlight before it enters the air. Use it to estimate the share of scattered light.

- **Call:** `=SOLAR.CLEARNESS_INDEX(ghi, zenith, dni_extra)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `ghi` | number | W/m² | all sunlight on a horizontal surface | at least 0. |
  | `zenith` | number | degrees from vertical | Sun position | [0, 180]. |
  | `dni_extra` | number | W/m² | direct sunlight outside the atmosphere | greater than 0. |

- **Result:** Clearness index, dimensionless, capped at 1. In Excel the result is one number.
- **Errors:**
  - `#NUM!`: an input is outside its limits, or the result has no finite value. The hover message names the input. Change that input to a value in its limits.
- **Example:**

  ```text
  =SOLAR.CLEARNESS_INDEX(600,30,1361)
  -> 0.509052404870
  ```

- **Method:** Uses a zenith cosine floor of 0.065 and caps the ratio.

### `ERBS_DIFFUSE_FRACTION`

- **In plain words:** Estimates the share of sunlight that comes from the sky rather than straight from the Sun. Use it with an existing clearness index and the Erbs model.

- **Call:** `=SOLAR.ERBS_DIFFUSE_FRACTION(clearness_index)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `clearness_index` | number | dimensionless | sunlight fraction relative to outside the atmosphere | [0, 1]. |

- **Result:** Diffuse fraction, dimensionless. In Excel the result is one number.
- **Errors:**
  - `#NUM!`: an input is outside its limits, or the result has no finite value. The hover message names the input. Change that input to a value in its limits.
- **Example:**

  ```text
  =SOLAR.ERBS_DIFFUSE_FRACTION(0.5)
  -> 0.659150000000
  ```

- **Method:** Uses the Erbs diffuse-fraction fit.

### `ERBS`

- **In plain words:** Splits measured sunlight on level ground into direct and scattered parts. Use it when you have total sunlight but need both parts with the Erbs model.

- **Call:** `=SOLAR.ERBS(ghi, zenith, dni_extra)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `ghi` | number | W/m² | all sunlight on a horizontal surface | at least 0. |
  | `zenith` | number | degrees from vertical | Sun position | [0, 180]. |
  | `dni_extra` | number | W/m² | direct sunlight outside the atmosphere | greater than 0. |

- **Result:** `Components` with ghi, dni and dhi in the input irradiance unit; at zenith at least 87 degrees dni is zero and dhi equals ghi. In Excel the result fills a row of adjacent cells: ghi, dni, dhi (W/m²). Leave the cells to the right empty.
- **Errors:**
  - `#NUM!`: an input is outside its limits, or the result has no finite value. The hover message names the input. Change that input to a value in its limits.
- **Example:**

  ```text
  =SOLAR.ERBS(600,30,1361)
  -> 600.000000000, 249.324162013, 384.078941920
  ```

- **Method:** Applies the Erbs diffuse fraction and the 87-degree direct-light cutoff.

### `BOLAND_DIFFUSE_FRACTION`

- **In plain words:** Estimates the share of sunlight that comes from the sky rather than straight from the Sun. Use it with an existing clearness index and the Boland model.

- **Call:** `=SOLAR.BOLAND_DIFFUSE_FRACTION(clearness_index, a, b)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `clearness_index` | number | dimensionless | sunlight fraction relative to outside the atmosphere | [0, 1]. |
  | `a` | number | dimensionless | model fit coefficient | any finite value. |
  | `b` | range of 6 cells | see meaning | Fit coefficient, dimensionless, finite. | see meaning |

- **Result:** Diffuse fraction, dimensionless. In Excel the result is one number.
- **Errors:**
  - `#NUM!`: an input is outside its limits, or the result has no finite value. The hover message names the input. Change that input to a value in its limits.
  - `#VALUE!`: a range has the wrong number of cells. Give the range the cell count in the Inputs table.
- **Example:**

  ```text
  =SOLAR.BOLAND_DIFFUSE_FRACTION(0.5,8.645,0.613)
  -> 0.726489695185
  ```

- **Method:** Uses the Boland diffuse-fraction fit.

### `BOLAND`

- **In plain words:** Splits measured sunlight on level ground into direct and scattered parts. Use it when you have total sunlight but need both parts with the Boland model.

- **Call:** `=SOLAR.BOLAND(ghi, zenith, dni_extra, a, b)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `ghi` | number | W/m² | all sunlight on a horizontal surface | at least 0. |
  | `zenith` | number | degrees from vertical | Sun position | [0, 180]. |
  | `dni_extra` | number | W/m² | direct sunlight outside the atmosphere | greater than 0. |
  | `a` | number | dimensionless | model fit coefficient | any finite value. |
  | `b` | range of 6 cells | see meaning | Fit coefficient, dimensionless, finite. | see meaning |

- **Result:** `Components` with ghi, dni and dhi in the input irradiance unit; at zenith at least 87 degrees dni is zero and dhi equals ghi. In Excel the result fills a row of adjacent cells: ghi, dni, dhi (W/m²). Leave the cells to the right empty.
- **Errors:**
  - `#NUM!`: an input is outside its limits, or the result has no finite value. The hover message names the input. Change that input to a value in its limits.
  - `#VALUE!`: a range has the wrong number of cells. Give the range the cell count in the Inputs table.
- **Example:**

  ```text
  =SOLAR.BOLAND(600,30,1361,8.645,0.613)
  -> 600.000000000, 200.455601864, 426.400356455
  ```

- **Method:** Applies the Boland diffuse fraction and the 87-degree direct-light cutoff.

### `ORGILL_HOLLANDS_DIFFUSE_FRACTION`

- **In plain words:** Estimates the share of sunlight that comes from the sky rather than straight from the Sun. Use it with an existing clearness index and the Orgill and Hollands model.

- **Call:** `=SOLAR.ORGILL_HOLLANDS_DIFFUSE_FRACTION(clearness_index)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `clearness_index` | number | dimensionless | sunlight fraction relative to outside the atmosphere | [0, 1]. |

- **Result:** Diffuse fraction, dimensionless. In Excel the result is one number.
- **Errors:**
  - `#NUM!`: an input is outside its limits, or the result has no finite value. The hover message names the input. Change that input to a value in its limits.
- **Example:**

  ```text
  =SOLAR.ORGILL_HOLLANDS_DIFFUSE_FRACTION(0.5)
  -> 0.637000000000
  ```

- **Method:** Uses the Orgill and Hollands diffuse-fraction fit.

### `ORGILL_HOLLANDS`

- **In plain words:** Splits measured sunlight on level ground into direct and scattered parts. Use it when you have total sunlight but need both parts with the Orgill and Hollands model.

- **Call:** `=SOLAR.ORGILL_HOLLANDS(ghi, zenith, dni_extra)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `ghi` | number | W/m² | all sunlight on a horizontal surface | at least 0. |
  | `zenith` | number | degrees from vertical | Sun position | [0, 180]. |
  | `dni_extra` | number | W/m² | direct sunlight outside the atmosphere | greater than 0. |

- **Result:** `Components` with ghi, dni and dhi in the input irradiance unit; at zenith at least 87 degrees dni is zero and dhi equals ghi. In Excel the result fills a row of adjacent cells: ghi, dni, dhi (W/m²). Leave the cells to the right empty.
- **Errors:**
  - `#NUM!`: an input is outside its limits, or the result has no finite value. The hover message names the input. Change that input to a value in its limits.
- **Example:**

  ```text
  =SOLAR.ORGILL_HOLLANDS(600,30,1361)
  -> 600.000000000, 263.033686980, 372.206145024
  ```

- **Method:** Applies the Orgill and Hollands diffuse fraction and the 87-degree direct-light cutoff.

### `CLOSURE_DNI`

- **In plain words:** Finds direct sunlight when total and scattered sunlight are known. Use it to fill a missing measurement.

- **Call:** `=SOLAR.CLOSURE_DNI(ghi, dhi, zenith)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `ghi` | number | W/m² | all sunlight on a horizontal surface | at least 0. |
  | `dhi` | number | W/m² | scattered horizontal sunlight | [0, ghi]. |
  | `zenith` | number | degrees from vertical | Sun position | [0, 180]. |

- **Result:** DNI in the input irradiance unit. In Excel the result is one number.
- **Errors:**
  - `#NUM!`: an input is outside its limits, or the result has no finite value. The hover message names the input. Change that input to a value in its limits.
- **Example:**

  ```text
  =SOLAR.CLOSURE_DNI(600,100,30)
  -> 577.350269190
  ```

- **Method:** Solves the horizontal light balance for direct normal light.

### `CLOSURE_GHI`

- **In plain words:** Finds total sunlight on level ground from direct and scattered light. Use it to combine the two measured parts.

- **Call:** `=SOLAR.CLOSURE_GHI(dni, dhi, zenith)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `dni` | number | W/m² | direct sunlight on a surface facing the Sun | at least 0. |
  | `dhi` | number | W/m² | scattered sunlight on a horizontal surface | at least 0. |
  | `zenith` | number | degrees from vertical | Sun position | [0, 180]. |

- **Result:** GHI in the input irradiance unit. In Excel the result is one number.
- **Errors:**
  - `#NUM!`: an input is outside its limits, or the result has no finite value. The hover message names the input. Change that input to a value in its limits.
- **Example:**

  ```text
  =SOLAR.CLOSURE_GHI(500,100,30)
  -> 533.012701892
  ```

- **Method:** Adds scattered light to the nonnegative horizontal projection of direct light.

### `CLOSURE_DHI`

- **In plain words:** Finds scattered sunlight when total and direct sunlight are known. Use it to fill a missing measurement.

- **Call:** `=SOLAR.CLOSURE_DHI(ghi, dni, zenith)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `ghi` | number | W/m² | all sunlight on a horizontal surface | at least 0. |
  | `dni` | number | W/m² | direct sunlight on a surface facing the Sun | at least 0. |
  | `zenith` | number | degrees from vertical | Sun position | [0, 180]. |

- **Result:** DHI in the input irradiance unit. In Excel the result is one number.
- **Errors:**
  - `#NUM!`: an input is outside its limits, or the result has no finite value. The hover message names the input. Change that input to a value in its limits.
- **Example:**

  ```text
  =SOLAR.CLOSURE_DHI(600,500,30)
  -> 166.987298108
  ```

- **Method:** Subtracts the nonnegative horizontal projection of direct light from total light.

### `CLEARSKY_INDEX`

- **In plain words:** Compares measured sunlight with a clear-sky estimate. Use it to see how much clouds reduce sunlight.

- **Call:** `=SOLAR.CLEARSKY_INDEX(ghi, clearsky_ghi, max_index)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `ghi` | number | W/m² | all sunlight on a horizontal surface | at least 0. |
  | `clearsky_ghi` | number | W/m² | modelled clear-sky horizontal sunlight | at least 0. |
  | `max_index` | number | dimensionless | upper limit for the returned ratio | greater than 0. |

- **Result:** Dimensionless ratio capped at max_index; zero if clearsky_ghi is zero. In Excel the result is one number.
- **Errors:**
  - `#NUM!`: an input is outside its limits, or the result has no finite value. The hover message names the input. Change that input to a value in its limits.
- **Example:**

  ```text
  =SOLAR.CLEARSKY_INDEX(600,800,2)
  -> 0.750000000000
  ```

- **Method:** Divides measured GHI by clear-sky GHI and caps the ratio.

### `COS_ANGLE_OF_INCIDENCE`

- **In plain words:** Tells you how directly sunlight strikes a surface. Use it to compare panel directions.

- **Call:** `=SOLAR.COS_ANGLE_OF_INCIDENCE(surface_tilt, surface_azimuth, solar_zenith, solar_azimuth)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `surface_tilt` | number | degrees | surface slope | [0, 180]. |
  | `surface_azimuth` | number | degrees eastward from north | surface direction | [-360, 360]. |
  | `solar_zenith` | number | degrees from vertical | Sun position | [0, 180]. |
  | `solar_azimuth` | number | degrees eastward from north | Sun direction | [-360, 360]. |

- **Result:** Dimensionless cosine in [-1, 1]; negative means the Sun is behind the surface. In Excel the result is one number.
- **Errors:**
  - `#NUM!`: an input is outside its limits, or the result has no finite value. The hover message names the input. Change that input to a value in its limits.
- **Example:**

  ```text
  =SOLAR.COS_ANGLE_OF_INCIDENCE(30,180,40,170)
  -> 0.979925058949
  ```

- **Method:** Takes the dot product of the Sun direction and the surface normal.

### `RELATIVE_AIR_MASS`

- **In plain words:** Estimates how much air sunlight passes through. Use it to estimate how strongly the air weakens sunlight.

- **Call:** `=SOLAR.RELATIVE_AIR_MASS(zenith)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `zenith` | number | degrees from vertical | Sun position | [0, 180]. |

- **Result:** Relative air mass, dimensionless. In Excel the result is one number.
- **Errors:**
  - `#NUM!`: an input is outside its limits, or the result has no finite value. The hover message names the input. Change that input to a value in its limits.
  - Note from the library: Zenith is not finite or outside [0, 180], or the Sun is below the horizon (zenith greater than 90 degrees).
- **Example:**

  ```text
  =SOLAR.RELATIVE_AIR_MASS(30)
  -> 1.15399223336
  ```

- **Method:** Uses the Kasten and Young model.

### `ABSOLUTE_AIR_MASS`

- **In plain words:** Adjusts the sunlight path through air for local pressure. Use it at a site above or below sea level.

- **Call:** `=SOLAR.ABSOLUTE_AIR_MASS(relative_air_mass, pressure)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `relative_air_mass` | number | dimensionless | uncorrected air mass | greater than 0. |
  | `pressure` | number | Pa | local air pressure | greater than 0. |

- **Result:** Pressure-corrected air mass, dimensionless. In Excel the result is one number.
- **Errors:**
  - `#NUM!`: an input is outside its limits, or the result has no finite value. The hover message names the input. Change that input to a value in its limits.
- **Example:**

  ```text
  =SOLAR.ABSOLUTE_AIR_MASS(1.15,101325)
  -> 1.15000000000
  ```

- **Method:** Scales relative air mass by pressure relative to 101325 Pa.

### `EXTRATERRESTRIAL_IRRADIANCE`

- **In plain words:** Estimates sunlight power outside the air around Earth for a day of the year. Use it as the starting light level for a sunlight model.

- **Call:** `=SOLAR.EXTRATERRESTRIAL_IRRADIANCE(day_of_year, solar_constant)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `day_of_year` | number | days | January 1 at midnight is 1 | [1, 367). |
  | `solar_constant` | number | W/m² | reference sunlight power | greater than 0. |

- **Result:** Direct normal irradiance in W/m². In Excel the result is one number.
- **Errors:**
  - `#NUM!`: an input is outside its limits, or the result has no finite value. The hover message names the input. Change that input to a value in its limits.
- **Example:**

  ```text
  =SOLAR.EXTRATERRESTRIAL_IRRADIANCE(172,1361)
  -> 1316.68963435
  ```

- **Method:** Uses the Spencer seasonal series.

### `TRACKER_IDEAL_ROTATION`

- **In plain words:** Finds the turn that points a panel toward the Sun around one axis. Use it before you apply movement limits or row shade control.

- **Call:** `=SOLAR.TRACKER_IDEAL_ROTATION(solar_zenith, solar_azimuth, axis_tilt, axis_azimuth)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `solar_zenith` | number | degrees from vertical | Sun position | [0, 180]. |
  | `solar_azimuth` | number | degrees eastward from north | Sun direction | [-360, 360]. |
  | `axis_tilt` | number | degrees | axis slope above horizontal | [0, 90). |
  | `axis_azimuth` | number | degrees eastward from north | direction in which axis rises | [-360, 360]. |

- **Result:** Rotation in degrees; positive is clockwise when looking along the axis azimuth. In Excel the result is one number.
- **Errors:**
  - `#NUM!`: an input is outside its limits, or the result has no finite value. The hover message names the input. Change that input to a value in its limits.
- **Example:**

  ```text
  =SOLAR.TRACKER_IDEAL_ROTATION(40,100,0,180)
  -> -39.5686869552
  ```

- **Method:** Projects the Sun direction into the tracker frame.

### `TRACKER_ROTATION`

- **In plain words:** Finds a panel turn within its movement limits. You can also reduce shade between rows.

- **Call:** `=SOLAR.TRACKER_ROTATION(solar_zenith, solar_azimuth, axis_tilt, axis_azimuth, max_angle, gcr, backtrack)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `solar_zenith` | number | degrees from vertical | Sun position | [0, 180]. |
  | `solar_azimuth` | number | degrees eastward from north | Sun direction | [-360, 360]. |
  | `axis_tilt` | number | degrees | axis slope above horizontal | [0, 90). |
  | `axis_azimuth` | number | degrees eastward from north | direction in which axis rises | [-360, 360]. |
  | `max_angle` | number | degrees | maximum movement each way | (0, 90]. |
  | `gcr` | number | dimensionless | row width divided by row spacing | (0, 1]. |
  | `backtrack` | TRUE, FALSE or number | boolean, no unit | TRUE or nonzero enables backtracking; FALSE or zero disables it | true enables row shade control, false disables it. |

- **Result:** Rotation in degrees, within ±max_angle. In Excel the result is one number.
- **Errors:**
  - `#NUM!`: an input is outside its limits, or the result has no finite value. The hover message names the input. Change that input to a value in its limits.
- **Example:**

  ```text
  =SOLAR.TRACKER_ROTATION(40,100,0,180,60,0.35,TRUE)
  -> -39.5686869552
  ```

- **Method:** Applies optional backtracking to the ideal turn, then limits the movement.

### `TRACKER_SURFACE`

- **In plain words:** Tells you the slope and direction of a panel after a tracker turns it. Use these angles to calculate light on the panel.

- **Call:** `=SOLAR.TRACKER_SURFACE(rotation, axis_tilt, axis_azimuth)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `rotation` | number | degrees | tracker turn | [-180, 180]. |
  | `axis_tilt` | number | degrees | axis slope above horizontal | [0, 90). |
  | `axis_azimuth` | number | degrees eastward from north | direction in which axis rises | [-360, 360]. |

- **Result:** Pair (tilt, azimuth) in degrees; azimuth [0, 360). In Excel the result fills a row of adjacent cells: surface tilt, surface azimuth (degrees). Leave the cells to the right empty.
- **Errors:**
  - `#NUM!`: an input is outside its limits, or the result has no finite value. The hover message names the input. Change that input to a value in its limits.
- **Example:**

  ```text
  =SOLAR.TRACKER_SURFACE(20,0,180)
  -> 20.0000000000, 270.000000000
  ```

- **Method:** Rotates the panel normal around the tracker axis.

### `PROFILE_ANGLE`

- **In plain words:** Finds the Sun height in a vertical slice across a panel row. Use it to calculate shade from the row in front.

- **Call:** `=SOLAR.PROFILE_ANGLE(solar_zenith, solar_azimuth, surface_azimuth)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `solar_zenith` | number | degrees from vertical | Sun position | [0, 180]. |
  | `solar_azimuth` | number | degrees eastward from north | Sun direction | [-360, 360]. |
  | `surface_azimuth` | number | degrees eastward from north | surface direction | [-360, 360]. |

- **Result:** Profile angle in degrees. In Excel the result is one number.
- **Errors:**
  - `#NUM!`: an input is outside its limits, or the result has no finite value. The hover message names the input. Change that input to a value in its limits.
- **Example:**

  ```text
  =SOLAR.PROFILE_ANGLE(40,100,180)
  -> 81.7098798494
  ```

- **Method:** Projects the Sun direction onto the vertical plane across the row.

### `MASKING_ANGLE`

- **In plain words:** Finds how high the next row blocks the sky from a point on a panel. Use it to estimate lost sky light.

- **Call:** `=SOLAR.MASKING_ANGLE(surface_tilt, gcr, slant_height)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `surface_tilt` | number | degrees | row slope | [0, 90]. |
  | `gcr` | number | dimensionless | row width divided by row spacing | (0, 1]. |
  | `slant_height` | number | dimensionless | point height along the panel, 0 at bottom and 1 at top | [0, 1]. |

- **Result:** Masking angle in degrees. In Excel the result is one number.
- **Errors:**
  - `#NUM!`: an input is outside its limits, or the result has no finite value. The hover message names the input. Change that input to a value in its limits.
- **Example:**

  ```text
  =SOLAR.MASKING_ANGLE(30,0.4,0.5)
  -> 6.89636793223
  ```

- **Method:** Uses the line from the panel point to the neighbouring row edge.

### `ROW_SHADED_FRACTION`

- **In plain words:** Estimates what part of a panel row is shaded by the row in front. Use it for long rows on flat ground.

- **Call:** `=SOLAR.ROW_SHADED_FRACTION(profile_angle, surface_tilt, gcr)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `profile_angle` | number | degrees | Sun height in the row slice | [0, 180]. |
  | `surface_tilt` | number | degrees | row slope | [0, 90]. |
  | `gcr` | number | dimensionless | row width divided by row spacing | (0, 1]. |

- **Result:** Shaded fraction, dimensionless, [0, 1]. In Excel the result is one number.
- **Errors:**
  - `#NUM!`: an input is outside its limits, or the result has no finite value. The hover message names the input. Change that input to a value in its limits.
- **Example:**

  ```text
  =SOLAR.ROW_SHADED_FRACTION(40,30,0.4)
  -> 0.00000000000
  ```

- **Method:** Intersects the Sun ray with the next row in a vertical slice.

### `MASKED_SKY_VIEW_FACTOR`

- **In plain words:** Estimates how much sky light remains after another row blocks part of the view. Use it to reduce sky light on a fixed row.

- **Call:** `=SOLAR.MASKED_SKY_VIEW_FACTOR(surface_tilt, masking_angle)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `surface_tilt` | number | degrees | row slope | [0, 90]. |
  | `masking_angle` | number | degrees | obstruction height | [0, 90]. |

- **Result:** Sky view factor, dimensionless. In Excel the result is one number.
- **Errors:**
  - `#NUM!`: an input is outside its limits, or the result has no finite value. The hover message names the input. Change that input to a value in its limits.
- **Example:**

  ```text
  =SOLAR.MASKED_SKY_VIEW_FACTOR(30,10)
  -> 0.883022221559
  ```

- **Method:** Uses the cosine half-angle form for the visible sky.

### `ASHRAE_IAM`

- **In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the ASHRAE model to adjust direct light for this loss.

- **Call:** `=SOLAR.ASHRAE_IAM(aoi, b0)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `aoi` | number | degrees from the surface normal | light entry angle | [0, 180]. |
  | `b0` | number | dimensionless | angle-loss coefficient | at least 0. |

- **Result:** IAM, dimensionless; zero at AOI at least 90 degrees. In Excel the result is one number.
- **Errors:**
  - `#NUM!`: an input is outside its limits, or the result has no finite value. The hover message names the input. Change that input to a value in its limits.
- **Example:**

  ```text
  =SOLAR.ASHRAE_IAM(40,0.05)
  -> 0.984729635533
  ```

- **Method:** Uses the ASHRAE light-entry fit based on the incidence angle cosine.

### `MARTIN_RUIZ_IAM`

- **In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the Martin and Ruiz model to adjust direct light for this loss.

- **Call:** `=SOLAR.MARTIN_RUIZ_IAM(aoi, a_r)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `aoi` | number | degrees from the surface normal | light entry angle | [0, 180]. |
  | `a_r` | number | dimensionless | angle-loss coefficient | greater than 0. |

- **Result:** IAM, dimensionless; zero at AOI at least 90 degrees. In Excel the result is one number.
- **Errors:**
  - `#NUM!`: an input is outside its limits, or the result has no finite value. The hover message names the input. Change that input to a value in its limits.
- **Example:**

  ```text
  =SOLAR.MARTIN_RUIZ_IAM(40,0.16)
  -> 0.993587124255
  ```

- **Method:** Uses the Martin and Ruiz angle-loss model.

### `PHYSICAL_IAM`

- **In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the physical glass model to adjust direct light for this loss.

- **Call:** `=SOLAR.PHYSICAL_IAM(aoi, n, extinction, thickness)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `aoi` | number | degrees from the surface normal | light entry angle | [0, 180]. |
  | `n` | number | dimensionless | glass refractive index | at least 1. |
  | `extinction` | number | 1/m | glass light absorption rate | at least 0. |
  | `thickness` | number | m | glass thickness | at least 0. |

- **Result:** IAM, dimensionless; zero at AOI at least 90 degrees. In Excel the result is one number.
- **Errors:**
  - `#NUM!`: an input is outside its limits, or the result has no finite value. The hover message names the input. Change that input to a value in its limits.
- **Example:**

  ```text
  =SOLAR.PHYSICAL_IAM(40,1.526,4,0.002)
  -> 0.993007242882
  ```

- **Method:** Combines Fresnel reflection at glass surfaces with Beer–Lambert absorption within the glass.

### `SCHLICK_IAM`

- **In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the Schlick model to adjust direct light for this loss.

- **Call:** `=SOLAR.SCHLICK_IAM(aoi)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `aoi` | number | degrees from the surface normal | light entry angle | [0, 180]. |

- **Result:** IAM, dimensionless; zero at AOI at least 90 degrees. In Excel the result is one number.
- **Errors:**
  - `#NUM!`: an input is outside its limits, or the result has no finite value. The hover message names the input. Change that input to a value in its limits.
- **Example:**

  ```text
  =SOLAR.SCHLICK_IAM(40)
  -> 0.999299082627
  ```

- **Method:** Uses the Schlick angle-loss model.

### `SAPM_IAM`

- **In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the Sandia polynomial model to adjust direct light for this loss.

- **Call:** `=SOLAR.SAPM_IAM(aoi, b)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `aoi` | number | degrees from the surface normal | light entry angle | [0, 180]. |
  | `b` | range of 6 cells | see meaning | Six finite coefficients b0 to b5, row by row, units degree^-i. | see meaning |

- **Result:** IAM, dimensionless; zero at AOI at least 90 degrees. In Excel the result is one number.
- **Errors:**
  - `#NUM!`: an input is outside its limits, or the result has no finite value. The hover message names the input. Change that input to a value in its limits.
  - `#VALUE!`: a range has the wrong number of cells. Give the range the cell count in the Inputs table.
- **Example:**

  ```text
  =SOLAR.SAPM_IAM(30,{1,-0.002438,0.0003103,-0.00001246,0.0000002112,-0.000000001359})
  -> 1.00775830000
  ```

- **Method:** Evaluates the six supplied Sandia coefficients as a polynomial in the incidence angle.

### `TABLE_IAM`

- **In plain words:** Finds an angle loss factor from your own measurements. Use it when you have a table for the panel instead of model coefficients.

- **Call:** `=SOLAR.TABLE_IAM(aoi, angles, values)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `aoi` | number | degrees from the surface normal | light entry angle | [0, 180]. |
  | `angles` | range of 2 or more cells | see meaning | At least two strictly rising finite degrees in [0, 90], row by row. | see meaning |
  | `values` | range of the same size as angles | see meaning | Matching finite dimensionless values >= 0, row by row. | see meaning |

- **Result:** IAM, dimensionless; uses the first or last value outside the table angle span, including beyond 90 degrees. In Excel the result is one number.
- **Errors:**
  - `#NUM!`: an input is outside its limits, or the result has no finite value. The hover message names the input. Change that input to a value in its limits.
  - `#VALUE!`: a range has the wrong number of cells. Give the range the cell count in the Inputs table.
- **Example:**

  ```text
  =SOLAR.TABLE_IAM(30,{0,30,60,90},{1,0.99,0.93,0.6})
  -> 0.990000000000
  ```

- **Method:** Uses straight-line interpolation between adjacent table points.

### `SPA_GEOCENTRIC`

- **In plain words:** Finds the Sun position as seen from the centre of Earth. Calculate it once when several sites need the position at the same time.

- **Call:** `=SOLAR.SPA_GEOCENTRIC(jd, delta_t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `jd` | number | UT days | Julian day | [990557.5, 3912880.5]. |
  | `delta_t` | number | seconds | TT minus UT | [-8000, 8000]. |

- **Result:** `Geocentric`: heliocentric_longitude, heliocentric_latitude, nutation_longitude, nutation_obliquity, true_obliquity, apparent_longitude, apparent_sidereal_time, right_ascension and declination in degrees; radius_vector in AU; equation_of_time in minutes. In Excel the result fills a row of adjacent cells: the eleven geocentric fields in the order of the geocentric range. Leave the cells to the right empty.
- **Errors:**
  - `#NUM!`: an input is outside its limits, or the result has no finite value. The hover message names the input. Change that input to a value in its limits.
- **Example:**

  ```text
  =SOLAR.SPA_GEOCENTRIC(2451545,64)
  -> 100.378531828, -0.000189347502954, 0.983327576780, -0.00386754090186, -0.00160386799339, 23.4376872429, 280.368876174, 280.457069928, 281.278343630, -23.0324819243, -3.28169425103
  ```

- **Method:** Uses the geocentric part of the Reda and Andreas solar position algorithm.

### `SPA_TOPOCENTRIC`

- **In plain words:** Finds where the Sun appears in the sky at your site. Use it after you calculate the position from the centre of Earth.

- **Call:** `=SOLAR.SPA_TOPOCENTRIC(geocentric, site)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `geocentric` | range of 11 cells | see meaning | Eleven cells in SPA field order: heliocentric_longitude, heliocentric_latitude, radius_vector, nutation_longitude, nutation_obliquity, true_obliquity, apparent_longitude, apparent_sidereal_time, right_ascension, declination, equation_of_time; right_ascension and apparent_sidereal_time finite degrees, declination [-90,90] degrees, radius_vector > 0 AU; other fields unused. | see meaning |
  | `site` | range of 6 cells | see meaning | Six finite cells: latitude [-90,90] degrees, longitude [-180,180] degrees, elevation >= -6500000 m, pressure (0,5000] mbar, temperature [-273,6000] °C, atmospheric_refraction [-5,5] degrees. | see meaning |

- **Result:** `Topocentric`: hour_angle, right_ascension, declination, elevation_uncorrected, elevation, zenith and azimuth in degrees; azimuth runs eastward from north. In Excel the result fills a row of adjacent cells: hour_angle, right_ascension, declination, elevation_uncorrected, elevation, zenith, azimuth (degrees). Leave the cells to the right empty.
- **Errors:**
  - `#NUM!`: an input is outside its limits, or the result has no finite value. The hover message names the input. Change that input to a value in its limits.
  - `#VALUE!`: a range has the wrong number of cells. Give the range the cell count in the Inputs table.
- **Example:**

  ```text
  =SOLAR.SPA_TOPOCENTRIC({100.378531828, -0.000189347502954, 0.983327576780, -0.00386754090186, -0.00160386799339, 23.4376872429, 280.368876174, 280.457069928, 281.278343630, -23.0324819243, -3.28169425103},{40,-105,1600,835,15,0.5667})
  -> 254.176733552, 281.280336376, -23.0337406330, -26.3421582402, -26.3421582402, 116.342158240, 98.8864906129
  ```

- **Method:** Applies SPA parallax and air refraction corrections.

### `SOLAR_POSITION`

- **In plain words:** Finds where the Sun appears in the sky at a place and time. Use it to choose the direction of a panel.

- **Call:** `=SOLAR.SOLAR_POSITION(jd, delta_t, site)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `jd` | number | UT days | Julian day | [990557.5, 3912880.5]. |
  | `delta_t` | number | seconds | TT minus UT | [-8000, 8000]. |
  | `site` | range of 6 cells | see meaning | Six finite cells: latitude [-90,90] degrees, longitude [-180,180] degrees, elevation >= -6500000 m, pressure (0,5000] mbar, temperature [-273,6000] °C, atmospheric_refraction [-5,5] degrees. | see meaning |

- **Result:** `Topocentric`: hour_angle, right_ascension, declination, elevation_uncorrected, elevation, zenith and azimuth in degrees. In Excel the result fills a row of adjacent cells: hour_angle, right_ascension, declination, elevation_uncorrected, elevation, zenith, azimuth (degrees). Leave the cells to the right empty.
- **Errors:**
  - `#NUM!`: an input is outside its limits, or the result has no finite value. The hover message names the input. Change that input to a value in its limits.
  - `#VALUE!`: a range has the wrong number of cells. Give the range the cell count in the Inputs table.
- **Example:**

  ```text
  =SOLAR.SOLAR_POSITION(2451545,64,{40,-105,1600,835,15,0.5667})
  -> 254.176733552, 281.280336376, -23.0337406330, -26.3421582403, -26.3421582403, 116.342158240, 98.8864906129
  ```

- **Method:** Runs both parts of the Reda and Andreas solar position algorithm.

### `SUN_RISE_TRANSIT_SET`

- **In plain words:** Estimates sunrise, local solar noon and sunset for one day. Use it to find the hours with daylight.

- **Call:** `=SOLAR.SUN_RISE_TRANSIT_SET(jd_0h_ut, delta_t, site)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `jd_0h_ut` | number | UT days | Julian day at midnight, ending in .5 | [990557.5, 3912880.5], with both neighbouring days in that range. |
  | `delta_t` | number | seconds | TT minus UT | [-8000, 8000]. |
  | `site` | range of 6 cells | see meaning | Six finite cells: latitude [-90,90] degrees, longitude [-180,180] degrees, elevation >= -6500000 m, pressure (0,5000] mbar, temperature [-273,6000] °C, atmospheric_refraction [-5,5] degrees. | see meaning |

- **Result:** `SunTimes`: sunrise, transit and sunset as UT day fractions relative to the supplied midnight; corrections may move events outside [0, 1), and events can cross midnight. In Excel the result fills a row of adjacent cells: transit, sunrise, sunset (fractions of a UT day). Leave the cells to the right empty.
- **Errors:**
  - `#NUM!`: an input is outside its limits, or the result has no finite value. The hover message names the input. Change that input to a value in its limits.
  - `#VALUE!`: a range has the wrong number of cells. Give the range the cell count in the Inputs table.
- **Example:**

  ```text
  =SOLAR.SUN_RISE_TRANSIT_SET(2451544.5,64,{40,-105,1600,835,15,0.5667})
  -> 0.794044713942, 0.598513186796, 0.989668759219
  ```

- **Method:** Interpolates three SPA days and applies one event correction at a fixed -0.8333 degree horizon.

### `HOUR_ANGLE`

- **In plain words:** Tells you how far the Sun is from local solar noon. Use it before a simple Sun direction calculation.

- **Call:** `=SOLAR.HOUR_ANGLE(hours_ut, longitude, equation_of_time)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `hours_ut` | number | UT hours since midnight | UT hours, finite in [0, 24] | [0, 24]. |
  | `longitude` | number | degrees east | site longitude | [-180, 180]. |
  | `equation_of_time` | number | minutes | apparent minus mean solar time | [-30, 30]. |

- **Result:** Hour angle in degrees, [-180, 180). In Excel the result is one number.
- **Errors:**
  - `#NUM!`: an input is outside its limits, or the result has no finite value. The hover message names the input. Change that input to a value in its limits.
- **Example:**

  ```text
  =SOLAR.HOUR_ANGLE(12,-105,-3.5)
  -> -105.875000000
  ```

- **Method:** Adjusts UT for longitude and the equation of time.

### `ANALYTIC_SUN_POSITION`

- **In plain words:** Finds a simple Sun direction from its seasonal position and time of day. Use it when you do not need air bending or observer-distance corrections.

- **Call:** `=SOLAR.ANALYTIC_SUN_POSITION(latitude, declination, hour_angle)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `latitude` | number | degrees north | site latitude | [-90, 90]. |
  | `declination` | number | degrees | Sun angle north of the equator | [-24, 24]. |
  | `hour_angle` | number | degrees | Sun angle relative to local noon | [-180, 180]. |

- **Result:** Pair (zenith, azimuth) in degrees; azimuth [0, 360), using the SPA direction convention at straight up or straight down. In Excel the result fills a row of adjacent cells: zenith, azimuth (degrees). Leave the cells to the right empty.
- **Errors:**
  - `#NUM!`: an input is outside its limits, or the result has no finite value. The hover message names the input. Change that input to a value in its limits.
- **Example:**

  ```text
  =SOLAR.ANALYTIC_SUN_POSITION(40,10,15)
  -> 32.8261133195, 208.046764172
  ```

- **Method:** Rotates equatorial coordinates into the local sky.

### `SUNSET_HOUR_ANGLE`

- **In plain words:** Finds how far after solar noon sunset occurs. Use it to estimate day length without air bending.

- **Call:** `=SOLAR.SUNSET_HOUR_ANGLE(latitude, declination)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `latitude` | number | degrees north | site latitude | [-90, 90]. |
  | `declination` | number | degrees | Sun angle north of the equator | [-24, 24]. |

- **Result:** Sunset hour angle in degrees; 180 for polar day and 0 for polar night. In Excel the result is one number.
- **Errors:**
  - `#NUM!`: an input is outside its limits, or the result has no finite value. The hover message names the input. Change that input to a value in its limits.
- **Example:**

  ```text
  =SOLAR.SUNSET_HOUR_ANGLE(40,10)
  -> 98.5084867634
  ```

- **Method:** Uses the geometric horizon with polar limits.

### `DAILY_EXTRATERRESTRIAL_HORIZONTAL`

- **In plain words:** Estimates the sunlight energy for a whole day before air weakens it. Use it as a reference for daily sunlight on level ground.

- **Call:** `=SOLAR.DAILY_EXTRATERRESTRIAL_HORIZONTAL(latitude, declination, dni_extra)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `latitude` | number | degrees north | site latitude | [-90, 90]. |
  | `declination` | number | degrees | Sun angle north of the equator | [-24, 24]. |
  | `dni_extra` | number | W/m² | sunlight outside the atmosphere, held constant for the day | at least 0. |

- **Result:** Daily horizontal irradiation in Wh/m². In Excel the result is one number.
- **Errors:**
  - `#NUM!`: an input is outside its limits, or the result has no finite value. The hover message names the input. Change that input to a value in its limits.
- **Example:**

  ```text
  =SOLAR.DAILY_EXTRATERRESTRIAL_HORIZONTAL(40,10,1361)
  -> 9752.74253478
  ```

- **Method:** Integrates geometric sunlight from sunrise to sunset.

### `JULIAN_DAY`

- **In plain words:** Turns a calendar date into a continuous day count. Use it to supply a time to a Sun position calculation.

- **Call:** `=SOLAR.JULIAN_DAY(year, month, day)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `year` | number | year number | calendar year | integer [-2000, 6000]. |
  | `month` | number | month number | January is 1 | integer [1, 12]. |
  | `day` | number | days | day of month with a fraction for time | [1, 32). |

- **Result:** Julian day in days. Year 0 means 1 BCE. Days after the end of a month roll into the next month. In Excel the result is one number.
- **Errors:**
  - `#NUM!`: an input is outside its limits, or the result has no finite value. The hover message names the input. Change that input to a value in its limits.
- **Example:**

  ```text
  =SOLAR.JULIAN_DAY(2000,1,1.5)
  -> 2451545.00000
  ```

- **Method:** Uses the Julian calendar before 1582-10-15 and the Gregorian calendar from that date.

### `UNIX_TO_JULIAN_DAY`

- **In plain words:** Turns a computer time stamp into a continuous day count. Use it when your time is in seconds since 1970.

- **Call:** `=SOLAR.UNIX_TO_JULIAN_DAY(seconds)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `seconds` | number | seconds since 1970-01-01 00:00 UTC | any finite value | leap seconds are not counted. |

- **Result:** Julian day in days. In Excel the result is one number.
- **Errors:**
  - `#NUM!`: an input is outside its limits, or the result has no finite value. The hover message names the input. Change that input to a value in its limits.
- **Example:**

  ```text
  =SOLAR.UNIX_TO_JULIAN_DAY(946728000)
  -> 2451545.00000
  ```

- **Method:** Converts Unix seconds to days and adds the epoch offset.

### `ISOTROPIC_SKY_DIFFUSE`

- **In plain words:** Estimates scattered sky light on a sloped panel. Use it when you assume the sky is equally bright in every direction.

- **Call:** `=SOLAR.ISOTROPIC_SKY_DIFFUSE(surface_tilt, dhi)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `surface_tilt` | number | degrees | surface slope | [0, 180]. |
  | `dhi` | number | W/m² | scattered sunlight on a horizontal surface | at least 0. |

- **Result:** Sky diffuse irradiance on the panel, in the input irradiance unit. In Excel the result is one number.
- **Errors:**
  - `#NUM!`: an input is outside its limits, or the result has no finite value. The hover message names the input. Change that input to a value in its limits.
- **Example:**

  ```text
  =SOLAR.ISOTROPIC_SKY_DIFFUSE(30,100)
  -> 93.3012701892
  ```

- **Method:** Uses the visible-sky share of a uniformly bright sky.

### `GROUND_DIFFUSE`

- **In plain words:** Estimates light that reflects from the ground onto a panel. Add it to the direct and sky light on the panel.

- **Call:** `=SOLAR.GROUND_DIFFUSE(surface_tilt, ghi, albedo)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `surface_tilt` | number | degrees | surface slope | [0, 180]. |
  | `ghi` | number | W/m² | all sunlight on a horizontal surface | at least 0. |
  | `albedo` | number | dimensionless | fraction reflected by the ground | [0, 1]. |

- **Result:** Ground-reflected irradiance on the panel, in the input irradiance unit. In Excel the result is one number.
- **Errors:**
  - `#NUM!`: an input is outside its limits, or the result has no finite value. The hover message names the input. Change that input to a value in its limits.
- **Example:**

  ```text
  =SOLAR.GROUND_DIFFUSE(30,800,0.25)
  -> 13.3974596216
  ```

- **Method:** Uses ground reflection and the surface view of the ground.

### `BEAM_COMPONENT`

- **In plain words:** Finds direct sunlight power on a panel with a given slope and direction. Use it to account for light that strikes at an angle.

- **Call:** `=SOLAR.BEAM_COMPONENT(surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `surface_tilt` | number | degrees | surface slope | [0, 180]. |
  | `surface_azimuth` | number | degrees eastward from north | surface direction | [-360, 360]. |
  | `solar_zenith` | number | degrees from vertical | Sun position | [0, 180]. |
  | `solar_azimuth` | number | degrees eastward from north | Sun direction | [-360, 360]. |
  | `dni` | number | W/m² | direct sunlight on a surface facing the Sun | at least 0. |

- **Result:** Beam irradiance on the panel, in the input irradiance unit; zero for light from behind. In Excel the result is one number.
- **Errors:**
  - `#NUM!`: an input is outside its limits, or the result has no finite value. The hover message names the input. Change that input to a value in its limits.
- **Example:**

  ```text
  =SOLAR.BEAM_COMPONENT(30,180,40,170,700)
  -> 685.947541264
  ```

- **Method:** Projects direct normal light onto the front of the panel.

### `HAY_DAVIES_SKY_DIFFUSE`

- **In plain words:** Estimates scattered sky light on a sloped panel with extra brightness around the Sun. Use it as the Hay and Davies alternative to a uniformly bright sky.

- **Call:** `=SOLAR.HAY_DAVIES_SKY_DIFFUSE(surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni, dhi, dni_extra)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `surface_tilt` | number | degrees | surface slope | [0, 180]. |
  | `surface_azimuth` | number | degrees eastward from north | surface direction | [-360, 360]. |
  | `solar_zenith` | number | degrees from vertical | Sun position | [0, 180]. |
  | `solar_azimuth` | number | degrees eastward from north | Sun direction | [-360, 360]. |
  | `dni` | number | W/m² | direct sunlight on a surface facing the Sun | at least 0. |
  | `dhi` | number | W/m² | scattered sunlight on a horizontal surface | at least 0. |
  | `dni_extra` | number | W/m² | direct sunlight outside the atmosphere | greater than 0. |

- **Result:** Sky diffuse irradiance on the panel, in the input irradiance unit. In Excel the result is one number.
- **Errors:**
  - `#NUM!`: an input is outside its limits, or the result has no finite value. The hover message names the input. Change that input to a value in its limits.
- **Example:**

  ```text
  =SOLAR.HAY_DAVIES_SKY_DIFFUSE(30,180,40,170,700,100,1361)
  -> 111.106709509
  ```

- **Method:** Uses the Hay and Davies sky-light model.

### `REINDL_SKY_DIFFUSE`

- **In plain words:** Estimates scattered sky light on a sloped panel with extra brightness near the Sun and horizon. Use it as the Reindl alternative to a uniformly bright sky.

- **Call:** `=SOLAR.REINDL_SKY_DIFFUSE(surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni, ghi, dhi, dni_extra)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `surface_tilt` | number | degrees | surface slope | [0, 180]. |
  | `surface_azimuth` | number | degrees eastward from north | surface direction | [-360, 360]. |
  | `solar_zenith` | number | degrees from vertical | Sun position | [0, 180]. |
  | `solar_azimuth` | number | degrees eastward from north | Sun direction | [-360, 360]. |
  | `dni` | number | W/m² | direct sunlight on a surface facing the Sun | at least 0. |
  | `ghi` | number | W/m² | all sunlight on a horizontal surface | at least 0. |
  | `dhi` | number | W/m² | scattered sunlight on a horizontal surface | at least 0. |
  | `dni_extra` | number | W/m² | direct sunlight outside the atmosphere | greater than 0. |

- **Result:** Sky diffuse irradiance on the panel, in the input irradiance unit. In Excel the result is one number.
- **Errors:**
  - `#NUM!`: an input is outside its limits, or the result has no finite value. The hover message names the input. Change that input to a value in its limits.
- **Example:**

  ```text
  =SOLAR.REINDL_SKY_DIFFUSE(30,180,40,170,700,600,100,1361)
  -> 111.849420687
  ```

- **Method:** Uses the Reindl sky-light model.

### `PEREZ_SKY_DIFFUSE`

- **In plain words:** Estimates scattered sky light on a sloped panel with the Perez 1990 model. Use it when you want the model that most solar energy programs use as the standard.

- **Call:** `=SOLAR.PEREZ_SKY_DIFFUSE(surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni, dhi, dni_extra, airmass_absolute)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `surface_tilt` | number | degrees | surface slope | [0, 180]. |
  | `surface_azimuth` | number | degrees eastward from north | surface direction | [-360, 360]. |
  | `solar_zenith` | number | degrees from vertical | Sun position | [0, 180]. |
  | `solar_azimuth` | number | degrees eastward from north | Sun direction | [-360, 360]. |
  | `dni` | number | W/m² | direct sunlight on a surface facing the Sun | at least 0. |
  | `dhi` | number | W/m² | scattered sunlight on a horizontal surface | at least 0. |
  | `dni_extra` | number | W/m² | direct sunlight outside the atmosphere | greater than 0. |
  | `airmass_absolute` | number | no unit | air mass corrected for pressure | at least 0. |

- **Result:** Sky diffuse irradiance on the panel, in W/m². In Excel the result is one number.
- **Errors:**
  - `#NUM!`: an input is outside its limits, or the result has no finite value. The hover message names the input. Change that input to a value in its limits.
- **Example:**

  ```text
  =SOLAR.PEREZ_SKY_DIFFUSE(30,180,40,180,800,100,1361,1.3)
  -> 119.935563174
  ```

- **Method:** Uses the Perez 1990 sky-light model.

### `PEREZ_COMPONENTS`

- **In plain words:** Gives the three parts of the Perez sky light on a sloped panel: even, around the Sun and at the horizon.

- **Call:** `=SOLAR.PEREZ_COMPONENTS(surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni, dhi, dni_extra, airmass_absolute)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `surface_tilt` | number | degrees | surface slope | [0, 180]. |
  | `surface_azimuth` | number | degrees eastward from north | surface direction | [-360, 360]. |
  | `solar_zenith` | number | degrees from vertical | Sun position | [0, 180]. |
  | `solar_azimuth` | number | degrees eastward from north | Sun direction | [-360, 360]. |
  | `dni` | number | W/m² | direct sunlight on a surface facing the Sun | at least 0. |
  | `dhi` | number | W/m² | scattered sunlight on a horizontal surface | at least 0. |
  | `dni_extra` | number | W/m² | direct sunlight outside the atmosphere | greater than 0. |
  | `airmass_absolute` | number | no unit | air mass corrected for pressure | at least 0. |

- **Result:** One row of three numbers: isotropic, circumsolar and horizon, in W/m². The parts are not clamped, so one can be below 0.
- **Errors:**
  - `#NUM!`: an input is outside its limits, or the result has no finite value. The hover message names the input. Change that input to a value in its limits.
- **Example:**

  ```text
  =SOLAR.PEREZ_COMPONENTS(30,180,40,180,800,100,1361,1.3)
  -> 49.24136054, 60.70906419, 9.985138444 (one row)
  ```

- **Method:** Uses the Perez 1990 sky-light model.

### `KLUCHER_SKY_DIFFUSE`

- **In plain words:** Estimates scattered sky light on a sloped panel with uneven sky brightness. Use it as the Klucher alternative to a uniformly bright sky.

- **Call:** `=SOLAR.KLUCHER_SKY_DIFFUSE(surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, ghi, dhi)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `surface_tilt` | number | degrees | surface slope | [0, 180]. |
  | `surface_azimuth` | number | degrees eastward from north | surface direction | [-360, 360]. |
  | `solar_zenith` | number | degrees from vertical | Sun position | [0, 180]. |
  | `solar_azimuth` | number | degrees eastward from north | Sun direction | [-360, 360]. |
  | `ghi` | number | W/m² | all sunlight on a horizontal surface | at least 0. |
  | `dhi` | number | W/m² | scattered sunlight on a horizontal surface | at least 0. |

- **Result:** Sky diffuse irradiance on the panel, in the input irradiance unit. In Excel the result is one number.
- **Errors:**
  - `#NUM!`: an input is outside its limits, or the result has no finite value. The hover message names the input. Change that input to a value in its limits.
- **Example:**

  ```text
  =SOLAR.KLUCHER_SKY_DIFFUSE(30,180,40,170,600,100)
  -> 118.397391906
  ```

- **Method:** Uses the Klucher sky-light model.

### `KING_SKY_DIFFUSE`

- **In plain words:** Estimates scattered sky light on a sloped panel with a correction based on Sun height. Use it as the King alternative to a uniformly bright sky.

- **Call:** `=SOLAR.KING_SKY_DIFFUSE(surface_tilt, solar_zenith, ghi, dhi)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `surface_tilt` | number | degrees | surface slope | [0, 180]. |
  | `solar_zenith` | number | degrees from vertical | Sun position | [0, 180]. |
  | `ghi` | number | W/m² | all sunlight on a horizontal surface | at least 0. |
  | `dhi` | number | W/m² | scattered sunlight on a horizontal surface | at least 0. |

- **Result:** Sky diffuse irradiance on the panel, in the input irradiance unit. In Excel the result is one number.
- **Errors:**
  - `#NUM!`: an input is outside its limits, or the result has no finite value. The hover message names the input. Change that input to a value in its limits.
- **Example:**

  ```text
  =SOLAR.KING_SKY_DIFFUSE(30,40,600,100)
  -> 110.985916890
  ```

- **Method:** Uses the King sky-light model.

### `DESOTO_PARAMETERS`

- **In plain words:** Calculates the five circuit values of a solar module at the sunlight and cell temperature you give.

- **Call:** `=SOLAR.DESOTO_PARAMETERS(s, t_cell, alpha_sc, a_ref, il_ref, i0_ref, rsh_ref, rs, eg_ref, deg_dt)`
- **Inputs:**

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

- **Result:** One row: il (A), i0 (A), a (V), rs (ohm) and rsh (ohm; infinite at zero irradiance).
- **Errors:**
  - `#NUM!`: an input is outside its limits, or the result has no finite value. The hover message names the input. Change that input to a value in its limits.
- **Example:**

  ```text
  =SOLAR.DESOTO_PARAMETERS(1000,25,0.003,1.8,6,1E-10,300,0.3,1.121,-0.0002677)
  -> 6, 1E-10, 1.8, 0.3, 300 (one row)
  ```

- **Method:** Uses the single-diode model and the De Soto equations.

### `CURRENT_AT_VOLTAGE`

- **In plain words:** Calculates the current a solar module gives at a terminal voltage.

- **Call:** `=SOLAR.CURRENT_AT_VOLTAGE(v, il, i0, a, rs, rsh)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `v` | number | V | terminal voltage | at least 0 |
  | `il` | number | A | photocurrent | at least 0 |
  | `i0` | number | A | diode saturation current | greater than 0 |
  | `a` | number | V | modified ideality factor | greater than 0 |
  | `rs` | number | ohm | series resistance | at least 0 |
  | `rsh` | number | ohm | shunt resistance | greater than 0, infinite allowed |

- **Result:** the current in A.
- **Errors:**
  - `#NUM!`: an input is outside its limits, or the result has no finite value. The hover message names the input. Change that input to a value in its limits.
- **Example:**

  ```text
  =SOLAR.CURRENT_AT_VOLTAGE(30,6,1E-10,1.8,0.3,300)
  -> 5.889491625
  ```

- **Method:** Uses the single-diode model and the De Soto equations.

### `VOLTAGE_AT_CURRENT`

- **In plain words:** Calculates the voltage a solar module gives at a current.

- **Call:** `=SOLAR.VOLTAGE_AT_CURRENT(i, il, i0, a, rs, rsh)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `i` | number | A | current | between 0 and `il` |
  | `il` | number | A | photocurrent | at least 0 |
  | `i0` | number | A | diode saturation current | greater than 0 |
  | `a` | number | V | modified ideality factor | greater than 0 |
  | `rs` | number | ohm | series resistance | at least 0 |
  | `rsh` | number | ohm | shunt resistance | greater than 0, infinite allowed |

- **Result:** the voltage in V.
- **Errors:**
  - `#NUM!`: an input is outside its limits, or the result has no finite value. The hover message names the input. Change that input to a value in its limits.
- **Example:**

  ```text
  =SOLAR.VOLTAGE_AT_CURRENT(3,6,1E-10,1.8,0.3,300)
  -> 42.43520728
  ```

- **Method:** Uses the single-diode model and the De Soto equations.

### `OPEN_CIRCUIT_VOLTAGE`

- **In plain words:** Calculates the voltage of a solar module with no current.

- **Call:** `=SOLAR.OPEN_CIRCUIT_VOLTAGE(il, i0, a, rs, rsh)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `il` | number | A | photocurrent | at least 0 |
  | `i0` | number | A | diode saturation current | greater than 0 |
  | `a` | number | V | modified ideality factor | greater than 0 |
  | `rs` | number | ohm | series resistance | at least 0 |
  | `rsh` | number | ohm | shunt resistance | greater than 0, infinite allowed |

- **Result:** the voltage in V.
- **Errors:**
  - `#NUM!`: an input is outside its limits, or the result has no finite value. The hover message names the input. Change that input to a value in its limits.
- **Example:**

  ```text
  =SOLAR.OPEN_CIRCUIT_VOLTAGE(6,1E-10,1.8,0.3,300)
  -> 44.62650969
  ```

- **Method:** Uses the single-diode model and the De Soto equations.

### `SHORT_CIRCUIT_CURRENT`

- **In plain words:** Calculates the current of a solar module with no voltage.

- **Call:** `=SOLAR.SHORT_CIRCUIT_CURRENT(il, i0, a, rs, rsh)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `il` | number | A | photocurrent | at least 0 |
  | `i0` | number | A | diode saturation current | greater than 0 |
  | `a` | number | V | modified ideality factor | greater than 0 |
  | `rs` | number | ohm | series resistance | at least 0 |
  | `rsh` | number | ohm | shunt resistance | greater than 0, infinite allowed |

- **Result:** the current in A.
- **Errors:**
  - `#NUM!`: an input is outside its limits, or the result has no finite value. The hover message names the input. Change that input to a value in its limits.
- **Example:**

  ```text
  =SOLAR.SHORT_CIRCUIT_CURRENT(6,1E-10,1.8,0.3,300)
  -> 5.994005994
  ```

- **Method:** Uses the single-diode model and the De Soto equations.

### `MAX_POWER_POINT`

- **In plain words:** Finds the voltage and current where a solar module gives the most power.

- **Call:** `=SOLAR.MAX_POWER_POINT(il, i0, a, rs, rsh)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `il` | number | A | photocurrent | at least 0 |
  | `i0` | number | A | diode saturation current | greater than 0 |
  | `a` | number | V | modified ideality factor | greater than 0 |
  | `rs` | number | ohm | series resistance | at least 0 |
  | `rsh` | number | ohm | shunt resistance | greater than 0, infinite allowed |

- **Result:** One row: v_mp (V), i_mp (A), p_mp (W), i_sc (A), v_oc (V) and fill_factor (no unit; 0 when i_sc times v_oc is 0).
- **Errors:**
  - `#NUM!`: an input is outside its limits, or the result has no finite value. The hover message names the input. Change that input to a value in its limits.
- **Example:**

  ```text
  =SOLAR.MAX_POWER_POINT(6,1E-10,1.8,0.3,300)
  -> 37.44784158, 5.594074575, 209.4860185, 5.994005994, 44.62650969, 0.783149993 (one row)
  ```

- **Method:** Uses the single-diode model and the De Soto equations.

### `AIRMASS_KASTEN1966`

- **In plain words:** Estimates how much air the sunlight crosses compared with a Sun straight overhead. Use it as the air mass input of the DISC model.

- **Call:** `=SOLAR.AIRMASS_KASTEN1966(zenith)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `zenith` | number | degrees | apparent zenith angle of the Sun | at least 0 and below 90 |

- **Result:** the relative air mass, no unit, at least 1.
- **Errors:**
  - `#NUM!`: an input is outside its limits, or the result has no finite value. The hover message names the input. Change that input to a value in its limits.
- **Example:**

  ```text
  =SOLAR.AIRMASS_KASTEN1966(60)
  -> 1.992764346
  ```

- **Method:** Kasten 1966 formula, as in Maxwell (1987), SERI/TR-215-3087.

### `DISC_KN`

- **In plain words:** Gives the share of outside-air direct sunlight that reaches the ground in the DISC model. Use it when you already have the clearness index and the air mass.

- **Call:** `=SOLAR.DISC_KN(kt, airmass)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `kt` | number | no unit | clearness index | 0 to 1 |
  | `airmass` | number | no unit | absolute air mass | greater than 0 (above 12 is set to 12) |

- **Result:** the direct beam transmittance Kn, no unit, at least 0.
- **Errors:**
  - `#NUM!`: an input is outside its limits, or the result has no finite value. The hover message names the input. Change that input to a value in its limits.
- **Example:**

  ```text
  =SOLAR.DISC_KN(0.5,1.5)
  -> 0.1604753327
  ```

- **Method:** Kn = Knc - dKn, equations (3-3) and (3-8) to (3-17) of Maxwell (1987). The coefficients change at `kt` 0.60.

### `DISC`

- **In plain words:** Splits measured sunlight on level ground into its direct beam part with the DISC model. Use it with hourly data when you want direct normal irradiance.

- **Call:** `=SOLAR.DISC(ghi, zenith, i0_normal, airmass_absolute)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `ghi` | number | W/m² | all sunlight on a horizontal surface | at least 0 |
  | `zenith` | number | degrees | apparent zenith angle of the Sun | at least 0 and below 90 |
  | `i0_normal` | number | W/m² | direct sunlight outside the atmosphere on a surface facing the Sun | greater than 0 |
  | `airmass_absolute` | number | no unit | absolute air mass | greater than 0 (above 12 is set to 12) |

- **Result:** the direct normal irradiance in W/m², at least 0; zero when `ghi` is zero.
- **Errors:**
  - `#NUM!`: an input is outside its limits, or the result has no finite value. The hover message names the input. Change that input to a value in its limits.
- **Example:**

  ```text
  =SOLAR.DISC(600,40,1361,1.3)
  -> 333.3651227
  ```

- **Method:** DISC model of Maxwell (1987): direct normal irradiance is i0_normal times Kn, with the clearness index capped at 1.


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

### Missing: bulk call

The bulk call (one call for a whole column) is missing in Excel. Rust, C, Python, R, MATLAB, Go, JavaScript, Java, C# and Fortran have it; read the [guide to bulk data](https://github.com/ricemath/ricemath-solar/blob/main/docs/guide/bulk-data.md).

### Missing: bulk statistics

The statistics of the bulk call (summary, limits, histogram, groups and merge) are missing in Excel. Rust, C, Python, R, MATLAB, Go, JavaScript, Java, C# and Fortran have them; read the [guide to bulk data](https://github.com/ricemath/ricemath-solar/blob/main/docs/guide/bulk-data.md).

## Help

Ask a question or report a problem on the [issues page](https://github.com/ricemath/ricemath-solar/issues).

## Numbers with an uncertainty

Uncertainty is optional and has a section of its own. The formulas above do not change: an existing formula keeps its name, its arguments and its result.

A cell holds one number, so the same name cannot also return a value and a standard deviation. The uncertain form of a function has the suffix `_U`. Its arguments are the inputs in the same order as the plain function, then one standard deviation for each input in the same order. An empty standard deviation cell counts as 0. The result is a row for each output with three cells: value, std_dev and note. The value has the same bits as the plain result. The std_dev has the unit of its input. The note cell is empty, or holds the text `near_limit: <input>` when the nominal value plus or minus two standard deviations leaves the range of that input. An output that cannot be given has `#N/A` in the first two cells and the reason in the note cell.

| Plain formula | Uncertain formula |
|---|---|
| `=SOLAR.RELATIVE_AIR_MASS(60)` gives `1.99429285253` | `=SOLAR.RELATIVE_AIR_MASS_U(60, 1)` gives the row `1.99429285253`, `0.0598573090458`, empty note |

A negative, infinite or NaN standard deviation gives an error.

In the add-in, a refused call shows the error that the add-in uses for bad input (`#NUM!`), with the reason in the error text where Excel can show it. Each `_U` function has the same name as the plain function with `_U` at the end: for example `SOLAR.ERBS_U` and `SOLAR.TRACKER_ROTATION_U` (the `backtrack` argument has no standard deviation). They are listed in `functions.json`.

These functions have no `_U` form because they take a range, or because Excel has no function for them: `SOLAR.SOLAR_POSITION`, `SOLAR.SUN_RISE_TRANSIT_SET`, `SOLAR.SPA_TOPOCENTRIC`, `SOLAR.SAPM_IAM`, `SOLAR.TABLE_IAM` and `SOLAR.JULIAN_DAY`; the batch and array functions of the library; the integer calendar function `JULIAN_DAY`. The range functions can be given a `_U` form in a later row.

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

### Build and sideload (owner steps)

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

It prints eight successful worksheet formulas from different modules at 12 significant
digits and three error cells with their hover messages. The array constant `{1,0}` intentionally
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
=SOLAR.AIRMASS_KASTEN1966(30) | 1.15360795636
=SOLAR.DISC_KN(0.5,1.5) | 0.160475332728
=SOLAR.DISC(600,40,1361,1.3) | 333.365122670
=SOLAR.DISC(600,90,1361,1.3) | #NUM! | invalid_input (zenith): must be below 90 degrees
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
cell("=SOLAR.AIRMASS_KASTEN1966(30)", (): number => solar.airmass_kasten1966(30));
cell("=SOLAR.DISC_KN(0.5,1.5)", (): number => solar.disc_kn(0.5, 1.5));
cell("=SOLAR.DISC(600,40,1361,1.3)", (): number => solar.disc(600, 40, 1361, 1.3));
cell("=SOLAR.DISC(600,90,1361,1.3)", (): number => solar.disc(600, 90, 1361, 1.3));
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-solar/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-solar/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
