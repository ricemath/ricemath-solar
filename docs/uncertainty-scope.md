# Uncertain numbers: which functions, which limits, which seams

This page is made by `tools/oracle/gen_uncertainty_scope.py`. Do not edit it by hand.

A function is **in scope** when it takes real numbers (f64 or f32) and returns a number
or a small record of numbers. It is **not in scope** when it is an exact or integer
function, takes arrays or callbacks, is a batch or SIMD function, or is a helper.

A **seam** is a place where the formula, a table row, a clamp or a regime changes.
At a seam the step is the jump of the value; the slopes are the derivatives on both
sides. They are calculated with mpmath at 50 digits. The result is **corner** when the
step is at most 1 % of the std_dev that the caller can expect, and **jump** otherwise.
For a diffuse fraction a typical std_dev is 0.05,
so the limit is 0.0005.

Status: the limits come from `src/` for every function. The step and the slopes are
calculated for the two diffuse-fraction models; the other seams are listed with their
source line and marked
`open: step not yet calculated`. A follow-up row calculates them.

Java status: `Solar` has a `Measured` overload with the same name for every in-scope
function that has a `Propagate` method in `Uncertain`. Plain calls do not change.
`java/src/test/java/com/ricemath/solar/ReferenceTest.java` replays
`tests/data/uncertain_reference.tsv` against the overloads.

C# status: `Solar` has an overload with the same name, with `Measured` arguments,
for the same functions as Java. The class `Uncertain` has the `Propagate` methods.
Plain calls do not change. `csharp/tests/Program.cs` replays
`tests/data/uncertain_reference.tsv` against the overloads.

Excel status: both add-ins have a `_U` function beside each in-scope function that has a
`_propagate` export and takes plain numbers. `solar_position`, `sun_rise_transit_set` and
`spa_topocentric` take ranges and have no `_U` form yet.

| function | scope | input limits or reason | seams | result |
|---|---|---|---|---|
| `batch::faiman_temperature_batch` | not in scope | batch function (slices) | | |
| `batch::pvsyst_temperature_batch` | not in scope | batch function (slices) | | |
| `batch::ross_temperature_batch` | not in scope | batch function (slices) | | |
| `bulk::function_by_id` | not in scope | table lookup and a loop over rows; it adds no model, and each row uses the plain function | | |
| `bulk::function_by_name` | not in scope | table lookup and a loop over rows; it adds no model, and each row uses the plain function | | |
| `bulk::call_batch` | not in scope | table lookup and a loop over rows; it adds no model, and each row uses the plain function | | |
| `bulk::call_batch_f32` | not in scope | table lookup and a loop over rows; it adds no model, and each row uses the plain function | | |
| `bulk::call_batch_stats` | not in scope | the statistics describe the results of the formula, not the uncertainty of the inputs | | |
| `bulk::call_batch_stats_f32` | not in scope | the statistics describe the results of the formula, not the uncertainty of the inputs | | |
| `cell_temperature::sandia_module_temperature` | in scope | poa_global in [T::ZERO, T::MAX]; wind_speed in [T::ZERO, T::MAX]; temp_air finite; a finite; b finite | none read in src/ (one closed form on the whole domain) | none |
| `cell_temperature::sandia_cell_temperature` | in scope | poa_global in [T::ZERO, T::MAX]; wind_speed in [T::ZERO, T::MAX]; temp_air finite; a finite; b finite; delta_t finite | none read in src/ (one closed form on the whole domain) | none |
| `cell_temperature::faiman_temperature` | in scope | poa_global in [T::ZERO, T::MAX]; wind_speed in [T::ZERO, T::MAX]; u1 in [T::ZERO, T::MAX]; temp_air finite | none read in src/ (one closed form on the whole domain) | none |
| `cell_temperature::pvsyst_temperature` | in scope | poa_global in [T::ZERO, T::MAX]; wind_speed in [T::ZERO, T::MAX]; u_v in [T::ZERO, T::MAX]; alpha_absorption in [T::ZERO, T::ONE]; temp_air finite | none read in src/ (one closed form on the whole domain) | none |
| `cell_temperature::ross_temperature` | in scope | poa_global in [T::ZERO, T::MAX]; temp_air finite | none read in src/ (one closed form on the whole domain) | none |
| `cell_temperature::noct_simple_temperature` | in scope | poa_global in [T::ZERO, T::MAX]; transmittance_absorptance in [T::MIN_POSITIVE, T::ONE,]; temp_air finite | none read in src/ (one closed form on the whole domain) | none |
| `cell_temperature::generic_linear_temperature` | in scope | poa_global in [T::ZERO, T::MAX]; wind_speed in [T::ZERO, T::MAX]; du_wind in [T::ZERO, T::MAX]; absorptance in [T::MIN_POSITIVE, T::ONE]; temp_air finite | none read in src/ (one closed form on the whole domain) | none |
| `clearsky::haurwitz_ghi` | in scope | see the function doc | zenith >= 90: the formula to 0 (`src/clearsky.rs:97`) | open: step not yet calculated |
| `clearsky::ineichen_perez` | in scope | zenith in [T::ZERO, T::from_f64(180.0]; linke_turbidity in [T::ONE, T::MAX]; altitude in [T::from_f64(-1000.0), T::from_f64(10000.0] | zenith >= 90: the formula to 0; dni2 <= dni1 branch (`src/clearsky.rs:171, 190`) | open: step not yet calculated |
| `decomposition::clearness_index` | in scope | ghi in [T::ZERO, T::MAX]; zenith in [T::ZERO, T::from_f64(180.0] | cos(zenith) floor 0.065; kt capped at 1 (`src/decomposition.rs:89-90`) | open: step not yet calculated |
| `decomposition::erbs_diffuse_fraction` | in scope | clearness_index in [T::ZERO, T::ONE] | kt = 0.22: 1 - 0.09 kt to the quartic (`src/decomposition.rs:137`); step -0.00027240384, slope left -0.09, slope right -0.12010269 | corner |
| `decomposition::erbs_diffuse_fraction` | in scope | clearness_index in [T::ZERO, T::ONE] | kt = 0.8: the quartic to the constant 0.165 (`src/decomposition.rs:139`); step -0.0002696, slope left 0.179568, slope right 0.0 | corner |
| `decomposition::erbs` | in scope | see the function doc | zenith >= 87: the split to the fraction-only branch (`src/decomposition.rs:206`) | open: step not yet calculated |
| `decomposition::boland_diffuse_fraction` | in scope | clearness_index in [T::ZERO, T::ONE]; a finite; b finite | none read in src/ (one closed form on the whole domain) | none |
| `decomposition::boland` | in scope | see the function doc | none read in src/ (one closed form on the whole domain) | none |
| `decomposition::orgill_hollands_diffuse_fraction` | in scope | clearness_index in [T::ZERO, T::ONE] | kt = 0.35: 1 - 0.249 kt to 1.557 - 1.84 kt (`src/decomposition.rs:347`); step 0.00015, slope left -0.249, slope right -1.84 | corner |
| `decomposition::orgill_hollands_diffuse_fraction` | in scope | clearness_index in [T::ZERO, T::ONE] | kt = 0.75: 1.557 - 1.84 kt to the constant 0.177 (`src/decomposition.rs:349`); step -1.3363824e-51, slope left -1.84, slope right 0.0 | corner |
| `decomposition::orgill_hollands` | in scope | see the function doc | none read in src/ (one closed form on the whole domain) | none |
| `decomposition::closure_dni` | in scope | ghi in [T::ZERO, T::MAX]; dhi in [T::ZERO, ghi]; zenith in [T::ZERO, T::from_f64(180.0] | zenith >= 90 branch (`src/decomposition.rs:434`) | open: step not yet calculated |
| `decomposition::closure_ghi` | in scope | dni in [T::ZERO, T::MAX]; dhi in [T::ZERO, T::MAX]; zenith in [T::ZERO, T::from_f64(180.0] | cos(zenith) clamped at 0 (`src/decomposition.rs:473`) | open: step not yet calculated |
| `decomposition::closure_dhi` | in scope | ghi in [T::ZERO, T::MAX]; dni in [T::ZERO, T::MAX]; zenith in [T::ZERO, T::from_f64(180.0] | cos(zenith) clamped at 0; negative dhi branch (`src/decomposition.rs:507-508`) | open: step not yet calculated |
| `decomposition::clearsky_index` | in scope | ghi in [T::ZERO, T::MAX]; clearsky_ghi in [T::ZERO, T::MAX] | ratio capped at max_index (`src/decomposition.rs:551`) | open: step not yet calculated |
| `decomposition::airmass_kasten1966` | in scope | zenith in [T::ZERO, T::from_f64(90.0] | none read in src/ (one closed form on the whole domain) | none |
| `decomposition::disc_kn` | not in scope | empirical fit with a step at kt = 0.60 and no stated input uncertainty | | |
| `decomposition::disc` | not in scope | empirical fit with a step at kt = 0.60 and no stated input uncertainty | | |
| `delta_t::delta_t` | in scope | year in [T::from_f64(-2000.0), T::from_f64(6000.0] | polynomial pieces at the year edges (-500, 500, 1600, 1700, 1800, 1860, 1900, 1920, 1941, 1961, 1986, 2005, 2050, 2150) (`src/delta_t.rs:85-184`) | open: step not yet calculated |
| `geometry::cos_angle_of_incidence` | in scope | surface_tilt in [T::ZERO, d180]; surface_azimuth in [-d360, d360]; solar_zenith in [T::ZERO, d180]; solar_azimuth in [-d360, d360] | result clamped to [-1, 1] (`src/geometry.rs:72`) | open: step not yet calculated |
| `geometry::relative_air_mass` | in scope | zenith in [T::ZERO, T::from_f64(180.0] | zenith > 90 is an error (the domain edge) (`src/geometry.rs:121`) | open: step not yet calculated |
| `geometry::absolute_air_mass` | in scope | see the function doc | none read in src/ (one closed form on the whole domain) | none |
| `geometry::extraterrestrial_irradiance` | in scope | see the function doc | none read in src/ (one closed form on the whole domain) | none |
| `geometry::tracker_ideal_rotation` | in scope | see the function doc | none read in src/ (one closed form on the whole domain) | none |
| `geometry::tracker_rotation` | in scope | max_angle in [T::ZERO, T::from_f64(90.0]; gcr in [T::ZERO, T::ONE] | zenith >= 90; backtrack when ratio < 1; clamp at max_angle (`src/geometry.rs:391-406`) | open: step not yet calculated |
| `geometry::tracker_surface` | in scope | rotation in [T::from_f64(-180.0), T::from_f64(180.0]; axis_azimuth in [-d360, d360] | azimuth wrap at 0 and 360 (`src/geometry.rs:470-474`) | open: step not yet calculated |
| `geometry::profile_angle` | in scope | solar_zenith in [T::ZERO, T::from_f64(180.0]; solar_azimuth in [-d360, d360]; surface_azimuth in [-d360, d360] | zenith > 90 is an error; cos(z) clamped at 0 (`src/geometry.rs:516-523`) | open: step not yet calculated |
| `geometry::masking_angle` | in scope | surface_tilt in [T::ZERO, T::from_f64(90.0]; gcr in [T::ZERO, T::ONE]; slant_height in [T::ZERO, T::ONE] | none read in src/ (one closed form on the whole domain) | none |
| `geometry::row_shaded_fraction` | in scope | profile_angle in [T::ZERO, T::from_f64(180.0]; surface_tilt in [T::ZERO, T::from_f64(90.0]; gcr in [T::ZERO, T::ONE] | sum >= 180 or 0 branch; result clamped to [0, 1] (`src/geometry.rs:600-608`) | open: step not yet calculated |
| `geometry::masked_sky_view_factor` | in scope | surface_tilt in [T::ZERO, T::from_f64(90.0]; masking_angle in [T::ZERO, T::from_f64(90.0] | none read in src/ (one closed form on the whole domain) | none |
| `iam::ashrae_iam` | in scope | aoi in [T::ZERO, T::from_f64(180.0]; b0 in [T::ZERO, T::MAX] | aoi >= 90 branch; result clamped at 0 (`src/iam.rs:96-101`) | open: step not yet calculated |
| `iam::martin_ruiz_iam` | in scope | aoi in [T::ZERO, T::from_f64(180.0] | aoi >= 90 branch (`src/iam.rs:150`) | open: step not yet calculated |
| `iam::physical_iam` | in scope | aoi in [T::ZERO, T::from_f64(180.0]; n in [T::ONE, T::MAX]; extinction in [T::ZERO, T::MAX]; thickness in [T::ZERO, T::MAX] | aoi >= 90 branch (`src/iam.rs:207`) | open: step not yet calculated |
| `iam::schlick_iam` | in scope | aoi in [T::ZERO, T::from_f64(180.0] | aoi >= 90 branch (`src/iam.rs:270`) | open: step not yet calculated |
| `iam::sapm_iam` | not in scope | takes an array of coefficients | | |
| `iam::table_iam` | not in scope | takes slices (table of angles and values) | | |
| `position::solar_position` | in scope | see the function doc | topocentric hour angle and azimuth wrap (`src/spa_topocentric.rs:limit`); step 360 | jump |
| `position::solar_position` | in scope | see the function doc | refraction switches on at -(0.26667 + refraction) (`src/spa_topocentric.rs:de`); step of the refraction at the horizon, about 0.5 degree | jump |
| `position::sun_rise_transit_set` | in scope | jd_0h_ut in [990_557.5, 3_912_880.5] | |argument| >= 1: no sunrise or sunset (error edge) (`src/position.rs:179`); step 0, slope infinite at the edge | corner |
| `position::sun_rise_transit_set` | in scope | jd_0h_ut in [990_557.5, 3_912_880.5] | event moves to the next or previous day (`src/position.rs:186`); step 1 day | jump |
| `position::hour_angle` | in scope | see the function doc | angle wraps at -180 and 180 (`src/position.rs:247`); step 360 | jump |
| `position::analytic_sun_position` | in scope | see the function doc | cosine clamped to [-1, 1] (`src/position.rs:294`); step 0, slope infinite at the edge | corner |
| `position::analytic_sun_position` | in scope | see the function doc | azimuth wraps at north (sin h = 0, south < 0) (`src/position.rs:297`); step 360 | jump |
| `position::sunset_hour_angle` | in scope | see the function doc | polar day and night branches (`src/position.rs:330-332`); step 0 (acos(-1) = 180, acos(1) = 0), slope infinite at the edge | corner |
| `position::daily_extraterrestrial_horizontal` | in scope | see the function doc | polar day and night branches (`src/position.rs:376`); step 0 | corner |
| `position::daily_extraterrestrial_horizontal` | in scope | see the function doc | integral clamped at 0 (`src/position.rs:376`); step 0 | corner |
| `single_diode::desoto_parameters` | not in scope | implicit root found by iteration; the first-order rule needs implicit-function derivatives, left to a later task (docs/expansion/single-diode-pv-model.md) | | |
| `single_diode::current_at_voltage` | not in scope | implicit root found by iteration; the first-order rule needs implicit-function derivatives, left to a later task (docs/expansion/single-diode-pv-model.md) | | |
| `single_diode::voltage_at_current` | not in scope | implicit root found by iteration; the first-order rule needs implicit-function derivatives, left to a later task (docs/expansion/single-diode-pv-model.md) | | |
| `single_diode::open_circuit_voltage` | not in scope | implicit root found by iteration; the first-order rule needs implicit-function derivatives, left to a later task (docs/expansion/single-diode-pv-model.md) | | |
| `single_diode::short_circuit_current` | not in scope | implicit root found by iteration; the first-order rule needs implicit-function derivatives, left to a later task (docs/expansion/single-diode-pv-model.md) | | |
| `single_diode::max_power_point` | not in scope | implicit root found by iteration; the first-order rule needs implicit-function derivatives, left to a later task (docs/expansion/single-diode-pv-model.md) | | |
| `spa_geocentric::spa_geocentric` | in scope | jd in [990_557.5, 3_912_880.5]; delta_t in [-8000.0, 8000.0] | longitude, right ascension and sidereal time wrap (`src/spa_geocentric.rs:limit`); step 360 | jump |
| `spa_geocentric::spa_geocentric` | in scope | jd in [990_557.5, 3_912_880.5]; delta_t in [-8000.0, 8000.0] | equation of time changes by 1440 minutes beyond +-20 (`src/spa_geocentric.rs:equation_of_time`); step 1440 | jump |
| `spa_topocentric::spa_topocentric` | in scope | right_ascension finite; apparent_sidereal_time finite | topocentric hour angle wraps by 360 degrees (`src/spa_topocentric/uncertain_forms.rs:topocentric_dual`); step 360 | jump |
| `spa_topocentric::spa_topocentric` | in scope | right_ascension finite; apparent_sidereal_time finite | refraction switches on at -(0.26667 + refraction) (`src/spa_topocentric/uncertain_forms.rs:topocentric_dual`); step of the refraction at the horizon, about 0.5 degree | jump |
| `spa_topocentric::spa_topocentric` | in scope | right_ascension finite; apparent_sidereal_time finite | azimuth wraps by 360 degrees (`src/spa_topocentric/uncertain_forms.rs:topocentric_dual`); step 360 | jump |
| `time::julian_day` | not in scope | integer arguments (year, month): exact calendar function | | |
| `time::unix_to_julian_day` | in scope | seconds finite | none read in src/ (one closed form on the whole domain) | none |
| `transposition::isotropic_sky_diffuse` | in scope | surface_tilt in [T::ZERO, T::from_f64(180.0]; dhi in [T::ZERO, T::MAX] | none read in src/ (one closed form on the whole domain) | none |
| `transposition::ground_diffuse` | in scope | surface_tilt in [T::ZERO, T::from_f64(180.0]; ghi in [T::ZERO, T::MAX]; albedo in [T::ZERO, T::ONE] | none read in src/ (one closed form on the whole domain) | none |
| `transposition::beam_component` | in scope | dni in [T::ZERO, T::MAX] | cos(aoi) clamped at 0 (`src/transposition.rs:187`) | open: step not yet calculated |
| `transposition::hay_davies_sky_diffuse` | in scope | dni in [T::ZERO, T::MAX]; dhi in [T::ZERO, T::MAX] | cos(zenith) floor 0.01745; cos(aoi) clamped at 0 (`src/transposition.rs:263-264`) | open: step not yet calculated |
| `transposition::reindl_sky_diffuse` | in scope | dni in [T::ZERO, T::MAX]; ghi in [T::ZERO, T::MAX]; dhi in [T::ZERO, T::MAX] | cos(zenith) floor 0.01745; result clamped at 0 (`src/transposition.rs:315-323`) | open: step not yet calculated |
| `transposition::klucher_sky_diffuse` | in scope | ghi in [T::ZERO, T::MAX]; dhi in [T::ZERO, T::MAX] | result clamped at 0 (`src/transposition.rs:372`) | open: step not yet calculated |
| `transposition::king_sky_diffuse` | in scope | see the function doc | result clamped at 0 (`src/transposition.rs:437`) | open: step not yet calculated |
| `transposition::perez_components` | in scope | dni in [T::ZERO, T::MAX]; dhi in [T::ZERO, T::MAX]; airmass_absolute in [T::ZERO, T::MAX] | dhi == 0 branch; e bin bounds (jump); cos(aoi) clamped at 0; cos(zenith) floor cos 85 deg (`src/transposition.rs:533-552`) | open: step not yet calculated |
| `transposition::perez_sky_diffuse` | in scope | see the function doc | e bin bounds (jump); sum clamped at 0; dhi == 0 branch (`src/transposition.rs:599-620`) | open: step not yet calculated |
| `uncertain_rest_hand::julian_day_u` | not in scope | Rust measured adapter; C ABI is a separate binding task | | |
| `uncertain_rest_hand::sapm_iam_u` | not in scope | Rust measured adapter; C ABI is a separate binding task | | |
| `uncertain_rest_hand::desoto_parameters_u` | not in scope | Rust measured adapter; C ABI is a separate binding task | | |
| `uncertain_rest_hand::max_power_point_u` | not in scope | Rust measured adapter; C ABI is a separate binding task | | |
| `uncertain_rest_hand::panel_energy_day_u` | not in scope | Rust measured adapter; C ABI is a separate binding task | | |
| `whole_task::panel_energy_day` | not in scope | the result is a record; each part has its own form for uncertain numbers | | |
