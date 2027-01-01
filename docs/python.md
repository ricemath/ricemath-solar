# Python

## Status

The package `python/pyrmathsolar` is built with maturin as platform wheels named `pyrmathsolar`
(`cp311-abi3-<platform>`: one wheel per platform for every CPython 3.11 or later). The wheel
uses the compiled module: it holds the pyo3 module `pyrmathsolar._native_pyo3`, built from
`python/pyo3` over the Rust crate, and the ctypes layer (`_native.py`, `_functions.py`,
`_errors.py`). `import pyrmathsolar` uses `pyrmathsolar._native_pyo3` when it imports; only when
the compiled module is absent (a source checkout on `PYTHONPATH`) does the package fall back
to the ctypes layer over the C library of `capi/`. It needs no runtime dependency outside the
Python standard library. Tests use pytest; lint checks use ruff.

## Install

```sh
pip install pyrmathsolar
```

```python
import pyrmathsolar
```

The package needs Python 3.11 or later. The wheels are for these platforms:

- Linux x86_64 and aarch64 (manylinux and musllinux)
- macOS x86_64 and arm64
- Windows AMD64

A wheel has no runtime dependency.

### Build from source

You need Rust and maturin. Start at the repository root. Build the wheel:

```sh
cd python && maturin build --release --locked --out ../wheelhouse
```

Then install the wheel from that directory:

```sh
pip install --no-index --find-links ../wheelhouse pyrmathsolar
```

The build backend in `python/pyproject.toml` is maturin with `bindings = "pyo3"`,
`module-name = "pyrmathsolar._native_pyo3"` and the pyo3 feature `abi3-py311`.
`.github/workflows/wheels.yml` builds the wheels with maturin-action. It runs the replay test
on each platform except musllinux. The gate (`tools/python/wheel_step.sh`) builds the
wheel, installs it into a fresh virtual environment, checks that `import pyrmathsolar` uses
`pyrmathsolar._native_pyo3`, and replays the fixture results through it with equal bits.

## Compiled module and ctypes layer

Both layers give the same public names, signatures, dataclasses and error classes, and the
Rust core performs all solar calculations; neither layer contains solar formulas. The ctypes
layer calls the C library directly and needs no extension build.

Call overhead: a ctypes call converts each argument through its `argtypes`, builds the C
call frame with libffi and converts the result back, which costs some microseconds per call.
The pyo3 module is a direct CPython extension call with no libffi step, and typically costs a
fraction of that. For a scalar function such as `julian_day` the solar arithmetic is small,
so the call overhead dominates, and the compiled module is several times faster per call. For
the SPA position calls the arithmetic dominates, and the two layers differ less.

## Setup

From the repository root, build the shared C library, then run the example:

```sh
cargo build --offline --locked --release -j 2 -p ricemath-solar-capi
PYTHONPATH=python python3 python/examples/example.py
```

`PYTHONPATH=python` makes the package importable. The loader tries `RICEMATH_SOLAR_LIB`, then
`_lib/` next to `_native.py` (an installed wheel), then `target/release/`: `libricemath_solar_capi.so` on Linux,
`libricemath_solar_capi.dylib` on macOS, or `ricemath_solar_capi.dll` on Windows.
Set `RICEMATH_SOLAR_LIB` before import to use a different build:

```sh
PYTHONPATH=python RICEMATH_SOLAR_LIB=/absolute/path/libricemath_solar_capi.so python3 python/examples/example.py
```

The override selects the native library, not the Python import path. An unavailable library
raises `LibraryNotFoundError`, with the override, the wheel path and the repository path in
the message.

## API

Import with `import pyrmathsolar as solar`. Functions accept positional or keyword
arguments. The table lists every public export; C calls also take output and detail pointers,
which the wrapper supplies. Python omits array lengths and derives them from the sequences.
`b` in `sapm_iam` must contain six coefficients; `angles` and `values` in `table_iam`
are sequences. `tracker_rotation` takes a boolean `backtrack`.

Unsuffixed numeric functions use f64. Each listed `_f32` function converts inputs to f32
and returns its f32 result as a Python float, including fields of result dataclasses.
The `_ratio` forms accept integers and `fractions.Fraction` values and return a `Fraction`.
A float argument selects the plain function and returns a float; an integer that cannot be
represented exactly as a float raises `ValueError`. The `_i64` forms accept only signed
64-bit integers and return a `Fraction`. Both forms refuse `bool`. See
[Number types](../python/README.md#number-types) for examples and unavailable forms.

Angles are degrees, irradiance W/m², temperature °C, wind speed m/s; pressure is Pa for
`absolute_air_mass` and mbar for `Site`. Sun times are UT day fractions and daily
extraterrestrial horizontal irradiation is Wh/m². See [C API](c-api.md) and [specs](../spec/)
for parameter ranges and model units. `__version__` is the string from `rm_solar_version()`.

| Python name | C function or counterpart | Arguments / result or meaning |
|---|---|---|
| `AnalyticPosition` | `rm_solar_analytic_position` | Frozen dataclass: `zenith, azimuth` |
| `Components` | `rm_solar_components` | Frozen dataclass: `ghi, dni, dhi` |
| `ErrorKind` | `rm_solar_error_kind` | IntEnum: OK=0, INVALID_INPUT=1, NO_VALUE=2, NULL_POINTER=3, PANIC=4, UNKNOWN_ERROR=5 |
| `Geocentric` | `rm_solar_geocentric` | Frozen dataclass: `heliocentric_longitude, heliocentric_latitude, radius_vector, nutation_longitude, nutation_obliquity, true_obliquity, apparent_longitude, apparent_sidereal_time, right_ascension, declination, equation_of_time` |
| `InvalidInputError` | `rm_solar_error_detail` | Kind 1; also ValueError |
| `LibraryNotFoundError` | `ctypes.CDLL` | OSError subclass when native library loading fails |
| `NoValueError` | `rm_solar_error_detail` | Kind 2; also ArithmeticError |
| `NullPointerError` | `rm_solar_error_detail` | Kind 3 |
| `PanicError` | `rm_solar_error_detail` | Kind 4 |
| `ClearSky` | `rm_solar_clear_sky` | Frozen dataclass: `linke_turbidity, albedo, solar_constant, delta_t` |
| `Panel` | `rm_solar_panel` | Frozen dataclass: `tilt, azimuth, area_m2, efficiency` |
| `PanelEnergyDay` | `rm_solar_panel_energy_day_record` | Frozen dataclass: the day record of `panel_energy_day`; an absent field is `None` |
| `panel_energy_day` | `rm_solar_panel_energy_day` | Clear-sky energy of a panel in one day, one call; see python/tests/test_whole_task.py |
| `Site` | `rm_solar_site` | Frozen dataclass: `latitude, longitude, elevation, pressure, temperature, atmospheric_refraction` |
| `SolarError` | `rm_solar_error_detail` | Base exception for nonzero C status |
| `SunTimes` | `rm_solar_sun_times` | Frozen dataclass: `transit, sunrise, sunset` |
| `DesotoParameters` | `rm_solar_desoto` | Frozen dataclass: `il, i0, a, rs, rsh` |
| `MaxPowerPoint` | `rm_solar_max_power_point` | Frozen dataclass: `v_mp, i_mp, p_mp, i_sc, v_oc, fill_factor` |
| `Topocentric` | `rm_solar_topocentric` | Frozen dataclass: `hour_angle, right_ascension, declination, elevation_uncorrected, elevation, zenith, azimuth` |
| `TrackerSurface` | `rm_solar_surface_orientation` | Frozen dataclass: `surface_tilt, surface_azimuth` |
| `PerezComponents` | `rm_solar_perez_parts` | Frozen dataclass: `isotropic, circumsolar, horizon` |
| `UnknownError` | `rm_solar_error_detail` | Kind 5 |
| `NearLimitWarning` | `rm_solar_*_propagate` | UserWarning subclass; names the inputs that are near a range limit |
| `UncertainAnalyticPosition` | `rm_solar_analytic_position_propagate` | Frozen dataclass: `zenith, azimuth, unavailable`; an unavailable field is None with its reason in `unavailable` |
| `UncertainComponents` | `rm_solar_components_propagate` | Frozen dataclass: `ghi, dni, dhi, unavailable` |
| `UncertainGeocentric` | `rm_solar_geocentric_propagate` | Frozen dataclass of the Geocentric fields plus `unavailable` |
| `UncertainSunTimes` | `rm_solar_sun_times_propagate` | Frozen dataclass: `transit, sunrise, sunset, unavailable` |
| `UncertainTopocentric` | `rm_solar_topocentric_propagate` | Frozen dataclass of the Topocentric fields plus `unavailable` |
| `UncertainTrackerSurface` | `rm_solar_surface_orientation_propagate` | Frozen dataclass: `surface_tilt, surface_azimuth, unavailable` |
| `cos_angle_of_incidence` | `rm_solar_cos_angle_of_incidence` | `(surface_tilt, surface_azimuth, solar_zenith, solar_azimuth) → float` |
| `cos_angle_of_incidence_f32` | `rm_solar_cos_angle_of_incidence_f32` | `(surface_tilt, surface_azimuth, solar_zenith, solar_azimuth) → float` |
| `relative_air_mass` | `rm_solar_relative_air_mass` | `(zenith) → float` |
| `relative_air_mass_f32` | `rm_solar_relative_air_mass_f32` | `(zenith) → float` |
| `absolute_air_mass` | `rm_solar_absolute_air_mass` | `(relative_air_mass, pressure) → float` |
| `absolute_air_mass_f32` | `rm_solar_absolute_air_mass_f32` | `(relative_air_mass, pressure) → float` |
| `extraterrestrial_irradiance` | `rm_solar_extraterrestrial_irradiance` | `(day_of_year, solar_constant) → float` |
| `extraterrestrial_irradiance_f32` | `rm_solar_extraterrestrial_irradiance_f32` | `(day_of_year, solar_constant) → float` |
| `haurwitz_ghi` | `rm_solar_haurwitz_ghi` | `(zenith) → float` |
| `haurwitz_ghi_f32` | `rm_solar_haurwitz_ghi_f32` | `(zenith) → float` |
| `desoto_parameters` | `rm_solar_desoto_parameters` | `(s, t_cell, alpha_sc, a_ref, il_ref, i0_ref, rsh_ref, rs, eg_ref, deg_dt) → DesotoParameters` |
| `desoto_parameters_f32` | `rm_solar_desoto_parameters_f32` | `(s, t_cell, alpha_sc, a_ref, il_ref, i0_ref, rsh_ref, rs, eg_ref, deg_dt) → DesotoParameters` |
| `current_at_voltage` | `rm_solar_current_at_voltage` | `(v, il, i0, a, rs, rsh) → float` |
| `current_at_voltage_f32` | `rm_solar_current_at_voltage_f32` | `(v, il, i0, a, rs, rsh) → float` |
| `voltage_at_current` | `rm_solar_voltage_at_current` | `(i, il, i0, a, rs, rsh) → float` |
| `voltage_at_current_f32` | `rm_solar_voltage_at_current_f32` | `(i, il, i0, a, rs, rsh) → float` |
| `open_circuit_voltage` | `rm_solar_open_circuit_voltage` | `(il, i0, a, rs, rsh) → float` |
| `open_circuit_voltage_f32` | `rm_solar_open_circuit_voltage_f32` | `(il, i0, a, rs, rsh) → float` |
| `short_circuit_current` | `rm_solar_short_circuit_current` | `(il, i0, a, rs, rsh) → float` |
| `short_circuit_current_f32` | `rm_solar_short_circuit_current_f32` | `(il, i0, a, rs, rsh) → float` |
| `max_power_point` | `rm_solar_max_power_point` | `(il, i0, a, rs, rsh) → MaxPowerPoint` |
| `max_power_point_f32` | `rm_solar_max_power_point_f32` | `(il, i0, a, rs, rsh) → MaxPowerPoint` |
| `ineichen_perez` | `rm_solar_ineichen_perez` | `(zenith, air_mass, linke_turbidity, altitude, dni_extra) → Components` |
| `ineichen_perez_f32` | `rm_solar_ineichen_perez_f32` | `(zenith, air_mass, linke_turbidity, altitude, dni_extra) → Components` |
| `clearness_index` | `rm_solar_clearness_index` | `(ghi, zenith, dni_extra) → float` |
| `clearness_index_f32` | `rm_solar_clearness_index_f32` | `(ghi, zenith, dni_extra) → float` |
| `airmass_kasten1966` | `rm_solar_airmass_kasten1966` | `(zenith) → float` |
| `airmass_kasten1966_f32` | `rm_solar_airmass_kasten1966_f32` | `(zenith) → float` |
| `disc_kn` | `rm_solar_disc_kn` | `(kt, airmass) → float` |
| `disc_kn_f32` | `rm_solar_disc_kn_f32` | `(kt, airmass) → float` |
| `disc` | `rm_solar_disc` | `(ghi, zenith, i0_normal, airmass_absolute) → float` |
| `disc_f32` | `rm_solar_disc_f32` | `(ghi, zenith, i0_normal, airmass_absolute) → float` |
| `erbs_diffuse_fraction` | `rm_solar_erbs_diffuse_fraction` | `(clearness_index) → float` |
| `erbs_diffuse_fraction_f32` | `rm_solar_erbs_diffuse_fraction_f32` | `(clearness_index) → float` |
| `erbs` | `rm_solar_erbs` | `(ghi, zenith, dni_extra) → Components` |
| `erbs_f32` | `rm_solar_erbs_f32` | `(ghi, zenith, dni_extra) → Components` |
| `sandia_module_temperature` | `rm_solar_sandia_module_temperature` | `(poa_global, temp_air, wind_speed, a, b) → float` |
| `sandia_module_temperature_f32` | `rm_solar_sandia_module_temperature_f32` | `(poa_global, temp_air, wind_speed, a, b) → float` |
| `sandia_cell_temperature` | `rm_solar_sandia_cell_temperature` | `(poa_global, temp_air, wind_speed, a, b, delta_t) → float` |
| `sandia_cell_temperature_f32` | `rm_solar_sandia_cell_temperature_f32` | `(poa_global, temp_air, wind_speed, a, b, delta_t) → float` |
| `faiman_temperature` | `rm_solar_faiman_temperature` | `(poa_global, temp_air, wind_speed, u0, u1) → float` |
| `faiman_temperature_f32` | `rm_solar_faiman_temperature_f32` | `(poa_global, temp_air, wind_speed, u0, u1) → float` |
| `pvsyst_temperature` | `rm_solar_pvsyst_temperature` | `(poa_global, temp_air, wind_speed, u_c, u_v, module_efficiency, alpha_absorption) → float` |
| `pvsyst_temperature_f32` | `rm_solar_pvsyst_temperature_f32` | `(poa_global, temp_air, wind_speed, u_c, u_v, module_efficiency, alpha_absorption) → float` |
| `ross_temperature` | `rm_solar_ross_temperature` | `(poa_global, temp_air, noct) → float` |
| `ross_temperature_f32` | `rm_solar_ross_temperature_f32` | `(poa_global, temp_air, noct) → float` |
| `noct_simple_temperature` | `rm_solar_noct_simple_temperature` | `(poa_global, temp_air, noct, module_efficiency, transmittance_absorptance) → float` |
| `noct_simple_temperature_f32` | `rm_solar_noct_simple_temperature_f32` | `(poa_global, temp_air, noct, module_efficiency, transmittance_absorptance) → float` |
| `generic_linear_temperature` | `rm_solar_generic_linear_temperature` | `(poa_global, temp_air, wind_speed, u_const, du_wind, module_efficiency, absorptance) → float` |
| `generic_linear_temperature_f32` | `rm_solar_generic_linear_temperature_f32` | `(poa_global, temp_air, wind_speed, u_const, du_wind, module_efficiency, absorptance) → float` |
| `boland_diffuse_fraction` | `rm_solar_boland_diffuse_fraction` | `(clearness_index, a, b) → float` |
| `boland_diffuse_fraction_f32` | `rm_solar_boland_diffuse_fraction_f32` | `(clearness_index, a, b) → float` |
| `boland` | `rm_solar_boland` | `(ghi, zenith, dni_extra, a, b) → Components` |
| `boland_f32` | `rm_solar_boland_f32` | `(ghi, zenith, dni_extra, a, b) → Components` |
| `orgill_hollands_diffuse_fraction` | `rm_solar_orgill_hollands_diffuse_fraction` | `(clearness_index) → float` |
| `orgill_hollands_diffuse_fraction_f32` | `rm_solar_orgill_hollands_diffuse_fraction_f32` | `(clearness_index) → float` |
| `orgill_hollands` | `rm_solar_orgill_hollands` | `(ghi, zenith, dni_extra) → Components` |
| `orgill_hollands_f32` | `rm_solar_orgill_hollands_f32` | `(ghi, zenith, dni_extra) → Components` |
| `closure_dni` | `rm_solar_closure_dni` | `(ghi, dhi, zenith) → float` |
| `closure_dni_f32` | `rm_solar_closure_dni_f32` | `(ghi, dhi, zenith) → float` |
| `closure_ghi` | `rm_solar_closure_ghi` | `(dni, dhi, zenith) → float` |
| `closure_ghi_f32` | `rm_solar_closure_ghi_f32` | `(dni, dhi, zenith) → float` |
| `closure_dhi` | `rm_solar_closure_dhi` | `(ghi, dni, zenith) → float` |
| `closure_dhi_f32` | `rm_solar_closure_dhi_f32` | `(ghi, dni, zenith) → float` |
| `clearsky_index` | `rm_solar_clearsky_index` | `(ghi, clearsky_ghi, max_index) → float` |
| `clearsky_index_f32` | `rm_solar_clearsky_index_f32` | `(ghi, clearsky_ghi, max_index) → float` |
| `tracker_ideal_rotation` | `rm_solar_tracker_ideal_rotation` | `(solar_zenith, solar_azimuth, axis_tilt, axis_azimuth) → float` |
| `tracker_ideal_rotation_f32` | `rm_solar_tracker_ideal_rotation_f32` | `(solar_zenith, solar_azimuth, axis_tilt, axis_azimuth) → float` |
| `profile_angle` | `rm_solar_profile_angle` | `(solar_zenith, solar_azimuth, surface_azimuth) → float` |
| `profile_angle_f32` | `rm_solar_profile_angle_f32` | `(solar_zenith, solar_azimuth, surface_azimuth) → float` |
| `masking_angle` | `rm_solar_masking_angle` | `(surface_tilt, gcr, slant_height) → float` |
| `masking_angle_f32` | `rm_solar_masking_angle_f32` | `(surface_tilt, gcr, slant_height) → float` |
| `row_shaded_fraction` | `rm_solar_row_shaded_fraction` | `(profile_angle, surface_tilt, gcr) → float` |
| `row_shaded_fraction_f32` | `rm_solar_row_shaded_fraction_f32` | `(profile_angle, surface_tilt, gcr) → float` |
| `masked_sky_view_factor` | `rm_solar_masked_sky_view_factor` | `(surface_tilt, masking_angle) → float` |
| `masked_sky_view_factor_f32` | `rm_solar_masked_sky_view_factor_f32` | `(surface_tilt, masking_angle) → float` |
| `tracker_rotation` | `rm_solar_tracker_rotation` | `(solar_zenith, solar_azimuth, axis_tilt, axis_azimuth, max_angle, gcr, backtrack) → float` |
| `tracker_surface` | `rm_solar_tracker_surface` | `(rotation, axis_tilt, axis_azimuth) → TrackerSurface` |
| `tracker_rotation_f32` | `rm_solar_tracker_rotation_f32` | `(solar_zenith, solar_azimuth, axis_tilt, axis_azimuth, max_angle, gcr, backtrack) → float` |
| `tracker_surface_f32` | `rm_solar_tracker_surface_f32` | `(rotation, axis_tilt, axis_azimuth) → TrackerSurface` |
| `julian_day` | `rm_solar_julian_day` | `(year, month, day) → float` |
| `unix_to_julian_day` | `rm_solar_unix_to_julian_day` | `(seconds) → float` |
| `spa_geocentric` | `rm_solar_spa_geocentric` | `(jd, delta_t) → Geocentric` |
| `spa_topocentric` | `rm_solar_spa_topocentric` | `(geocentric, site) → Topocentric` |
| `solar_position` | `rm_solar_solar_position` | `(jd, delta_t, site) → Topocentric` |
| `isotropic_sky_diffuse` | `rm_solar_isotropic_sky_diffuse` | `(surface_tilt, dhi) → float` |
| `isotropic_sky_diffuse_f32` | `rm_solar_isotropic_sky_diffuse_f32` | `(surface_tilt, dhi) → float` |
| `ground_diffuse` | `rm_solar_ground_diffuse` | `(surface_tilt, ghi, albedo) → float` |
| `ground_diffuse_f32` | `rm_solar_ground_diffuse_f32` | `(surface_tilt, ghi, albedo) → float` |
| `beam_component` | `rm_solar_beam_component` | `(surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni) → float` |
| `beam_component_f32` | `rm_solar_beam_component_f32` | `(surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni) → float` |
| `hay_davies_sky_diffuse` | `rm_solar_hay_davies_sky_diffuse` | `(surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni, dhi, dni_extra) → float` |
| `hay_davies_sky_diffuse_f32` | `rm_solar_hay_davies_sky_diffuse_f32` | `(surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni, dhi, dni_extra) → float` |
| `ashrae_iam` | `rm_solar_ashrae_iam` | `(aoi, b0) → float` |
| `ashrae_iam_f32` | `rm_solar_ashrae_iam_f32` | `(aoi, b0) → float` |
| `martin_ruiz_iam` | `rm_solar_martin_ruiz_iam` | `(aoi, a_r) → float` |
| `martin_ruiz_iam_f32` | `rm_solar_martin_ruiz_iam_f32` | `(aoi, a_r) → float` |
| `physical_iam` | `rm_solar_physical_iam` | `(aoi, n, extinction, thickness) → float` |
| `physical_iam_f32` | `rm_solar_physical_iam_f32` | `(aoi, n, extinction, thickness) → float` |
| `schlick_iam` | `rm_solar_schlick_iam` | `(aoi) → float` |
| `hour_angle` | `rm_solar_hour_angle` | `(hours_ut, longitude, equation_of_time) → float` |
| `sunset_hour_angle` | `rm_solar_sunset_hour_angle` | `(latitude, declination) → float` |
| `daily_extraterrestrial_horizontal` | `rm_solar_daily_extraterrestrial_horizontal` | `(latitude, declination, dni_extra) → float` |
| `reindl_sky_diffuse` | `rm_solar_reindl_sky_diffuse` | `(surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni, ghi, dhi, dni_extra) → float` |
| `perez_sky_diffuse` | `rm_solar_perez_sky_diffuse` | `(surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni, dhi, dni_extra, airmass_absolute) → float` |
| `perez_components` | `rm_solar_perez_components` | `(surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni, dhi, dni_extra, airmass_absolute) → PerezComponents` |
| `klucher_sky_diffuse` | `rm_solar_klucher_sky_diffuse` | `(surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, ghi, dhi) → float` |
| `king_sky_diffuse` | `rm_solar_king_sky_diffuse` | `(surface_tilt, solar_zenith, ghi, dhi) → float` |
| `analytic_sun_position` | `rm_solar_analytic_sun_position` | `(latitude, declination, hour_angle) → AnalyticPosition` |
| `sapm_iam` | `rm_solar_sapm_iam` | `(aoi, b) → float` |
| `table_iam` | `rm_solar_table_iam` | `(aoi, angles, values) → float` |
| `schlick_iam_f32` | `rm_solar_schlick_iam_f32` | `(aoi) → float` |
| `hour_angle_f32` | `rm_solar_hour_angle_f32` | `(hours_ut, longitude, equation_of_time) → float` |
| `sunset_hour_angle_f32` | `rm_solar_sunset_hour_angle_f32` | `(latitude, declination) → float` |
| `daily_extraterrestrial_horizontal_f32` | `rm_solar_daily_extraterrestrial_horizontal_f32` | `(latitude, declination, dni_extra) → float` |
| `reindl_sky_diffuse_f32` | `rm_solar_reindl_sky_diffuse_f32` | `(surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni, ghi, dhi, dni_extra) → float` |
| `perez_sky_diffuse_f32` | `rm_solar_perez_sky_diffuse_f32` | `(surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni, dhi, dni_extra, airmass_absolute) → float` |
| `perez_components_f32` | `rm_solar_perez_components_f32` | `(surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni, dhi, dni_extra, airmass_absolute) → PerezComponents` |
| `klucher_sky_diffuse_f32` | `rm_solar_klucher_sky_diffuse_f32` | `(surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, ghi, dhi) → float` |
| `king_sky_diffuse_f32` | `rm_solar_king_sky_diffuse_f32` | `(surface_tilt, solar_zenith, ghi, dhi) → float` |
| `analytic_sun_position_f32` | `rm_solar_analytic_sun_position_f32` | `(latitude, declination, hour_angle) → AnalyticPosition` |
| `sapm_iam_f32` | `rm_solar_sapm_iam_f32` | `(aoi, b) → float` |
| `table_iam_f32` | `rm_solar_table_iam_f32` | `(aoi, angles, values) → float` |
| `delta_t` | `rm_solar_delta_t` | `(year) → float` |
| `delta_t_f32` | `rm_solar_delta_t_f32` | `(year) → float` |
| `bulk_function_id` | `rm_solar_bulk_function_id` | `(name) → int` |
| `call_batch` | `rm_solar_bulk_call`, `rm_solar_bulk_call_f32` | `(function, inputs, outputs, row_status) → None` |
| `call_array` | `rm_solar_bulk_call` | `(name, inputs) → (results, status)` |
| `Statistics` | `rm_solar_bulk_call_stats`, `rm_solar_bulk_stats_merge` | object with named fields and `merge`; returned when a statistics keyword is given |
| `Summary` | `rm_solar_bulk_call_stats`, `rm_solar_bulk_stats_merge` | count, failed rows, smallest and largest with their row, mean, standard deviation |
| `sun_rise_transit_set` | `rm_solar_sun_rise_transit_set` | `(jd_0h_ut, delta_t, site) → SunTimes` |

| `absolute_air_mass_ratio` | `rm_solar_absolute_air_mass_ratio` | `(relative_air_mass, pressure) → Fraction` |
| `absolute_air_mass_i64` | `rm_solar_absolute_air_mass_i64` | `(relative_air_mass, pressure) → Fraction` |
| `faiman_temperature_ratio` | `rm_solar_faiman_temperature_ratio` | `(poa_global, temp_air, wind_speed, u0, u1) → Fraction` |
| `faiman_temperature_i64` | `rm_solar_faiman_temperature_i64` | `(poa_global, temp_air, wind_speed, u0, u1) → Fraction` |
| `generic_linear_temperature_ratio` | `rm_solar_generic_linear_temperature_ratio` | `(poa_global, temp_air, wind_speed, u_const, du_wind, module_efficiency, absorptance) → Fraction` |
| `generic_linear_temperature_i64` | `rm_solar_generic_linear_temperature_i64` | `(poa_global, temp_air, wind_speed, u_const, du_wind, module_efficiency, absorptance) → Fraction` |
| `noct_simple_temperature_ratio` | `rm_solar_noct_simple_temperature_ratio` | `(poa_global, temp_air, noct) → Fraction` |
| `noct_simple_temperature_i64` | `rm_solar_noct_simple_temperature_i64` | `(poa_global, temp_air, noct) → Fraction` |
| `pvsyst_temperature_ratio` | `rm_solar_pvsyst_temperature_ratio` | `(poa_global, temp_air, wind_speed, u_c, u_v, module_efficiency, alpha_absorption) → Fraction` |
| `pvsyst_temperature_i64` | `rm_solar_pvsyst_temperature_i64` | `(poa_global, temp_air, wind_speed, u_c, u_v, module_efficiency, alpha_absorption) → Fraction` |
| `ross_temperature_ratio` | `rm_solar_ross_temperature_ratio` | `(poa_global, temp_air, noct) → Fraction` |
| `ross_temperature_i64` | `rm_solar_ross_temperature_i64` | `(poa_global, temp_air, noct) → Fraction` |
| `unix_to_julian_day_ratio` | `rm_solar_unix_to_julian_day_ratio` | `(seconds) → Fraction` |
| `unix_to_julian_day_i64` | `rm_solar_unix_to_julian_day_i64` | `(seconds) → Fraction` |

All dataclass fields are Python floats. `Site` is the input to the position calls;
`Geocentric` is both a result and the input to `spa_topocentric`. Other dataclasses
are results. They use the same field order as their C counterparts.

`SolarError` and its subclasses copy these per-call fields:

| Field | Meaning |
|---|---|
| `status` | Full integer C status code |
| `kind` | `ErrorKind(status & 255)` |
| `kind_name` | C kind name, such as `invalid_input` or `no_value` |
| `position` | Zero-based C argument position, or `None` when absent |
| `name` | Core argument or struct field name; empty when absent |
| `reason` | Core error explanation |
| `expected`, `found`, `index` | Integer detail, or `None` when its C detail bit is unset |
| `expected_value`, `found_value` | Float detail, or `None` when its C detail bit is unset |

For `table_iam`, a failure of `values` has C argument position 3 because the preceding
array length occupies a C argument. Python conversion errors can also raise `TypeError`,
`ValueError` or `OverflowError` before a native call.

## Bulk calls

The [guide to bulk data](guide/bulk-data.md) has examples for one column, a constant input, failed rows, chunks of a large file and threads, and a table of measured times.

Use a bulk call for a large table: one call runs one function on all rows. Each row has the bits of the plain call of the same name. A bad row has NaN and a code that is not 0 in the status (1 invalid input, 2 no value, 3 other); the other rows are computed. An input of length 1 is used for every row. The call has no state and releases the interpreter lock, so you can cut the rows into parts and call each part on its own thread.

- `call_batch(function, inputs, outputs, row_status)` takes anything with the buffer protocol (`array.array`, `memoryview`, NumPy arrays) and needs no package. `function` is a name or a number from `bulk_function_id`. `inputs` is a list of buffers of float64 (or all float32), `outputs` is a list with one writable buffer, `row_status` is a writable buffer of int32 with one value for each row. A buffer of another item type, or a read-only output, raises `TypeError`; an unknown name raises `ValueError`. Nothing is written then.
- Statistics keywords of `call_batch` and `call_array`: `summary=True`, `limits`, `histogram=(low, high, bins)`, `groups`, `values=False` and `first_row` (the number of the first row in the whole file, for chunks). They return a `Statistics` object. The statistics describe the results of the formula, not the uncertainty of the inputs; a failed row is counted and left out; a percentile from a histogram is a range between two bin edges.
- `call_array(name, inputs)` takes lists, NumPy arrays and pandas columns and returns `(results, status)` as NumPy arrays. It needs NumPy, which is an optional extra: `pip install "pyrmathsolar[numpy]"`. Without NumPy it raises `ImportError` with that text; `call_batch` does not need it.

The compiled module and the ctypes layer both give these calls, with one call into the library for the whole array. A bulk call has no formula of its own: the sources of the method are in the "Sources" line of the plain function in [the function catalog](pages/functions.md).

## Uncertain numbers

Plain calls do not change.

Each f64 function that has a `_propagate` export in the C header accepts caller-owned uncertain
scalars: any object with `nominal` and `std_dev` attributes that supports `+`, `-` and `*` with
floats. The package does not import or require any uncertainty package. A call whose arguments are
all `int` or `float` is the plain call. The package reads `nominal` and `std_dev` only after it
finds another type.

The result is `value + sum(g[i] * (x[i] - x[i].nominal))`, built with the caller's operators, so
correlations that the caller type tracks survive the call. If the caller type has a
`covariance(other)` method, the package gives the matrix to `_propagate`; the same object twice has
correlation 1. A near-limit result raises `NearLimitWarning` (a `UserWarning`) that names the input.
A function with several fields returns `UncertainComponents`, `UncertainTopocentric` and so on:
unavailable fields are `None`, and `unavailable` maps each field to the C note text; `str()` prints
it. A fatal error keeps its class (`InvalidInputError`, `NoValueError`). An uncertain element in a
list argument (`sapm_iam`, `table_iam`) raises `TypeError`. The stubs are made by
`tools/gen_python_uncertain_stubs.py`.

The plain call and the uncertain call side by side (`x` is a caller value with `nominal` 800.0 and
`std_dev` 5.0):

```python
plain = solar.faiman_temperature(800.0, 25.0, 2.0, 25.0, 6.0)      # a float
measured = solar.faiman_temperature(x, 25.0, 2.0, 25.0, 6.0)       # a caller value
```

## Delta-T by year

Call `solar.delta_t(year)` for TT minus UT in seconds. The decimal year must be finite
and in `[-2000, 6000]`. Future values are predictions. Invalid years raise
`InvalidInputError` with `name == "year"`. `solar.delta_t_f32(year)` rounds the input
and computes in single precision. Both the ctypes and compiled modules offer these calls.

```python
import pyrmathsolar as solar
print(f"{solar.delta_t(2000.0):.2f}")
```

Output:

```text
63.86
```

## Threads

Calls may run concurrently. The C library keeps no state. Every call creates its own
output and error detail structs, and exceptions copy details before the call returns.
`ctypes.CDLL` releases the Python interpreter lock during the native call. Python argument
conversion and result construction still run under the interpreter lock.

`python/tests/test_threads.py::test_threads_equal_serial_bits` uses
`ThreadPoolExecutor(max_workers=8)` to run every fixture record four times. It compares
all result fields bit for bit with serial calls, and compares exception class, status
and name for failures. Its elapsed-time assertion is under 20 seconds.

## Equal bits

The package calls the same C library as the C example. f64 results retain the Rust core
bits; f32 results are promoted exactly to Python floats. Use `_f32` explicitly to request
f32 arithmetic. Python float equality alone does not distinguish signed zero; replay and
thread tests compare packed bits for every numeric field instead.

The gate generates `RICEMATH_SOLAR_RESULTS` from the Rust fixture runner before running
`python/tests/`. `test_replay.py` checks every record against independent Rust results;
the thread test compares concurrent calls with serial Python calls on those arguments.
These tests cover errors and both precisions, including array and struct arguments.

## Example

Run `python/examples/example.py` with the setup above. It prints the same lines and
numeric formats as `capi/examples/example.c`. `python/tests/test_example.py` executes it
in a subprocess and compares stdout with this block and the [C example block](c-api.md#example).
The same test file checks the required document sections and every name in `__all__`.

<!-- expected output of python/examples/example.py -->
```text
julian_day 2452930.3128472222
zenith 50.111622024037 azimuth 194.34024051024
extraterrestrial_irradiance 1408.7030500000001
ineichen_perez ghi 766.47585039745752 dni 873.97770160075299 dhi 96.970088676304385
erbs_f32 ghi 500 dni 192.588348 dhi 352.46875
relative_air_mass(90.5): code 2 kind no_value reason the zenith angle is above 90 degrees
version 0.1.2
```
