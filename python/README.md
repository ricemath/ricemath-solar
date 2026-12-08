# pyrmathsolar

`pyrmathsolar` calculates solar position and solar irradiance for Python.
It is for people who model solar energy systems.
It calculates clear-sky irradiance, decomposition, transposition, incidence angle modifiers and
photovoltaic cell temperature.
The solar position uses the SPA method of Reda and Andreas (2004).

## Install

```sh
pip install pyrmathsolar
```

The package needs Python 3.11 or later.
One wheel for each platform works with every CPython 3.11 or later.
The wheels are for these platforms:

- Linux x86_64 and aarch64 (manylinux and musllinux)
- macOS x86_64 and arm64
- Windows AMD64

A wheel has no runtime dependency.
The wheel holds a compiled module over the Rust core.

Read the [install guide](https://github.com/ricemath/ricemath-solar/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-solar/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-solar/blob/main/docs/python-notes.md).

## Example

This example calculates the sun position for one time and one site.
It also shows an input that has no value.

```python
import pyrmathsolar as solar

site = solar.Site(
    latitude=39.742476,
    longitude=-105.1786,
    elevation=1830.14,
    pressure=820,
    temperature=11,
    atmospheric_refraction=0.5667,
)
jd = solar.julian_day(2003, 10, 17 + 70230 / 86400)  # UT day of month, with the fraction
position = solar.solar_position(jd, 67, site)  # 67 is delta T in seconds
print(f"zenith {position.zenith:.4f} azimuth {position.azimuth:.4f}")

try:
    solar.relative_air_mass(90.5)
except solar.NoValueError as error:
    print(error.reason)
```

Output:

```text
zenith 50.1116 azimuth 194.3402
the zenith angle is above 90 degrees
```

## What you can calculate

Angles are in degrees.
Irradiance is in W/m², temperature in °C and wind speed in m/s.
Pressure is in Pa for `absolute_air_mass` and in mbar for `Site`.
Sun times are UT day fractions.
Daily extraterrestrial horizontal irradiation is in Wh/m².

- Time: `julian_day`, `unix_to_julian_day`.
- Sun position (SPA): `solar_position`, `spa_geocentric`, `spa_topocentric`,
  `sun_rise_transit_set`.
- Simple sun geometry: `analytic_sun_position`, `hour_angle`, `sunset_hour_angle`,
  `cos_angle_of_incidence`.
- Air mass and extraterrestrial radiation: `relative_air_mass`, `absolute_air_mass`,
  `extraterrestrial_irradiance`, `daily_extraterrestrial_horizontal`.
- Clear sky: `haurwitz_ghi`, `ineichen_perez`, `clearsky_index`.
- Decomposition of global irradiance: `clearness_index`, `erbs`, `erbs_diffuse_fraction`,
  `boland`, `boland_diffuse_fraction`, `orgill_hollands`, `orgill_hollands_diffuse_fraction`.
- Closure of the three components: `closure_dni`, `closure_ghi`, `closure_dhi`.
- Transposition to a tilted surface: `beam_component`, `ground_diffuse`,
  `isotropic_sky_diffuse`, `hay_davies_sky_diffuse`, `reindl_sky_diffuse`,
  `klucher_sky_diffuse`, `king_sky_diffuse`.
- Incidence angle modifiers: `ashrae_iam`, `martin_ruiz_iam`, `physical_iam`, `schlick_iam`,
  `sapm_iam`, `table_iam`.
- Module and cell temperature: `sandia_module_temperature`, `sandia_cell_temperature`,
  `faiman_temperature`, `pvsyst_temperature`, `ross_temperature`, `noct_simple_temperature`,
  `generic_linear_temperature`.
- Trackers and row shading: `tracker_ideal_rotation`, `tracker_rotation`, `tracker_surface`,
  `profile_angle`, `masking_angle`, `row_shaded_fraction`, `masked_sky_view_factor`.

Most functions also have a form with the suffix `_f32`.
These functions have no `_f32` form: `julian_day`, `unix_to_julian_day`, `solar_position`,
`spa_geocentric`, `spa_topocentric` and `sun_rise_transit_set`.
`__version__` gives the version string.
The [Python document](https://github.com/ricemath/ricemath-solar/blob/main/docs/python.md)
gives the arguments and the results of each function.

## Errors and number types

`SolarError` is the base class for a failed calculation.

| Exception | Meaning |
|---|---|
| `InvalidInputError` | An argument is invalid. It is also a `ValueError`. |
| `NoValueError` | No finite value exists. It is also an `ArithmeticError`. |
| `NullPointerError` | A required pointer of the C layer was null. |
| `PanicError` | The Rust code stopped with a panic. |
| `UnknownError` | The core returned an error that the package does not know. |

An error has the fields `status`, `kind`, `kind_name`, `position`, `name` and `reason`.
It also has the fields `expected`, `found`, `index`, `expected_value` and `found_value`.
A Python argument conversion can raise `TypeError`, `ValueError` or `OverflowError`.
`LibraryNotFoundError` is an `OSError`.
The package raises it when it cannot load the C library.

You can give a Python `int` or `float` as a number.
A function without a suffix uses 64-bit floating point numbers (f64).
A `_f32` function converts its inputs to 32-bit numbers (f32).
It returns its f32 result as a Python `float`.

The wheel uses its compiled module.
Without that module, the package loads a C library.
The environment variable `RICEMATH_SOLAR_LIB` names a different C library for that case.

## Accuracy

The Rust core does all solar calculations, and the Python results keep the bits of its results.
The validation report of the core covers 25 root functions.
It has 2941 f64 rows (350 of them are error rows) and 1994 f32 rows (264 of them are error rows).
Struct fields count separately.
Reference values come from independent routes, for example mpmath at 70 digits.
The `worst` value of the report is the error divided by `eps × scale`.
It is not in degrees, and it is not a universal relative-error bound.
Read the
[validation report](https://github.com/ricemath/ricemath-solar/blob/main/docs/validation-report.json).

## Rust core

The package calls the Rust crate [`ricemath-solar`](https://crates.io/crates/ricemath-solar).

## Licence

`MIT OR Apache-2.0`
