# pyrmathsolar

**Languages:** [Rust](https://github.com/ricemath/ricemath-solar/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-solar/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-solar/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-solar/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-solar/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-solar/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-solar/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-solar/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-solar/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-solar/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-solar/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-solar/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-solar/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-solar/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-solar/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-solar/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-solar/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-solar/blob/main/vb/README.md)

This library helps you estimate sunlight on a solar panel.
It tells you where the Sun will be for a place and time.
It estimates how much sunlight reaches the panel.
It also estimates how hot the panel will get.
Engineers and programmers can use these results to plan a solar energy system.
For example, you can compare a flat panel with one that slopes toward the south.
This package gives you these calculations as Python functions.
You need no knowledge of Rust to use it.

## Install

```sh
pip install pyrmathsolar
```

- The package needs Python 3.11 or later.
- One wheel for each platform works with every CPython 3.11 or later.
- The wheels are for Linux x86_64 and aarch64 (manylinux and musllinux), macOS x86_64 and arm64, and Windows AMD64.
- A wheel has no runtime dependency.
- The newest release is 0.1.2, from 2026-12-14.

| Platform | Package | State |
| --- | --- | --- |
| Linux, macOS and Windows (CPython 3.11 or later) | wheels | on PyPI |
| Other platforms with Rust (for example FreeBSD, riscv64, ppc64le) | source package | build from source |
| Free-threaded Python 3.14t | wheels | use the source package |

Import the package like this:

```python
import pyrmathsolar as solar
```

Read the [install guide](https://github.com/ricemath/ricemath-solar/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-solar/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-solar/blob/main/docs/python-notes.md).
Details of the package are in the [Python document](https://github.com/ricemath/ricemath-solar/blob/main/docs/python.md).

Try it in a notebook: [first steps on Colab](https://colab.research.google.com/github/ricemath/ricemath-solar/blob/main/notebooks/first_steps.ipynb).

## Quick start

This program finds the Sun position for one time and one site.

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
jd = solar.julian_day(2003, 10, 17 + 70230 / 86400)  # day of month, with the fraction of the day
position = solar.solar_position(jd, 67, site)
print(f"zenith {position.zenith:.4f} azimuth {position.azimuth:.4f}")
```

Output:

```text
zenith 50.1116 azimuth 194.3402
```

This program shows an error.
Zenith is an angle from straight up, so air mass has no value for a Sun below the horizon.

```python
import pyrmathsolar as solar

try:
    solar.relative_air_mass(90.5)
except solar.NoValueError as error:
    print(error.reason)
```

Output:

```text
the zenith angle is above 90 degrees
```

## Functions

Angles are in degrees.
Irradiance is in W/m², temperature in °C and wind speed in m/s.
Pressure is in Pa for `absolute_air_mass` and in mbar for `Site`.
Sun times are UT day fractions.
Each function has an `_f32` form unless its section says that it has none.

Words to know:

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

The batch functions are in the Rust library only.

Not in this language: from_f64, to_f64, abs, min, max, floor, sqrt, powf, exp, exp_m1, ln, ln_1p, sin, cos, tan, asin, acos, atan, atan2, radians, degrees, is_nan, is_finite., faiman_temperature_batch, pvsyst_temperature_batch, ross_temperature_batch
These are helpers of the Rust number trait. Python has its own numbers and the `math` module.

Index of functions:

- [`delta_t`](#delta_t)

- [`julian_day`](#julian_day)
- [`unix_to_julian_day`](#unix_to_julian_day)
- [`spa_geocentric`](#spa_geocentric)
- [`spa_topocentric`](#spa_topocentric)
- [`solar_position`](#solar_position)
- [`sun_rise_transit_set`](#sun_rise_transit_set)
- [`hour_angle`](#hour_angle)
- [`analytic_sun_position`](#analytic_sun_position)
- [`sunset_hour_angle`](#sunset_hour_angle)
- [`daily_extraterrestrial_horizontal`](#daily_extraterrestrial_horizontal)
- [`cos_angle_of_incidence`](#cos_angle_of_incidence)
- [`relative_air_mass`](#relative_air_mass)
- [`absolute_air_mass`](#absolute_air_mass)
- [`extraterrestrial_irradiance`](#extraterrestrial_irradiance)
- [`tracker_ideal_rotation`](#tracker_ideal_rotation)
- [`tracker_rotation`](#tracker_rotation)
- [`tracker_surface`](#tracker_surface)
- [`profile_angle`](#profile_angle)
- [`masking_angle`](#masking_angle)
- [`row_shaded_fraction`](#row_shaded_fraction)
- [`masked_sky_view_factor`](#masked_sky_view_factor)
- [`haurwitz_ghi`](#haurwitz_ghi)
- [`desoto_parameters`](#desoto_parameters)
- [`current_at_voltage`](#current_at_voltage)
- [`voltage_at_current`](#voltage_at_current)
- [`open_circuit_voltage`](#open_circuit_voltage)
- [`short_circuit_current`](#short_circuit_current)
- [`max_power_point`](#max_power_point)
- [`panel_energy_day`](#panel_energy_day)
- [`ineichen_perez`](#ineichen_perez)
- [`clearness_index`](#clearness_index)
- [`erbs_diffuse_fraction`](#erbs_diffuse_fraction)
- [`airmass_kasten1966`](#airmass_kasten1966)
- [`disc_kn`](#disc_kn)
- [`disc`](#disc)
- [`erbs`](#erbs)
- [`boland_diffuse_fraction`](#boland_diffuse_fraction)
- [`boland`](#boland)
- [`orgill_hollands_diffuse_fraction`](#orgill_hollands_diffuse_fraction)
- [`orgill_hollands`](#orgill_hollands)
- [`closure_dni`](#closure_dni)
- [`closure_ghi`](#closure_ghi)
- [`closure_dhi`](#closure_dhi)
- [`clearsky_index`](#clearsky_index)
- [`isotropic_sky_diffuse`](#isotropic_sky_diffuse)
- [`ground_diffuse`](#ground_diffuse)
- [`beam_component`](#beam_component)
- [`hay_davies_sky_diffuse`](#hay_davies_sky_diffuse)
- [`reindl_sky_diffuse`](#reindl_sky_diffuse)
- [`perez_sky_diffuse`](#perez_sky_diffuse)
- [`perez_components`](#perez_components)
- [`klucher_sky_diffuse`](#klucher_sky_diffuse)
- [`king_sky_diffuse`](#king_sky_diffuse)
- [`ashrae_iam`](#ashrae_iam)
- [`martin_ruiz_iam`](#martin_ruiz_iam)
- [`physical_iam`](#physical_iam)
- [`schlick_iam`](#schlick_iam)
- [`sapm_iam`](#sapm_iam)
- [`table_iam`](#table_iam)
- [`sandia_module_temperature`](#sandia_module_temperature)
- [`sandia_cell_temperature`](#sandia_cell_temperature)
- [`faiman_temperature`](#faiman_temperature)
- [`pvsyst_temperature`](#pvsyst_temperature)
- [`ross_temperature`](#ross_temperature)
- [`noct_simple_temperature`](#noct_simple_temperature)
- [`generic_linear_temperature`](#generic_linear_temperature)

### `delta_t`

**Call:** `solar.delta_t(year)`. Use `solar.delta_t_f32(year)` for single precision.

**In plain words:** Gives the difference between terrestrial time and universal time, in seconds, for a decimal year. Pass the result as `delta_t` to the Sun position functions.

**Inputs:** `year` is a decimal year, finite and in `[-2000, 6000]`.

**Result:** A float in seconds, TT minus UT. Future values are predictions.

**It fails when:** The year is not finite or is outside the range. This raises
`InvalidInputError` with `name == "year"`. A nonfinite result raises `NoValueError`.

**Method:** Uses the polynomial expressions by year range of Espenak and Meeus.

```python
import pyrmathsolar as solar

print(f"{solar.delta_t(2000.0):.2f}")
```

Output:

```text
63.86
```

### `julian_day`

**In plain words:** Turns a calendar date into a continuous day count. Use it to supply a time to a Sun position calculation.

**Call:** `def julian_day(year: int, month: int, day: float) -> float: ...`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `year` | `int` | none | year number | calendar year; integer [-2000, 6000] |
| `month` | `int` | none | month number | January is 1; integer [1, 12] |
| `day` | `float` | days | day of month with a fraction for time | [1, 32) |

**Result:** `float`. Julian day in days. Year 0 means 1 BCE. Days after the end of a month roll into the next month.
**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is NaN, infinite or outside its limits. Read `error.name` to find the input, then correct it.
- `NoValueError` (also an `ArithmeticError`): the inputs are valid, but the result is not a finite number. Change the inputs. Detail: An input breaks its stated rule, or a calculated result is not finite.

**Example:**

```python
import pyrmathsolar as solar

result = solar.julian_day(2003, 10, 17.5)
print(result)
```

Output:

```text
2452930.0
```

**Method:** Uses the Julian calendar before 1582-10-15 and the Gregorian calendar from that date.

### `unix_to_julian_day`

**In plain words:** Turns a computer time stamp into a continuous day count. Use it when your time is in seconds since 1970.

**Call:** `def unix_to_julian_day(seconds: float) -> float: ...`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `seconds` | `float` | seconds since 1970-01-01 00:00 UTC | any finite value | leap seconds are not counted |

**Result:** `float`. Julian day in days.
**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is NaN, infinite or outside its limits. Read `error.name` to find the input, then correct it.
- `NoValueError` (also an `ArithmeticError`): the inputs are valid, but the result is not a finite number. Change the inputs. Detail: An input breaks its stated rule, or a calculated result is not finite.

**Example:**

```python
import pyrmathsolar as solar

result = solar.unix_to_julian_day(1_700_000_000)
print(result)
```

Output:

```text
2460263.425925926
```

**Method:** Converts Unix seconds to days and adds the epoch offset.

### `spa_geocentric`

**In plain words:** Finds the Sun position as seen from the centre of Earth. Calculate it once when several sites need the position at the same time.

**Call:** `def spa_geocentric(jd: float, delta_t: float) -> Geocentric: ...`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd` | `float` | UT days | Julian day | [990557.5, 3912880.5] |
| `delta_t` | `float` | seconds | TT minus UT | [-8000, 8000] |

**Result:** `Geocentric`, an object. It has these fields:

| Field | Type | Unit | Meaning |
|---|---|---|---|
| `heliocentric_longitude` | `float` | degrees | longitude seen from the Sun |
| `heliocentric_latitude` | `float` | degrees | latitude seen from the Sun |
| `radius_vector` | `float` | AU | distance from Earth to the Sun |
| `nutation_longitude` | `float` | degrees | nutation in longitude |
| `nutation_obliquity` | `float` | degrees | nutation in obliquity |
| `true_obliquity` | `float` | degrees | true obliquity of the ecliptic |
| `apparent_longitude` | `float` | degrees | apparent longitude of the Sun |
| `apparent_sidereal_time` | `float` | degrees | apparent sidereal time |
| `right_ascension` | `float` | degrees | right ascension |
| `declination` | `float` | degrees | declination |
| `equation_of_time` | `float` | minutes | equation of time |
**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is NaN, infinite or outside its limits. Read `error.name` to find the input, then correct it.
- `NoValueError` (also an `ArithmeticError`): the inputs are valid, but the result is not a finite number. Change the inputs. Detail: An input breaks its stated rule, or a calculated result is not finite.

**Example:**

```python
import pyrmathsolar as solar

jd = solar.julian_day(2003, 10, 17 + 70230 / 86400)  # day of month, with the fraction of the day
result = solar.spa_geocentric(jd, 67)
print(result)
```

Output:

```text
Geocentric(heliocentric_longitude=24.0182616916793, heliocentric_latitude=-0.00010112192480034237, radius_vector=0.9965422973539708, nutation_longitude=-0.003998404303332777, nutation_obliquity=0.0016665681772496856, true_obliquity=23.440464519617525, apparent_longitude=204.0085519280827, apparent_sidereal_time=318.5119098411589, right_ascension=202.22740782720712, declination=-9.314340090849058, equation_of_time=14.641510770820009)
```

**Method:** Uses the geocentric part of the Reda and Andreas solar position algorithm.

### `spa_topocentric`

**In plain words:** Finds where the Sun appears in the sky at your site. Use it after you calculate the position from the centre of Earth.

**Call:** `def spa_topocentric(geocentric: Geocentric, site: Site) -> Topocentric: ...`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `geocentric` | `Geocentric` | none | result of `spa_geocentric` | `right_ascension` and `apparent_sidereal_time`: any finite degrees; `declination`: [-90, 90]; `radius_vector`: above 0 AU |
| `site` | `Site` | none | the site; its fields follow | see each `site.` field |
| `site.latitude` | `float` | degrees north | site latitude | [-90, 90] |
| `site.longitude` | `float` | degrees east | site longitude | [-180, 180] |
| `site.elevation` | `float` | m above sea level | site height | at least -6500000 |
| `site.pressure` | `float` | millibar (hPa) | local air pressure | (0, 5000] |
| `site.temperature` | `float` | °C | local air temperature | [-273, 6000] |
| `site.atmospheric_refraction` | `float` | degrees | air bending at sunrise and sunset | [-5, 5] |

**Result:** `Topocentric`, an object. It has these fields:

| Field | Type | Unit | Meaning |
|---|---|---|---|
| `hour_angle` | `float` | degrees | hour angle |
| `right_ascension` | `float` | degrees | right ascension |
| `declination` | `float` | degrees | declination |
| `elevation_uncorrected` | `float` | degrees | angle above the horizon, without air refraction |
| `elevation` | `float` | degrees | angle above the horizon, with air refraction |
| `zenith` | `float` | degrees | angle from straight up to the Sun |
| `azimuth` | `float` | degrees | direction around the horizon, east of north |
**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is NaN, infinite or outside its limits. Read `error.name` to find the input, then correct it.
- `NoValueError` (also an `ArithmeticError`): the inputs are valid, but the result is not a finite number. Change the inputs. Detail: An input breaks its stated rule, or a calculated result is not finite.

**Example:**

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
jd = solar.julian_day(2003, 10, 17 + 70230 / 86400)  # day of month, with the fraction of the day
geocentric = solar.spa_geocentric(jd, 67)
result = solar.spa_topocentric(geocentric, site)
print(result)
```

Output:

```text
Topocentric(hour_angle=11.106270548935946, right_ascension=202.22703929222294, declination=-9.316178699714861, elevation_uncorrected=39.872045903839926, elevation=39.88837797596303, zenith=50.11162202403697, azimuth=194.34024051024002)
```

**Method:** Applies SPA parallax and air refraction corrections.

### `solar_position`

**In plain words:** Finds where the Sun appears in the sky at a place and time. Use it to choose the direction of a panel.

**Call:** `def solar_position(jd: float, delta_t: float, site: Site) -> Topocentric: ...`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd` | `float` | UT days | Julian day | [990557.5, 3912880.5] |
| `delta_t` | `float` | seconds | TT minus UT | [-8000, 8000] |
| `site` | `Site` | none | the site; its fields follow | see each `site.` field |
| `site.latitude` | `float` | degrees north | site latitude | [-90, 90] |
| `site.longitude` | `float` | degrees east | site longitude | [-180, 180] |
| `site.elevation` | `float` | m above sea level | site height | at least -6500000 |
| `site.pressure` | `float` | millibar (hPa) | local air pressure | (0, 5000] |
| `site.temperature` | `float` | °C | local air temperature | [-273, 6000] |
| `site.atmospheric_refraction` | `float` | degrees | air bending at sunrise and sunset | [-5, 5] |

**Result:** `Topocentric`, an object. [`spa_topocentric`](#spa_topocentric) describes its fields.
**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is NaN, infinite or outside its limits. Read `error.name` to find the input, then correct it.
- `NoValueError` (also an `ArithmeticError`): the inputs are valid, but the result is not a finite number. Change the inputs. Detail: An input breaks its stated rule, or a calculated result is not finite.

**Example:**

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
jd = solar.julian_day(2003, 10, 17 + 70230 / 86400)  # day of month, with the fraction of the day
result = solar.solar_position(jd, 67, site)
print(result)
```

Output:

```text
Topocentric(hour_angle=11.106270548935946, right_ascension=202.22703929222294, declination=-9.316178699714861, elevation_uncorrected=39.872045903839926, elevation=39.88837797596303, zenith=50.11162202403697, azimuth=194.34024051024002)
```

**Method:** Runs both parts of the Reda and Andreas solar position algorithm.

### `sun_rise_transit_set`

**In plain words:** Estimates sunrise, local solar noon and sunset for one day. Use it to find the hours with daylight.

**Call:** `def sun_rise_transit_set(jd_0h_ut: float, delta_t: float, site: Site) -> SunTimes: ...`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd_0h_ut` | `float` | UT days | Julian day at midnight, ending in .5 | [990557.5, 3912880.5], with both neighbouring days in that range |
| `delta_t` | `float` | seconds | TT minus UT | [-8000, 8000] |
| `site` | `Site` | none | the site; its fields follow | see each `site.` field |
| `site.latitude` | `float` | degrees north | site latitude | [-90, 90] |
| `site.longitude` | `float` | degrees east | site longitude | [-180, 180] |
| `site.elevation` | `float` | m above sea level | site height | at least -6500000 |
| `site.pressure` | `float` | millibar (hPa) | local air pressure | (0, 5000] |
| `site.temperature` | `float` | °C | local air temperature | [-273, 6000] |
| `site.atmospheric_refraction` | `float` | degrees | air bending at sunrise and sunset | [-5, 5] |

**Result:** `SunTimes`, an object. It has these fields:

| Field | Type | Unit | Meaning |
|---|---|---|---|
| `transit` | `float` | UT day fraction | time of Sun transit |
| `sunrise` | `float` | UT day fraction | time of sunrise |
| `sunset` | `float` | UT day fraction | time of sunset |
**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is NaN, infinite or outside its limits. Read `error.name` to find the input, then correct it.
- `NoValueError` (also an `ArithmeticError`): the inputs are valid, but the result is not a finite number. Change the inputs. Detail: An input breaks its stated rule, a neighbouring day is outside the SPA range, no sunrise or sunset crossing exists (including polar day, polar night or tangency), or a result is not finite.

**Example:**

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
jd = solar.julian_day(2003, 10, 17)
result = solar.sun_rise_transit_set(jd, 67, site)
print(result)
```

Output:

```text
SunTimes(transit=0.7820018762263464, sunrise=0.5505030334595941, sunset=0.014110847366029347)
```

**Method:** Interpolates three SPA days and applies one event correction at a fixed -0.8333 degree horizon.

### `hour_angle`

**In plain words:** Tells you how far the Sun is from local solar noon. Use it before a simple Sun direction calculation.

**Call:** `def hour_angle(hours_ut: float, longitude: float, equation_of_time: float) -> float: ...`

**32-bit form:** `hour_angle_f32` takes the same arguments. It gives a 32-bit result as a Python `float`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `hours_ut` | `float` | UT hours since midnight | [0, 24] | any finite value |
| `longitude` | `float` | degrees east | site longitude | [-180, 180] |
| `equation_of_time` | `float` | minutes | apparent minus mean solar time | [-30, 30] |

**Result:** `float`. Hour angle in degrees, [-180, 180).
**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is NaN, infinite or outside its limits. Read `error.name` to find the input, then correct it.
- `NoValueError` (also an `ArithmeticError`): the inputs are valid, but the result is not a finite number. Change the inputs. Detail: An input breaks its stated rule, or a calculated result is not finite.

**Example:**

```python
import pyrmathsolar as solar

result = solar.hour_angle(hours_ut=18.0, longitude=-105.18, equation_of_time=14.3)
print(result)
```

Output:

```text
-11.605000000000008
```

**Method:** Adjusts UT for longitude and the equation of time.

### `analytic_sun_position`

**In plain words:** Finds a simple Sun direction from its seasonal position and time of day. Use it when you do not need air bending or observer-distance corrections.

**Call:** `def analytic_sun_position(latitude: float, declination: float, hour_angle: float) -> AnalyticPosition: ...`

**32-bit form:** `analytic_sun_position_f32` takes the same arguments. It gives a 32-bit result as a Python `float`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `latitude` | `float` | degrees north | site latitude | [-90, 90] |
| `declination` | `float` | degrees | Sun angle north of the equator | [-24, 24] |
| `hour_angle` | `float` | degrees | Sun angle relative to local noon | [-180, 180] |

**Result:** `AnalyticPosition`, an object. It has these fields:

| Field | Type | Unit | Meaning |
|---|---|---|---|
| `zenith` | `float` | degrees | angle from straight up to the Sun |
| `azimuth` | `float` | degrees | direction around the horizon, east of north |
**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is NaN, infinite or outside its limits. Read `error.name` to find the input, then correct it.
- `NoValueError` (also an `ArithmeticError`): the inputs are valid, but the result is not a finite number. Change the inputs. Detail: An input breaks its stated rule, or a calculated result is not finite.

**Example:**

```python
import pyrmathsolar as solar

result = solar.analytic_sun_position(latitude=39.74, declination=-9.3, hour_angle=15.0)
print(result)
```

Output:

```text
AnalyticPosition(zenith=50.973856522714314, azimuth=199.1948557606421)
```

**Method:** Rotates equatorial coordinates into the local sky.

### `sunset_hour_angle`

**In plain words:** Finds how far after solar noon sunset occurs. Use it to estimate day length without air bending.

**Call:** `def sunset_hour_angle(latitude: float, declination: float) -> float: ...`

**32-bit form:** `sunset_hour_angle_f32` takes the same arguments. It gives a 32-bit result as a Python `float`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `latitude` | `float` | degrees north | site latitude | [-90, 90] |
| `declination` | `float` | degrees | Sun angle north of the equator | [-24, 24] |

**Result:** `float`. Sunset hour angle in degrees; 180 for polar day and 0 for polar night.
**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is NaN, infinite or outside its limits. Read `error.name` to find the input, then correct it.
- `NoValueError` (also an `ArithmeticError`): the inputs are valid, but the result is not a finite number. Change the inputs. Detail: An input breaks its stated rule, or a calculated result is not finite.

**Example:**

```python
import pyrmathsolar as solar

result = solar.sunset_hour_angle(latitude=39.74, declination=-9.3)
print(result)
```

Output:

```text
82.17508893796189
```

**Method:** Uses the geometric horizon with polar limits.

### `daily_extraterrestrial_horizontal`

**In plain words:** Estimates the sunlight energy for a whole day before air weakens it. Use it as a reference for daily sunlight on level ground.

**Call:** `def daily_extraterrestrial_horizontal(latitude: float, declination: float, dni_extra: float) -> float: ...`

**32-bit form:** `daily_extraterrestrial_horizontal_f32` takes the same arguments. It gives a 32-bit result as a Python `float`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `latitude` | `float` | degrees north | site latitude | [-90, 90] |
| `declination` | `float` | degrees | Sun angle north of the equator | [-24, 24] |
| `dni_extra` | `float` | W/m² | sunlight outside the atmosphere, held constant for the day | at least 0 |

**Result:** `float`. Daily horizontal irradiation in Wh/m².
**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is NaN, infinite or outside its limits. Read `error.name` to find the input, then correct it.
- `NoValueError` (also an `ArithmeticError`): the inputs are valid, but the result is not a finite number. Change the inputs. Detail: An input breaks its stated rule, or a calculated result is not finite.

**Example:**

```python
import pyrmathsolar as solar

result = solar.daily_extraterrestrial_horizontal(latitude=39.74, declination=-9.3, dni_extra=1360)
print(result)
```

Output:

```text
6271.230410526292
```

**Method:** Integrates geometric sunlight from sunrise to sunset.

### `cos_angle_of_incidence`

**In plain words:** Tells you how directly sunlight strikes a surface. Use it to compare panel directions.

**Call:** `def cos_angle_of_incidence(surface_tilt: float, surface_azimuth: float, solar_zenith: float, solar_azimuth: float) -> float: ...`

**32-bit form:** `cos_angle_of_incidence_f32` takes the same arguments. It gives a 32-bit result as a Python `float`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `surface_tilt` | `float` | degrees | surface slope | [0, 180] |
| `surface_azimuth` | `float` | degrees eastward from north | surface direction | [-360, 360] |
| `solar_zenith` | `float` | degrees from vertical | Sun position | [0, 180] |
| `solar_azimuth` | `float` | degrees eastward from north | Sun direction | [-360, 360] |

**Result:** `float`. Dimensionless cosine in [-1, 1]; negative means the Sun is behind the surface.
**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is NaN, infinite or outside its limits. Read `error.name` to find the input, then correct it.
- `NoValueError` (also an `ArithmeticError`): the inputs are valid, but the result is not a finite number. Change the inputs. Detail: An input breaks its stated rule, or a calculated result is not finite.

**Example:**

```python
import pyrmathsolar as solar

result = solar.cos_angle_of_incidence(30, 180, 40, 170)
print(result)
```

Output:

```text
0.9799250589486828
```

**Method:** Takes the dot product of the Sun direction and the surface normal.

### `relative_air_mass`

**In plain words:** Estimates how much air sunlight passes through. Use it to estimate how strongly the air weakens sunlight.

**Call:** `def relative_air_mass(zenith: float) -> float: ...`

**32-bit form:** `relative_air_mass_f32` takes the same arguments. It gives a 32-bit result as a Python `float`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `zenith` | `float` | degrees from vertical | Sun position | [0, 180] |

**Result:** `float`. Relative air mass, dimensionless.
**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is NaN, infinite or outside its limits. Read `error.name` to find the input, then correct it.
- `NoValueError` (also an `ArithmeticError`): the inputs are valid, but the result is not a finite number. Change the inputs. Detail: Zenith is not finite or outside [0, 180], or the Sun is below the horizon (zenith greater than 90 degrees).

**Example:**

```python
import pyrmathsolar as solar

result = solar.relative_air_mass(40)
print(result)
```

Output:

```text
1.304223540913535
```

**Method:** Uses the Kasten and Young model.

### `absolute_air_mass`

**In plain words:** Adjusts the sunlight path through air for local pressure. Use it at a site above or below sea level.

**Call:** `def absolute_air_mass(relative_air_mass: float, pressure: float) -> float: ...`

**32-bit form:** `absolute_air_mass_f32` takes the same arguments. It gives a 32-bit result as a Python `float`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `relative_air_mass` | `float` | dimensionless | uncorrected air mass | greater than 0 |
| `pressure` | `float` | Pa | local air pressure | greater than 0 |

**Result:** `float`. Pressure-corrected air mass, dimensionless.
**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is NaN, infinite or outside its limits. Read `error.name` to find the input, then correct it.
- `NoValueError` (also an `ArithmeticError`): the inputs are valid, but the result is not a finite number. Change the inputs. Detail: An input breaks its stated rule, or a calculated result is not finite.

**Example:**

```python
import pyrmathsolar as solar

result = solar.absolute_air_mass(1.3, 82000)
print(result)
```

Output:

```text
1.0520602023192698
```

**Method:** Scales relative air mass by pressure relative to 101325 Pa.

### `extraterrestrial_irradiance`

**In plain words:** Estimates sunlight power outside the air around Earth for a day of the year. Use it as the starting light level for a sunlight model.

**Call:** `def extraterrestrial_irradiance(day_of_year: float, solar_constant: float) -> float: ...`

**32-bit form:** `extraterrestrial_irradiance_f32` takes the same arguments. It gives a 32-bit result as a Python `float`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `day_of_year` | `float` | days | January 1 at midnight is 1 | [1, 367) |
| `solar_constant` | `float` | W/m² | reference sunlight power | greater than 0 |

**Result:** `float`. Direct normal irradiance in W/m².
**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is NaN, infinite or outside its limits. Read `error.name` to find the input, then correct it.
- `NoValueError` (also an `ArithmeticError`): the inputs are valid, but the result is not a finite number. Change the inputs. Detail: An input breaks its stated rule, or a calculated result is not finite.

**Example:**

```python
import pyrmathsolar as solar

result = solar.extraterrestrial_irradiance(day_of_year=290, solar_constant=1361)
print(result)
```

Output:

```text
1370.6547360450065
```

**Method:** Uses the Spencer seasonal series.

### `tracker_ideal_rotation`

**In plain words:** Finds the turn that points a panel toward the Sun around one axis. Use it before you apply movement limits or row shade control.

**Call:** `def tracker_ideal_rotation(solar_zenith: float, solar_azimuth: float, axis_tilt: float, axis_azimuth: float) -> float: ...`

**32-bit form:** `tracker_ideal_rotation_f32` takes the same arguments. It gives a 32-bit result as a Python `float`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `solar_zenith` | `float` | degrees from vertical | Sun position | [0, 180] |
| `solar_azimuth` | `float` | degrees eastward from north | Sun direction | [-360, 360] |
| `axis_tilt` | `float` | degrees | axis slope above horizontal | [0, 90) |
| `axis_azimuth` | `float` | degrees eastward from north | direction in which axis rises | [-360, 360] |

**Result:** `float`. Rotation in degrees; positive is clockwise when looking along the axis azimuth.
**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is NaN, infinite or outside its limits. Read `error.name` to find the input, then correct it.
- `NoValueError` (also an `ArithmeticError`): the inputs are valid, but the result is not a finite number. Change the inputs. Detail: An input breaks its stated rule, or a calculated result is not finite.

**Example:**

```python
import pyrmathsolar as solar

result = solar.tracker_ideal_rotation(40, 100, 0, 180)
print(result)
```

Output:

```text
-39.568686955154966
```

**Method:** Projects the Sun direction into the tracker frame.

### `tracker_rotation`

**In plain words:** Finds a panel turn within its movement limits. You can also reduce shade between rows.

**Call:** `def tracker_rotation(solar_zenith: float, solar_azimuth: float, axis_tilt: float, axis_azimuth: float, max_angle: float, gcr: float, backtrack: bool) -> float: ...`

**32-bit form:** `tracker_rotation_f32` takes the same arguments. It gives a 32-bit result as a Python `float`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `solar_zenith` | `float` | degrees from vertical | Sun position | [0, 180] |
| `solar_azimuth` | `float` | degrees eastward from north | Sun direction | [-360, 360] |
| `axis_tilt` | `float` | degrees | axis slope above horizontal | [0, 90) |
| `axis_azimuth` | `float` | degrees eastward from north | direction in which axis rises | [-360, 360] |
| `max_angle` | `float` | degrees | maximum movement each way | (0, 90] |
| `gcr` | `float` | dimensionless | row width divided by row spacing | (0, 1] |
| `backtrack` | `bool` | boolean, no unit | true enables row shade control, false disables it | any finite value |

**Result:** `float`. Rotation in degrees, within ±max_angle.
**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is NaN, infinite or outside its limits. Read `error.name` to find the input, then correct it.
- `NoValueError` (also an `ArithmeticError`): the inputs are valid, but the result is not a finite number. Change the inputs. Detail: An input breaks its stated rule, solar_zenith is at least 90 degrees, or a result is not finite.

**Example:**

```python
import pyrmathsolar as solar

result = solar.tracker_rotation(40, 100, 0, 180, max_angle=60, gcr=0.35, backtrack=True)
print(result)
```

Output:

```text
-39.568686955154966
```

**Method:** Applies optional backtracking to the ideal turn, then limits the movement.

### `tracker_surface`

**In plain words:** Tells you the slope and direction of a panel after a tracker turns it. Use these angles to calculate light on the panel.

**Call:** `def tracker_surface(rotation: float, axis_tilt: float, axis_azimuth: float) -> TrackerSurface: ...`

**32-bit form:** `tracker_surface_f32` takes the same arguments. It gives a 32-bit result as a Python `float`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rotation` | `float` | degrees | tracker turn | [-180, 180] |
| `axis_tilt` | `float` | degrees | axis slope above horizontal | [0, 90) |
| `axis_azimuth` | `float` | degrees eastward from north | direction in which axis rises | [-360, 360] |

**Result:** `TrackerSurface`, an object. It has these fields:

| Field | Type | Unit | Meaning |
|---|---|---|---|
| `surface_tilt` | `float` | degrees | tilt of the panel surface |
| `surface_azimuth` | `float` | degrees | azimuth of the panel surface |
**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is NaN, infinite or outside its limits. Read `error.name` to find the input, then correct it.
- `NoValueError` (also an `ArithmeticError`): the inputs are valid, but the result is not a finite number. Change the inputs. Detail: An input breaks its stated rule, or a calculated result is not finite.

**Example:**

```python
import pyrmathsolar as solar

result = solar.tracker_surface(rotation=20, axis_tilt=0, axis_azimuth=180)
print(result)
```

Output:

```text
TrackerSurface(surface_tilt=20.0, surface_azimuth=270.0)
```

**Method:** Rotates the panel normal around the tracker axis.

### `profile_angle`

**In plain words:** Finds the Sun height in a vertical slice across a panel row. Use it to calculate shade from the row in front.

**Call:** `def profile_angle(solar_zenith: float, solar_azimuth: float, surface_azimuth: float) -> float: ...`

**32-bit form:** `profile_angle_f32` takes the same arguments. It gives a 32-bit result as a Python `float`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `solar_zenith` | `float` | degrees from vertical | Sun position | [0, 180] |
| `solar_azimuth` | `float` | degrees eastward from north | Sun direction | [-360, 360] |
| `surface_azimuth` | `float` | degrees eastward from north | surface direction | [-360, 360] |

**Result:** `float`. Profile angle in degrees.
**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is NaN, infinite or outside its limits. Read `error.name` to find the input, then correct it.
- `NoValueError` (also an `ArithmeticError`): the inputs are valid, but the result is not a finite number. Change the inputs. Detail: An input breaks its stated rule, zenith is greater than 90 degrees, or a result is not finite.

**Example:**

```python
import pyrmathsolar as solar

result = solar.profile_angle(40, 100, 180)
print(result)
```

Output:

```text
81.70987984943734
```

**Method:** Projects the Sun direction onto the vertical plane across the row.

### `masking_angle`

**In plain words:** Finds how high the next row blocks the sky from a point on a panel. Use it to estimate lost sky light.

**Call:** `def masking_angle(surface_tilt: float, gcr: float, slant_height: float) -> float: ...`

**32-bit form:** `masking_angle_f32` takes the same arguments. It gives a 32-bit result as a Python `float`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `surface_tilt` | `float` | degrees | row slope | [0, 90] |
| `gcr` | `float` | dimensionless | row width divided by row spacing | (0, 1] |
| `slant_height` | `float` | dimensionless | point height along the panel, 0 at bottom and 1 at top | [0, 1] |

**Result:** `float`. Masking angle in degrees.
**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is NaN, infinite or outside its limits. Read `error.name` to find the input, then correct it.
- `NoValueError` (also an `ArithmeticError`): the inputs are valid, but the result is not a finite number. Change the inputs. Detail: An input breaks its stated rule, or a calculated result is not finite.

**Example:**

```python
import pyrmathsolar as solar

result = solar.masking_angle(surface_tilt=30, gcr=0.4, slant_height=0.5)
print(result)
```

Output:

```text
6.896367932228822
```

**Method:** Uses the line from the panel point to the neighbouring row edge.

### `row_shaded_fraction`

**In plain words:** Estimates what part of a panel row is shaded by the row in front. Use it for long rows on flat ground.

**Call:** `def row_shaded_fraction(profile_angle: float, surface_tilt: float, gcr: float) -> float: ...`

**32-bit form:** `row_shaded_fraction_f32` takes the same arguments. It gives a 32-bit result as a Python `float`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `profile_angle` | `float` | degrees | Sun height in the row slice | [0, 180] |
| `surface_tilt` | `float` | degrees | row slope | [0, 90] |
| `gcr` | `float` | dimensionless | row width divided by row spacing | (0, 1] |

**Result:** `float`. Shaded fraction, dimensionless, [0, 1].
**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is NaN, infinite or outside its limits. Read `error.name` to find the input, then correct it.
- `NoValueError` (also an `ArithmeticError`): the inputs are valid, but the result is not a finite number. Change the inputs. Detail: An input breaks its stated rule, profile_angle plus surface_tilt is zero or at least 180 degrees, or no front-side light exists.

**Example:**

```python
import pyrmathsolar as solar

result = solar.row_shaded_fraction(profile_angle=30, surface_tilt=30, gcr=0.4)
print(result)
```

Output:

```text
0.0
```

**Method:** Intersects the Sun ray with the next row in a vertical slice.

### `masked_sky_view_factor`

**In plain words:** Estimates how much sky light remains after another row blocks part of the view. Use it to reduce sky light on a fixed row.

**Call:** `def masked_sky_view_factor(surface_tilt: float, masking_angle: float) -> float: ...`

**32-bit form:** `masked_sky_view_factor_f32` takes the same arguments. It gives a 32-bit result as a Python `float`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `surface_tilt` | `float` | degrees | row slope | [0, 90] |
| `masking_angle` | `float` | degrees | obstruction height | [0, 90] |

**Result:** `float`. Sky view factor, dimensionless.
**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is NaN, infinite or outside its limits. Read `error.name` to find the input, then correct it.
- `NoValueError` (also an `ArithmeticError`): the inputs are valid, but the result is not a finite number. Change the inputs. Detail: An input breaks its stated rule, or a calculated result is not finite.

**Example:**

```python
import pyrmathsolar as solar

result = solar.masked_sky_view_factor(surface_tilt=30, masking_angle=10)
print(result)
```

Output:

```text
0.8830222215594891
```

**Method:** Uses the cosine half-angle form for the visible sky.

### `haurwitz_ghi`

**In plain words:** Estimates sunlight on level ground when the sky is clear. Use it when only the Sun height is available.

**Call:** `def haurwitz_ghi(zenith: float) -> float: ...`

**32-bit form:** `haurwitz_ghi_f32` takes the same arguments. It gives a 32-bit result as a Python `float`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `zenith` | `float` | degrees from vertical | Sun position | [0, 180] |

**Result:** `float`. GHI in W/m²; zero at zenith at least 90 degrees.
**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is NaN, infinite or outside its limits. Read `error.name` to find the input, then correct it.
- `NoValueError` (also an `ArithmeticError`): the inputs are valid, but the result is not a finite number. Change the inputs. Detail: An input breaks its stated rule, or a calculated result is not finite.

**Example:**

```python
import pyrmathsolar as solar

result = solar.haurwitz_ghi(40)
print(result)
```

Output:

```text
778.7666893443626
```

**Method:** Uses the Haurwitz clear-sky model.

### `desoto_parameters`

**In plain words:** Calculates the five circuit values of a solar module at the sunlight and cell temperature you give.

**Call:** `def desoto_parameters(s: float, t_cell: float, alpha_sc: float, a_ref: float, il_ref: float, i0_ref: float, rsh_ref: float, rs: float, eg_ref: float, deg_dt: float) -> DesotoParameters: ...`

**32-bit form:** `desoto_parameters_f32` takes the same arguments. It gives a 32-bit result as a Python `float`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `float` | W/m² | effective irradiance, with the air mass modifier | at least 0. |
| `t_cell` | `float` | °C | cell temperature | above -273.15. |
| `alpha_sc` | `float` | A/K | short-circuit current temperature coefficient. | no limit. |
| `a_ref` | `float` | V | ideality factor at 25 °C | greater than 0. |
| `il_ref` | `float` | A | photocurrent at 1000 W/m² and 25 °C | at least 0. |
| `i0_ref` | `float` | A | saturation current at reference | greater than 0. |
| `rsh_ref` | `float` | ohm | shunt resistance at reference | greater than 0, infinite allowed. |
| `rs` | `float` | ohm | series resistance | at least 0. |
| `eg_ref` | `float` | eV | band gap at 25 °C | greater than 0. |
| `deg_dt` | `float` | 1/K | band gap temperature coefficient. | no limit. |

**Result:** `DesotoParameters`. A record with `il` (A), `i0` (A), `a` (V), `rs` (ohm) and `rsh` (ohm; infinite at zero irradiance).

**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is NaN, infinite or outside its limits. Read `error.name` to find the input, then correct it.
- `NoValueError` (also an `ArithmeticError`): the inputs are valid, but the result is not a finite number. Change the inputs.

**Example:**

```python
import pyrmathsolar as solar

result = solar.desoto_parameters(1000, 25, 0.003, 1.8, 6, 1e-10, 300, 0.3, 1.121, -0.0002677)
print(result.il)
print(result.rsh)
```

Output:

```text
6.0
300.0
```

**Method:** Uses the De Soto five-parameter equations.

### `current_at_voltage`

**In plain words:** Calculates the current a solar module gives at a terminal voltage.

**Call:** `def current_at_voltage(v: float, il: float, i0: float, a: float, rs: float, rsh: float) -> float: ...`

**32-bit form:** `current_at_voltage_f32` takes the same arguments. It gives a 32-bit result as a Python `float`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | `float` | V | terminal voltage | at least 0. |
| `il` | `float` | A | photocurrent | at least 0. |
| `i0` | `float` | A | diode saturation current | greater than 0. |
| `a` | `float` | V | modified ideality factor | greater than 0. |
| `rs` | `float` | ohm | series resistance | at least 0. |
| `rsh` | `float` | ohm | shunt resistance | greater than 0, infinite allowed. |

**Result:** `float`. Current in A.

**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is NaN, infinite or outside its limits. Read `error.name` to find the input, then correct it.
- `NoValueError` (also an `ArithmeticError`): the inputs are valid, but the result is not a finite number. Change the inputs.

**Example:**

```python
import pyrmathsolar as solar

result = solar.current_at_voltage(30, 6, 1e-10, 1.8, 0.3, 300)
print(result)
```

Output:

```text
5.889491625233302
```

**Method:** Solves `I = IL - I0 (exp((V + I Rs)/a) - 1) - (V + I Rs)/Rsh` by its diode voltage.

### `voltage_at_current`

**In plain words:** Calculates the voltage a solar module gives at a current.

**Call:** `def voltage_at_current(i: float, il: float, i0: float, a: float, rs: float, rsh: float) -> float: ...`

**32-bit form:** `voltage_at_current_f32` takes the same arguments. It gives a 32-bit result as a Python `float`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `i` | `float` | A | current | from 0 to `il`. |
| `il` | `float` | A | photocurrent | at least 0. |
| `i0` | `float` | A | diode saturation current | greater than 0. |
| `a` | `float` | V | modified ideality factor | greater than 0. |
| `rs` | `float` | ohm | series resistance | at least 0. |
| `rsh` | `float` | ohm | shunt resistance | greater than 0, infinite allowed. |

**Result:** `float`. Voltage in V.

**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is NaN, infinite or outside its limits. Read `error.name` to find the input, then correct it.
- `NoValueError` (also an `ArithmeticError`): the inputs are valid, but the result is not a finite number. Change the inputs.

**Example:**

```python
import pyrmathsolar as solar

result = solar.voltage_at_current(3, 6, 1e-10, 1.8, 0.3, 300)
print(result)
```

Output:

```text
42.43520728268734
```

**Method:** Solves the circuit equation by its diode voltage.

### `open_circuit_voltage`

**In plain words:** Calculates the voltage of a solar module with no current.

**Call:** `def open_circuit_voltage(il: float, i0: float, a: float, rs: float, rsh: float) -> float: ...`

**32-bit form:** `open_circuit_voltage_f32` takes the same arguments. It gives a 32-bit result as a Python `float`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `il` | `float` | A | photocurrent | at least 0. |
| `i0` | `float` | A | diode saturation current | greater than 0. |
| `a` | `float` | V | modified ideality factor | greater than 0. |
| `rs` | `float` | ohm | series resistance | at least 0. |
| `rsh` | `float` | ohm | shunt resistance | greater than 0, infinite allowed. |

**Result:** `float`. Voltage in V.

**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is NaN, infinite or outside its limits. Read `error.name` to find the input, then correct it.
- `NoValueError` (also an `ArithmeticError`): the inputs are valid, but the result is not a finite number. Change the inputs.

**Example:**

```python
import pyrmathsolar as solar

result = solar.open_circuit_voltage(6, 1e-10, 1.8, 0.3, 300)
print(result)
```

Output:

```text
44.62650969039116
```

**Method:** Solves `I = 0` for the diode voltage.

### `short_circuit_current`

**In plain words:** Calculates the current of a solar module with no voltage.

**Call:** `def short_circuit_current(il: float, i0: float, a: float, rs: float, rsh: float) -> float: ...`

**32-bit form:** `short_circuit_current_f32` takes the same arguments. It gives a 32-bit result as a Python `float`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `il` | `float` | A | photocurrent | at least 0. |
| `i0` | `float` | A | diode saturation current | greater than 0. |
| `a` | `float` | V | modified ideality factor | greater than 0. |
| `rs` | `float` | ohm | series resistance | at least 0. |
| `rsh` | `float` | ohm | shunt resistance | greater than 0, infinite allowed. |

**Result:** `float`. Current in A.

**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is NaN, infinite or outside its limits. Read `error.name` to find the input, then correct it.
- `NoValueError` (also an `ArithmeticError`): the inputs are valid, but the result is not a finite number. Change the inputs.

**Example:**

```python
import pyrmathsolar as solar

result = solar.short_circuit_current(6, 1e-10, 1.8, 0.3, 300)
print(result)
```

Output:

```text
5.994005993834608
```

**Method:** Solves `V = 0` for the diode voltage.

### `max_power_point`

**In plain words:** Finds the voltage and current where a solar module gives the most power.

**Call:** `def max_power_point(il: float, i0: float, a: float, rs: float, rsh: float) -> MaxPowerPoint: ...`

**32-bit form:** `max_power_point_f32` takes the same arguments. It gives a 32-bit result as a Python `float`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `il` | `float` | A | photocurrent | at least 0. |
| `i0` | `float` | A | diode saturation current | greater than 0. |
| `a` | `float` | V | modified ideality factor | greater than 0. |
| `rs` | `float` | ohm | series resistance | at least 0. |
| `rsh` | `float` | ohm | shunt resistance | greater than 0, infinite allowed. |

**Result:** `MaxPowerPoint`. A record with `v_mp` (V), `i_mp` (A), `p_mp` (W), `i_sc` (A), `v_oc` (V) and `fill_factor` (`p_mp / (i_sc v_oc)`, 0 if that product is 0).

**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is NaN, infinite or outside its limits. Read `error.name` to find the input, then correct it.
- `NoValueError` (also an `ArithmeticError`): the inputs are valid, but the result is not a finite number. Change the inputs.

**Example:**

```python
import pyrmathsolar as solar

result = solar.max_power_point(6, 1e-10, 1.8, 0.3, 300)
print(result.v_mp)
print(result.i_mp)
print(result.p_mp)
print(result.fill_factor)
```

Output:

```text
37.44784158265114
5.594074575024251
209.48601848704465
0.7831499930062066
```

**Method:** Solves `I' V + I V' = 0` with a bracketed Newton step.

### `panel_energy_day`

**In plain words:** Gives the clear-sky energy that one panel receives in one day, in one record. Use it when you want the answer for a whole task and not the small functions one by one.

**Call:** `def panel_energy_day(*, year: int, month: int, day: int, utc_offset_hours: float, site: Site, panel: Panel, sky: ClearSky, steps: int) -> PanelEnergyDay: ...` Use keyword arguments. It has no 32-bit form and no measured form: to see the effect of the least known input, call two times, with `linke_turbidity` plus and minus its standard deviation.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `year`, `month`, `day` | `int` | no unit | a real calendar date | year in -2000 to 6000, month 1 to 12. |
| `utc_offset_hours` | `float` | hours | local time minus UTC | -14 to 14. |
| `site` | `Site` | see `solar_position` | place and air | as for `solar_position`. |
| `panel` | `Panel` | degrees, m2, fraction | `tilt` 0 to 180, `azimuth` 0 to 360, `area_m2` greater than 0, `efficiency` greater than 0 and at most 1 | see the unit. |
| `sky` | `ClearSky` | see the field | `linke_turbidity` at least 1, `albedo` 0 to 1, `solar_constant` (W/m2) greater than 0, `delta_t` (s) | see the field. |
| `steps` | `int` | no unit | steps in the day | 24 to 86400 (1440 is one minute). |

**Result:** `PanelEnergyDay`, a frozen record with `beam`, `sky_diffuse`, `ground_reflected`, `plane_energy` and `horizontal_energy` (Wh/m2), `peak_irradiance` (W/m2), `peak_hour` (local hour 0 to 24, or `None` when no step has sun), `sun_hours` (h) and `output_kwh` (kWh).

**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is NaN, infinite or outside its limits. Read `error.name` to find the input (for example `steps` or `linke_turbidity`), then correct it.

**Example:**

```python
import pyrmathsolar as solar

site = solar.Site(48.0, 11.0, 500.0, 954.6, 12.0, 0.5667)
day = solar.panel_energy_day(
    year=2026,
    month=6,
    day=21,
    utc_offset_hours=1.0,
    site=site,
    panel=solar.Panel(30.0, 180.0, 10.0, 0.2),
    sky=solar.ClearSky(3.0, 0.2, 1361.0, 69.2),
    steps=1440,
)
print(round(day.plane_energy, 1), round(day.output_kwh, 2))
```

Output:

```text
8262.2 16.52
```

**Method:** For each step of the day it calls the plain functions of this package and adds the irradiances over the day. Clear sky only: no clouds, no temperature, wiring or inverter loss.

### `ineichen_perez`

**In plain words:** Estimates direct and scattered sunlight under a clear sky. Use it when you know the site height and air clarity.

**Call:** `def ineichen_perez(zenith: float, air_mass: float, linke_turbidity: float, altitude: float, dni_extra: float) -> Components: ...`

**32-bit form:** `ineichen_perez_f32` takes the same arguments. It gives a 32-bit result as a Python `float`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `zenith` | `float` | degrees from vertical | Sun position | [0, 180] |
| `air_mass` | `float` | dimensionless | pressure-corrected air mass | greater than 0 |
| `linke_turbidity` | `float` | dimensionless | air weakening factor | at least 1 |
| `altitude` | `float` | m above sea level | site height | [-1000, 10000] |
| `dni_extra` | `float` | W/m² | direct sunlight outside the atmosphere | greater than 0 |

**Result:** `Components`, an object. It has these fields:

| Field | Type | Unit | Meaning |
|---|---|---|---|
| `ghi` | `float` | W/m² | global horizontal irradiance |
| `dni` | `float` | W/m² | direct normal irradiance |
| `dhi` | `float` | W/m² | diffuse horizontal irradiance |
**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is NaN, infinite or outside its limits. Read `error.name` to find the input, then correct it.
- `NoValueError` (also an `ArithmeticError`): the inputs are valid, but the result is not a finite number. Change the inputs. Detail: An input breaks its stated rule, or a calculated result is not finite.

**Example:**

```python
import pyrmathsolar as solar

result = solar.ineichen_perez(
    zenith=40, air_mass=1.3, linke_turbidity=3.0, altitude=1830, dni_extra=1361
)
print(result)
```

Output:

```text
Components(ghi=836.4811908459025, dni=935.838214652732, dhi=119.58752685279183)
```

**Method:** Uses Ineichen and Perez without the Perez enhancement factor.

### `clearness_index`

**In plain words:** Compares sunlight on level ground with sunlight before it enters the air. Use it to estimate the share of scattered light.

**Call:** `def clearness_index(ghi: float, zenith: float, dni_extra: float) -> float: ...`

**32-bit form:** `clearness_index_f32` takes the same arguments. It gives a 32-bit result as a Python `float`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ghi` | `float` | W/m² | all sunlight on a horizontal surface | at least 0 |
| `zenith` | `float` | degrees from vertical | Sun position | [0, 180] |
| `dni_extra` | `float` | W/m² | direct sunlight outside the atmosphere | greater than 0 |

**Result:** `float`. Clearness index, dimensionless, capped at 1.
**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is NaN, infinite or outside its limits. Read `error.name` to find the input, then correct it.
- `NoValueError` (also an `ArithmeticError`): the inputs are valid, but the result is not a finite number. Change the inputs. Detail: An input breaks its stated rule, or a calculated result is not finite.

**Example:**

```python
import pyrmathsolar as solar

result = solar.clearness_index(ghi=600, zenith=40, dni_extra=1330)
print(result)
```

Output:

```text
0.5889055440596745
```

**Method:** Uses a zenith cosine floor of 0.065 and caps the ratio.

### `erbs_diffuse_fraction`

**In plain words:** Estimates the share of sunlight that comes from the sky rather than straight from the Sun. Use it with an existing clearness index and the Erbs model.

**Call:** `def erbs_diffuse_fraction(clearness_index: float) -> float: ...`

**32-bit form:** `erbs_diffuse_fraction_f32` takes the same arguments. It gives a 32-bit result as a Python `float`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `clearness_index` | `float` | dimensionless | sunlight fraction relative to outside the atmosphere | [0, 1] |

**Result:** `float`. Diffuse fraction, dimensionless.
**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is NaN, infinite or outside its limits. Read `error.name` to find the input, then correct it.
- `NoValueError` (also an `ArithmeticError`): the inputs are valid, but the result is not a finite number. Change the inputs. Detail: An input breaks its stated rule, or a calculated result is not finite.

**Example:**

```python
import pyrmathsolar as solar

result = solar.erbs_diffuse_fraction(0.5)
print(result)
```

Output:

```text
0.6591499999999997
```

**Method:** Uses the Erbs diffuse-fraction fit.

### `airmass_kasten1966`

**In plain words:** Estimates how much air the sunlight crosses compared with a Sun straight overhead. Use it as the air mass input of the DISC model.

**Call:** `def airmass_kasten1966(zenith: float) -> float: ...`

**32-bit form:** `airmass_kasten1966_f32` takes the same arguments. It gives a 32-bit result as a Python `float`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `zenith` | `float` | degrees | angle of the Sun from vertical | [0, 90) |

**Result:** `float`. Relative air mass, dimensionless, at least 1.
**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is NaN, infinite or outside its limits. Read `error.name` to find the input, then correct it.
- `NoValueError` (also an `ArithmeticError`): the inputs are valid, but the result is not a finite number. Change the inputs.

**Example:**

```python
import pyrmathsolar as solar

result = solar.airmass_kasten1966(60.0)
print(result)
```

Output:

```text
1.9927643456208861
```

**Method:** Computes 1 / (cos z + 0.15 (93.885 - z)^-1.253) (Maxwell 1987).

### `disc_kn`

**In plain words:** Gives the share of outside-air direct sunlight that reaches the ground in the DISC model. Use it when you already have the clearness index and the air mass.

**Call:** `def disc_kn(kt: float, airmass: float) -> float: ...`

**32-bit form:** `disc_kn_f32` takes the same arguments. It gives a 32-bit result as a Python `float`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `kt` | `float` | dimensionless | clearness index of the DISC model | [0, 1] |
| `airmass` | `float` | dimensionless | absolute air mass; above 12 is set to 12 | greater than 0 |

**Result:** `float`. Direct beam transmittance, dimensionless, at least 0.
**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is NaN, infinite or outside its limits. Read `error.name` to find the input, then correct it.
- `NoValueError` (also an `ArithmeticError`): the inputs are valid, but the result is not a finite number. Change the inputs.

**Example:**

```python
import pyrmathsolar as solar

result = solar.disc_kn(0.5, 1.5)
print(result)
```

Output:

```text
0.1604753327281676
```

**Method:** Kn = Knc - dKn from the DISC fit (Maxwell 1987).

### `disc`

**In plain words:** Splits measured sunlight on level ground into its direct beam part with the DISC model. Use it with hourly data when you want direct normal irradiance.

**Call:** `def disc(ghi: float, zenith: float, i0_normal: float, airmass_absolute: float) -> float: ...`

**32-bit form:** `disc_f32` takes the same arguments. It gives a 32-bit result as a Python `float`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ghi` | `float` | W/m² | all sunlight on a horizontal surface | at least 0 |
| `zenith` | `float` | degrees | angle of the Sun from vertical | [0, 90) |
| `i0_normal` | `float` | W/m² | direct sunlight outside the atmosphere | greater than 0 |
| `airmass_absolute` | `float` | dimensionless | absolute air mass; above 12 is set to 12 | greater than 0 |

**Result:** `float`. Direct normal irradiance in W/m², at least 0.
**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is NaN, infinite or outside its limits. Read `error.name` to find the input, then correct it.
- `NoValueError` (also an `ArithmeticError`): the inputs are valid, but the result is not a finite number. Change the inputs.

**Example:**

```python
import pyrmathsolar as solar

result = solar.disc(600.0, 40.0, 1361.0, 1.3)
print(result)
```

Output:

```text
333.365122669632
```

**Method:** In = I0n Kn with Kt = GHI / (I0n cos Z) capped at 1.

### `erbs`

**In plain words:** Splits measured sunlight on level ground into direct and scattered parts. Use it when you have total sunlight but need both parts with the Erbs model.

**Call:** `def erbs(ghi: float, zenith: float, dni_extra: float) -> Components: ...`

**32-bit form:** `erbs_f32` takes the same arguments. It gives a 32-bit result as a Python `float`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ghi` | `float` | W/m² | all sunlight on a horizontal surface | at least 0 |
| `zenith` | `float` | degrees from vertical | Sun position | [0, 180] |
| `dni_extra` | `float` | W/m² | direct sunlight outside the atmosphere | greater than 0 |

**Result:** `Components`, an object. [`ineichen_perez`](#ineichen_perez) describes its fields.
**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is NaN, infinite or outside its limits. Read `error.name` to find the input, then correct it.
- `NoValueError` (also an `ArithmeticError`): the inputs are valid, but the result is not a finite number. Change the inputs. Detail: An input breaks its stated rule, or a calculated result is not finite.

**Example:**

```python
import pyrmathsolar as solar

result = solar.erbs(ghi=600, zenith=40, dni_extra=1330)
print(result)
```

Output:

```text
Components(ghi=600.0, dni=419.76972357990917, dhi=278.4377358620211)
```

**Method:** Applies the Erbs diffuse fraction and the 87-degree direct-light cutoff.

### `boland_diffuse_fraction`

**In plain words:** Estimates the share of sunlight that comes from the sky rather than straight from the Sun. Use it with an existing clearness index and the Boland model.

**Call:** `def boland_diffuse_fraction(clearness_index: float, a: float, b: float) -> float: ...`

**32-bit form:** `boland_diffuse_fraction_f32` takes the same arguments. It gives a 32-bit result as a Python `float`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `clearness_index` | `float` | dimensionless | sunlight fraction relative to outside the atmosphere | [0, 1] |
| `a` | `float` | dimensionless | model fit coefficient | any finite value |
| `b` | `float` | dimensionless | model fit coefficient | any finite value |

**Result:** `float`. Diffuse fraction, dimensionless.
**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is NaN, infinite or outside its limits. Read `error.name` to find the input, then correct it.
- `NoValueError` (also an `ArithmeticError`): the inputs are valid, but the result is not a finite number. Change the inputs. Detail: An input breaks its stated rule, or a calculated result is not finite.

**Example:**

```python
import pyrmathsolar as solar

result = solar.boland_diffuse_fraction(0.5, a=8.0, b=0.5)
print(result)
```

Output:

```text
0.5
```

**Method:** Uses the Boland diffuse-fraction fit.

### `boland`

**In plain words:** Splits measured sunlight on level ground into direct and scattered parts. Use it when you have total sunlight but need both parts with the Boland model.

**Call:** `def boland(ghi: float, zenith: float, dni_extra: float, a: float, b: float) -> Components: ...`

**32-bit form:** `boland_f32` takes the same arguments. It gives a 32-bit result as a Python `float`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ghi` | `float` | W/m² | all sunlight on a horizontal surface | at least 0 |
| `zenith` | `float` | degrees from vertical | Sun position | [0, 180] |
| `dni_extra` | `float` | W/m² | direct sunlight outside the atmosphere | greater than 0 |
| `a` | `float` | dimensionless | model fit coefficient | any finite value |
| `b` | `float` | dimensionless | model fit coefficient | any finite value |

**Result:** `Components`, an object. [`ineichen_perez`](#ineichen_perez) describes its fields.
**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is NaN, infinite or outside its limits. Read `error.name` to find the input, then correct it.
- `NoValueError` (also an `ArithmeticError`): the inputs are valid, but the result is not a finite number. Change the inputs. Detail: An input breaks its stated rule, or a calculated result is not finite.

**Example:**

```python
import pyrmathsolar as solar

result = solar.boland(ghi=600, zenith=40, dni_extra=1330, a=8.0, b=0.5)
print(result)
```

Output:

```text
Components(ghi=600.0, dni=525.3032488533763, dhi=197.59436526352548)
```

**Method:** Applies the Boland diffuse fraction and the 87-degree direct-light cutoff.

### `orgill_hollands_diffuse_fraction`

**In plain words:** Estimates the share of sunlight that comes from the sky rather than straight from the Sun. Use it with an existing clearness index and the Orgill and Hollands model.

**Call:** `def orgill_hollands_diffuse_fraction(clearness_index: float) -> float: ...`

**32-bit form:** `orgill_hollands_diffuse_fraction_f32` takes the same arguments. It gives a 32-bit result as a Python `float`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `clearness_index` | `float` | dimensionless | sunlight fraction relative to outside the atmosphere | [0, 1] |

**Result:** `float`. Diffuse fraction, dimensionless.
**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is NaN, infinite or outside its limits. Read `error.name` to find the input, then correct it.
- `NoValueError` (also an `ArithmeticError`): the inputs are valid, but the result is not a finite number. Change the inputs. Detail: An input breaks its stated rule, or a calculated result is not finite.

**Example:**

```python
import pyrmathsolar as solar

result = solar.orgill_hollands_diffuse_fraction(0.5)
print(result)
```

Output:

```text
0.6369999999999999
```

**Method:** Uses the Orgill and Hollands diffuse-fraction fit.

### `orgill_hollands`

**In plain words:** Splits measured sunlight on level ground into direct and scattered parts. Use it when you have total sunlight but need both parts with the Orgill and Hollands model.

**Call:** `def orgill_hollands(ghi: float, zenith: float, dni_extra: float) -> Components: ...`

**32-bit form:** `orgill_hollands_f32` takes the same arguments. It gives a 32-bit result as a Python `float`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ghi` | `float` | W/m² | all sunlight on a horizontal surface | at least 0 |
| `zenith` | `float` | degrees from vertical | Sun position | [0, 180] |
| `dni_extra` | `float` | W/m² | direct sunlight outside the atmosphere | greater than 0 |

**Result:** `Components`, an object. [`ineichen_perez`](#ineichen_perez) describes its fields.
**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is NaN, infinite or outside its limits. Read `error.name` to find the input, then correct it.
- `NoValueError` (also an `ArithmeticError`): the inputs are valid, but the result is not a finite number. Change the inputs. Detail: An input breaks its stated rule, or a calculated result is not finite.

**Example:**

```python
import pyrmathsolar as solar

result = solar.orgill_hollands(ghi=600, zenith=40, dni_extra=1330)
print(result)
```

Output:

```text
Components(ghi=600.0, dni=412.44567920298687, dhi=284.04827935811926)
```

**Method:** Applies the Orgill and Hollands diffuse fraction and the 87-degree direct-light cutoff.

### `closure_dni`

**In plain words:** Finds direct sunlight when total and scattered sunlight are known. Use it to fill a missing measurement.

**Call:** `def closure_dni(ghi: float, dhi: float, zenith: float) -> float: ...`

**32-bit form:** `closure_dni_f32` takes the same arguments. It gives a 32-bit result as a Python `float`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ghi` | `float` | W/m² | all sunlight on a horizontal surface | at least 0 |
| `dhi` | `float` | W/m² | scattered horizontal sunlight | [0, ghi] |
| `zenith` | `float` | degrees from vertical | Sun position | [0, 180] |

**Result:** `float`. DNI in the input irradiance unit.
**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is NaN, infinite or outside its limits. Read `error.name` to find the input, then correct it.
- `NoValueError` (also an `ArithmeticError`): the inputs are valid, but the result is not a finite number. Change the inputs. Detail: An input breaks its stated rule, zenith is at least 90 degrees, or the result is not finite.

**Example:**

```python
import pyrmathsolar as solar

result = solar.closure_dni(ghi=600, dhi=100, zenith=40)
print(result)
```

Output:

```text
652.7036446661393
```

**Method:** Solves the horizontal light balance for direct normal light.

### `closure_ghi`

**In plain words:** Finds total sunlight on level ground from direct and scattered light. Use it to combine the two measured parts.

**Call:** `def closure_ghi(dni: float, dhi: float, zenith: float) -> float: ...`

**32-bit form:** `closure_ghi_f32` takes the same arguments. It gives a 32-bit result as a Python `float`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `dni` | `float` | W/m² | direct sunlight on a surface facing the Sun | at least 0 |
| `dhi` | `float` | W/m² | scattered sunlight on a horizontal surface | at least 0 |
| `zenith` | `float` | degrees from vertical | Sun position | [0, 180] |

**Result:** `float`. GHI in the input irradiance unit.
**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is NaN, infinite or outside its limits. Read `error.name` to find the input, then correct it.
- `NoValueError` (also an `ArithmeticError`): the inputs are valid, but the result is not a finite number. Change the inputs. Detail: An input breaks its stated rule, or a calculated result is not finite.

**Example:**

```python
import pyrmathsolar as solar

result = solar.closure_ghi(dni=500, dhi=100, zenith=40)
print(result)
```

Output:

```text
483.022221559489
```

**Method:** Adds scattered light to the nonnegative horizontal projection of direct light.

### `closure_dhi`

**In plain words:** Finds scattered sunlight when total and direct sunlight are known. Use it to fill a missing measurement.

**Call:** `def closure_dhi(ghi: float, dni: float, zenith: float) -> float: ...`

**32-bit form:** `closure_dhi_f32` takes the same arguments. It gives a 32-bit result as a Python `float`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ghi` | `float` | W/m² | all sunlight on a horizontal surface | at least 0 |
| `dni` | `float` | W/m² | direct sunlight on a surface facing the Sun | at least 0 |
| `zenith` | `float` | degrees from vertical | Sun position | [0, 180] |

**Result:** `float`. DHI in the input irradiance unit.
**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is NaN, infinite or outside its limits. Read `error.name` to find the input, then correct it.
- `NoValueError` (also an `ArithmeticError`): the inputs are valid, but the result is not a finite number. Change the inputs. Detail: An input breaks its stated rule, the calculated scattered light is negative, or the result is not finite.

**Example:**

```python
import pyrmathsolar as solar

result = solar.closure_dhi(ghi=600, dni=500, zenith=40)
print(result)
```

Output:

```text
216.97777844051097
```

**Method:** Subtracts the nonnegative horizontal projection of direct light from total light.

### `clearsky_index`

**In plain words:** Compares measured sunlight with a clear-sky estimate. Use it to see how much clouds reduce sunlight.

**Call:** `def clearsky_index(ghi: float, clearsky_ghi: float, max_index: float) -> float: ...`

**32-bit form:** `clearsky_index_f32` takes the same arguments. It gives a 32-bit result as a Python `float`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ghi` | `float` | W/m² | all sunlight on a horizontal surface | at least 0 |
| `clearsky_ghi` | `float` | W/m² | modelled clear-sky horizontal sunlight | at least 0 |
| `max_index` | `float` | dimensionless | upper limit for the returned ratio | greater than 0 |

**Result:** `float`. Dimensionless ratio capped at max_index; zero if clearsky_ghi is zero.
**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is NaN, infinite or outside its limits. Read `error.name` to find the input, then correct it.
- `NoValueError` (also an `ArithmeticError`): the inputs are valid, but the result is not a finite number. Change the inputs. Detail: An input breaks its stated rule, or a calculated result is not finite.

**Example:**

```python
import pyrmathsolar as solar

result = solar.clearsky_index(ghi=600, clearsky_ghi=800, max_index=2.0)
print(result)
```

Output:

```text
0.75
```

**Method:** Divides measured GHI by clear-sky GHI and caps the ratio.

### `isotropic_sky_diffuse`

**In plain words:** Estimates scattered sky light on a sloped panel. Use it when you assume the sky is equally bright in every direction.

**Call:** `def isotropic_sky_diffuse(surface_tilt: float, dhi: float) -> float: ...`

**32-bit form:** `isotropic_sky_diffuse_f32` takes the same arguments. It gives a 32-bit result as a Python `float`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `surface_tilt` | `float` | degrees | surface slope | [0, 180] |
| `dhi` | `float` | W/m² | scattered sunlight on a horizontal surface | at least 0 |

**Result:** `float`. Sky diffuse irradiance on the panel, in the input irradiance unit.
**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is NaN, infinite or outside its limits. Read `error.name` to find the input, then correct it.
- `NoValueError` (also an `ArithmeticError`): the inputs are valid, but the result is not a finite number. Change the inputs. Detail: An input breaks its stated rule, or a calculated result is not finite.

**Example:**

```python
import pyrmathsolar as solar

result = solar.isotropic_sky_diffuse(surface_tilt=30, dhi=100)
print(result)
```

Output:

```text
93.30127018922194
```

**Method:** Uses the visible-sky share of a uniformly bright sky.

### `ground_diffuse`

**In plain words:** Estimates light that reflects from the ground onto a panel. Add it to the direct and sky light on the panel.

**Call:** `def ground_diffuse(surface_tilt: float, ghi: float, albedo: float) -> float: ...`

**32-bit form:** `ground_diffuse_f32` takes the same arguments. It gives a 32-bit result as a Python `float`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `surface_tilt` | `float` | degrees | surface slope | [0, 180] |
| `ghi` | `float` | W/m² | all sunlight on a horizontal surface | at least 0 |
| `albedo` | `float` | dimensionless | fraction reflected by the ground | [0, 1] |

**Result:** `float`. Ground-reflected irradiance on the panel, in the input irradiance unit.
**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is NaN, infinite or outside its limits. Read `error.name` to find the input, then correct it.
- `NoValueError` (also an `ArithmeticError`): the inputs are valid, but the result is not a finite number. Change the inputs. Detail: An input breaks its stated rule, or a calculated result is not finite.

**Example:**

```python
import pyrmathsolar as solar

result = solar.ground_diffuse(surface_tilt=30, ghi=600, albedo=0.2)
print(result)
```

Output:

```text
8.03847577293368
```

**Method:** Uses ground reflection and the surface view of the ground.

### `beam_component`

**In plain words:** Finds direct sunlight power on a panel with a given slope and direction. Use it to account for light that strikes at an angle.

**Call:** `def beam_component(surface_tilt: float, surface_azimuth: float, solar_zenith: float, solar_azimuth: float, dni: float) -> float: ...`

**32-bit form:** `beam_component_f32` takes the same arguments. It gives a 32-bit result as a Python `float`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `surface_tilt` | `float` | degrees | surface slope | [0, 180] |
| `surface_azimuth` | `float` | degrees eastward from north | surface direction | [-360, 360] |
| `solar_zenith` | `float` | degrees from vertical | Sun position | [0, 180] |
| `solar_azimuth` | `float` | degrees eastward from north | Sun direction | [-360, 360] |
| `dni` | `float` | W/m² | direct sunlight on a surface facing the Sun | at least 0 |

**Result:** `float`. Beam irradiance on the panel, in the input irradiance unit; zero for light from behind.
**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is NaN, infinite or outside its limits. Read `error.name` to find the input, then correct it.
- `NoValueError` (also an `ArithmeticError`): the inputs are valid, but the result is not a finite number. Change the inputs. Detail: An input breaks its stated rule, or a calculated result is not finite.

**Example:**

```python
import pyrmathsolar as solar

result = solar.beam_component(30, 180, 40, 170, dni=500)
print(result)
```

Output:

```text
489.96252947434135
```

**Method:** Projects direct normal light onto the front of the panel.

### `hay_davies_sky_diffuse`

**In plain words:** Estimates scattered sky light on a sloped panel with extra brightness around the Sun. Use it as the Hay and Davies alternative to a uniformly bright sky.

**Call:** `def hay_davies_sky_diffuse(surface_tilt: float, surface_azimuth: float, solar_zenith: float, solar_azimuth: float, dni: float, dhi: float, dni_extra: float) -> float: ...`

**32-bit form:** `hay_davies_sky_diffuse_f32` takes the same arguments. It gives a 32-bit result as a Python `float`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `surface_tilt` | `float` | degrees | surface slope | [0, 180] |
| `surface_azimuth` | `float` | degrees eastward from north | surface direction | [-360, 360] |
| `solar_zenith` | `float` | degrees from vertical | Sun position | [0, 180] |
| `solar_azimuth` | `float` | degrees eastward from north | Sun direction | [-360, 360] |
| `dni` | `float` | W/m² | direct sunlight on a surface facing the Sun | at least 0 |
| `dhi` | `float` | W/m² | scattered sunlight on a horizontal surface | at least 0 |
| `dni_extra` | `float` | W/m² | direct sunlight outside the atmosphere | greater than 0 |

**Result:** `float`. Sky diffuse irradiance on the panel, in the input irradiance unit.
**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is NaN, infinite or outside its limits. Read `error.name` to find the input, then correct it.
- `NoValueError` (also an `ArithmeticError`): the inputs are valid, but the result is not a finite number. Change the inputs. Detail: An input breaks its stated rule, or a calculated result is not finite.

**Example:**

```python
import pyrmathsolar as solar

result = solar.hay_davies_sky_diffuse(30, 180, 40, 170, dni=500, dhi=100, dni_extra=1330)
print(result)
```

Output:

```text
106.31587970270893
```

**Method:** Uses the Hay and Davies sky-light model.

### `reindl_sky_diffuse`

**In plain words:** Estimates scattered sky light on a sloped panel with extra brightness near the Sun and horizon. Use it as the Reindl alternative to a uniformly bright sky.

**Call:** `def reindl_sky_diffuse(surface_tilt: float, surface_azimuth: float, solar_zenith: float, solar_azimuth: float, dni: float, ghi: float, dhi: float, dni_extra: float) -> float: ...`

**32-bit form:** `reindl_sky_diffuse_f32` takes the same arguments. It gives a 32-bit result as a Python `float`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `surface_tilt` | `float` | degrees | surface slope | [0, 180] |
| `surface_azimuth` | `float` | degrees eastward from north | surface direction | [-360, 360] |
| `solar_zenith` | `float` | degrees from vertical | Sun position | [0, 180] |
| `solar_azimuth` | `float` | degrees eastward from north | Sun direction | [-360, 360] |
| `dni` | `float` | W/m² | direct sunlight on a surface facing the Sun | at least 0 |
| `ghi` | `float` | W/m² | all sunlight on a horizontal surface | at least 0 |
| `dhi` | `float` | W/m² | scattered sunlight on a horizontal surface | at least 0 |
| `dni_extra` | `float` | W/m² | direct sunlight outside the atmosphere | greater than 0 |

**Result:** `float`. Sky diffuse irradiance on the panel, in the input irradiance unit.
**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is NaN, infinite or outside its limits. Read `error.name` to find the input, then correct it.
- `NoValueError` (also an `ArithmeticError`): the inputs are valid, but the result is not a finite number. Change the inputs. Detail: An input breaks its stated rule, or a calculated result is not finite.

**Example:**

```python
import pyrmathsolar as solar

result = solar.reindl_sky_diffuse(30, 180, 40, 170, dni=500, ghi=600, dhi=100, dni_extra=1330)
print(result)
```

Output:

```text
107.12244412182947
```

**Method:** Uses the Reindl sky-light model.

### `perez_sky_diffuse`

**In plain words:** Estimates scattered sky light on a sloped panel with the Perez 1990 model. Use it when you want the model that most solar energy programs use as the standard.

**Call:** `def perez_sky_diffuse(surface_tilt: float, surface_azimuth: float, solar_zenith: float, solar_azimuth: float, dni: float, dhi: float, dni_extra: float, airmass_absolute: float) -> float: ...`

**32-bit form:** `perez_sky_diffuse_f32` takes the same arguments. It gives 32-bit values as Python `float`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `surface_tilt` | `float` | degrees | surface slope | [0, 180] |
| `surface_azimuth` | `float` | degrees eastward from north | surface direction | [-360, 360] |
| `solar_zenith` | `float` | degrees from vertical | Sun position | [0, 180] |
| `solar_azimuth` | `float` | degrees eastward from north | Sun direction | [-360, 360] |
| `dni` | `float` | W/m² | direct sunlight on a surface facing the Sun | at least 0 |
| `dhi` | `float` | W/m² | scattered sunlight on a horizontal surface | at least 0 |
| `dni_extra` | `float` | W/m² | direct sunlight outside the atmosphere | greater than 0 |
| `airmass_absolute` | `float` | none | pressure-corrected air mass | at least 0 |

**Result:** `float`. Sky diffuse irradiance on the panel in W/m². A sum below 0 gives 0. An uncertain input gives an uncertain result.
**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is NaN, infinite or outside its limits. Read `error.name` to find the input, then correct it.
- `NoValueError` (also an `ArithmeticError`): the inputs are valid, but the result is not a finite number. Change the inputs.

**Example:**

```python
import pyrmathsolar as solar

result = solar.perez_sky_diffuse(
    30, 180, 40, 170, dni=800, dhi=100, dni_extra=1367, airmass_absolute=1.3
)
print(result)
```

Output:

```text
119.66817760539621
```

**Method:** Uses the Perez 1990 sky-light model.

### `perez_components`

**In plain words:** Gives the three parts of the Perez sky light on a sloped panel: even, around the Sun and at the horizon.

**Call:** `def perez_components(surface_tilt: float, surface_azimuth: float, solar_zenith: float, solar_azimuth: float, dni: float, dhi: float, dni_extra: float, airmass_absolute: float) -> PerezComponents: ...`

**32-bit form:** `perez_components_f32` takes the same arguments. It gives 32-bit values as Python `float`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `surface_tilt` | `float` | degrees | surface slope | [0, 180] |
| `surface_azimuth` | `float` | degrees eastward from north | surface direction | [-360, 360] |
| `solar_zenith` | `float` | degrees from vertical | Sun position | [0, 180] |
| `solar_azimuth` | `float` | degrees eastward from north | Sun direction | [-360, 360] |
| `dni` | `float` | W/m² | direct sunlight on a surface facing the Sun | at least 0 |
| `dhi` | `float` | W/m² | scattered sunlight on a horizontal surface | at least 0 |
| `dni_extra` | `float` | W/m² | direct sunlight outside the atmosphere | greater than 0 |
| `airmass_absolute` | `float` | none | pressure-corrected air mass | at least 0 |

**Result:** `PerezComponents` with the float fields `isotropic`, `circumsolar` and `horizon` in W/m². The parts are not clamped. This function has no uncertain form.
**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is NaN, infinite or outside its limits. Read `error.name` to find the input, then correct it.
- `NoValueError` (also an `ArithmeticError`): the inputs are valid, but the result is not a finite number. Change the inputs.

**Example:**

```python
import pyrmathsolar as solar

result = solar.perez_components(
    30, 180, 40, 170, dni=800, dhi=100, dni_extra=1367, airmass_absolute=1.3
)
print(result)
```

Output:

```text
PerezComponents(isotropic=49.22856958023388, circumsolar=60.42560455835123, horizon=10.014003466811094)
```

**Method:** Uses the Perez 1990 sky-light model.

### `klucher_sky_diffuse`

**In plain words:** Estimates scattered sky light on a sloped panel with uneven sky brightness. Use it as the Klucher alternative to a uniformly bright sky.

**Call:** `def klucher_sky_diffuse(surface_tilt: float, surface_azimuth: float, solar_zenith: float, solar_azimuth: float, ghi: float, dhi: float) -> float: ...`

**32-bit form:** `klucher_sky_diffuse_f32` takes the same arguments. It gives a 32-bit result as a Python `float`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `surface_tilt` | `float` | degrees | surface slope | [0, 180] |
| `surface_azimuth` | `float` | degrees eastward from north | surface direction | [-360, 360] |
| `solar_zenith` | `float` | degrees from vertical | Sun position | [0, 180] |
| `solar_azimuth` | `float` | degrees eastward from north | Sun direction | [-360, 360] |
| `ghi` | `float` | W/m² | all sunlight on a horizontal surface | at least 0 |
| `dhi` | `float` | W/m² | scattered sunlight on a horizontal surface | at least 0 |

**Result:** `float`. Sky diffuse irradiance on the panel, in the input irradiance unit.
**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is NaN, infinite or outside its limits. Read `error.name` to find the input, then correct it.
- `NoValueError` (also an `ArithmeticError`): the inputs are valid, but the result is not a finite number. Change the inputs. Detail: An input breaks its stated rule, or a calculated result is not finite.

**Example:**

```python
import pyrmathsolar as solar

result = solar.klucher_sky_diffuse(30, 180, 40, 170, ghi=600, dhi=100)
print(result)
```

Output:

```text
118.39739190636963
```

**Method:** Uses the Klucher sky-light model.

### `king_sky_diffuse`

**In plain words:** Estimates scattered sky light on a sloped panel with a correction based on Sun height. Use it as the King alternative to a uniformly bright sky.

**Call:** `def king_sky_diffuse(surface_tilt: float, solar_zenith: float, ghi: float, dhi: float) -> float: ...`

**32-bit form:** `king_sky_diffuse_f32` takes the same arguments. It gives a 32-bit result as a Python `float`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `surface_tilt` | `float` | degrees | surface slope | [0, 180] |
| `solar_zenith` | `float` | degrees from vertical | Sun position | [0, 180] |
| `ghi` | `float` | W/m² | all sunlight on a horizontal surface | at least 0 |
| `dhi` | `float` | W/m² | scattered sunlight on a horizontal surface | at least 0 |

**Result:** `float`. Sky diffuse irradiance on the panel, in the input irradiance unit.
**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is NaN, infinite or outside its limits. Read `error.name` to find the input, then correct it.
- `NoValueError` (also an `ArithmeticError`): the inputs are valid, but the result is not a finite number. Change the inputs. Detail: An input breaks its stated rule, or a calculated result is not finite.

**Example:**

```python
import pyrmathsolar as solar

result = solar.king_sky_diffuse(surface_tilt=30, solar_zenith=40, ghi=600, dhi=100)
print(result)
```

Output:

```text
110.98591688967603
```

**Method:** Uses the King sky-light model.

### `ashrae_iam`

**In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the ASHRAE model to adjust direct light for this loss.

**Call:** `def ashrae_iam(aoi: float, b0: float) -> float: ...`

**32-bit form:** `ashrae_iam_f32` takes the same arguments. It gives a 32-bit result as a Python `float`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `aoi` | `float` | degrees from the surface normal | light entry angle | [0, 180] |
| `b0` | `float` | dimensionless | angle-loss coefficient | at least 0 |

**Result:** `float`. IAM, dimensionless; zero at AOI at least 90 degrees.
**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is NaN, infinite or outside its limits. Read `error.name` to find the input, then correct it.
- `NoValueError` (also an `ArithmeticError`): the inputs are valid, but the result is not a finite number. Change the inputs. Detail: An input breaks its stated rule, or a calculated result is not finite.

**Example:**

```python
import pyrmathsolar as solar

result = solar.ashrae_iam(aoi=50, b0=0.05)
print(result)
```

Output:

```text
0.9722138086569794
```

**Method:** Uses the ASHRAE light-entry fit based on the incidence angle cosine.

### `martin_ruiz_iam`

**In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the Martin and Ruiz model to adjust direct light for this loss.

**Call:** `def martin_ruiz_iam(aoi: float, a_r: float) -> float: ...`

**32-bit form:** `martin_ruiz_iam_f32` takes the same arguments. It gives a 32-bit result as a Python `float`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `aoi` | `float` | degrees from the surface normal | light entry angle | [0, 180] |
| `a_r` | `float` | dimensionless | angle-loss coefficient | greater than 0 |

**Result:** `float`. IAM, dimensionless; zero at AOI at least 90 degrees.
**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is NaN, infinite or outside its limits. Read `error.name` to find the input, then correct it.
- `NoValueError` (also an `ArithmeticError`): the inputs are valid, but the result is not a finite number. Change the inputs. Detail: An input breaks its stated rule, or a calculated result is not finite.

**Example:**

```python
import pyrmathsolar as solar

result = solar.martin_ruiz_iam(aoi=50, a_r=0.16)
print(result)
```

Output:

```text
0.9839000766691123
```

**Method:** Uses the Martin and Ruiz angle-loss model.

### `physical_iam`

**In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the physical glass model to adjust direct light for this loss.

**Call:** `def physical_iam(aoi: float, n: float, extinction: float, thickness: float) -> float: ...`

**32-bit form:** `physical_iam_f32` takes the same arguments. It gives a 32-bit result as a Python `float`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `aoi` | `float` | degrees from the surface normal | light entry angle | [0, 180] |
| `n` | `float` | dimensionless | glass refractive index | at least 1 |
| `extinction` | `float` | 1/m | glass light absorption rate | at least 0 |
| `thickness` | `float` | m | glass thickness | at least 0 |

**Result:** `float`. IAM, dimensionless; zero at AOI at least 90 degrees.
**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is NaN, infinite or outside its limits. Read `error.name` to find the input, then correct it.
- `NoValueError` (also an `ArithmeticError`): the inputs are valid, but the result is not a finite number. Change the inputs. Detail: An input breaks its stated rule, or a calculated result is not finite.

**Example:**

```python
import pyrmathsolar as solar

result = solar.physical_iam(aoi=50, n=1.5, extinction=4.0, thickness=0.002)
print(result)
```

Output:

```text
0.9803210340454365
```

**Method:** Combines Fresnel reflection at glass surfaces with Beer–Lambert absorption within the glass.

### `schlick_iam`

**In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the Schlick model to adjust direct light for this loss.

**Call:** `def schlick_iam(aoi: float) -> float: ...`

**32-bit form:** `schlick_iam_f32` takes the same arguments. It gives a 32-bit result as a Python `float`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `aoi` | `float` | degrees from the surface normal | light entry angle | [0, 180] |

**Result:** `float`. IAM, dimensionless; zero at AOI at least 90 degrees.
**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is NaN, infinite or outside its limits. Read `error.name` to find the input, then correct it.
- `NoValueError` (also an `ArithmeticError`): the inputs are valid, but the result is not a finite number. Change the inputs. Detail: An input breaks its stated rule, or a calculated result is not finite.

**Example:**

```python
import pyrmathsolar as solar

result = solar.schlick_iam(aoi=50)
print(result)
```

Output:

```text
0.9941838905274111
```

**Method:** Uses the Schlick angle-loss model.

### `sapm_iam`

**In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the Sandia polynomial model to adjust direct light for this loss.

**Call:** `def sapm_iam(aoi: float, b: list[float]) -> float: ...`

**32-bit form:** `sapm_iam_f32` takes the same arguments. It gives a 32-bit result as a Python `float`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `aoi` | `float` | degrees from the surface normal | light entry angle | [0, 180] |
| `b` | `list[float]` | none | six coefficients, all finite | coefficient i has units degrees raised to -i |

**Result:** `float`. IAM, dimensionless; zero at AOI at least 90 degrees.
**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is NaN, infinite or outside its limits. Read `error.name` to find the input, then correct it.
- `NoValueError` (also an `ArithmeticError`): the inputs are valid, but the result is not a finite number. Change the inputs. Detail: An input breaks its stated rule, or a calculated result is not finite.
- `TypeError`: the list holds a value that is not a number.

**Example:**

```python
import pyrmathsolar as solar

result = solar.sapm_iam(50, [1.0, -0.002, 0.0003, -0.00001, 2e-7, -1e-9])
print(result)
```

Output:

```text
1.3374999999999997
```

**Method:** Evaluates the six supplied Sandia coefficients as a polynomial in the incidence angle.

### `table_iam`

**In plain words:** Finds an angle loss factor from your own measurements. Use it when you have a table for the panel instead of model coefficients.

**Call:** `def table_iam(aoi: float, angles: list[float], values: list[float]) -> float: ...`

**32-bit form:** `table_iam_f32` takes the same arguments. It gives a 32-bit result as a Python `float`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `aoi` | `float` | degrees from the surface normal | light entry angle | [0, 180] |
| `angles` | `list[float]` | degrees | at least two strictly increasing table angles in [0, 90] | any finite value |
| `values` | `list[float]` | dimensionless | one finite nonnegative loss factor per angle | any finite value |

**Result:** `float`. IAM, dimensionless; uses the first or last value outside the table angle span, including beyond 90 degrees.
**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is NaN, infinite or outside its limits. Read `error.name` to find the input, then correct it.
- `NoValueError` (also an `ArithmeticError`): the inputs are valid, but the result is not a finite number. Change the inputs. Detail: An input breaks its stated rule, or a calculated result is not finite.
- `TypeError`: the list holds a value that is not a number.

**Example:**

```python
import pyrmathsolar as solar

result = solar.table_iam(50, [0, 30, 60, 90], [1.0, 0.99, 0.93, 0.0])
print(result)
```

Output:

```text
0.9500000000000001
```

**Method:** Uses straight-line interpolation between adjacent table points.

### `sandia_module_temperature`

**In plain words:** Estimates how hot the panel back will get in sunlight. Use it to account for sunlight heating and wind cooling.

**Call:** `def sandia_module_temperature(poa_global: float, temp_air: float, wind_speed: float, a: float, b: float) -> float: ...`

**32-bit form:** `sandia_module_temperature_f32` takes the same arguments. It gives a 32-bit result as a Python `float`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `poa_global` | `float` | W/m² | all sunlight on the panel | at least 0 |
| `temp_air` | `float` | °C | surrounding air temperature | any finite value |
| `wind_speed` | `float` | m/s | wind speed | at least 0 |
| `a` | `float` | none | logarithmic fit coefficient | any finite value; a + b × wind_speed is dimensionless |
| `b` | `float` | s/m | wind fit coefficient | any finite value |

**Result:** `float`. Temperature in °C.
**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is NaN, infinite or outside its limits. Read `error.name` to find the input, then correct it.
- `NoValueError` (also an `ArithmeticError`): the inputs are valid, but the result is not a finite number. Change the inputs. Detail: An input breaks its stated rule, or a calculated result is not finite.

**Example:**

```python
import pyrmathsolar as solar

result = solar.sandia_module_temperature(800, 20, 3, a=-3.5, b=-0.075)
print(result)
```

Output:

```text
39.29048034145349
```

**Method:** Uses the Sandia module model.

### `sandia_cell_temperature`

**In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating and wind cooling.

**Call:** `def sandia_cell_temperature(poa_global: float, temp_air: float, wind_speed: float, a: float, b: float, delta_t: float) -> float: ...`

**32-bit form:** `sandia_cell_temperature_f32` takes the same arguments. It gives a 32-bit result as a Python `float`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `poa_global` | `float` | W/m² | all sunlight on the panel | at least 0 |
| `temp_air` | `float` | °C | surrounding air temperature | any finite value |
| `wind_speed` | `float` | m/s | wind speed | at least 0 |
| `a` | `float` | none | logarithmic fit coefficient | any finite value; a + b × wind_speed is dimensionless |
| `b` | `float` | s/m | wind fit coefficient | any finite value |
| `delta_t` | `float` | °C | cell minus module temperature at 1000 W/m² | any finite value |

**Result:** `float`. Temperature in °C.
**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is NaN, infinite or outside its limits. Read `error.name` to find the input, then correct it.
- `NoValueError` (also an `ArithmeticError`): the inputs are valid, but the result is not a finite number. Change the inputs. Detail: An input breaks its stated rule, or a calculated result is not finite.

**Example:**

```python
import pyrmathsolar as solar

result = solar.sandia_cell_temperature(800, 20, 3, a=-3.5, b=-0.075, delta_t=3)
print(result)
```

Output:

```text
41.69048034145349
```

**Method:** Uses the Sandia module model with the cell temperature offset.

### `faiman_temperature`

**In plain words:** Estimates how hot the panel will get in sunlight. Use it to account for sunlight heating and wind cooling.

**Call:** `def faiman_temperature(poa_global: float, temp_air: float, wind_speed: float, u0: float, u1: float) -> float: ...`

**32-bit form:** `faiman_temperature_f32` takes the same arguments. It gives a 32-bit result as a Python `float`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `poa_global` | `float` | W/m² | all sunlight on the panel | at least 0 |
| `temp_air` | `float` | °C | surrounding air temperature | any finite value |
| `wind_speed` | `float` | m/s | wind speed | at least 0 |
| `u0` | `float` | W/(m²·K) | heat loss without wind | greater than 0 |
| `u1` | `float` | W/(m²·K) per m/s | added heat loss from wind | at least 0 |

**Result:** `float`. Temperature in °C.
**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is NaN, infinite or outside its limits. Read `error.name` to find the input, then correct it.
- `NoValueError` (also an `ArithmeticError`): the inputs are valid, but the result is not a finite number. Change the inputs. Detail: An input breaks its stated rule, or a calculated result is not finite.

**Example:**

```python
import pyrmathsolar as solar

result = solar.faiman_temperature(800, 20, 3, u0=25, u1=6.8)
print(result)
```

Output:

```text
37.62114537444934
```

**Method:** Uses the Faiman heat-loss model.

### `pvsyst_temperature`

**In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating and wind cooling.

**Call:** `def pvsyst_temperature(poa_global: float, temp_air: float, wind_speed: float, u_c: float, u_v: float, module_efficiency: float, alpha_absorption: float) -> float: ...`

**32-bit form:** `pvsyst_temperature_f32` takes the same arguments. It gives a 32-bit result as a Python `float`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `poa_global` | `float` | W/m² | all sunlight on the panel | at least 0 |
| `temp_air` | `float` | °C | surrounding air temperature | any finite value |
| `wind_speed` | `float` | m/s | wind speed | at least 0 |
| `u_c` | `float` | W/(m²·K) | heat loss without wind | greater than 0 |
| `u_v` | `float` | W/(m²·K) per m/s | added heat loss from wind | at least 0 |
| `module_efficiency` | `float` | dimensionless | fraction converted to electricity | [0, 1) |
| `alpha_absorption` | `float` | dimensionless | fraction of light absorbed | [0, 1] |

**Result:** `float`. Temperature in °C.
**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is NaN, infinite or outside its limits. Read `error.name` to find the input, then correct it.
- `NoValueError` (also an `ArithmeticError`): the inputs are valid, but the result is not a finite number. Change the inputs. Detail: An input breaks its stated rule, or a calculated result is not finite.

**Example:**

```python
import pyrmathsolar as solar

result = solar.pvsyst_temperature(
    800, 20, 3, u_c=29, u_v=0, module_efficiency=0.15, alpha_absorption=0.9
)
print(result)
```

Output:

```text
41.103448275862064
```

**Method:** Uses the PVsyst heat balance.

### `ross_temperature`

**In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating with a panel temperature rating.

**Call:** `def ross_temperature(poa_global: float, temp_air: float, noct: float) -> float: ...`

**32-bit form:** `ross_temperature_f32` takes the same arguments. It gives a 32-bit result as a Python `float`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `poa_global` | `float` | W/m² | all sunlight on the panel | at least 0 |
| `temp_air` | `float` | °C | surrounding air temperature | any finite value |
| `noct` | `float` | °C | nominal operating cell temperature | greater than 20, with a finite difference from 20 |

**Result:** `float`. Temperature in °C.
**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is NaN, infinite or outside its limits. Read `error.name` to find the input, then correct it.
- `NoValueError` (also an `ArithmeticError`): the inputs are valid, but the result is not a finite number. Change the inputs. Detail: An input breaks its stated rule, or a calculated result is not finite.

**Example:**

```python
import pyrmathsolar as solar

result = solar.ross_temperature(800, 20, noct=45)
print(result)
```

Output:

```text
45.0
```

**Method:** Uses the Ross NOCT model.

### `noct_simple_temperature`

**In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating with a panel temperature rating.

**Call:** `def noct_simple_temperature(poa_global: float, temp_air: float, noct: float, module_efficiency: float, transmittance_absorptance: float) -> float: ...`

**32-bit form:** `noct_simple_temperature_f32` takes the same arguments. It gives a 32-bit result as a Python `float`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `poa_global` | `float` | W/m² | all sunlight on the panel | at least 0 |
| `temp_air` | `float` | °C | surrounding air temperature | any finite value |
| `noct` | `float` | °C | nominal operating cell temperature | greater than 20, with a finite difference from 20 |
| `module_efficiency` | `float` | dimensionless | fraction converted to electricity | [0, 1) |
| `transmittance_absorptance` | `float` | dimensionless | combined glass transmission and cell absorption | [T::MIN_POSITIVE, 1] |

**Result:** `float`. Temperature in °C.
**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is NaN, infinite or outside its limits. Read `error.name` to find the input, then correct it.
- `NoValueError` (also an `ArithmeticError`): the inputs are valid, but the result is not a finite number. Change the inputs. Detail: An input breaks its stated rule, or a calculated result is not finite.

**Example:**

```python
import pyrmathsolar as solar

result = solar.noct_simple_temperature(
    800, 20, noct=45, module_efficiency=0.15, transmittance_absorptance=0.9
)
print(result)
```

Output:

```text
40.833333333333336
```

**Method:** Uses the simple NOCT heat balance.

### `generic_linear_temperature`

**In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating and wind cooling.

**Call:** `def generic_linear_temperature(poa_global: float, temp_air: float, wind_speed: float, u_const: float, du_wind: float, module_efficiency: float, absorptance: float) -> float: ...`

**32-bit form:** `generic_linear_temperature_f32` takes the same arguments. It gives a 32-bit result as a Python `float`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `poa_global` | `float` | W/m² | all sunlight on the panel | at least 0 |
| `temp_air` | `float` | °C | surrounding air temperature | any finite value |
| `wind_speed` | `float` | m/s | wind speed | at least 0 |
| `u_const` | `float` | W/(m²·K) | heat loss without wind | greater than 0 |
| `du_wind` | `float` | W/(m²·K) per m/s | added heat loss from wind | at least 0 |
| `module_efficiency` | `float` | dimensionless | fraction converted to electricity | [0, 1) |
| `absorptance` | `float` | dimensionless | fraction absorbed | [T::MIN_POSITIVE, 1] |

**Result:** `float`. Temperature in °C.
**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is NaN, infinite or outside its limits. Read `error.name` to find the input, then correct it.
- `NoValueError` (also an `ArithmeticError`): the inputs are valid, but the result is not a finite number. Change the inputs. Detail: An input breaks its stated rule, or a calculated result is not finite.

**Example:**

```python
import pyrmathsolar as solar

result = solar.generic_linear_temperature(
    800, 20, 3, u_const=25, du_wind=6.8, module_efficiency=0.15, absorptance=0.9
)
print(result)
```

Output:

```text
33.215859030837
```

**Method:** Uses the linear absorbed-power heat balance.

## Errors

`SolarError` is the base class of each failed calculation.

| Exception | Built-in base class | Meaning |
|---|---|---|
| `InvalidInputError` | `ValueError` | An argument is invalid. |
| `NoValueError` | `ArithmeticError` | No finite value exists. |
| `NullPointerError` | none | A required pointer was null. |
| `PanicError` | none | The calculation stopped with a panic. |
| `UnknownError` | none | The core returned an error that the package does not know. |
| `LibraryNotFoundError` | `OSError` | The package cannot load its library. |

An error has the attributes `status`, `kind`, `kind_name`, `position`, `name` and `reason`.
It also has `expected`, `found`, `index`, `expected_value` and `found_value`.
An attribute that does not apply is `None`.
A Python argument conversion can also raise `TypeError`, `ValueError` or `OverflowError`.

```python
import pyrmathsolar as solar

try:
    solar.haurwitz_ghi(200)
except solar.InvalidInputError as error:
    print(type(error).__name__, isinstance(error, ValueError))
    print(error.kind_name, error.name, error.position)
    print(error.reason)
    print(error.expected, error.found)
```

Output:

```text
InvalidInputError True
invalid_input zenith 0
must be finite and in its stated interval
None None
```

## Number types

- You can give a Python `int` or `float` as a number.
- A function without a suffix uses 64-bit floating point numbers (f64).
- A `_f32` function converts its inputs to 32-bit numbers (f32).
- It returns its f32 result as a Python `float`.
- These functions have no `_f32` form: `julian_day`, `unix_to_julian_day`,
  `solar_position`, `spa_geocentric`, `spa_topocentric` and `sun_rise_transit_set`.
- Seven functions with an exact result have a `_ratio` form and an `_i64` form: `faiman_temperature`,
  `pvsyst_temperature`, `ross_temperature`, `noct_simple_temperature`, `generic_linear_temperature`,
  `absolute_air_mass` and `unix_to_julian_day` (the `_ratio` and `_i64` functions use the C exports of the same names).
- `NAME_ratio` takes `int` and `fractions.Fraction` (each part in 64 bits) and returns a `Fraction`.
  `NAME_i64` takes `int` only and returns a `Fraction`. `bool` is refused with `TypeError`.
- A `float` among the arguments of `NAME_ratio` selects the plain function, with the same bits as before.
  An `int` that a float cannot hold (above 2^53) is then a `ValueError`.
- The `_f32` forms keep their names. The batch functions `faiman_temperature_batch`,
  `pvsyst_temperature_batch` and `ross_temperature_batch` have no ratio or integer form here: their
  outputs are lists, and the C binding has no entry point that converts a borrowed list without
  workspace that the library would allocate.
- `call_batch` and `call_batch_stats` have no ratio or integer form: they need nested borrowed buffers.
- `__version__` gives the version string.

```python
from fractions import Fraction

import pyrmathsolar as solar

print(solar.ross_temperature_i64(800, 25, 45))
print(solar.ross_temperature_ratio(Fraction(1600, 3), 25, 45))
print(solar.ross_temperature_ratio(800, 25, 45.0))
```

Output:

```text
50
125/3
50.0
```

### Uncertain numbers

For the plain and the uncertain call side by side, see the [guide on numbers with an uncertainty](https://github.com/ricemath/ricemath-solar/blob/main/docs/guide/numbers-with-an-uncertainty.md).

Plain calls do not change. A call with plain numbers gives the same result and the same type as before, and the package does not import an uncertainty package.

You can pass a caller-owned value that has `nominal` and `std_dev` attributes and supports `+`, `-` and `*` with floats. The same call with a plain number and with an uncertain number:

```python
import pyrmathsolar as solar


class Value:
    """A nominal value and an independent standard deviation."""

    def __init__(self, nominal, std_dev):
        self.nominal, self.std_dev = nominal, std_dev

    def __sub__(self, other):
        return Value(self.nominal - other, self.std_dev)

    def __rmul__(self, k):
        return Value(k * self.nominal, abs(k) * self.std_dev)

    def __radd__(self, other):
        return Value(other + self.nominal, self.std_dev)


plain = solar.faiman_temperature(800.0, 25.0, 2.0, 25.0, 6.0)
measured = solar.faiman_temperature(Value(800.0, 5.0), 25.0, 2.0, 25.0, 6.0)
print(f"plain:     {plain:.4f}")
print(f"uncertain: {measured.nominal:.4f} +/- {measured.std_dev:.4f}")
```

Output:

```text
plain:     46.6216
uncertain: 46.6216 +/- 0.1351
```

A result near a limit gives a `NearLimitWarning` that names the input. A function with several results returns a record with an `unavailable` mapping that gives the reason for each field with no value. An uncertain element in a list argument raises `TypeError`. The full rules are in [docs/python.md](https://github.com/ricemath/ricemath-solar/blob/main/docs/python.md).

## Accuracy

The Rust core does all solar calculations, and the Python results keep the bits of its results.
The core was compared with independent reference values.
Some reference values come from mpmath at 70 digits.
The validation report covers 25 root functions.
It has 2941 f64 rows (350 of them are error rows) and 1994 f32 rows (264 of them are error rows).
Struct fields count separately.
The `worst` value of the report is the largest error divided by `eps × scale`.
It is not in degrees, and it is not a universal relative-error bound.
Read the [validation report](https://github.com/ricemath/ricemath-solar/blob/main/docs/validation-report.json).

## Bulk calls

The [guide to bulk data](https://github.com/ricemath/ricemath-solar/blob/main/docs/guide/bulk-data.md) has examples for one column, a constant input, failed rows, chunks of a large file and threads, and a table of measured times.

Use one bulk call for a large table, not one call for each row.
`call_batch` takes any object with the buffer protocol and needs no other package.
`call_array` takes lists, NumPy arrays and pandas columns, and returns the arrays and the row status.
NumPy is an optional extra: without it, `call_array` raises an ImportError that names the extra.
`bulk_function_id` finds the id of a function from its name.
Each row has the bits of the plain call. A bad row gives NaN and a status that is not 0.

### Statistics in the same call

`call_array` and `call_batch` take optional keywords that make statistics of the results in the same
pass, in the library (never in a Python loop): `summary=True`, `limits=[...]`,
`histogram=(low, high, bins)`, `groups=` (a group number for each row) and, for `call_array`,
`values=False` (statistics only; no result array is made). `call_array` then returns
`(results, status, statistics)`; `call_batch` returns the statistics (with no such keyword, both
return what they returned before). The object has the fields `summary` (count, failed, mean,
std_dev, min, min_row, max, max_row), `limits`, `histogram` and `groups`, and the method `merge`
to join the objects of parts that ran in other threads.

To read a file in chunks, give `first_row=` (the number of the first row of the chunk in the whole
file) and `statistics=` (the object of the chunk before): the statistics continue, and `min_row`
and `max_row` are row numbers of the whole file.

The statistics describe the results of the formula, not the uncertainty of the inputs. A failed
row is counted and left out. A percentile from a histogram is a range between two bin edges. The
method and sources are those of `call_batch_stats` in the
[function reference](https://github.com/ricemath/ricemath-solar/blob/main/docs/pages/functions.md).
The [guide](https://github.com/ricemath/ricemath-solar/blob/main/docs/guide/bulk-data.md) has an example.

## Release notes

Newest first. The [full change log](https://github.com/ricemath/ricemath-solar/blob/main/CHANGELOG.md) has all releases.

### 0.1.2 (2026-12-14)

- The package gains more models. They split sunlight into direct and scattered parts, and they combine measured sunlight parts or calculate a missing part.
- More models estimate scattered light on sloped panels, light entry losses and cell temperature.
- More functions calculate sunrise and sunset, simple Sun directions, daily sunlight energy, tracker movement and shade between panel rows.

### 0.1.1 (2026-12-11)

- Install `pyrmathsolar` from PyPI to calculate Sun position, sunlight and panel temperature in Python.
- The Python interface provides the solar models with named inputs and errors. See the [Python guide](https://github.com/ricemath/ricemath-solar/blob/main/docs/python.md).

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-solar/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-solar/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-solar/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
