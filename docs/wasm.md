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
| 3 | JavaScript wrapper | open |
| 4 | Gate step with the types check and the fixture replay | open |
| 5 | This document in full and the example | open |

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
| 46 | `sun_rise_transit_set` | yes | jd_0h_ut, delta_t, Site (6 fields) | transit, sunrise, sunset |
| 47 | `hour_angle` | yes | hours_ut, longitude, equation_of_time | 1 |
| 48 | `analytic_sun_position` | yes | latitude, declination, hour_angle | zenith, azimuth |
| 49 | `sunset_hour_angle` | yes | latitude, declination | 1 |
| 50 | `daily_extraterrestrial_horizontal` | yes | latitude, declination, dni_extra | 1 |
| 51 | `reindl_sky_diffuse` | yes | surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni, ghi, dhi, dni_extra | 1 |
| 52 | `klucher_sky_diffuse` | yes | surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, ghi, dhi | 1 |
| 53 | `king_sky_diffuse` | yes | surface_tilt, solar_zenith, ghi, dhi | 1 |

Struct arguments are flattened in core field order: `Site` is latitude, longitude, elevation,
pressure, temperature, atmospheric_refraction. `Geocentric` is heliocentric_longitude,
heliocentric_latitude, radius_vector, nutation_longitude, nutation_obliquity, true_obliquity,
apparent_longitude, apparent_sidereal_time, right_ascension, declination, equation_of_time.
`Topocentric` results are hour_angle, right_ascension, declination, elevation_uncorrected,
elevation, zenith, azimuth. Time and SPA use the f64 core even through `call_f32`: inputs
are rounded to f32 and widened, and outputs retain their f64 core bits. Calendar year and
month must be integers representable as i32 and u32; conversion errors name that input.
For `table_iam`, N is half the remaining argument count; an odd remainder gives status 100.
An even remainder with fewer than two knots reaches core validation and gives a core error.
