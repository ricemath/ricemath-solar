# Excel XLL add-in

A native add-in (`ricemath_solar.xll`) that gives every function of the C library as an Excel worksheet
function `SOLAR.<ID>`. It calls the C library `capi/` (see [c-api.md](c-api.md)), so each result has the
bits of the Rust result.

## Which route

- The Office.js add-in ([excel.md](excel.md)) works where Office.js exists: Excel on the web, on Mac and on Windows.
- The XLL works in Windows desktop Excel only. It needs no web server and is faster on large sheets.
- Both routes use the same names `SOLAR.<ID>`. Load only one of them in a workbook session.

## Install

The add-in works with 64-bit Excel for Windows only. The build refuses a 32-bit target.
The XLL is not signed and not published. Nothing here uploads it to a store or a registry.

### Build

Build the XLL as below. It needs mingw-w64, the Rust `x86_64-pc-windows-gnu` target and wine. The commands are:

```sh
cargo build --release --target x86_64-pc-windows-gnu -p ricemath-solar-capi
tools/gate.sh
```

The output is `target/xll/ricemath_solar.xll`. The build has no signing step and no certificate placeholder.

### Unblock and install

Do these steps by hand on your computer. No script installs the add-in.

1. Copy `ricemath_solar.xll` to a trusted folder (a folder in Excel's trusted locations).
2. The add-in is never code-signed. If the file came from a download, right-click it, choose
   Properties, tick Unblock, and choose OK. Without this step Excel may refuse to load the file.
3. In Excel choose File > Options > Add-ins. In Manage choose Excel Add-ins, then Go, then Browse, and pick the file.
4. Windows SmartScreen or Excel may warn that the publisher is unknown, because the add-in is unsigned. This is
   expected. Continue only for a file that you built yourself.

## Functions

Angles are in degrees, irradiance in W/m^2, temperature in C, wind speed in m/s, and fractions have no unit.
An argument named `site` is a range of six numbers, a `geocentric` argument a range of eleven numbers, and
coefficient or table arguments are ranges in row-major order. A function with a struct result returns one
row of numbers. The field names and ranges are in [excel.md](excel.md) and [c-api.md](c-api.md).
Enum arguments are numbers: `backtrack` is 0 (off) or 1 (on).

| Excel name | Arguments (unit) | C function |
|---|---|---|
| `SOLAR.JULIAN_DAY` | year (year); month (month 1 to 12); day (day of month with fraction) | `rm_solar_julian_day` |
| `SOLAR.UNIX_TO_JULIAN_DAY` | seconds (s) | `rm_solar_unix_to_julian_day` |
| `SOLAR.SPA_GEOCENTRIC` | jd (days); delta_t (s) | `rm_solar_spa_geocentric` |
| `SOLAR.SPA_TOPOCENTRIC` | geocentric; site | `rm_solar_spa_topocentric` |
| `SOLAR.SOLAR_POSITION` | jd (days); delta_t (s); site | `rm_solar_solar_position` |
| `SOLAR.COS_ANGLE_OF_INCIDENCE` | surface_tilt (deg); surface_azimuth (deg); solar_zenith (deg); solar_azimuth (deg) | `rm_solar_cos_angle_of_incidence` |
| `SOLAR.RELATIVE_AIR_MASS` | zenith (deg) | `rm_solar_relative_air_mass` |
| `SOLAR.ABSOLUTE_AIR_MASS` | relative_air_mass (-); pressure (Pa) | `rm_solar_absolute_air_mass` |
| `SOLAR.AIRMASS_KASTEN1966` | zenith (deg, 0 up to but not 90) | `rm_solar_airmass_kasten1966` |
| `SOLAR.DISC_KN` | kt (-, 0 to 1); airmass (-, above 12 is set to 12) | `rm_solar_disc_kn` |
| `SOLAR.DISC` | ghi (W/m^2); zenith (deg); i0_normal (W/m^2); airmass_absolute (-) | `rm_solar_disc` |
| `SOLAR.VERSION` | no inputs | C library version text |
| `SOLAR.PANEL_ENERGY_DAY` | year; month; day; UTC offset (h); site (6 cells); panel (4 cells); sky (4 cells); steps | `rm_solar_panel_energy_day` |
| `SOLAR.EXTRATERRESTRIAL_IRRADIANCE` | day_of_year (day); solar_constant (W/m^2) | `rm_solar_extraterrestrial_irradiance` |
| `SOLAR.HAURWITZ_GHI` | zenith (deg) | `rm_solar_haurwitz_ghi` |
| `SOLAR.INEICHEN_PEREZ` | zenith (deg); air_mass (-); linke_turbidity (-); altitude (m); dni_extra (W/m^2) | `rm_solar_ineichen_perez` |
| `SOLAR.CLEARNESS_INDEX` | ghi (W/m^2); zenith (deg); dni_extra (W/m^2) | `rm_solar_clearness_index` |
| `SOLAR.ERBS_DIFFUSE_FRACTION` | clearness_index (fraction) | `rm_solar_erbs_diffuse_fraction` |
| `SOLAR.ERBS` | ghi (W/m^2); zenith (deg); dni_extra (W/m^2) | `rm_solar_erbs` |
| `SOLAR.ISOTROPIC_SKY_DIFFUSE` | surface_tilt (deg); dhi (W/m^2) | `rm_solar_isotropic_sky_diffuse` |
| `SOLAR.GROUND_DIFFUSE` | surface_tilt (deg); ghi (W/m^2); albedo (fraction) | `rm_solar_ground_diffuse` |
| `SOLAR.BEAM_COMPONENT` | surface_tilt (deg); surface_azimuth (deg); solar_zenith (deg); solar_azimuth (deg); dni (W/m^2) | `rm_solar_beam_component` |
| `SOLAR.HAY_DAVIES_SKY_DIFFUSE` | surface_tilt (deg); surface_azimuth (deg); solar_zenith (deg); solar_azimuth (deg); dni (W/m^2); dhi (W/m^2); dni_extra (W/m^2) | `rm_solar_hay_davies_sky_diffuse` |
| `SOLAR.ASHRAE_IAM` | aoi (deg); b0 | `rm_solar_ashrae_iam` |
| `SOLAR.MARTIN_RUIZ_IAM` | aoi (deg); a_r | `rm_solar_martin_ruiz_iam` |
| `SOLAR.PHYSICAL_IAM` | aoi (deg); n; extinction; thickness | `rm_solar_physical_iam` |
| `SOLAR.SANDIA_MODULE_TEMPERATURE` | poa_global (W/m^2); temp_air (C); wind_speed (m/s); a; b | `rm_solar_sandia_module_temperature` |
| `SOLAR.SANDIA_CELL_TEMPERATURE` | poa_global (W/m^2); temp_air (C); wind_speed (m/s); a; b; delta_t (s) | `rm_solar_sandia_cell_temperature` |
| `SOLAR.FAIMAN_TEMPERATURE` | poa_global (W/m^2); temp_air (C); wind_speed (m/s); u0; u1 | `rm_solar_faiman_temperature` |
| `SOLAR.PVSYST_TEMPERATURE` | poa_global (W/m^2); temp_air (C); wind_speed (m/s); u_c; u_v; module_efficiency (fraction); alpha_absorption | `rm_solar_pvsyst_temperature` |
| `SOLAR.ROSS_TEMPERATURE` | poa_global (W/m^2); temp_air (C); noct (C) | `rm_solar_ross_temperature` |
| `SOLAR.NOCT_SIMPLE_TEMPERATURE` | poa_global (W/m^2); temp_air (C); noct (C); module_efficiency (fraction); transmittance_absorptance | `rm_solar_noct_simple_temperature` |
| `SOLAR.GENERIC_LINEAR_TEMPERATURE` | poa_global (W/m^2); temp_air (C); wind_speed (m/s); u_const; du_wind; module_efficiency (fraction); absorptance | `rm_solar_generic_linear_temperature` |
| `SOLAR.BOLAND_DIFFUSE_FRACTION` | clearness_index (fraction); a; b | `rm_solar_boland_diffuse_fraction` |
| `SOLAR.BOLAND` | ghi (W/m^2); zenith (deg); dni_extra (W/m^2); a; b | `rm_solar_boland` |
| `SOLAR.ORGILL_HOLLANDS_DIFFUSE_FRACTION` | clearness_index (fraction) | `rm_solar_orgill_hollands_diffuse_fraction` |
| `SOLAR.ORGILL_HOLLANDS` | ghi (W/m^2); zenith (deg); dni_extra (W/m^2) | `rm_solar_orgill_hollands` |
| `SOLAR.CLOSURE_DNI` | ghi (W/m^2); dhi (W/m^2); zenith (deg) | `rm_solar_closure_dni` |
| `SOLAR.CLOSURE_GHI` | dni (W/m^2); dhi (W/m^2); zenith (deg) | `rm_solar_closure_ghi` |
| `SOLAR.CLOSURE_DHI` | ghi (W/m^2); dni (W/m^2); zenith (deg) | `rm_solar_closure_dhi` |
| `SOLAR.CLEARSKY_INDEX` | ghi (W/m^2); clearsky_ghi (W/m^2); max_index | `rm_solar_clearsky_index` |
| `SOLAR.TRACKER_IDEAL_ROTATION` | solar_zenith (deg); solar_azimuth (deg); axis_tilt (deg); axis_azimuth (deg) | `rm_solar_tracker_ideal_rotation` |
| `SOLAR.TRACKER_ROTATION` | solar_zenith (deg); solar_azimuth (deg); axis_tilt (deg); axis_azimuth (deg); max_angle (deg); gcr (fraction); backtrack (0 or 1) | `rm_solar_tracker_rotation` |
| `SOLAR.TRACKER_SURFACE` | rotation (deg); axis_tilt (deg); axis_azimuth (deg) | `rm_solar_tracker_surface` |
| `SOLAR.PROFILE_ANGLE` | solar_zenith (deg); solar_azimuth (deg); surface_azimuth (deg) | `rm_solar_profile_angle` |
| `SOLAR.MASKING_ANGLE` | surface_tilt (deg); gcr (fraction); slant_height | `rm_solar_masking_angle` |
| `SOLAR.ROW_SHADED_FRACTION` | profile_angle (deg); surface_tilt (deg); gcr (fraction) | `rm_solar_row_shaded_fraction` |
| `SOLAR.MASKED_SKY_VIEW_FACTOR` | surface_tilt (deg); masking_angle (deg) | `rm_solar_masked_sky_view_factor` |
| `SOLAR.SCHLICK_IAM` | aoi (deg) | `rm_solar_schlick_iam` |
| `SOLAR.SAPM_IAM` | aoi (deg); b | `rm_solar_sapm_iam` |
| `SOLAR.TABLE_IAM` | aoi (deg); angles; angles_len; values; values_len | `rm_solar_table_iam` |
| `SOLAR.SUN_RISE_TRANSIT_SET` | jd_0h_ut (days); delta_t (s); site | `rm_solar_sun_rise_transit_set` |
| `SOLAR.HOUR_ANGLE` | hours_ut (h); longitude (deg); equation_of_time (min) | `rm_solar_hour_angle` |
| `SOLAR.ANALYTIC_SUN_POSITION` | latitude (deg); declination (deg); hour_angle (deg) | `rm_solar_analytic_sun_position` |
| `SOLAR.SUNSET_HOUR_ANGLE` | latitude (deg); declination (deg) | `rm_solar_sunset_hour_angle` |
| `SOLAR.DAILY_EXTRATERRESTRIAL_HORIZONTAL` | latitude (deg); declination (deg); dni_extra (W/m^2) | `rm_solar_daily_extraterrestrial_horizontal` |
| `SOLAR.REINDL_SKY_DIFFUSE` | surface_tilt (deg); surface_azimuth (deg); solar_zenith (deg); solar_azimuth (deg); dni (W/m^2); ghi (W/m^2); dhi (W/m^2); dni_extra (W/m^2) | `rm_solar_reindl_sky_diffuse` |
| `SOLAR.PEREZ_SKY_DIFFUSE` | surface_tilt (deg); surface_azimuth (deg); solar_zenith (deg); solar_azimuth (deg); dni (W/m^2); dhi (W/m^2); dni_extra (W/m^2); airmass_absolute (no unit) | `rm_solar_perez_sky_diffuse` |
| `SOLAR.DESOTO_PARAMETERS` | s (W/m^2); t_cell (deg C); alpha_sc (A/K); a_ref (V); il_ref (A); i0_ref (A); rsh_ref (ohm); rs (ohm); eg_ref (eV); deg_dt (1/K) | `rm_solar_desoto_parameters` |
| `SOLAR.CURRENT_AT_VOLTAGE` | v (V); il (A); i0 (A); a (V); rs (ohm); rsh (ohm) | `rm_solar_current_at_voltage` |
| `SOLAR.VOLTAGE_AT_CURRENT` | i (A); il (A); i0 (A); a (V); rs (ohm); rsh (ohm) | `rm_solar_voltage_at_current` |
| `SOLAR.OPEN_CIRCUIT_VOLTAGE` | il (A); i0 (A); a (V); rs (ohm); rsh (ohm) | `rm_solar_open_circuit_voltage` |
| `SOLAR.SHORT_CIRCUIT_CURRENT` | il (A); i0 (A); a (V); rs (ohm); rsh (ohm) | `rm_solar_short_circuit_current` |
| `SOLAR.MAX_POWER_POINT` | il (A); i0 (A); a (V); rs (ohm); rsh (ohm) | `rm_solar_max_power_point` |
| `SOLAR.PEREZ_COMPONENTS` | surface_tilt (deg); surface_azimuth (deg); solar_zenith (deg); solar_azimuth (deg); dni (W/m^2); dhi (W/m^2); dni_extra (W/m^2); airmass_absolute (no unit) | `rm_solar_perez_components` |
| `SOLAR.KLUCHER_SKY_DIFFUSE` | surface_tilt (deg); surface_azimuth (deg); solar_zenith (deg); solar_azimuth (deg); ghi (W/m^2); dhi (W/m^2) | `rm_solar_klucher_sky_diffuse` |
| `SOLAR.KING_SKY_DIFFUSE` | surface_tilt (deg); solar_zenith (deg); ghi (W/m^2); dhi (W/m^2) | `rm_solar_king_sky_diffuse` |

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

## Errors

- `#NUM!`: the C library returned invalid_input or no_value (an argument is out of range, not finite, or has no result).
- `#VALUE!`: any other failure, such as a null pointer, a text cell where a number is needed, or a failed range read.

The C error codes and kinds are listed in [c-api.md](c-api.md).

## The declarations

The XLL uses its own declarations of the Excel C API interface facts (`excel-xll/src/xll_abi.h`), written from the
public reference text. No Microsoft SDK file is in the tree or fetched at build time, so there is no SDK licence
to carry. Static size checks pin the layout: `XLOPER12` is 32 bytes and `xltype` is at offset 24 on 64-bit Windows.

## Delta-T by year

The function is `SOLAR.DELTA_T`. Call `=SOLAR.DELTA_T(2000)` to get `63.86` seconds, TT minus UT.
The input is a decimal year, finite and in `[-2000, 6000]`.
Future values are predictions. Invalid years and nonfinite results return `#NUM!`.
The harness checks the example output below and replays the reference years and errors.
Excel numbers use double precision; there is no separate single-precision worksheet call.

## Example

The harness prints these lines with 12 significant digits and compares them with the block below.

<!-- expected output of the XLL harness example -->
```text
SOLAR.JULIAN_DAY(2024, 3, 15.5) = 2460385
SOLAR.RELATIVE_AIR_MASS(60) = 1.99429285253
SOLAR.ROSS_TEMPERATURE(800, 20, 45) = 45
SOLAR.JULIAN_DAY(2024, 13, 1) = #NUM!
SOLAR.DELTA_T(2000) = 63.86
```

## Numbers with an uncertainty

Uncertainty is optional and has a section of its own. The formulas above do not change: an existing formula keeps its name, its arguments and its result.

A cell holds one number, so the same name cannot also return a value and a standard deviation. The uncertain form of a function has the suffix `_U`. Its arguments are the inputs in the same order as the plain function, then one standard deviation for each input in the same order. An empty standard deviation cell counts as 0. The result is a row for each output with three cells: value, std_dev and note. The value has the same bits as the plain result. The std_dev has the unit of its input. The note cell is empty, or holds the text `near_limit: <input>` when the nominal value plus or minus two standard deviations leaves the range of that input. An output that cannot be given has `#N/A` in the first two cells and the reason in the note cell.

| Plain formula | Uncertain formula |
|---|---|
| `=SOLAR.RELATIVE_AIR_MASS(60)` gives `1.99429285253` | `=SOLAR.RELATIVE_AIR_MASS_U(60, 1)` gives the row `1.99429285253`, `0.0598573090458`, empty note |

A negative, infinite or NaN standard deviation gives an error.

In the XLL an error cell holds no text, so a refused call shows `#NUM!` (bad input) or `#VALUE!` (other failure) and the reason is in [c-api.md](c-api.md). A function with a range argument has no `_U` form here: `SOLAR.SOLAR_POSITION`, `SOLAR.SUN_RISE_TRANSIT_SET`, `SOLAR.SPA_TOPOCENTRIC`, `SOLAR.SAPM_IAM`, `SOLAR.TABLE_IAM` and `SOLAR.JULIAN_DAY`. The `_U` functions are:

`SOLAR.COS_ANGLE_OF_INCIDENCE_U`, `SOLAR.RELATIVE_AIR_MASS_U`, `SOLAR.ABSOLUTE_AIR_MASS_U`, `SOLAR.EXTRATERRESTRIAL_IRRADIANCE_U`, `SOLAR.HAURWITZ_GHI_U`, `SOLAR.INEICHEN_PEREZ_U`, `SOLAR.CLEARNESS_INDEX_U`, `SOLAR.ERBS_DIFFUSE_FRACTION_U`, `SOLAR.ERBS_U`, `SOLAR.ISOTROPIC_SKY_DIFFUSE_U`, `SOLAR.GROUND_DIFFUSE_U`, `SOLAR.BEAM_COMPONENT_U`, `SOLAR.HAY_DAVIES_SKY_DIFFUSE_U`, `SOLAR.ASHRAE_IAM_U`, `SOLAR.MARTIN_RUIZ_IAM_U`, `SOLAR.PHYSICAL_IAM_U`, `SOLAR.SANDIA_MODULE_TEMPERATURE_U`, `SOLAR.SANDIA_CELL_TEMPERATURE_U`, `SOLAR.FAIMAN_TEMPERATURE_U`, `SOLAR.PVSYST_TEMPERATURE_U`, `SOLAR.DELTA_T_U`, `SOLAR.ROSS_TEMPERATURE_U`, `SOLAR.NOCT_SIMPLE_TEMPERATURE_U`, `SOLAR.GENERIC_LINEAR_TEMPERATURE_U`, `SOLAR.BOLAND_DIFFUSE_FRACTION_U`, `SOLAR.BOLAND_U`, `SOLAR.ORGILL_HOLLANDS_DIFFUSE_FRACTION_U`, `SOLAR.ORGILL_HOLLANDS_U`, `SOLAR.CLOSURE_DNI_U`, `SOLAR.CLOSURE_GHI_U`, `SOLAR.CLOSURE_DHI_U`, `SOLAR.CLEARSKY_INDEX_U`, `SOLAR.TRACKER_IDEAL_ROTATION_U`, `SOLAR.PROFILE_ANGLE_U`, `SOLAR.MASKING_ANGLE_U`, `SOLAR.ROW_SHADED_FRACTION_U`, `SOLAR.MASKED_SKY_VIEW_FACTOR_U`, `SOLAR.SCHLICK_IAM_U`, `SOLAR.HOUR_ANGLE_U`, `SOLAR.SUNSET_HOUR_ANGLE_U`, `SOLAR.DAILY_EXTRATERRESTRIAL_HORIZONTAL_U`, `SOLAR.REINDL_SKY_DIFFUSE_U`, `SOLAR.KLUCHER_SKY_DIFFUSE_U`, `SOLAR.KING_SKY_DIFFUSE_U`, `SOLAR.UNIX_TO_JULIAN_DAY_U`, `SOLAR.SPA_GEOCENTRIC_U`, `SOLAR.ANALYTIC_SUN_POSITION_U`, `SOLAR.TRACKER_ROTATION_U`, `SOLAR.TRACKER_SURFACE_U`


`SOLAR.PEREZ_COMPONENTS` returns three values (isotropic, circumsolar, horizon) in three cells of one row. It has no `_U` form here: the C header has no uncertain function for `perez_components`, so there is nothing to call.

## Technical notes

These notes are for people who maintain the add-in.

### Lint and tests

- gcc flags: `-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -fanalyzer` and more
  (the full list is `XLL_FLAGS` in `tools/gate.sh`).
- `clang-tidy` with `excel-xll/.clang-tidy` and `cppcheck` run on the XLL and the harness.
- The harness `excel-xll/tests/harness.c` runs under wine. It registers every UDF, replays every f64 fixture row
  against the exported functions, and checks this document (`excel-xll/tests/docs.c`).
- The wine prefix is `target/xll/wine`. The gate sets `WINEDLLOVERRIDES="mscoree,mshtml="` so wine does not ask to
  install Mono or Gecko.
- The harness exits with 1 if the function list or the example below differs from the XLL, and prints the first
  differing line.
- Exception syntax: a check that the tools flag falsely has `// NOLINT(<check>): <reason>` or
  `// cppcheck-suppress <id>`; each has a reason on the same line.
