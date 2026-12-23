# ricemath-solar
**Languages:** [Rust](https://github.com/ricemath/ricemath-solar/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-solar/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-solar/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-solar/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-solar/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-solar/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-solar/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-solar/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-solar/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-solar/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-solar/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-solar/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-solar/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-solar/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-solar/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-solar/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-solar/blob/main/docs/pages/under-construction.md#vb)

## In plain words

This library helps you estimate sunlight on a <abbr title="A module is a solar panel made of cells that turn light into electricity.">solar panel</abbr>.
It also estimates how hot the panel will get.

## What you can do with it

- For example, compare a flat panel with one that slopes toward the south using [sunlight on a panel](#beam_component)
- Find where the Sun will be for a place and time with [solar_position](#solar_position)
- Find the hours with daylight with [sun_rise_transit_set](#sun_rise_transit_set)
- Estimate sunlight without clouds with [ineichen_perez](#ineichen_perez)
- Split measured sunlight into direct and scattered parts with [erbs](#erbs)
- Reduce shade between moving panel rows with [tracker_rotation](#tracker_rotation)
- Estimate panel heating and wind cooling with [faiman_temperature](#faiman_temperature)

## A short worked example

For a vertical panel, set the slope, or <abbr title="Tilt is the angle of a surface above a horizontal plane.">tilt</abbr>, to 90 degrees.
Use horizontal scattered sunlight power, or <abbr title="DHI is diffuse horizontal irradiance: scattered sunlight power on a horizontal surface.">DHI</abbr>, of 120 W/m².
Use total horizontal sunlight power, or <abbr title="GHI is global horizontal irradiance: all sunlight power on a horizontal surface.">GHI</abbr>, of 800 W/m².
Set the ground reflection fraction, or <abbr title="Albedo is the fraction of light that a surface reflects.">albedo</abbr>, to 0.25.

```rust
use ricemath_solar::{ground_diffuse, isotropic_sky_diffuse};

let sky = isotropic_sky_diffuse(90.0_f64, 120.0).unwrap(); // about 60 W/m²
let ground = ground_diffuse(90.0_f64, 800.0, 0.25).unwrap(); // about 100 W/m²
let scattered = sky + ground; // about 160 W/m²
```

This uniform-sky <abbr title="A model is a calculation that estimates a real process from given inputs.">model</abbr> gives about 160 W/m² of scattered <abbr title="Irradiance is sunlight power per square metre, measured in W/m².">irradiance</abbr> before light entry losses.
The sum excludes light that comes straight from the Sun, or the [<abbr title="The direct beam is sunlight that reaches a surface without being scattered.">direct beam</abbr>](#beam_component).

## Words to know

- [<abbr title="Irradiance is the power of sunlight on each square metre, in watts per square metre (W/m²).">Irradiance</abbr>](https://en.wikipedia.org/wiki/Irradiance) is the power of sunlight on each square metre, in watts per square metre (W/m²).
- [<abbr title="Irradiation is the energy received over a time, here in watt-hours per square metre (Wh/m²).">Irradiation</abbr>](https://en.wikipedia.org/wiki/Solar_irradiance) is the energy received over a time, here in watt-hours per square metre (Wh/m²).
- [<abbr title="A module is a solar panel made of cells that turn light into electricity.">A module</abbr>](https://en.wikipedia.org/wiki/Solar_panel) is a solar panel made of cells that turn light into electricity.
- [<abbr title="A model is a calculation that estimates a real process from given inputs.">A model</abbr>](https://en.wikipedia.org/wiki/Mathematical_model) is a calculation that estimates a real process from given inputs.
- [<abbr title="A coefficient is a number that adjusts a model to a panel or site.">A coefficient</abbr>](https://en.wikipedia.org/wiki/Coefficient) is a number that adjusts a model to a panel or site.
- [<abbr title="A logarithm reverses an exponential calculation, which describes repeated growth or decay.">A logarithm</abbr>](https://en.wikipedia.org/wiki/Logarithm) reverses an exponential calculation, which describes repeated growth or decay.
- [<abbr title="Zenith is the angle from straight up to the Sun.">Zenith</abbr>](https://en.wikipedia.org/wiki/Solar_zenith_angle) is the angle from straight up to the Sun.
- [<abbr title="Azimuth is direction around the horizon, measured eastward from north.">Azimuth</abbr>](https://en.wikipedia.org/wiki/Azimuth) is direction around the horizon, measured eastward from north.
- <abbr title="Tilt is the angle of a surface above a horizontal plane.">Tilt</abbr> is the angle of a surface above a horizontal plane.
- <abbr title="Elevation is height above sea level for a site, or angle above the horizon for the Sun.">Elevation</abbr> is height above sea level for a site, or angle above the horizon for the Sun.
- [<abbr title="A normal is a line at a right angle to a surface.">A normal</abbr>](https://en.wikipedia.org/wiki/Normal_(geometry)) is a line at a right angle to a surface.
- [<abbr title="Angle of incidence (AOI) is the angle between incoming light and the surface normal.">Angle of incidence (AOI)</abbr>](https://en.wikipedia.org/wiki/Angle_of_incidence_(optics)) is the angle between incoming light and the surface normal.
- [<abbr title="Plane of array (POA) means the plane of the solar panels.">Plane of array (POA)</abbr>](https://en.wikipedia.org/wiki/Solar_panel) means the plane of the solar panels.
- [<abbr title="Global horizontal irradiance (GHI) is all sunlight power on a horizontal surface.">Global horizontal irradiance (GHI)</abbr>](https://en.wikipedia.org/wiki/Solar_irradiance) is all sunlight power on a horizontal surface.
- [<abbr title="Direct normal irradiance (DNI) is sunlight power from the Sun on a surface that faces it.">Direct normal irradiance (DNI)</abbr>](https://en.wikipedia.org/wiki/Solar_irradiance) is sunlight power from the Sun on a surface that faces it.
- [<abbr title="Diffuse horizontal irradiance (DHI) is scattered sunlight power on a horizontal surface.">Diffuse horizontal irradiance (DHI)</abbr>](https://en.wikipedia.org/wiki/Diffuse_sky_radiation) is scattered sunlight power on a horizontal surface.
- [<abbr title="Extraterrestrial irradiance is sunlight power before it enters the air around Earth.">Extraterrestrial irradiance</abbr>](https://en.wikipedia.org/wiki/Solar_irradiance) is sunlight power before it enters the air around Earth.
- [<abbr title="Air mass compares the path of sunlight through air with a vertical path at sea level.">Air mass</abbr>](https://en.wikipedia.org/wiki/Air_mass_(solar_energy)) compares the path of sunlight through air with a vertical path at sea level.
- <abbr title="Linke turbidity is a number that describes how much the air weakens sunlight.">Linke turbidity</abbr> is a number that describes how much the air weakens sunlight.
- [<abbr title="Albedo is the fraction of light that a surface reflects.">Albedo</abbr>](https://en.wikipedia.org/wiki/Albedo) is the fraction of light that a surface reflects.
- [<abbr title="An incidence angle modifier (IAM) compares light entry at an angle with light entry straight on.">An incidence angle modifier (IAM)</abbr>](https://en.wikipedia.org/wiki/Angle_of_incidence_(optics)) compares light entry at an angle with light entry straight on.
- [<abbr title="Refraction is the bending of light as it passes through air or glass.">Refraction</abbr>](https://en.wikipedia.org/wiki/Refraction) is the bending of light as it passes through air or glass.
- [<abbr title="A refractive index describes how much a material bends light.">A refractive index</abbr>](https://en.wikipedia.org/wiki/Refractive_index) describes how much a material bends light.
- [<abbr title="Extinction describes how much light a material absorbs per metre of travel.">Extinction</abbr>](https://en.wikipedia.org/wiki/Attenuation) describes how much light a material absorbs per metre of travel.
- [<abbr title="Parallax is the change in apparent direction when the observer moves.">Parallax</abbr>](https://en.wikipedia.org/wiki/Parallax) is the change in apparent direction when the observer moves.
- [<abbr title="A Julian day (JD) is a continuous count of days, with the integer boundary at noon.">A Julian day (JD)</abbr>](https://en.wikipedia.org/wiki/Julian_day) is a continuous count of days, with the integer boundary at noon.
- [<abbr title="Universal Time (UT) follows Earth&#x27;s rotation; supply it for solar position calculations.">Universal Time (UT)</abbr>](https://en.wikipedia.org/wiki/Universal_Time) follows Earth's rotation; supply it for solar position calculations.
- [<abbr title="UTC is the civil time reference used by Unix time.">UTC</abbr>](https://en.wikipedia.org/wiki/Coordinated_Universal_Time) is the civil time reference used by Unix time.
- [<abbr title="Terrestrial Time (TT) is a uniform time reference used for Earth&#x27;s orbit.">Terrestrial Time (TT)</abbr>](https://en.wikipedia.org/wiki/Terrestrial_Time) is a uniform time reference used for Earth's orbit.
- [<abbr title="Delta-T is TT minus UT, in seconds.">Delta-T</abbr>](https://en.wikipedia.org/wiki/%CE%94T_(timekeeping)) is TT minus UT, in seconds.
- [<abbr title="An astronomical unit (AU) is a distance unit based on the distance from Earth to the Sun.">An astronomical unit (AU)</abbr>](https://en.wikipedia.org/wiki/Astronomical_unit) is a distance unit based on the distance from Earth to the Sun.
- [<abbr title="Geocentric means viewed from the centre of Earth.">Geocentric</abbr>](https://en.wikipedia.org/wiki/Astronomical_coordinate_systems) means viewed from the centre of Earth.
- <abbr title="Heliocentric means viewed from the centre of the Sun.">Heliocentric</abbr> means viewed from the centre of the Sun.
- [<abbr title="Topocentric means viewed from the observer&#x27;s site.">Topocentric</abbr>](https://en.wikipedia.org/wiki/Horizontal_coordinate_system) means viewed from the observer's site.
- [<abbr title="Right ascension and declination locate the Sun relative to Earth&#x27;s equator.">Right ascension and declination</abbr>](https://en.wikipedia.org/wiki/Equatorial_coordinate_system) locate the Sun relative to Earth's equator.
- [<abbr title="Nutation is a small wobble in the direction of Earth&#x27;s axis.">Nutation</abbr>](https://en.wikipedia.org/wiki/Astronomical_nutation) is a small wobble in the direction of Earth's axis.
- [<abbr title="Obliquity is the tilt of Earth&#x27;s equator relative to its orbit.">Obliquity</abbr>](https://en.wikipedia.org/wiki/Axial_tilt) is the tilt of Earth's equator relative to its orbit.
- [<abbr title="The ecliptic is the plane of Earth&#x27;s orbit.">The ecliptic</abbr>](https://en.wikipedia.org/wiki/Ecliptic) is the plane of Earth's orbit.
- [<abbr title="Sidereal time measures Earth&#x27;s turn relative to distant stars.">Sidereal time</abbr>](https://en.wikipedia.org/wiki/Sidereal_time) measures Earth's turn relative to distant stars.
- [<abbr title="The equation of time is the difference between apparent solar time and mean solar time.">The equation of time</abbr>](https://en.wikipedia.org/wiki/Equation_of_time) is the difference between apparent solar time and mean solar time.
- [<abbr title="Hour angle measures the Sun&#x27;s position before or after local solar noon.">Hour angle</abbr>](https://en.wikipedia.org/wiki/Hour_angle) measures the Sun's position before or after local solar noon.
- [<abbr title="Transit is the time when the Sun crosses the site&#x27;s north-south sky line.">Transit</abbr>](https://en.wikipedia.org/wiki/Culmination) is the time when the Sun crosses the site's north-south sky line.
- [<abbr title="A tracker turns panels around an axis to follow the Sun.">A tracker</abbr>](https://en.wikipedia.org/wiki/Solar_tracker) turns panels around an axis to follow the Sun.
- [<abbr title="Backtracking turns a tracker away from the Sun to reduce shade from nearby rows.">Backtracking</abbr>](https://en.wikipedia.org/wiki/Solar_tracker) turns a tracker away from the Sun to reduce shade from nearby rows.
- <abbr title="Ground coverage ratio (GCR) is row width divided by row spacing.">Ground coverage ratio (GCR)</abbr> is row width divided by row spacing.
- <abbr title="A profile angle is the Sun&#x27;s height in a vertical slice across a row.">A profile angle</abbr> is the Sun's height in a vertical slice across a row.
- <abbr title="A masking angle is the height of a nearby row above a point&#x27;s horizon.">A masking angle</abbr> is the height of a nearby row above a point's horizon.
- [<abbr title="A sky view factor is the fraction of sky contribution that reaches a surface.">A sky view factor</abbr>](https://en.wikipedia.org/wiki/View_factor) is the fraction of sky contribution that reaches a surface.
- <abbr title="Nominal operating cell temperature (NOCT) is a panel rating used by temperature models.">Nominal operating cell temperature (NOCT)</abbr> is a panel rating used by temperature models.
- [<abbr title="A dimensionless number has no physical unit.">A dimensionless number</abbr>](https://en.wikipedia.org/wiki/Dimensionless_quantity) has no physical unit.
- [<abbr title="A radian is an angle unit; one full turn is 2π radians or 360 degrees.">A radian</abbr>](https://en.wikipedia.org/wiki/Radian) is an angle unit; one full turn is 2π radians or 360 degrees.
- [<abbr title="A cosine is a number that describes the alignment of two directions.">A cosine</abbr>](https://en.wikipedia.org/wiki/Sine_and_cosine) is a number that describes the alignment of two directions.
- [<abbr title="A polynomial adds powers of an input, each multiplied by a coefficient.">A polynomial</abbr>](https://en.wikipedia.org/wiki/Polynomial) adds powers of an input, each multiplied by a coefficient.
- [<abbr title="A floating-point number stores an approximate number as `f32` or `f64`.">A floating-point number</abbr>](https://en.wikipedia.org/wiki/Floating-point_arithmetic) stores an approximate number as `f32` or `f64`.
- [<abbr title="Finite means neither infinite nor NaN, the marker for an undefined number.">Finite</abbr>](https://en.wikipedia.org/wiki/Floating-point_arithmetic) means neither infinite nor NaN, the marker for an undefined number.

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

## How the parts fit together

Use the groups in this order when you start with a date and weather data.
You can skip a group if you already have its results.

- **Time:** Use [julian_day](#julian_day) for a calendar date or [unix_to_julian_day](#unix_to_julian_day) for a computer time stamp. Use [delta_t](#delta_t) for the difference between the two time references required by the Sun position calculation.
- **Sun direction:** Pass the day count, time difference and site to [solar_position](#solar_position). Its zenith and azimuth feed the panel direction and sunlight calls. For several sites at one time, call [spa_geocentric](#spa_geocentric) once, then [spa_topocentric](#spa_topocentric) for each site. [analytic_sun_position](#analytic_sun_position) is a simpler alternative using declination and [hour_angle](#hour_angle). Use [sun_rise_transit_set](#sun_rise_transit_set) when you need daylight times instead.
- **Panel direction and shade:** Use a fixed tilt and direction, or call [tracker_ideal_rotation](#tracker_ideal_rotation), [tracker_rotation](#tracker_rotation) and [tracker_surface](#tracker_surface) for a moving panel. The resulting tilt and direction feed the sunlight calls. [profile_angle](#profile_angle), [masking_angle](#masking_angle), [row_shaded_fraction](#row_shaded_fraction) and [masked_sky_view_factor](#masked_sky_view_factor) describe row shade; apply these results explicitly in your own calculation.
- **Air and sunlight above the air:** Pass zenith to [relative_air_mass](#relative_air_mass), then use pressure with [absolute_air_mass](#absolute_air_mass). [extraterrestrial_irradiance](#extraterrestrial_irradiance) supplies the sunlight before it reaches the air. These values feed the clear-sky and some sky-light calculations.
- **Sunlight at the ground:** Use measurements when available. Otherwise, [haurwitz_ghi](#haurwitz_ghi) estimates only GHI; [ineichen_perez](#ineichen_perez) estimates GHI, DNI and DHI with more air inputs. If you have only GHI, [erbs](#erbs), [boland](#boland) or [orgill_hollands](#orgill_hollands) splits it into components. The [closure functions](#closure_dni) recover one component from the other two and zenith. Clear-sky estimates and measured cloudy weather are different inputs, not interchangeable observations.
- **Sunlight on the panel:** Feed DNI and the Sun and panel directions to [beam_component](#beam_component). Feed DHI and tilt to [isotropic_sky_diffuse](#isotropic_sky_diffuse), or use [hay_davies_sky_diffuse](#hay_davies_sky_diffuse) when you also have DNI, sunlight above the air and Sun direction. [reindl_sky_diffuse](#reindl_sky_diffuse), [klucher_sky_diffuse](#klucher_sky_diffuse) and [king_sky_diffuse](#king_sky_diffuse) are alternatives with their own inputs. Add the selected sky result, [ground_diffuse](#ground_diffuse) and beam result to get total POA irradiance.
- **Light entry:** Use [cos_angle_of_incidence](#cos_angle_of_incidence) to find the alignment of light and the panel. Convert its cosine result to an angle in degrees before an IAM call. Choose one of [ashrae_iam](#ashrae_iam), [martin_ruiz_iam](#martin_ruiz_iam), [physical_iam](#physical_iam), [schlick_iam](#schlick_iam), [sapm_iam](#sapm_iam) or [table_iam](#table_iam) according to the panel data available. An IAM is a multiplier for the light component at the specified angle, not a temperature or electricity prediction.
- **Temperature:** Pass total POA irradiance, air temperature, wind and fitted coefficients to a temperature model. [sandia_module_temperature](#sandia_module_temperature) estimates the panel back temperature. [sandia_cell_temperature](#sandia_cell_temperature) includes the cell offset itself; do not pass the module result as its air temperature. [faiman_temperature](#faiman_temperature), [pvsyst_temperature](#pvsyst_temperature), [ross_temperature](#ross_temperature), [noct_simple_temperature](#noct_simple_temperature) and [generic_linear_temperature](#generic_linear_temperature) are alternatives, not successive stages. The batch calls process several inputs with the same model.
- **Number operations:** The [Float operations](#number-operations-float) support both number types. Solar model calls take degrees; the raw sine and cosine operations take radians. Use [radians](#radians) and [degrees](#degrees) at that boundary.

![Time and site lead to Sun direction; weather and direction lead to panel sunlight; panel sunlight and weather lead to temperature.](../images/solar-call-map.svg)

*Call map: illustration, not to scale. Arrows show selected inputs; the bullets give alternatives and details.*

![A vertical panel receives scattered sky light from above and reflected ground light from below.](../images/solar-light-paths.svg)

*Light paths: illustration, not to scale. The worked example uses a uniform sky and a flat ground surface.*

## Who uses it

- Solar design engineers compare panel slopes and row spacing to reduce shade
- Building engineers estimate sunlight on roofs and walls when studying heat gain
- Energy analysts separate measured sunlight into parts before estimating light on a panel
- Software developers build tools that report Sun direction, daylight and panel temperature

## Main topics

These English Wikipedia articles are optional reading aids, not scientific citations for the models.

- **Time:** Turn a calendar date into a continuous count of days; read about the [Julian day](https://en.wikipedia.org/wiki/Julian_day).
- **Sun direction:** Locate the Sun for an observer; read about the [position of the Sun](https://en.wikipedia.org/wiki/Position_of_the_Sun).
- **Panel direction and shade:** Choose where panels face and how rows avoid shade; read about a [solar tracker](https://en.wikipedia.org/wiki/Solar_tracker).
- **Sunlight through air:** Estimate how the air weakens sunlight; read about [air mass in solar energy](https://en.wikipedia.org/wiki/Air_mass_(solar_energy)).
- **Sunlight components:** Separate direct and scattered light; read about [solar irradiance](https://en.wikipedia.org/wiki/Solar_irradiance).
- **Sunlight on a slope:** Account for the direction that light meets a surface; read about the [angle of incidence](https://en.wikipedia.org/wiki/Angle_of_incidence_(optics)).
- **Light entry:** Estimate how much light enters the panel cover; read about [refraction](https://en.wikipedia.org/wiki/Refraction).
- **Temperature:** Estimate heating by sunlight and cooling by wind; read about [heat transfer](https://en.wikipedia.org/wiki/Heat_transfer).
- **Number operations:** Work with approximate computer numbers; read about [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic).

## Dates and time

Module: `time`.

### julian_day

**In plain words:** Turns a calendar date into a continuous day count. Use it to supply a time to a Sun position calculation.

**Inputs:**

- `year`: year number; calendar year; integer [-2000, 6000].
- `month`: month number; January is 1; integer [1, 12].
- `day`: days; day of month with a fraction for time; [1, 32).

**Result:** Julian day in days. Year 0 means 1 BCE. Days after the end of a month roll into the next month.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses the Julian calendar before 1582-10-15 and the Gregorian calendar from that date.

### unix_to_julian_day

**In plain words:** Turns a computer time stamp into a continuous day count. Use it when your time is in seconds since 1970.

**Inputs:**

- `seconds`: seconds since 1970-01-01 00:00 UTC; any finite value; leap seconds are not counted.

**Result:** Julian day in days.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Converts Unix seconds to days and adds the epoch offset.

## Delta-T by year

Module: `delta_t`.

### delta_t

**In plain words:** Gives the difference between terrestrial time and universal time, in seconds, for a decimal year. Pass the result as `delta_t` to the Sun position functions.

**Inputs:**

- `year`: decimal year, for example 2024.5 for mid-year (year + (month - 0.5) / 12); finite; [-2000, 6000].

**Result:** seconds, TT minus UT. Values for years after the present are predictions, not measurements.

**It fails when:** `year` is not finite or is outside its range, or the result is not finite.

**Method:** Uses the polynomial expressions by year range of Espenak and Meeus (NASA eclipse site).

**Example:** `delta_t(2000.0)` returns 63.86.

## Sun position from Earth’s centre

Module: `spa_geocentric`.

### spa_geocentric

**In plain words:** Finds the Sun position as seen from the centre of Earth. Calculate it once when several sites need the position at the same time.

**Inputs:**

- `jd`: UT days; Julian day; [990557.5, 3912880.5].
- `delta_t`: seconds; TT minus UT; [-8000, 8000].

**Result:** `Geocentric`: heliocentric_longitude, heliocentric_latitude, nutation_longitude, nutation_obliquity, true_obliquity, apparent_longitude, apparent_sidereal_time, right_ascension and declination in degrees; radius_vector in AU; equation_of_time in minutes.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses the geocentric part of the Reda and Andreas solar position algorithm.

## Sun position at a site

Module: `spa_topocentric`.

### spa_topocentric

**In plain words:** Finds where the Sun appears in the sky at your site. Use it after you calculate the position from the centre of Earth.

**Inputs:**

- `geocentric`: `Geocentric`; right_ascension and apparent_sidereal_time: any finite degrees; declination: [-90, 90] degrees; radius_vector: greater than 0 AU; other fields are unused.
- `site`: `Site`, the observer location and air conditions:
  - `latitude`: degrees north; site latitude; [-90, 90].
  - `longitude`: degrees east; site longitude; [-180, 180].
  - `elevation`: m above sea level; site height; at least -6500000.
  - `pressure`: millibar (hPa); local air pressure; (0, 5000].
  - `temperature`: °C; local air temperature; [-273, 6000].
  - `atmospheric_refraction`: degrees; air bending at sunrise and sunset; [-5, 5].

**Result:** `Topocentric`: hour_angle, right_ascension, declination, elevation_uncorrected, elevation, zenith and azimuth in degrees; azimuth runs eastward from north.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Applies SPA parallax and air refraction corrections.

## Sun direction and daylight

Module: `position`.

### solar_position

**In plain words:** Finds where the Sun appears in the sky at a place and time. Use it to choose the direction of a panel.

**Inputs:**

- `jd`: UT days; Julian day; [990557.5, 3912880.5].
- `delta_t`: seconds; TT minus UT; [-8000, 8000].
- `site`: `Site`, the observer location and air conditions:
  - `latitude`: degrees north; site latitude; [-90, 90].
  - `longitude`: degrees east; site longitude; [-180, 180].
  - `elevation`: m above sea level; site height; at least -6500000.
  - `pressure`: millibar (hPa); local air pressure; (0, 5000].
  - `temperature`: °C; local air temperature; [-273, 6000].
  - `atmospheric_refraction`: degrees; air bending at sunrise and sunset; [-5, 5].

**Result:** `Topocentric`: hour_angle, right_ascension, declination, elevation_uncorrected, elevation, zenith and azimuth in degrees.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Runs both parts of the Reda and Andreas solar position algorithm.

### sun_rise_transit_set

**In plain words:** Estimates sunrise, local solar noon and sunset for one day. Use it to find the hours with daylight.

**Inputs:**

- `jd_0h_ut`: UT days; Julian day at midnight, ending in .5; [990557.5, 3912880.5], with both neighbouring days in that range.
- `delta_t`: seconds; TT minus UT; [-8000, 8000].
- `site`: `Site`, the observer location and air conditions:
  - `latitude`: degrees north; site latitude; [-90, 90].
  - `longitude`: degrees east; site longitude; [-180, 180].
  - `elevation`: m above sea level; site height; at least -6500000.
  - `pressure`: millibar (hPa); local air pressure; (0, 5000].
  - `temperature`: °C; local air temperature; [-273, 6000].
  - `atmospheric_refraction`: degrees; air bending at sunrise and sunset; [-5, 5].

**Result:** `SunTimes`: sunrise, transit and sunset as UT day fractions relative to the supplied midnight; corrections may move events outside [0, 1), and events can cross midnight.

**It fails when:** An input breaks its stated rule, a neighbouring day is outside the SPA range, no sunrise or sunset crossing exists (including polar day, polar night or tangency), or a result is not finite.

**Method:** Interpolates three SPA days and applies one event correction at a fixed -0.8333 degree horizon.

### hour_angle

**In plain words:** Tells you how far the Sun is from local solar noon. Use it before a simple Sun direction calculation.

**Inputs:**

- `hours_ut`: UT hours since midnight; [0, 24].
- `longitude`: degrees east; site longitude; [-180, 180].
- `equation_of_time`: minutes; apparent minus mean solar time; [-30, 30].

**Result:** Hour angle in degrees, [-180, 180).

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Adjusts UT for longitude and the equation of time.

### analytic_sun_position

**In plain words:** Finds a simple Sun direction from its seasonal position and time of day. Use it when you do not need air bending or observer-distance corrections.

**Inputs:**

- `latitude`: degrees north; site latitude; [-90, 90].
- `declination`: degrees; Sun angle north of the equator; [-24, 24].
- `hour_angle`: degrees; Sun angle relative to local noon; [-180, 180].

**Result:** Pair (zenith, azimuth) in degrees; azimuth [0, 360), using the SPA direction convention at straight up or straight down.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Rotates equatorial coordinates into the local sky.

### sunset_hour_angle

**In plain words:** Finds how far after solar noon sunset occurs. Use it to estimate day length without air bending.

**Inputs:**

- `latitude`: degrees north; site latitude; [-90, 90].
- `declination`: degrees; Sun angle north of the equator; [-24, 24].

**Result:** Sunset hour angle in degrees; 180 for polar day and 0 for polar night.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses the geometric horizon with polar limits.

### daily_extraterrestrial_horizontal

**In plain words:** Estimates the sunlight energy for a whole day before air weakens it. Use it as a reference for daily sunlight on level ground.

**Inputs:**

- `latitude`: degrees north; site latitude; [-90, 90].
- `declination`: degrees; Sun angle north of the equator; [-24, 24].
- `dni_extra`: W/m²; sunlight outside the atmosphere, held constant for the day; at least 0.

**Result:** Daily horizontal irradiation in Wh/m².

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Integrates geometric sunlight from sunrise to sunset.

## Panel direction, air and row shade

Module: `geometry`.

### cos_angle_of_incidence

**In plain words:** Tells you how directly sunlight strikes a surface. Use it to compare panel directions.

**Inputs:**

- `surface_tilt`: degrees; surface slope; [0, 180].
- `surface_azimuth`: degrees eastward from north; surface direction; [-360, 360].
- `solar_zenith`: degrees from vertical; Sun position; [0, 180].
- `solar_azimuth`: degrees eastward from north; Sun direction; [-360, 360].

**Result:** Dimensionless cosine in [-1, 1]; negative means the Sun is behind the surface.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Takes the dot product of the Sun direction and the surface normal.

### relative_air_mass

**In plain words:** Estimates how much air sunlight passes through. Use it to estimate how strongly the air weakens sunlight.

**Inputs:**

- `zenith`: degrees from vertical; Sun position; [0, 180].

**Result:** Relative air mass, dimensionless.

**It fails when:** Zenith is not finite or outside [0, 180], or the Sun is below the horizon (zenith greater than 90 degrees).

**Method:** Uses the Kasten and Young model.

### absolute_air_mass

**In plain words:** Adjusts the sunlight path through air for local pressure. Use it at a site above or below sea level.

**Inputs:**

- `relative_air_mass`: dimensionless; uncorrected air mass; greater than 0.
- `pressure`: Pa; local air pressure; greater than 0.

**Result:** Pressure-corrected air mass, dimensionless.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Scales relative air mass by pressure relative to 101325 Pa.

### extraterrestrial_irradiance

**In plain words:** Estimates sunlight power outside the air around Earth for a day of the year. Use it as the starting light level for a sunlight model.

**Inputs:**

- `day_of_year`: days; January 1 at midnight is 1; [1, 367).
- `solar_constant`: W/m²; reference sunlight power; greater than 0.

**Result:** Direct normal irradiance in W/m².

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses the Spencer seasonal series.

### tracker_ideal_rotation

**In plain words:** Finds the turn that points a panel toward the Sun around one axis. Use it before you apply movement limits or row shade control.

**Inputs:**

- `solar_zenith`: degrees from vertical; Sun position; [0, 180].
- `solar_azimuth`: degrees eastward from north; Sun direction; [-360, 360].
- `axis_tilt`: degrees; axis slope above horizontal; [0, 90).
- `axis_azimuth`: degrees eastward from north; direction in which axis rises; [-360, 360].

**Result:** Rotation in degrees; positive is clockwise when looking along the axis azimuth.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Projects the Sun direction into the tracker frame.

### tracker_rotation

**In plain words:** Finds a panel turn within its movement limits. You can also reduce shade between rows.

**Inputs:**

- `solar_zenith`: degrees from vertical; Sun position; [0, 180].
- `solar_azimuth`: degrees eastward from north; Sun direction; [-360, 360].
- `axis_tilt`: degrees; axis slope above horizontal; [0, 90).
- `axis_azimuth`: degrees eastward from north; direction in which axis rises; [-360, 360].
- `max_angle`: degrees; maximum movement each way; (0, 90].
- `gcr`: dimensionless; row width divided by row spacing; (0, 1].
- `backtrack`: boolean, no unit; true enables row shade control, false disables it.

**Result:** Rotation in degrees, within ±max_angle.

**It fails when:** An input breaks its stated rule, solar_zenith is at least 90 degrees, or a result is not finite.

**Method:** Applies optional backtracking to the ideal turn, then limits the movement.

### tracker_surface

**In plain words:** Tells you the slope and direction of a panel after a tracker turns it. Use these angles to calculate light on the panel.

**Inputs:**

- `rotation`: degrees; tracker turn; [-180, 180].
- `axis_tilt`: degrees; axis slope above horizontal; [0, 90).
- `axis_azimuth`: degrees eastward from north; direction in which axis rises; [-360, 360].

**Result:** Pair (tilt, azimuth) in degrees; azimuth [0, 360).

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Rotates the panel normal around the tracker axis.

### profile_angle

**In plain words:** Finds the Sun height in a vertical slice across a panel row. Use it to calculate shade from the row in front.

**Inputs:**

- `solar_zenith`: degrees from vertical; Sun position; [0, 180].
- `solar_azimuth`: degrees eastward from north; Sun direction; [-360, 360].
- `surface_azimuth`: degrees eastward from north; surface direction; [-360, 360].

**Result:** Profile angle in degrees.

**It fails when:** An input breaks its stated rule, zenith is greater than 90 degrees, or a result is not finite.

**Method:** Projects the Sun direction onto the vertical plane across the row.

### masking_angle

**In plain words:** Finds how high the next row blocks the sky from a point on a panel. Use it to estimate lost sky light.

**Inputs:**

- `surface_tilt`: degrees; row slope; [0, 90].
- `gcr`: dimensionless; row width divided by row spacing; (0, 1].
- `slant_height`: dimensionless; point height along the panel, 0 at bottom and 1 at top; [0, 1].

**Result:** Masking angle in degrees.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses the line from the panel point to the neighbouring row edge.

### row_shaded_fraction

**In plain words:** Estimates what part of a panel row is shaded by the row in front. Use it for long rows on flat ground.

**Inputs:**

- `profile_angle`: degrees; Sun height in the row slice; [0, 180].
- `surface_tilt`: degrees; row slope; [0, 90].
- `gcr`: dimensionless; row width divided by row spacing; (0, 1].

**Result:** Shaded fraction, dimensionless, [0, 1].

**It fails when:** An input breaks its stated rule, profile_angle plus surface_tilt is zero or at least 180 degrees, or no front-side light exists.

**Method:** Intersects the Sun ray with the next row in a vertical slice.

### masked_sky_view_factor

**In plain words:** Estimates how much sky light remains after another row blocks part of the view. Use it to reduce sky light on a fixed row.

**Inputs:**

- `surface_tilt`: degrees; row slope; [0, 90].
- `masking_angle`: degrees; obstruction height; [0, 90].

**Result:** Sky view factor, dimensionless.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses the cosine half-angle form for the visible sky.

## Sunlight under a clear sky

Module: `clearsky`.

### haurwitz_ghi

**In plain words:** Estimates sunlight on level ground when the sky is clear. Use it when only the Sun height is available.

**Inputs:**

- `zenith`: degrees from vertical; Sun position; [0, 180].

**Result:** GHI in W/m²; zero at zenith at least 90 degrees.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses the Haurwitz clear-sky model.

### ineichen_perez

**In plain words:** Estimates direct and scattered sunlight under a clear sky. Use it when you know the site height and air clarity.

**Inputs:**

- `zenith`: degrees from vertical; Sun position; [0, 180].
- `air_mass`: dimensionless; pressure-corrected air mass; greater than 0.
- `linke_turbidity`: dimensionless; air weakening factor; at least 1.
- `altitude`: m above sea level; site height; [-1000, 10000].
- `dni_extra`: W/m²; direct sunlight outside the atmosphere; greater than 0.

**Result:** `Components` with ghi, dni and dhi in W/m²; all zero at zenith at least 90 degrees.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses Ineichen and Perez without the Perez enhancement factor.

## Split and combine sunlight

Module: `decomposition`.

### clearness_index

**In plain words:** Compares sunlight on level ground with sunlight before it enters the air. Use it to estimate the share of scattered light.

**Inputs:**

- `ghi`: W/m²; all sunlight on a horizontal surface; at least 0.
- `zenith`: degrees from vertical; Sun position; [0, 180].
- `dni_extra`: W/m²; direct sunlight outside the atmosphere; greater than 0.

**Result:** Clearness index, dimensionless, capped at 1.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses a zenith cosine floor of 0.065 and caps the ratio.

### erbs_diffuse_fraction

**In plain words:** Estimates the share of sunlight that comes from the sky rather than straight from the Sun. Use it with an existing clearness index and the Erbs model.

**Inputs:**

- `clearness_index`: dimensionless; sunlight fraction relative to outside the atmosphere; [0, 1].

**Result:** Diffuse fraction, dimensionless.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses the Erbs diffuse-fraction fit.

### erbs

**In plain words:** Splits measured sunlight on level ground into direct and scattered parts. Use it when you have total sunlight but need both parts with the Erbs model.

**Inputs:**

- `ghi`: W/m²; all sunlight on a horizontal surface; at least 0.
- `zenith`: degrees from vertical; Sun position; [0, 180].
- `dni_extra`: W/m²; direct sunlight outside the atmosphere; greater than 0.

**Result:** `Components` with ghi, dni and dhi in the input irradiance unit; at zenith at least 87 degrees dni is zero and dhi equals ghi.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Applies the Erbs diffuse fraction and the 87-degree direct-light cutoff.

### boland_diffuse_fraction

**In plain words:** Estimates the share of sunlight that comes from the sky rather than straight from the Sun. Use it with an existing clearness index and the Boland model.

**Inputs:**

- `clearness_index`: dimensionless; sunlight fraction relative to outside the atmosphere; [0, 1].
- `a`: dimensionless; model fit coefficient; any finite value.
- `b`: dimensionless; model fit coefficient; any finite value.

**Result:** Diffuse fraction, dimensionless.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses the Boland diffuse-fraction fit.

### boland

**In plain words:** Splits measured sunlight on level ground into direct and scattered parts. Use it when you have total sunlight but need both parts with the Boland model.

**Inputs:**

- `ghi`: W/m²; all sunlight on a horizontal surface; at least 0.
- `zenith`: degrees from vertical; Sun position; [0, 180].
- `dni_extra`: W/m²; direct sunlight outside the atmosphere; greater than 0.
- `a`: dimensionless; model fit coefficient; any finite value.
- `b`: dimensionless; model fit coefficient; any finite value.

**Result:** `Components` with ghi, dni and dhi in the input irradiance unit; at zenith at least 87 degrees dni is zero and dhi equals ghi.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Applies the Boland diffuse fraction and the 87-degree direct-light cutoff.

### orgill_hollands_diffuse_fraction

**In plain words:** Estimates the share of sunlight that comes from the sky rather than straight from the Sun. Use it with an existing clearness index and the Orgill and Hollands model.

**Inputs:**

- `clearness_index`: dimensionless; sunlight fraction relative to outside the atmosphere; [0, 1].

**Result:** Diffuse fraction, dimensionless.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses the Orgill and Hollands diffuse-fraction fit.

### orgill_hollands

**In plain words:** Splits measured sunlight on level ground into direct and scattered parts. Use it when you have total sunlight but need both parts with the Orgill and Hollands model.

**Inputs:**

- `ghi`: W/m²; all sunlight on a horizontal surface; at least 0.
- `zenith`: degrees from vertical; Sun position; [0, 180].
- `dni_extra`: W/m²; direct sunlight outside the atmosphere; greater than 0.

**Result:** `Components` with ghi, dni and dhi in the input irradiance unit; at zenith at least 87 degrees dni is zero and dhi equals ghi.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Applies the Orgill and Hollands diffuse fraction and the 87-degree direct-light cutoff.

### closure_dni

**In plain words:** Finds direct sunlight when total and scattered sunlight are known. Use it to fill a missing measurement.

**Inputs:**

- `ghi`: W/m²; all sunlight on a horizontal surface; at least 0.
- `dhi`: W/m²; scattered horizontal sunlight; [0, ghi].
- `zenith`: degrees from vertical; Sun position; [0, 180].

**Result:** DNI in the input irradiance unit.

**It fails when:** An input breaks its stated rule, zenith is at least 90 degrees, or the result is not finite.

**Method:** Solves the horizontal light balance for direct normal light.

### closure_ghi

**In plain words:** Finds total sunlight on level ground from direct and scattered light. Use it to combine the two measured parts.

**Inputs:**

- `dni`: W/m²; direct sunlight on a surface facing the Sun; at least 0.
- `dhi`: W/m²; scattered sunlight on a horizontal surface; at least 0.
- `zenith`: degrees from vertical; Sun position; [0, 180].

**Result:** GHI in the input irradiance unit.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Adds scattered light to the nonnegative horizontal projection of direct light.

### closure_dhi

**In plain words:** Finds scattered sunlight when total and direct sunlight are known. Use it to fill a missing measurement.

**Inputs:**

- `ghi`: W/m²; all sunlight on a horizontal surface; at least 0.
- `dni`: W/m²; direct sunlight on a surface facing the Sun; at least 0.
- `zenith`: degrees from vertical; Sun position; [0, 180].

**Result:** DHI in the input irradiance unit.

**It fails when:** An input breaks its stated rule, the calculated scattered light is negative, or the result is not finite.

**Method:** Subtracts the nonnegative horizontal projection of direct light from total light.

### clearsky_index

**In plain words:** Compares measured sunlight with a clear-sky estimate. Use it to see how much clouds reduce sunlight.

**Inputs:**

- `ghi`: W/m²; all sunlight on a horizontal surface; at least 0.
- `clearsky_ghi`: W/m²; modelled clear-sky horizontal sunlight; at least 0.
- `max_index`: dimensionless; upper limit for the returned ratio; greater than 0.

**Result:** Dimensionless ratio capped at max_index; zero if clearsky_ghi is zero.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Divides measured GHI by clear-sky GHI and caps the ratio.

## Sunlight on a sloped panel

Module: `transposition`.

### isotropic_sky_diffuse

**In plain words:** Estimates scattered sky light on a sloped panel. Use it when you assume the sky is equally bright in every direction.

**Inputs:**

- `surface_tilt`: degrees; surface slope; [0, 180].
- `dhi`: W/m²; scattered sunlight on a horizontal surface; at least 0.

**Result:** Sky diffuse irradiance on the panel, in the input irradiance unit.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses the visible-sky share of a uniformly bright sky.

### ground_diffuse

**In plain words:** Estimates light that reflects from the ground onto a panel. Add it to the direct and sky light on the panel.

**Inputs:**

- `surface_tilt`: degrees; surface slope; [0, 180].
- `ghi`: W/m²; all sunlight on a horizontal surface; at least 0.
- `albedo`: dimensionless; fraction reflected by the ground; [0, 1].

**Result:** Ground-reflected irradiance on the panel, in the input irradiance unit.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses ground reflection and the surface view of the ground.

### beam_component

**In plain words:** Finds direct sunlight power on a panel with a given slope and direction. Use it to account for light that strikes at an angle.

**Inputs:**

- `surface_tilt`: degrees; surface slope; [0, 180].
- `surface_azimuth`: degrees eastward from north; surface direction; [-360, 360].
- `solar_zenith`: degrees from vertical; Sun position; [0, 180].
- `solar_azimuth`: degrees eastward from north; Sun direction; [-360, 360].
- `dni`: W/m²; direct sunlight on a surface facing the Sun; at least 0.

**Result:** Beam irradiance on the panel, in the input irradiance unit; zero for light from behind.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Projects direct normal light onto the front of the panel.

### hay_davies_sky_diffuse

**In plain words:** Estimates scattered sky light on a sloped panel with extra brightness around the Sun. Use it as the Hay and Davies alternative to a uniformly bright sky.

**Inputs:**

- `surface_tilt`: degrees; surface slope; [0, 180].
- `surface_azimuth`: degrees eastward from north; surface direction; [-360, 360].
- `solar_zenith`: degrees from vertical; Sun position; [0, 180].
- `solar_azimuth`: degrees eastward from north; Sun direction; [-360, 360].
- `dni`: W/m²; direct sunlight on a surface facing the Sun; at least 0.
- `dhi`: W/m²; scattered sunlight on a horizontal surface; at least 0.
- `dni_extra`: W/m²; direct sunlight outside the atmosphere; greater than 0.

**Result:** Sky diffuse irradiance on the panel, in the input irradiance unit.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses the Hay and Davies sky-light model.

### reindl_sky_diffuse

**In plain words:** Estimates scattered sky light on a sloped panel with extra brightness near the Sun and horizon. Use it as the Reindl alternative to a uniformly bright sky.

**Inputs:**

- `surface_tilt`: degrees; surface slope; [0, 180].
- `surface_azimuth`: degrees eastward from north; surface direction; [-360, 360].
- `solar_zenith`: degrees from vertical; Sun position; [0, 180].
- `solar_azimuth`: degrees eastward from north; Sun direction; [-360, 360].
- `dni`: W/m²; direct sunlight on a surface facing the Sun; at least 0.
- `ghi`: W/m²; all sunlight on a horizontal surface; at least 0.
- `dhi`: W/m²; scattered sunlight on a horizontal surface; at least 0.
- `dni_extra`: W/m²; direct sunlight outside the atmosphere; greater than 0.

**Result:** Sky diffuse irradiance on the panel, in the input irradiance unit.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses the Reindl sky-light model.

### klucher_sky_diffuse

**In plain words:** Estimates scattered sky light on a sloped panel with uneven sky brightness. Use it as the Klucher alternative to a uniformly bright sky.

**Inputs:**

- `surface_tilt`: degrees; surface slope; [0, 180].
- `surface_azimuth`: degrees eastward from north; surface direction; [-360, 360].
- `solar_zenith`: degrees from vertical; Sun position; [0, 180].
- `solar_azimuth`: degrees eastward from north; Sun direction; [-360, 360].
- `ghi`: W/m²; all sunlight on a horizontal surface; at least 0.
- `dhi`: W/m²; scattered sunlight on a horizontal surface; at least 0.

**Result:** Sky diffuse irradiance on the panel, in the input irradiance unit.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses the Klucher sky-light model.

### king_sky_diffuse

**In plain words:** Estimates scattered sky light on a sloped panel with a correction based on Sun height. Use it as the King alternative to a uniformly bright sky.

**Inputs:**

- `surface_tilt`: degrees; surface slope; [0, 180].
- `solar_zenith`: degrees from vertical; Sun position; [0, 180].
- `ghi`: W/m²; all sunlight on a horizontal surface; at least 0.
- `dhi`: W/m²; scattered sunlight on a horizontal surface; at least 0.

**Result:** Sky diffuse irradiance on the panel, in the input irradiance unit.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses the King sky-light model.

## Light entry losses

Module: `iam`.

### ashrae_iam

**In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the ASHRAE model to adjust direct light for this loss.

**Inputs:**

- `aoi`: degrees from the surface normal; light entry angle; [0, 180].
- `b0`: dimensionless; angle-loss coefficient; at least 0.

**Result:** IAM, dimensionless; zero at AOI at least 90 degrees.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses the ASHRAE light-entry fit based on the incidence angle cosine.

### martin_ruiz_iam

**In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the Martin and Ruiz model to adjust direct light for this loss.

**Inputs:**

- `aoi`: degrees from the surface normal; light entry angle; [0, 180].
- `a_r`: dimensionless; angle-loss coefficient; greater than 0.

**Result:** IAM, dimensionless; zero at AOI at least 90 degrees.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses the Martin and Ruiz angle-loss model.

### physical_iam

**In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the physical glass model to adjust direct light for this loss.

**Inputs:**

- `aoi`: degrees from the surface normal; light entry angle; [0, 180].
- `n`: dimensionless; glass refractive index; at least 1.
- `extinction`: 1/m; glass light absorption rate; at least 0.
- `thickness`: m; glass thickness; at least 0.

**Result:** IAM, dimensionless; zero at AOI at least 90 degrees.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Combines Fresnel reflection at glass surfaces with Beer–Lambert absorption within the glass.

### schlick_iam

**In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the Schlick model to adjust direct light for this loss.

**Inputs:**

- `aoi`: degrees from the surface normal; light entry angle; [0, 180].

**Result:** IAM, dimensionless; zero at AOI at least 90 degrees.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses the Schlick angle-loss model.

### sapm_iam

**In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the Sandia polynomial model to adjust direct light for this loss.

**Inputs:**

- `aoi`: degrees from the surface normal; light entry angle; [0, 180].
- `b`: six coefficients, all finite; coefficient i has units degrees raised to -i.

**Result:** IAM, dimensionless; zero at AOI at least 90 degrees.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Evaluates the six supplied Sandia coefficients as a polynomial in the incidence angle.

### table_iam

**In plain words:** Finds an angle loss factor from your own measurements. Use it when you have a table for the panel instead of model coefficients.

**Inputs:**

- `aoi`: degrees from the surface normal; light entry angle; [0, 180].
- `angles`: degrees; at least two strictly increasing table angles in [0, 90].
- `values`: dimensionless; one finite nonnegative loss factor per angle.

**Result:** IAM, dimensionless; uses the first or last value outside the table angle span, including beyond 90 degrees.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses straight-line interpolation between adjacent table points.

## Panel and cell temperature

Module: `cell_temperature`.

### sandia_module_temperature

**In plain words:** Estimates how hot the panel back will get in sunlight. Use it to account for sunlight heating and wind cooling.

**Inputs:**

- `poa_global`: W/m²; all sunlight on the panel; at least 0.
- `temp_air`: °C; surrounding air temperature; any finite value.
- `wind_speed`: m/s; wind speed; at least 0.
- `a`: logarithmic fit coefficient; any finite value; a + b × wind_speed is dimensionless.
- `b`: s/m; wind fit coefficient; any finite value.

**Result:** Temperature in °C.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses the Sandia module model.

### sandia_cell_temperature

**In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating and wind cooling.

**Inputs:**

- `poa_global`: W/m²; all sunlight on the panel; at least 0.
- `temp_air`: °C; surrounding air temperature; any finite value.
- `wind_speed`: m/s; wind speed; at least 0.
- `a`: logarithmic fit coefficient; any finite value; a + b × wind_speed is dimensionless.
- `b`: s/m; wind fit coefficient; any finite value.
- `delta_t`: °C; cell minus module temperature at 1000 W/m²; any finite value.

**Result:** Temperature in °C.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses the Sandia module model with the cell temperature offset.

### faiman_temperature

**In plain words:** Estimates how hot the panel will get in sunlight. Use it to account for sunlight heating and wind cooling.

**Inputs:**

- `poa_global`: W/m²; all sunlight on the panel; at least 0.
- `temp_air`: °C; surrounding air temperature; any finite value.
- `wind_speed`: m/s; wind speed; at least 0.
- `u0`: W/(m²·K); heat loss without wind; greater than 0.
- `u1`: W/(m²·K) per m/s; added heat loss from wind; at least 0.

**Result:** Temperature in °C.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses the Faiman heat-loss model.

### pvsyst_temperature

**In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating and wind cooling.

**Inputs:**

- `poa_global`: W/m²; all sunlight on the panel; at least 0.
- `temp_air`: °C; surrounding air temperature; any finite value.
- `wind_speed`: m/s; wind speed; at least 0.
- `u_c`: W/(m²·K); heat loss without wind; greater than 0.
- `u_v`: W/(m²·K) per m/s; added heat loss from wind; at least 0.
- `module_efficiency`: dimensionless; fraction converted to electricity; [0, 1).
- `alpha_absorption`: dimensionless; fraction of light absorbed; [0, 1].

**Result:** Temperature in °C.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses the PVsyst heat balance.

### ross_temperature

**In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating with a panel temperature rating.

**Inputs:**

- `poa_global`: W/m²; all sunlight on the panel; at least 0.
- `temp_air`: °C; surrounding air temperature; any finite value.
- `noct`: °C; nominal operating cell temperature; greater than 20, with a finite difference from 20.

**Result:** Temperature in °C.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses the Ross NOCT model.

### faiman_temperature_batch

**In plain words:** Estimates how hot the cells inside a panel will get in sunlight, for a list of inputs in one call. Use it to account for sunlight heating with a panel temperature rating.

**Inputs:**

- Lists of `poa_global`, `temp_air`, `wind_speed` with the same length, and the fixed values of `faiman_temperature`. The rules are those of the single call.

**Result:** A list of temperatures in °C, or the error of `faiman_temperature` for each entry. A list with a wrong length gives a length error and no result.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Runs `faiman_temperature` on each entry. The Rust library only.

### pvsyst_temperature_batch

**In plain words:** Estimates how hot the cells inside a panel will get in sunlight, for a list of inputs in one call. Use it to account for sunlight heating with a panel temperature rating.

**Inputs:**

- Lists of `poa_global`, `temp_air`, `wind_speed` with the same length, and the fixed values of `pvsyst_temperature`. The rules are those of the single call.

**Result:** A list of temperatures in °C, or the error of `pvsyst_temperature` for each entry. A list with a wrong length gives a length error and no result.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Runs `pvsyst_temperature` on each entry. The Rust library only.

### ross_temperature_batch

**In plain words:** Estimates how hot the cells inside a panel will get in sunlight, for a list of inputs in one call. Use it to account for sunlight heating with a panel temperature rating.

**Inputs:**

- Lists of `poa_global`, `temp_air` with the same length, and the fixed values of `ross_temperature`. The rules are those of the single call.

**Result:** A list of temperatures in °C, or the error of `ross_temperature` for each entry. A list with a wrong length gives a length error and no result.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Runs `ross_temperature` on each entry. The Rust library only.

### noct_simple_temperature

**In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating with a panel temperature rating.

**Inputs:**

- `poa_global`: W/m²; all sunlight on the panel; at least 0.
- `temp_air`: °C; surrounding air temperature; any finite value.
- `noct`: °C; nominal operating cell temperature; greater than 20, with a finite difference from 20.
- `module_efficiency`: dimensionless; fraction converted to electricity; [0, 1).
- `transmittance_absorptance`: dimensionless; combined glass transmission and cell absorption; [T::MIN_POSITIVE, 1].

**Result:** Temperature in °C.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses the simple NOCT heat balance.

### generic_linear_temperature

**In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating and wind cooling.

**Inputs:**

- `poa_global`: W/m²; all sunlight on the panel; at least 0.
- `temp_air`: °C; surrounding air temperature; any finite value.
- `wind_speed`: m/s; wind speed; at least 0.
- `u_const`: W/(m²·K); heat loss without wind; greater than 0.
- `du_wind`: W/(m²·K) per m/s; added heat loss from wind; at least 0.
- `module_efficiency`: dimensionless; fraction converted to electricity; [0, 1).
- `absorptance`: dimensionless; fraction absorbed; [T::MIN_POSITIVE, 1].

**Result:** Temperature in °C.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses the linear absorbed-power heat balance.

## Number operations (`Float`)

These methods support custom calculations with `f32` and `f64`.
They return values directly and do not return the model error type.
They accept NaN and infinity; the domain notes below describe useful real-number results.

### from_f64

**In plain words:** Converts a number to your selected precision. Use it to create a value in generic code.

**Inputs:** `v`: f64 number, no fixed unit; any floating-point value.

**Result:** Nearest value of the selected type; a large value can become infinity.

**It fails when:** Never returns an error.

**Method:** Rounds to nearest, with ties to even.

### to_f64

**In plain words:** Converts a number to double precision. Use it to pass a value to a calculation that requires f64.

**Inputs:** `self`: f32 or f64 number, no fixed unit; any floating-point value.

**Result:** Same value as f64; finite conversion is exact.

**It fails when:** Never returns an error.

**Method:** Widens f32 or keeps f64.

### abs

**In plain words:** Removes the sign of a number. Use it to compare the size of an error.

**Inputs:** `self`: number, any unit; any floating-point value.

**Result:** Magnitude in the input unit.

**It fails when:** NaN gives NaN.

**Method:** Uses the libm absolute-value operation.

### min

**In plain words:** Chooses the smaller of two numbers. Use it to apply an upper limit.

**Inputs:** `self`, `other`: numbers in the same unit; any floating-point values.

**Result:** Smaller value; other if self is NaN or values compare equal; a NaN other gives NaN.

**It fails when:** Never returns an error; NaN follows the stated selection rule.

**Method:** Compares the two values.

### max

**In plain words:** Chooses the larger of two numbers. Use it to apply a lower limit.

**Inputs:** `self`, `other`: numbers in the same unit; any floating-point values.

**Result:** Larger value; other if self is NaN or values compare equal; a NaN other gives NaN.

**It fails when:** Never returns an error; NaN follows the stated selection rule.

**Method:** Compares the two values.

### floor

**In plain words:** Rounds down to a whole number. Use it to find the start of a counted interval.

**Inputs:** `self`: number, no fixed unit; any floating-point value.

**Result:** Greatest integer value no greater than the input, in the same unit.

**It fails when:** NaN gives NaN; infinity stays infinite.

**Method:** Uses libm floor.

### sqrt

**In plain words:** Finds a number whose square is the input. Use it to recover a length from its squared value.

**Inputs:** `self`: number in a squared unit; at least 0 for a real result.

**Result:** Square root, in the square-root unit.

**It fails when:** A negative nonzero input or NaN gives NaN.

**Method:** Uses libm square root.

### powf

**In plain words:** Raises a number to a chosen power. Use it for a power-based model.

**Inputs:** `self`: base, unit chosen by the calculation; `e`: dimensionless exponent; any floating-point values, subject to the real-number power domain.

**Result:** Power result; units are the base unit raised to e.

**It fails when:** A negative base with a noninteger exponent gives NaN; zero with a negative exponent can give infinity; overflow can give infinity.

**Method:** Uses libm power.

### exp

**In plain words:** Finds the growth factor for a given amount of exponential growth. Use it for growth or decay models.

**Inputs:** `self`: dimensionless exponent; any floating-point value.

**Result:** Dimensionless exponential value.

**It fails when:** NaN gives NaN; overflow gives infinity.

**Method:** Uses libm exponential.

### exp_m1

**In plain words:** Finds a small exponential change without losing the small difference. Use it when a growth factor is close to one.

**Inputs:** `self`: dimensionless exponent; any floating-point value.

**Result:** Dimensionless exponential value minus one.

**It fails when:** NaN gives NaN; overflow gives infinity.

**Method:** Uses libm expm1.

### ln

**In plain words:** Finds the exponent that produces a positive number with natural exponential growth. Use it to reverse an exponential calculation.

**Inputs:** `self`: dimensionless number; greater than 0 for a finite result.

**Result:** Dimensionless natural logarithm.

**It fails when:** Negative input gives NaN; zero gives negative infinity; NaN gives NaN.

**Method:** Uses libm natural logarithm.

### ln_1p

**In plain words:** Finds the natural logarithm after adding one to a small change. Use it when that change is close to zero.

**Inputs:** `self`: dimensionless change; greater than -1 for a finite result.

**Result:** Dimensionless natural logarithm of one plus the input.

**It fails when:** Input below -1 gives NaN; -1 gives negative infinity; NaN gives NaN.

**Method:** Uses libm log1p.

### sin

**In plain words:** Finds the sine of an angle. Use it to calculate direction or slope from an angle in radians.

**Inputs:** `self`: angle in radians; any finite value.

**Result:** Dimensionless angle ratio.

**It fails when:** NaN or infinite input gives NaN; tangent grows very large near odd quarter turns.

**Method:** Uses libm sine.

### cos

**In plain words:** Finds the cosine of an angle. Use it to calculate direction or slope from an angle in radians.

**Inputs:** `self`: angle in radians; any finite value.

**Result:** Dimensionless angle ratio.

**It fails when:** NaN or infinite input gives NaN; tangent grows very large near odd quarter turns.

**Method:** Uses libm cosine.

### tan

**In plain words:** Finds the tangent of an angle. Use it to calculate direction or slope from an angle in radians.

**Inputs:** `self`: angle in radians; any finite value.

**Result:** Dimensionless angle ratio.

**It fails when:** NaN or infinite input gives NaN; tangent grows very large near odd quarter turns.

**Method:** Uses libm tangent.

### asin

**In plain words:** Finds an angle from its sine. Use it to turn a direction ratio into an angle.

**Inputs:** `self`: dimensionless ratio; [-1, 1].

**Result:** Angle in radians; [-π/2, π/2].

**It fails when:** NaN gives NaN. A value outside [-1, 1] gives NaN.

**Method:** Uses libm inverse sine.

### acos

**In plain words:** Finds an angle from its cosine. Use it to turn a direction ratio into an angle.

**Inputs:** `self`: dimensionless ratio; [-1, 1].

**Result:** Angle in radians; [0, π].

**It fails when:** NaN gives NaN. A value outside [-1, 1] gives NaN.

**Method:** Uses libm inverse cosine.

### atan

**In plain words:** Finds an angle from its tangent. Use it to turn a direction ratio into an angle.

**Inputs:** `self`: dimensionless ratio; any floating-point value.

**Result:** Angle in radians; [-π/2, π/2].

**It fails when:** NaN gives NaN. Infinite inputs give the corresponding ±π/2 limit.

**Method:** Uses libm inverse tangent.

### atan2

**In plain words:** Finds a direction from two coordinates. Use it when the direction can lie in any quarter of a circle.

**Inputs:** `self`: y coordinate; `x`: x coordinate; same unit, any floating-point values.

**Result:** Angle in radians in [-π, π], with signed-zero conventions.

**It fails when:** A NaN coordinate gives NaN.

**Method:** Uses libm two-argument inverse tangent.

### radians

**In plain words:** Changes an angle from degrees to radians. Use it before the Float angle operations.

**Inputs:** `self`: degrees; any floating-point value.

**Result:** Angle in radians.

**It fails when:** NaN gives NaN; infinite input stays infinite.

**Method:** Multiplies by the degrees-to-radians constant.

### degrees

**In plain words:** Changes an angle from radians to degrees. Use it to read a calculated angle in degrees.

**Inputs:** `self`: radians; any floating-point value.

**Result:** Angle in degrees.

**It fails when:** NaN gives NaN; overflow can give infinity.

**Method:** Multiplies by the radians-to-degrees constant.

### is_nan

**In plain words:** Checks whether a value marks an undefined number. Use it to detect a failed raw number operation.

**Inputs:** `self`: number, any unit; any floating-point value.

**Result:** Boolean: true for NaN.

**It fails when:** Never fails.

**Method:** Uses the floating-point NaN test.

### is_finite

**In plain words:** Checks whether a value is an ordinary bounded number. Use it before you accept a raw calculation result.

**Inputs:** `self`: number, any unit; any floating-point value.

**Result:** Boolean: false for NaN and infinity.

**It fails when:** Never fails.

**Method:** Uses the floating-point finiteness test.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-solar/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-solar/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
