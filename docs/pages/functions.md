# ricemath-solar
**Languages:** [Rust](https://github.com/ricemath/ricemath-solar/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-solar/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-solar/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-solar/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-solar/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-solar/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-solar/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-solar/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-solar/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-solar/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-solar/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-solar/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-solar/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-solar/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-solar/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-solar/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-solar/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-solar/blob/main/vb/README.md)

## In plain words

This library helps you estimate sunlight on a <abbr title="A solar panel contains cells that turn light into electricity">solar panel</abbr>.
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

- [<abbr title="Interpolation estimates a value between known data points.">Interpolation</abbr>](https://en.wikipedia.org/wiki/Interpolation): Interpolation estimates a value between known data points.
- [<abbr title="Linear interpolation joins two known values with a straight line.">Linear interpolation</abbr>](https://en.wikipedia.org/wiki/Linear_interpolation): Linear interpolation joins two known values with a straight line.
- [<abbr title="A dot product multiplies matching direction components and adds them to measure alignment.">Dot product</abbr>](https://en.wikipedia.org/wiki/Dot_product): A dot product multiplies matching direction components and adds them to measure alignment.
- [<abbr title="A projection is the part of a direction or light beam along a chosen direction or surface.">Projection</abbr>](https://en.wikipedia.org/wiki/Vector_projection): A projection is the part of a direction or light beam along a chosen direction or surface.
- [<abbr title="Isotropic means the same in every direction.">Isotropic</abbr>](https://en.wikipedia.org/wiki/Isotropy): Isotropic means the same in every direction.
- [<abbr title="Anisotropic means different in different directions.">Anisotropic</abbr>](https://en.wikipedia.org/wiki/Anisotropy): Anisotropic means different in different directions.
- [<abbr title="The Fresnel equations describe how much light reflects and passes through a boundary between materials.">Fresnel equations</abbr>](https://en.wikipedia.org/wiki/Fresnel_equations): The Fresnel equations describe how much light reflects and passes through a boundary between materials.
- [<abbr title="The Beer–Lambert law describes how light weakens as it travels through an absorbing material.">Beer–Lambert law</abbr>](https://en.wikipedia.org/wiki/Beer%E2%80%93Lambert_law): The Beer–Lambert law describes how light weakens as it travels through an absorbing material.
- [<abbr title="The Schlick approximation estimates how surface reflection changes with the angle of incoming light.">Schlick approximation</abbr>](https://en.wikipedia.org/wiki/Schlick%27s_approximation): The Schlick approximation estimates how surface reflection changes with the angle of incoming light.
- [<abbr title="A logistic function gives a smooth S-shaped change between limiting values.">Logistic function</abbr>](https://en.wikipedia.org/wiki/Logistic_function): A logistic function gives a smooth S-shaped change between limiting values.
- [<abbr title="A piecewise function uses different formulas for different input ranges.">Piecewise function</abbr>](https://en.wikipedia.org/wiki/Piecewise): A piecewise function uses different formulas for different input ranges.
- [<abbr title="Heat transfer is the movement of heat between a panel and its surroundings.">Heat transfer</abbr>](https://en.wikipedia.org/wiki/Heat_transfer): Heat transfer is the movement of heat between a panel and its surroundings.
- [<abbr title="An exponential function converts an amount of continuous growth or decay into a multiplier.">Exponential function</abbr>](https://en.wikipedia.org/wiki/Exponential_function): An exponential function converts an amount of continuous growth or decay into a multiplier.
- [<abbr title="A natural logarithm gives the continuous-growth exponent for a positive multiplier.">Natural logarithm</abbr>](https://en.wikipedia.org/wiki/Natural_logarithm): A natural logarithm gives the continuous-growth exponent for a positive multiplier.
- [<abbr title="Absolute value measures the distance of a number from zero.">Absolute value</abbr>](https://en.wikipedia.org/wiki/Absolute_value): Absolute value measures the distance of a number from zero.
- [<abbr title="The square root of a nonnegative number is the nonnegative number that gives it when squared.">Square root</abbr>](https://en.wikipedia.org/wiki/Square_root): The square root of a nonnegative number is the nonnegative number that gives it when squared.
- [<abbr title="Exponentiation raises a base number to a chosen power.">Exponentiation</abbr>](https://en.wikipedia.org/wiki/Exponentiation): Exponentiation raises a base number to a chosen power.
- [<abbr title="Sine gives the signed vertical coordinate of an angle on a unit circle.">Sine</abbr>](https://en.wikipedia.org/wiki/Sine_and_cosine): Sine gives the signed vertical coordinate of an angle on a unit circle.
- [<abbr title="Tangent is the ratio of the sine to the cosine of an angle.">Tangent</abbr>](https://en.wikipedia.org/wiki/Trigonometric_functions): Tangent is the ratio of the sine to the cosine of an angle.
- [<abbr title="An inverse trigonometric function finds a principal angle from a direction ratio.">Inverse trigonometric function</abbr>](https://en.wikipedia.org/wiki/Inverse_trigonometric_functions): An inverse trigonometric function finds a principal angle from a direction ratio.
- [<abbr title="A quadrant is one of the four regions formed by two perpendicular coordinate axes.">Quadrant</abbr>](https://en.wikipedia.org/wiki/Quadrant_(plane_geometry)): A quadrant is one of the four regions formed by two perpendicular coordinate axes.
- [<abbr title="Overflow occurs when a result is too large in magnitude for the number format.">Overflow</abbr>](https://en.wikipedia.org/wiki/Arithmetic_overflow): Overflow occurs when a result is too large in magnitude for the number format.
- [<abbr title="Underflow occurs when a result is too small in magnitude to keep full precision in the number format.">Underflow</abbr>](https://en.wikipedia.org/wiki/Arithmetic_underflow): Underflow occurs when a result is too small in magnitude to keep full precision in the number format.
- [<abbr title="NaN is a stored marker for an undefined numerical result.">NaN</abbr>](https://en.wikipedia.org/wiki/NaN): NaN is a stored marker for an undefined numerical result.
- [<abbr title="Infinity is a stored value beyond all finite numbers in its sign direction.">Infinity</abbr>](https://en.wikipedia.org/wiki/Floating-point_arithmetic): Infinity is a stored value beyond all finite numbers in its sign direction.
- [<abbr title="Signed zero is a stored zero that retains a positive or negative sign.">Signed zero</abbr>](https://en.wikipedia.org/wiki/Signed_zero): Signed zero is a stored zero that retains a positive or negative sign.
- [<abbr title="Rounding replaces a number with a nearby value that can be stored in the chosen format.">Rounding</abbr>](https://en.wikipedia.org/wiki/Rounding): Rounding replaces a number with a nearby value that can be stored in the chosen format.
- [<abbr title="Precision describes how many significant digits a number format can retain.">Precision</abbr>](https://en.wikipedia.org/wiki/Floating-point_arithmetic): Precision describes how many significant digits a number format can retain.
- [<abbr title="Unix time counts seconds from its reference instant without counting leap seconds.">Unix time</abbr>](https://en.wikipedia.org/wiki/Unix_time): Unix time counts seconds from its reference instant without counting leap seconds.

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

**Number types.** Each function `name` takes `f64`. The form `name_f32` takes `f32` and rounds one time. The form `name_u` takes measured numbers, each a value with its standard deviation. The form `name_ratio` takes integers and exact ratios. The ratio result is exact when the formula uses only `+ - * /` and whole powers. A 64-bit integer that `f64` cannot hold, above 2^53, is an error. Example of `name_f32`: `unix_to_julian_day_f32(946728000.0)` gives `2451545.0`. Example of `name_ratio`: `unix_to_julian_day_ratio(946_728_000)` gives the exact value `2451545`. Example of `name_u`: `faiman_temperature_u(Measured::new(800.0, 5.0)?, Measured::exact(25.0), Measured::exact(2.0), Measured::exact(25.0), Measured::exact(6.0))` gives 46.6216 +/- 0.1351. The list of every form, with its formula and reason, is in `docs/number-forms.tsv`.

## Dates and time

Module: `time`.

### julian_day

**In plain words:** Turns a calendar date into a continuous day count. Use it to supply a time to a Sun position calculation.

**More detail:** The [Julian day](https://en.wikipedia.org/wiki/Julian_day) puts dates on one continuous scale so time differences are simple subtractions. The calculation counts whole calendar days and keeps the time of day as a fraction. The calendar switches at the stated reform date, and the accepted day range deliberately allows dates to roll into the next month.

**How it fits:** Pass the result to [solar_position](#solar_position) or [spa_geocentric](#spa_geocentric). Use [unix_to_julian_day](#unix_to_julian_day) instead when your clock already supplies Unix seconds.

**Inputs:**

- `year`: year number; calendar year; integer [-2000, 6000].
- `month`: month number; January is 1; integer [1, 12].
- `day`: days; day of month with a fraction for time; [1, 32).

**Result:** Julian day in days. Year 0 means 1 BCE. Days after the end of a month roll into the next month.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses the Julian calendar before 1582-10-15 and the Gregorian calendar from that date.

**Sources:** Reda 2004 (not read); method: `docs/methods/time.md#julian_day`.

### unix_to_julian_day

**In plain words:** Turns a computer time stamp into a continuous day count. Use it when your time is in seconds since 1970.

**More detail:** The [Unix time](https://en.wikipedia.org/wiki/Unix_time) count is divided by the number of seconds in a day, then shifted to the Julian day origin. This changes the time scale representation without estimating Earth’s rotation. Leap seconds are absent from the input, and an accepted timestamp may still lie outside the Sun position functions’ time range.

**How it fits:** This is the timestamp alternative to [julian_day](#julian_day). Check the required UT time reference before passing its result to [solar_position](#solar_position).

**Inputs:**

- `seconds`: seconds since 1970-01-01 00:00 UTC; any finite value; leap seconds are not counted.

**Result:** Julian day in days.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Converts Unix seconds to days and adds the epoch offset.

**Sources:** definition; method: `docs/methods/time.md#unix_to_julian_day`.

## Delta-T by year

Module: `delta_t`.

### delta_t

**In plain words:** Gives the difference between terrestrial time and universal time, in seconds, for a decimal year. Pass the result as `delta_t` to the Sun position functions.

**More detail:** The result connects the time used for Earth’s rotation with the uniform time used for its orbit, called [Delta-T](https://en.wikipedia.org/wiki/%CE%94T_(timekeeping)). Separate polynomials describe different year ranges. Future values are predictions, so passing the input checks does not give an accuracy guarantee for a future date.

**How it fits:** Use this estimate as the time correction in [solar_position](#solar_position), [spa_geocentric](#spa_geocentric) or [sun_rise_transit_set](#sun_rise_transit_set).

**Inputs:**

- `year`: decimal year, for example 2024.5 for mid-year (year + (month - 0.5) / 12); finite; [-2000, 6000].

**Result:** seconds, TT minus UT. Values for years after the present are predictions, not measurements.

**It fails when:** `year` is not finite or is outside its range, or the result is not finite.

**Method:** Uses the polynomial expressions by year range of Espenak and Meeus (NASA eclipse site).

**Sources:** Espenak n.d. (read directly); method: `docs/methods/delta_t.md#delta_t`.

**Example:** `delta_t(2000.0)` returns 63.86.

## Sun position from Earth’s centre

Module: `spa_geocentric`.

### spa_geocentric

**In plain words:** Finds the Sun position as seen from the centre of Earth. Calculate it once when several sites need the position at the same time.

**More detail:** This calculation starts with Earth’s position around the Sun and expresses the Sun’s direction from Earth’s centre. It adds the small axis wobble, axis tilt and apparent-direction corrections before producing [equatorial coordinates](https://en.wikipedia.org/wiki/Equatorial_coordinate_system). The checked time range limits where you may call it; the code does not estimate uncertainty for each date.

**How it fits:** Reuse one result in [spa_topocentric](#spa_topocentric) for several sites at the same time. For one site, [solar_position](#solar_position) performs both stages.

**Inputs:**

- `jd`: UT days; Julian day; [990557.5, 3912880.5].
- `delta_t`: seconds; TT minus UT; [-8000, 8000].

**Result:** `Geocentric`: heliocentric_longitude, heliocentric_latitude, nutation_longitude, nutation_obliquity, true_obliquity, apparent_longitude, apparent_sidereal_time, right_ascension and declination in degrees; radius_vector in AU; equation_of_time in minutes.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses the geocentric part of the Reda and Andreas solar position algorithm.

**Sources:** Reda 2004 (not read); Reda 2004 (not read); method: `docs/methods/spa_geocentric.md#spa_geocentric`.

## Sun position at a site

Module: `spa_topocentric`.

### spa_topocentric

**In plain words:** Finds where the Sun appears in the sky at your site. Use it after you calculate the position from the centre of Earth.

**More detail:** The calculation shifts the centre-of-Earth direction to the observer using [parallax](https://en.wikipedia.org/wiki/Parallax). It then bends the apparent elevation for the supplied air pressure and temperature when the Sun is above the refraction threshold. The uncorrected elevation remains available, and the air correction is an estimate rather than a measurement of local conditions.

**How it fits:** Supply the output of [spa_geocentric](#spa_geocentric) here, or use [solar_position](#solar_position) for both calls together. Feed the returned Sun angles to [cos_angle_of_incidence](#cos_angle_of_incidence).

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

**Sources:** Reda 2004 (not read); method: `docs/methods/spa_topocentric.md#spa_topocentric`.

## Sun direction and daylight

Module: `position`.

### solar_position

**In plain words:** Finds where the Sun appears in the sky at a place and time. Use it to choose the direction of a panel.

**More detail:** The result gives the Sun’s direction at the site, including the effect of observer location and [air refraction](https://en.wikipedia.org/wiki/Atmospheric_refraction). It first calculates the view from Earth’s centre and then adjusts that view for the site. It has the same input limits and corrections as those two stages and adds no separate accuracy estimate.

**How it fits:** This combines [spa_geocentric](#spa_geocentric) and [spa_topocentric](#spa_topocentric). Use its zenith and azimuth in [beam_component](#beam_component) or [tracker_rotation](#tracker_rotation).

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

**Sources:** Reda 2004 (not read); method: `docs/methods/position.md#solar_position`.

### sun_rise_transit_set

**In plain words:** Estimates sunrise, local solar noon and sunset for one day. Use it to find the hours with daylight.

**More detail:** This routine estimates when the Sun crosses the horizon and when it reaches the local north-south sky line, called [transit](https://en.wikipedia.org/wiki/Culmination). It fills in positions between three calculated days and corrects each estimated event once. The fixed horizon includes a conventional allowance for the Sun’s size and air bending rather than a local terrain survey. Polar days, polar nights and a touching rather than crossing event have no returned event times.

**How it fits:** Build the midnight day count with [julian_day](#julian_day) and the time correction with [delta_t](#delta_t). Use [solar_position](#solar_position) for the Sun’s direction at a particular instant.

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

**Sources:** Reda 2004 (not read); method: `docs/methods/position.md#sun_rise_transit_set`.

### hour_angle

**In plain words:** Tells you how far the Sun is from local solar noon. Use it before a simple Sun direction calculation.

**More detail:** The [hour angle](https://en.wikipedia.org/wiki/Hour_angle) expresses time of day as an angle before or after solar noon. Longitude shifts clock time to local mean solar time, and the equation of time adds the seasonal clock correction. The result wraps into the stated interval, so the upper endpoint becomes the lower endpoint.

**How it fits:** Use the equation of time from [spa_geocentric](#spa_geocentric) if available. Pass the resulting angle to [analytic_sun_position](#analytic_sun_position).

**Inputs:**

- `hours_ut`: UT hours since midnight; [0, 24].
- `longitude`: degrees east; site longitude; [-180, 180].
- `equation_of_time`: minutes; apparent minus mean solar time; [-30, 30].

**Result:** Hour angle in degrees, [-180, 180).

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Adjusts UT for longitude and the equation of time.

**Sources:** derived in this repository; method: `docs/methods/position.md#hour_angle`.

### analytic_sun_position

**In plain words:** Finds a simple Sun direction from its seasonal position and time of day. Use it when you do not need air bending or observer-distance corrections.

**More detail:** The calculation turns the Sun’s angle north of the equator and its angle from noon into a local sky direction. This is a rotation between [equatorial coordinates](https://en.wikipedia.org/wiki/Equatorial_coordinate_system) and the observer’s horizon. It omits air bending and the displacement from Earth’s centre, and uses the stated azimuth convention when the direction is straight up or down.

**How it fits:** Obtain time of day as an angle from [hour_angle](#hour_angle). Use [solar_position](#solar_position) when you need the site and air corrections.

**Inputs:**

- `latitude`: degrees north; site latitude; [-90, 90].
- `declination`: degrees; Sun angle north of the equator; [-24, 24].
- `hour_angle`: degrees; Sun angle relative to local noon; [-180, 180].

**Result:** Pair (zenith, azimuth) in degrees; azimuth [0, 360), using the SPA direction convention at straight up or straight down.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Rotates equatorial coordinates into the local sky.

**Sources:** derived in this repository; method: `docs/methods/position.md#analytic_sun_position`.

### sunset_hour_angle

**In plain words:** Finds how far after solar noon sunset occurs. Use it to estimate day length without air bending.

**More detail:** The calculation finds where the Sun’s centre meets a flat geometric horizon using the site latitude and Sun declination. The resulting [hour angle](https://en.wikipedia.org/wiki/Hour_angle) measures the half-day span around solar noon. It returns the stated polar limits rather than applying air bending, terrain or a finite Sun size.

**How it fits:** [daily_extraterrestrial_horizontal](#daily_extraterrestrial_horizontal) uses this daylight span internally. Use [sun_rise_transit_set](#sun_rise_transit_set) for event times with its fixed apparent horizon.

**Inputs:**

- `latitude`: degrees north; site latitude; [-90, 90].
- `declination`: degrees; Sun angle north of the equator; [-24, 24].

**Result:** Sunset hour angle in degrees; 180 for polar day and 0 for polar night.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses the geometric horizon with polar limits.

**Sources:** derived in this repository; method: `docs/methods/position.md#sunset_hour_angle`.

### daily_extraterrestrial_horizontal

**In plain words:** Estimates the sunlight energy for a whole day before air weakens it. Use it as a reference for daily sunlight on level ground.

**More detail:** The result is a day’s energy per area, called [irradiation](https://en.wikipedia.org/wiki/Solar_irradiance), rather than instantaneous power. The calculation adds the horizontal projection of sunlight over the geometric daylight span while holding the supplied outside-air light level and declination constant. Polar night gives zero energy, and the calculation includes no atmospheric loss.

**How it fits:** Provide the outside-air light level from [extraterrestrial_irradiance](#extraterrestrial_irradiance). The integration uses [sunset_hour_angle](#sunset_hour_angle) to set the daylight span.

**Inputs:**

- `latitude`: degrees north; site latitude; [-90, 90].
- `declination`: degrees; Sun angle north of the equator; [-24, 24].
- `dni_extra`: W/m²; sunlight outside the atmosphere, held constant for the day; at least 0.

**Result:** Daily horizontal irradiation in Wh/m².

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Integrates geometric sunlight from sunrise to sunset.

**Sources:** derived in this repository; method: `docs/methods/position.md#daily_extraterrestrial_horizontal`.

## Panel direction, air and row shade

Module: `geometry`.

### cos_angle_of_incidence

**In plain words:** Tells you how directly sunlight strikes a surface. Use it to compare panel directions.

**More detail:** The calculation compares the direction toward the Sun with the line pointing straight out of the panel. Their [dot product](https://en.wikipedia.org/wiki/Dot_product) gives one for straight-on light, zero for light along the surface and a negative value for light behind it. Rounding is limited to the stated cosine range, but a negative value is kept for callers that need to distinguish the back side.

**How it fits:** Use Sun angles from [solar_position](#solar_position) and panel angles from [tracker_surface](#tracker_surface) if the panel moves. [beam_component](#beam_component) uses this alignment to project direct light.

**Inputs:**

- `surface_tilt`: degrees; surface slope; [0, 180].
- `surface_azimuth`: degrees eastward from north; surface direction; [-360, 360].
- `solar_zenith`: degrees from vertical; Sun position; [0, 180].
- `solar_azimuth`: degrees eastward from north; Sun direction; [-360, 360].

**Result:** Dimensionless cosine in [-1, 1]; negative means the Sun is behind the surface.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Takes the dot product of the Sun direction and the surface normal.

**Sources:** derived in this repository; method: `docs/methods/geometry.md#cos_angle_of_incidence`.

### relative_air_mass

**In plain words:** Estimates how much air sunlight passes through. Use it to estimate how strongly the air weakens sunlight.

**More detail:** The Kasten and Young fit estimates the length of the sunlight path relative to the vertical sea-level path, called [air mass](https://en.wikipedia.org/wiki/Air_mass_(solar_energy)). It adds a horizon correction to the simple inverse-cosine estimate so the horizon result stays finite. This is an empirical path estimate for the apparent zenith, and a below-horizon direction has no value.

**How it fits:** Adjust this result for pressure with [absolute_air_mass](#absolute_air_mass). That corrected value supplies the air-mass input of [ineichen_perez](#ineichen_perez).

**Inputs:**

- `zenith`: degrees from vertical; Sun position; [0, 180].

**Result:** Relative air mass, dimensionless.

**It fails when:** Zenith is not finite or outside [0, 180], or the Sun is below the horizon (zenith greater than 90 degrees).

**Method:** Uses the Kasten and Young model.

**Sources:** Kasten 1989 (not read); Young 1994 (not read); method: `docs/methods/geometry.md#relative_air_mass`.

### absolute_air_mass

**In plain words:** Adjusts the sunlight path through air for local pressure. Use it at a site above or below sea level.

**More detail:** The result scales [air mass](https://en.wikipedia.org/wiki/Air_mass_(solar_energy)) by local pressure divided by the reference pressure. Less pressure gives a smaller effective amount of air for the same Sun direction. Supply pressure in Pa here, even though the Sun position site structure uses millibar.

**How it fits:** Call [relative_air_mass](#relative_air_mass) first. Pass the corrected amount of air to [ineichen_perez](#ineichen_perez).

**Inputs:**

- `relative_air_mass`: dimensionless; uncorrected air mass; greater than 0.
- `pressure`: Pa; local air pressure; greater than 0.

**Result:** Pressure-corrected air mass, dimensionless.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Scales relative air mass by pressure relative to 101325 Pa.

**Sources:** definition; method: `docs/methods/geometry.md#absolute_air_mass`.

### extraterrestrial_irradiance

**In plain words:** Estimates sunlight power outside the air around Earth for a day of the year. Use it as the starting light level for a sunlight model.

**More detail:** The Spencer calculation adds seasonal sine and cosine terms to adjust the reference sunlight for Earth’s changing distance from the Sun. This gives [direct normal irradiance](https://en.wikipedia.org/wiki/Solar_irradiance) outside the atmosphere for the supplied day number. It is a seasonal approximation, and the supplied solar constant sets its overall level.

**How it fits:** Use this outside-air value in [clearness_index](#clearness_index), [ineichen_perez](#ineichen_perez) or [daily_extraterrestrial_horizontal](#daily_extraterrestrial_horizontal).

**Inputs:**

- `day_of_year`: days; January 1 at midnight is 1; [1, 367).
- `solar_constant`: W/m²; reference sunlight power; greater than 0.

**Result:** Direct normal irradiance in W/m².

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses the Spencer seasonal series.

**Sources:** Spencer 1971 (not read); method: `docs/methods/geometry.md#extraterrestrial_irradiance`.

### tracker_ideal_rotation

**In plain words:** Finds the turn that points a panel toward the Sun around one axis. Use it before you apply movement limits or row shade control.

**More detail:** The calculation expresses the Sun direction relative to the panel’s turning axis. It chooses the turn that best aligns the panel with the Sun within that single-axis geometry, as used by a [solar tracker](https://en.wikipedia.org/wiki/Solar_tracker). It does not enforce movement limits or avoid shade from another row.

**How it fits:** [tracker_rotation](#tracker_rotation) adds movement limits and optional shade control. Convert either turn to panel angles with [tracker_surface](#tracker_surface).

**Inputs:**

- `solar_zenith`: degrees from vertical; Sun position; [0, 180].
- `solar_azimuth`: degrees eastward from north; Sun direction; [-360, 360].
- `axis_tilt`: degrees; axis slope above horizontal; [0, 90).
- `axis_azimuth`: degrees eastward from north; direction in which axis rises; [-360, 360].

**Result:** Rotation in degrees; positive is clockwise when looking along the axis azimuth.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Projects the Sun direction into the tracker frame.

**Sources:** Marion 2013 (not read); Anderson 2020 (not read); method: `docs/methods/geometry.md#tracker_ideal_rotation`.

### tracker_rotation

**In plain words:** Finds a panel turn within its movement limits. You can also reduce shade between rows.

**More detail:** The calculation starts with the best single-axis turn, then optionally turns away from the Sun to avoid overlap between rows. This shade control is called [backtracking](https://en.wikipedia.org/wiki/Solar_tracker), and uses the supplied row width and spacing ratio. The final turn is limited by the allowed movement, and the Sun must be above the horizon. The geometry assumes the row arrangement represented by that ratio rather than a terrain model.

**How it fits:** Use [tracker_ideal_rotation](#tracker_ideal_rotation) for the unrestricted turn. Feed the limited turn into [tracker_surface](#tracker_surface) before calculating sunlight on the panel.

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

**Sources:** Marion 2013 (not read); Anderson 2020 (not read); method: `docs/methods/geometry.md#tracker_rotation`.

### tracker_surface

**In plain words:** Tells you the slope and direction of a panel after a tracker turns it. Use these angles to calculate light on the panel.

**More detail:** The calculation rotates the outward panel direction around the tracker axis and reads its slope and compass direction. These are the surface angles needed to project [solar irradiance](https://en.wikipedia.org/wiki/Solar_irradiance). A wrapped compass direction is returned, with a defined convention when the panel is horizontal.

**How it fits:** Supply a turn from [tracker_rotation](#tracker_rotation). Pass the returned angles to [cos_angle_of_incidence](#cos_angle_of_incidence) or [hay_davies_sky_diffuse](#hay_davies_sky_diffuse).

**Inputs:**

- `rotation`: degrees; tracker turn; [-180, 180].
- `axis_tilt`: degrees; axis slope above horizontal; [0, 90).
- `axis_azimuth`: degrees eastward from north; direction in which axis rises; [-360, 360].

**Result:** Pair (tilt, azimuth) in degrees; azimuth [0, 360).

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Rotates the panel normal around the tracker axis.

**Sources:** derived in this repository; method: `docs/methods/geometry.md#tracker_surface`.

### profile_angle

**In plain words:** Finds the Sun height in a vertical slice across a panel row. Use it to calculate shade from the row in front.

**More detail:** The calculation looks across a row and measures the Sun’s height in that vertical slice, called the profile angle. It uses the vertical and across-row parts of the Sun direction, a [projection](https://en.wikipedia.org/wiki/Vector_projection) that removes the along-row part. The Sun may be at the horizon, but a below-horizon direction has no value.

**How it fits:** Use Sun angles from [solar_position](#solar_position). Pass the result to [row_shaded_fraction](#row_shaded_fraction) with the row slope and spacing.

**Inputs:**

- `solar_zenith`: degrees from vertical; Sun position; [0, 180].
- `solar_azimuth`: degrees eastward from north; Sun direction; [-360, 360].
- `surface_azimuth`: degrees eastward from north; surface direction; [-360, 360].

**Result:** Profile angle in degrees.

**It fails when:** An input breaks its stated rule, zenith is greater than 90 degrees, or a result is not finite.

**Method:** Projects the Sun direction onto the vertical plane across the row.

**Sources:** Passias 1984 (not read); method: `docs/methods/geometry.md#profile_angle`.

### masking_angle

**In plain words:** Finds how high the next row blocks the sky from a point on a panel. Use it to estimate lost sky light.

**More detail:** The calculation joins a chosen point on a panel to the upper edge of the row in front. The angle of that line describes an obstruction to sky light and therefore affects the [sky view factor](https://en.wikipedia.org/wiki/View_factor). The result depends on where the point lies along the panel; it is not an average over the whole panel.

**How it fits:** Pass this obstruction angle to [masked_sky_view_factor](#masked_sky_view_factor). Use [row_shaded_fraction](#row_shaded_fraction) for direct-beam shade rather than blocked sky light.

**Inputs:**

- `surface_tilt`: degrees; row slope; [0, 90].
- `gcr`: dimensionless; row width divided by row spacing; (0, 1].
- `slant_height`: dimensionless; point height along the panel, 0 at bottom and 1 at top; [0, 1].

**Result:** Masking angle in degrees.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses the line from the panel point to the neighbouring row edge.

**Sources:** definition; method: `docs/methods/geometry.md#masking_angle`.

### row_shaded_fraction

**In plain words:** Estimates what part of a panel row is shaded by the row in front. Use it for long rows on flat ground.

**More detail:** The calculation follows a ray from the Sun through a vertical slice of long parallel rows on flat ground. It compares the lit length with the row width and limits the shaded share to the stated fraction range. This [geometric model](https://en.wikipedia.org/wiki/Mathematical_model) does not calculate the electrical effect of shade or light reaching the panel’s back.

**How it fits:** Calculate the slice’s Sun height with [profile_angle](#profile_angle) first. For blocked scattered light, combine [masking_angle](#masking_angle) with [masked_sky_view_factor](#masked_sky_view_factor).

**Inputs:**

- `profile_angle`: degrees; Sun height in the row slice; [0, 180].
- `surface_tilt`: degrees; row slope; [0, 90].
- `gcr`: dimensionless; row width divided by row spacing; (0, 1].

**Result:** Shaded fraction, dimensionless, [0, 1].

**It fails when:** An input breaks its stated rule, profile_angle plus surface_tilt is zero or at least 180 degrees, or no front-side light exists.

**Method:** Intersects the Sun ray with the next row in a vertical slice.

**Sources:** Passias 1984 (not read); method: `docs/methods/geometry.md#row_shaded_fraction`.

### masked_sky_view_factor

**In plain words:** Estimates how much sky light remains after another row blocks part of the view. Use it to reduce sky light on a fixed row.

**More detail:** The result is the share of a uniformly bright sky that reaches the chosen panel point after an obstruction. This [view factor](https://en.wikipedia.org/wiki/View_factor) uses the squared cosine of half the sum of panel slope and masking angle. With no obstruction it reduces to the ordinary uniform-sky factor, and it does not include direct light.

**How it fits:** Calculate the obstruction with [masking_angle](#masking_angle). Multiply DHI by this factor instead of using the unobstructed sky term from [isotropic_sky_diffuse](#isotropic_sky_diffuse).

**Inputs:**

- `surface_tilt`: degrees; row slope; [0, 90].
- `masking_angle`: degrees; obstruction height; [0, 90].

**Result:** Sky view factor, dimensionless.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses the cosine half-angle form for the visible sky.

**Sources:** definition; method: `docs/methods/geometry.md#masked_sky_view_factor`.

## Sunlight under a clear sky

Module: `clearsky`.

### haurwitz_ghi

**In plain words:** Estimates sunlight on level ground when the sky is clear. Use it when only the Sun height is available.

**More detail:** The Haurwitz fit combines the Sun’s height with an exponential estimate of light lost through the air. It returns total [solar irradiance](https://en.wikipedia.org/wiki/Solar_irradiance) on level ground for a clear sky, without requiring a measured clarity input. It gives zero at and below the horizon and does not separate direct and scattered light.

**How it fits:** Use zenith from [solar_position](#solar_position). Choose [ineichen_perez](#ineichen_perez) when you have air clarity and need all three light components.

**Inputs:**

- `zenith`: degrees from vertical; Sun position; [0, 180].

**Result:** GHI in W/m²; zero at zenith at least 90 degrees.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses the Haurwitz clear-sky model.

**Sources:** Haurwitz 1945 (not read); method: `docs/methods/clearsky.md#haurwitz_ghi`.

### ineichen_perez

**In plain words:** Estimates direct and scattered sunlight under a clear sky. Use it when you know the site height and air clarity.

**More detail:** The calculation weakens the outside-air sunlight using the supplied air mass, site height and air clarity. The clarity input, Linke turbidity, controls how strongly the [clear-sky irradiance](https://en.wikipedia.org/wiki/Solar_irradiance) is reduced. The model splits the result into direct and scattered parts without the optional Perez enhancement. It returns zero at and below the horizon, and its predictions depend on the supplied clarity rather than a built-in weather record.

**How it fits:** Provide outside-air sunlight from [extraterrestrial_irradiance](#extraterrestrial_irradiance) and pressure-adjusted air mass from [absolute_air_mass](#absolute_air_mass). Use the components in [hay_davies_sky_diffuse](#hay_davies_sky_diffuse) and [beam_component](#beam_component).

**Inputs:**

- `zenith`: degrees from vertical; Sun position; [0, 180].
- `air_mass`: dimensionless; pressure-corrected air mass; greater than 0.
- `linke_turbidity`: dimensionless; air weakening factor; at least 1.
- `altitude`: m above sea level; site height; [-1000, 10000].
- `dni_extra`: W/m²; direct sunlight outside the atmosphere; greater than 0.

**Result:** `Components` with ghi, dni and dhi in W/m²; all zero at zenith at least 90 degrees.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses Ineichen and Perez without the Perez enhancement factor.

**Sources:** Ineichen 2002 (not read); method: `docs/methods/clearsky.md#ineichen_perez`.

## Split and combine sunlight

Module: `decomposition`.

### clearness_index

**In plain words:** Compares sunlight on level ground with sunlight before it enters the air. Use it to estimate the share of scattered light.

**More detail:** The calculation divides total horizontal sunlight by the horizontal part of the outside-air sunlight. This ratio describes the atmosphere’s overall effect on [solar irradiance](https://en.wikipedia.org/wiki/Solar_irradiance). A minimum cosine prevents division by a very small number near the horizon, and the final ratio is capped at the stated maximum. That protection changes the interpretation of the ratio when the Sun is very low.

**How it fits:** Use [extraterrestrial_irradiance](#extraterrestrial_irradiance) for the outside-air reference. Pass the index to [erbs_diffuse_fraction](#erbs_diffuse_fraction) or [boland_diffuse_fraction](#boland_diffuse_fraction).

**Inputs:**

- `ghi`: W/m²; all sunlight on a horizontal surface; at least 0.
- `zenith`: degrees from vertical; Sun position; [0, 180].
- `dni_extra`: W/m²; direct sunlight outside the atmosphere; greater than 0.

**Result:** Clearness index, dimensionless, capped at 1.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses a zenith cosine floor of 0.065 and caps the ratio.

**Sources:** definition; method: `docs/methods/decomposition.md#clearness_index`.

### erbs_diffuse_fraction

**In plain words:** Estimates the share of sunlight that comes from the sky rather than straight from the Sun. Use it with an existing clearness index and the Erbs model.

**More detail:** The Erbs fit maps the clearness index to the share of total horizontal sunlight that has been scattered. It uses different [polynomials](https://en.wikipedia.org/wiki/Polynomial) for cloudy, mixed and clear conditions. This is an empirical estimate of a fraction, not a direct measurement of sky light.

**How it fits:** Call [clearness_index](#clearness_index) first if you only have total sunlight. [erbs](#erbs) combines these steps and returns all light components.

**Inputs:**

- `clearness_index`: dimensionless; sunlight fraction relative to outside the atmosphere; [0, 1].

**Result:** Diffuse fraction, dimensionless.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses the Erbs diffuse-fraction fit.

**Sources:** Erbs 1982 (not read); method: `docs/methods/decomposition.md#erbs_diffuse_fraction`.

### erbs

**In plain words:** Splits measured sunlight on level ground into direct and scattered parts. Use it when you have total sunlight but need both parts with the Erbs model.

**More detail:** The calculation estimates the scattered share from the Erbs clearness-index fit and multiplies it by total horizontal sunlight. It then uses the horizontal light balance to recover [direct normal irradiance](https://en.wikipedia.org/wiki/Solar_irradiance). The low-Sun cutoff makes all supplied light scattered near the horizon, avoiding an unstable division by a small cosine.

**How it fits:** This combines [clearness_index](#clearness_index) and [erbs_diffuse_fraction](#erbs_diffuse_fraction). Pass its components to [beam_component](#beam_component) and a sky-light model such as [isotropic_sky_diffuse](#isotropic_sky_diffuse).

**Inputs:**

- `ghi`: W/m²; all sunlight on a horizontal surface; at least 0.
- `zenith`: degrees from vertical; Sun position; [0, 180].
- `dni_extra`: W/m²; direct sunlight outside the atmosphere; greater than 0.

**Result:** `Components` with ghi, dni and dhi in the input irradiance unit; at zenith at least 87 degrees dni is zero and dhi equals ghi.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Applies the Erbs diffuse fraction and the 87-degree direct-light cutoff.

**Sources:** Erbs 1982 (not read); method: `docs/methods/decomposition.md#erbs`.

### boland_diffuse_fraction

**In plain words:** Estimates the share of sunlight that comes from the sky rather than straight from the Sun. Use it with an existing clearness index and the Boland model.

**More detail:** The Boland fit describes the scattered share with a smooth S-shaped curve, called a [logistic function](https://en.wikipedia.org/wiki/Logistic_function). One coefficient controls the slope and the other sets the centre of the change with clearness. The coefficients come from the caller, so fitting them to suitable observations is part of using the model.

**How it fits:** Use the output of [clearness_index](#clearness_index) as the input. [boland](#boland) also calculates the direct and scattered light amounts.

**Inputs:**

- `clearness_index`: dimensionless; sunlight fraction relative to outside the atmosphere; [0, 1].
- `a`: dimensionless; model fit coefficient; any finite value.
- `b`: dimensionless; model fit coefficient; any finite value.

**Result:** Diffuse fraction, dimensionless.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses the Boland diffuse-fraction fit.

**Sources:** Boland 2008 (not read); method: `docs/methods/decomposition.md#boland_diffuse_fraction`.

### boland

**In plain words:** Splits measured sunlight on level ground into direct and scattered parts. Use it when you have total sunlight but need both parts with the Boland model.

**More detail:** The calculation uses the Boland [logistic function](https://en.wikipedia.org/wiki/Logistic_function) to estimate the scattered fraction from clearness. It multiplies that fraction by total sunlight and obtains direct sunlight from the remaining horizontal share. Like the Erbs wrapper, it assigns all light to the scattered part at the stated low-Sun cutoff.

**How it fits:** This wraps [clearness_index](#clearness_index) and [boland_diffuse_fraction](#boland_diffuse_fraction). Compare with [erbs](#erbs) when choosing an empirical split for your data.

**Inputs:**

- `ghi`: W/m²; all sunlight on a horizontal surface; at least 0.
- `zenith`: degrees from vertical; Sun position; [0, 180].
- `dni_extra`: W/m²; direct sunlight outside the atmosphere; greater than 0.
- `a`: dimensionless; model fit coefficient; any finite value.
- `b`: dimensionless; model fit coefficient; any finite value.

**Result:** `Components` with ghi, dni and dhi in the input irradiance unit; at zenith at least 87 degrees dni is zero and dhi equals ghi.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Applies the Boland diffuse fraction and the 87-degree direct-light cutoff.

**Sources:** Boland 2008 (not read); method: `docs/methods/decomposition.md#boland`.

### orgill_hollands_diffuse_fraction

**In plain words:** Estimates the share of sunlight that comes from the sky rather than straight from the Sun. Use it with an existing clearness index and the Orgill and Hollands model.

**More detail:** The Orgill and Hollands fit estimates the scattered share from the clearness index. It joins two straight-line pieces and a constant clear-sky piece, an empirical [piecewise function](https://en.wikipedia.org/wiki/Piecewise) of sky clearness. It takes no local fit coefficients, so its simplicity does not guarantee accuracy for a particular climate.

**How it fits:** Calculate the input with [clearness_index](#clearness_index). Use [orgill_hollands](#orgill_hollands) when you also need the component amounts.

**Inputs:**

- `clearness_index`: dimensionless; sunlight fraction relative to outside the atmosphere; [0, 1].

**Result:** Diffuse fraction, dimensionless.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses the Orgill and Hollands diffuse-fraction fit.

**Sources:** Orgill 1977 (not read); method: `docs/methods/decomposition.md#orgill_hollands_diffuse_fraction`.

### orgill_hollands

**In plain words:** Splits measured sunlight on level ground into direct and scattered parts. Use it when you have total sunlight but need both parts with the Orgill and Hollands model.

**More detail:** The calculation estimates the scattered share using the Orgill and Hollands piecewise fit. It applies the horizontal [irradiance](https://en.wikipedia.org/wiki/Irradiance) balance to recover direct normal light. At the stated low-Sun cutoff, direct light is set to zero and all supplied light remains scattered.

**How it fits:** This combines [clearness_index](#clearness_index) and [orgill_hollands_diffuse_fraction](#orgill_hollands_diffuse_fraction). [erbs](#erbs) and [boland](#boland) provide alternative empirical splits.

**Inputs:**

- `ghi`: W/m²; all sunlight on a horizontal surface; at least 0.
- `zenith`: degrees from vertical; Sun position; [0, 180].
- `dni_extra`: W/m²; direct sunlight outside the atmosphere; greater than 0.

**Result:** `Components` with ghi, dni and dhi in the input irradiance unit; at zenith at least 87 degrees dni is zero and dhi equals ghi.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Applies the Orgill and Hollands diffuse fraction and the 87-degree direct-light cutoff.

**Sources:** Orgill 1977 (not read); method: `docs/methods/decomposition.md#orgill_hollands`.

### airmass_kasten1966

**In plain words:** Estimates how much air the sunlight crosses compared with a Sun straight overhead. Use it as the air mass input of the DISC model.

**More detail:** The formula is the Kasten 1966 fit, which the DISC report uses. It divides 1 by the zenith cosine plus a small correction for the curved [atmosphere](https://en.wikipedia.org/wiki/Air_mass_(solar_energy)). The result is at least 1 for zenith angles below 90 degrees.

**How it fits:** It differs from [relative_air_mass](#relative_air_mass), which uses the Kasten and Young 1989 fit. Pass the result through [absolute_air_mass](#absolute_air_mass) before [disc](#disc).

**Inputs:**

- `zenith`: degrees from vertical; Sun position; [0, 90).

**Result:** Relative air mass, dimensionless, at least 1.

**It fails when:** `zenith` is not finite or is outside [0, 90), or the result is not finite.

**Method:** Computes 1 / (cos z + 0.15 (93.885 - z)^-1.253), z in degrees (Maxwell 1987).

**Sources:** Maxwell 1987 (taken via disc-request-text); method: `docs/methods/decomposition.md#airmass_kasten1966`.

**Example:** `airmass_kasten1966(0.0_f64)` is about 0.9995.

**Languages:** Rust, C and the languages over it, Go, Ada, JavaScript (WebAssembly) and the Excel add-in. Every language has this function.

### disc_kn

**In plain words:** Gives the share of outside-air direct sunlight that reaches the ground in the DISC model. Use it when you already have the clearness index and the air mass.

**More detail:** The DISC model subtracts a fitted correction from a clear-sky [transmittance](https://en.wikipedia.org/wiki/Transmittance) that depends on air mass. The correction has two coefficient sets with a change at clearness index 0.60, where the result steps by at most 0.0085. Air mass above 12 is set to 12 and a negative result is set to 0.

**How it fits:** [disc](#disc) multiplies this value by the outside-air direct irradiance. [clearness_index](#clearness_index) gives an index but with a cosine floor, so compute the DISC index as the report does.

**Inputs:**

- `kt`: dimensionless; clearness index GHI / (I0n cos Z); [0, 1].
- `airmass`: dimensionless; absolute air mass; greater than 0 (values above 12 are set to 12).

**Result:** Direct beam transmittance `Kn`, dimensionless, at least 0.

**It fails when:** An input breaks its stated rule, or the result is not finite.

**Method:** Kn = Knc - dKn, equations (3-3) and (3-8) to (3-17) of Maxwell 1987. The first constant of Knc is 0.866: the scanned report prints 0.886, struck out by hand and written as 0.866.

**Sources:** Maxwell 1987 (taken via disc-request-text); method: `docs/methods/decomposition.md#disc_kn`.

**Example:** `disc_kn(0.5_f64, 1.5)` is between 0 and 1.

**Languages:** Rust, C and the languages over it, Go, Ada, JavaScript (WebAssembly) and the Excel add-in. Every language has this function.

### disc

**In plain words:** Splits measured sunlight on level ground into its direct beam part with the DISC model. Use it with hourly data when you want direct normal irradiance.

**More detail:** The function forms the clearness index from total sunlight, the zenith angle and the outside-air irradiance, then applies [disc_kn](#disc_kn). An index above 1 is set to 1. The method is an empirical fit by Maxwell, the [DISC](https://en.wikipedia.org/wiki/Solar_irradiance) model, so it estimates and does not measure.

**How it fits:** Get the air mass from [airmass_kasten1966](#airmass_kasten1966) and [absolute_air_mass](#absolute_air_mass). Compare with [erbs](#erbs) when choosing a decomposition model.

**Inputs:**

- `ghi`: W/m²; all sunlight on a horizontal surface; at least 0.
- `zenith`: degrees from vertical; Sun position; [0, 90).
- `i0_normal`: W/m²; direct sunlight outside the atmosphere on a surface facing the Sun; greater than 0.
- `airmass_absolute`: dimensionless; absolute air mass; greater than 0 (values above 12 are set to 12).

**Result:** Direct normal irradiance in W/m², at least 0; zero when `ghi` is zero.

**It fails when:** An input breaks its stated rule, or the result is not finite.

**Method:** In = I0n Kn with Kt = GHI / (I0n cos Z) capped at 1.

**Sources:** Maxwell 1987 (taken via disc-request-text); method: `docs/methods/decomposition.md#disc`.

**Example:** `disc(600.0_f64, 40.0, 1361.0, 1.3)` is between 0 and 1361.

**Languages:** Rust, C and the languages over it, Go, Ada, JavaScript (WebAssembly) and the Excel add-in. Every language has this function.

### closure_dni

**In plain words:** Finds direct sunlight when total and scattered sunlight are known. Use it to fill a missing measurement.

**More detail:** The calculation subtracts scattered horizontal light from total horizontal light, then divides by the Sun’s zenith cosine. This reverses the [projection](https://en.wikipedia.org/wiki/Vector_projection) from Sun-facing light to level ground. It needs the Sun above the horizon, and near-horizon division can magnify measurement errors.

**How it fits:** Use this when both measured horizontal components are available, instead of estimating a scattered share with [erbs](#erbs). [closure_ghi](#closure_ghi) performs the forward balance.

**Inputs:**

- `ghi`: W/m²; all sunlight on a horizontal surface; at least 0.
- `dhi`: W/m²; scattered horizontal sunlight; [0, ghi].
- `zenith`: degrees from vertical; Sun position; [0, 180].

**Result:** DNI in the input irradiance unit.

**It fails when:** An input breaks its stated rule, zenith is at least 90 degrees, or the result is not finite.

**Method:** Solves the horizontal light balance for direct normal light.

**Sources:** definition; method: `docs/methods/decomposition.md#closure_dni`.

### closure_ghi

**In plain words:** Finds total sunlight on level ground from direct and scattered light. Use it to combine the two measured parts.

**More detail:** The calculation projects direct normal sunlight onto level ground and adds scattered horizontal sunlight. The result is total horizontal [irradiance](https://en.wikipedia.org/wiki/Irradiance). A negative Sun-height cosine is replaced by zero, so a below-horizon direction contributes no direct light.

**How it fits:** Use [closure_dni](#closure_dni) or [closure_dhi](#closure_dhi) to solve the same balance for another component. The resulting GHI can supply [ground_diffuse](#ground_diffuse).

**Inputs:**

- `dni`: W/m²; direct sunlight on a surface facing the Sun; at least 0.
- `dhi`: W/m²; scattered sunlight on a horizontal surface; at least 0.
- `zenith`: degrees from vertical; Sun position; [0, 180].

**Result:** GHI in the input irradiance unit.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Adds scattered light to the nonnegative horizontal projection of direct light.

**Sources:** definition; method: `docs/methods/decomposition.md#closure_ghi`.

### closure_dhi

**In plain words:** Finds scattered sunlight when total and direct sunlight are known. Use it to fill a missing measurement.

**More detail:** The calculation removes the horizontal projection of direct sunlight from the measured total. The remainder is scattered horizontal [irradiance](https://en.wikipedia.org/wiki/Irradiance). If the direct contribution exceeds the total, there is no nonnegative scattered result and the function reports no value.

**How it fits:** This reverses the addition in [closure_ghi](#closure_ghi). Supply its result to [isotropic_sky_diffuse](#isotropic_sky_diffuse) or [hay_davies_sky_diffuse](#hay_davies_sky_diffuse).

**Inputs:**

- `ghi`: W/m²; all sunlight on a horizontal surface; at least 0.
- `dni`: W/m²; direct sunlight on a surface facing the Sun; at least 0.
- `zenith`: degrees from vertical; Sun position; [0, 180].

**Result:** DHI in the input irradiance unit.

**It fails when:** An input breaks its stated rule, the calculated scattered light is negative, or the result is not finite.

**Method:** Subtracts the nonnegative horizontal projection of direct light from total light.

**Sources:** definition; method: `docs/methods/decomposition.md#closure_dhi`.

### clearsky_index

**In plain words:** Compares measured sunlight with a clear-sky estimate. Use it to see how much clouds reduce sunlight.

**More detail:** The calculation compares measured total horizontal sunlight with the clear-sky prediction at the same time. This [dimensionless ratio](https://en.wikipedia.org/wiki/Dimensionless_quantity) is capped at the supplied upper limit rather than necessarily at one. A zero clear-sky prediction gives zero, so the result does not divide by a zero night-time reference.

**How it fits:** Obtain the clear-sky reference from [haurwitz_ghi](#haurwitz_ghi) or [ineichen_perez](#ineichen_perez). Use [clearness_index](#clearness_index) instead for comparison with sunlight outside the atmosphere.

**Inputs:**

- `ghi`: W/m²; all sunlight on a horizontal surface; at least 0.
- `clearsky_ghi`: W/m²; modelled clear-sky horizontal sunlight; at least 0.
- `max_index`: dimensionless; upper limit for the returned ratio; greater than 0.

**Result:** Dimensionless ratio capped at max_index; zero if clearsky_ghi is zero.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Divides measured GHI by clear-sky GHI and caps the ratio.

**Sources:** definition; method: `docs/methods/decomposition.md#clearsky_index`.

## Sunlight on a sloped panel

Module: `transposition`.

### isotropic_sky_diffuse

**In plain words:** Estimates scattered sky light on a sloped panel. Use it when you assume the sky is equally bright in every direction.

**More detail:** The model treats scattered light as equally bright in all sky directions, called an [isotropic](https://en.wikipedia.org/wiki/Isotropy) sky. It multiplies DHI by the squared cosine of half the panel slope, which measures how much sky the panel sees. This stable form retains the small visible-sky share for a nearly downward-facing surface and makes no allowance for a bright region near the Sun.

**How it fits:** Add [beam_component](#beam_component) and [ground_diffuse](#ground_diffuse) for total panel sunlight. [hay_davies_sky_diffuse](#hay_davies_sky_diffuse) is an alternative when the sky is not uniformly bright.

**Inputs:**

- `surface_tilt`: degrees; surface slope; [0, 180].
- `dhi`: W/m²; scattered sunlight on a horizontal surface; at least 0.

**Result:** Sky diffuse irradiance on the panel, in the input irradiance unit.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses the visible-sky share of a uniformly bright sky.

**Sources:** derived in this repository; method: `docs/methods/transposition.md#isotropic_sky_diffuse`.

### ground_diffuse

**In plain words:** Estimates light that reflects from the ground onto a panel. Add it to the direct and sky light on the panel.

**More detail:** The calculation assumes the ground reflects a uniform share of the total horizontal sunlight, set by its [albedo](https://en.wikipedia.org/wiki/Albedo). It multiplies that reflected light by the squared sine of half the panel slope to account for the ground in view. This form preserves very small ground contributions at small slopes; it does not describe a patchy or directional reflector.

**How it fits:** Add this to [beam_component](#beam_component) and a sky term such as [isotropic_sky_diffuse](#isotropic_sky_diffuse). Use total horizontal sunlight from measurements or [ineichen_perez](#ineichen_perez).

**Inputs:**

- `surface_tilt`: degrees; surface slope; [0, 180].
- `ghi`: W/m²; all sunlight on a horizontal surface; at least 0.
- `albedo`: dimensionless; fraction reflected by the ground; [0, 1].

**Result:** Ground-reflected irradiance on the panel, in the input irradiance unit.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses ground reflection and the surface view of the ground.

**Sources:** derived in this repository; method: `docs/methods/transposition.md#ground_diffuse`.

### beam_component

**In plain words:** Finds direct sunlight power on a panel with a given slope and direction. Use it to account for light that strikes at an angle.

**More detail:** The calculation multiplies direct normal sunlight by the alignment between the Sun and the panel. That alignment is the [cosine of the incidence angle](https://en.wikipedia.org/wiki/Angle_of_incidence_(optics)). Light behind the panel contributes zero to this front-surface result.

**How it fits:** The alignment comes from [cos_angle_of_incidence](#cos_angle_of_incidence). Combine this beam with [ground_diffuse](#ground_diffuse) and [isotropic_sky_diffuse](#isotropic_sky_diffuse) for the total on the panel.

**Inputs:**

- `surface_tilt`: degrees; surface slope; [0, 180].
- `surface_azimuth`: degrees eastward from north; surface direction; [-360, 360].
- `solar_zenith`: degrees from vertical; Sun position; [0, 180].
- `solar_azimuth`: degrees eastward from north; Sun direction; [-360, 360].
- `dni`: W/m²; direct sunlight on a surface facing the Sun; at least 0.

**Result:** Beam irradiance on the panel, in the input irradiance unit; zero for light from behind.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Projects direct normal light onto the front of the panel.

**Sources:** derived in this repository; method: `docs/methods/transposition.md#beam_component`.

### hay_davies_sky_diffuse

**In plain words:** Estimates scattered sky light on a sloped panel with extra brightness around the Sun. Use it as the Hay and Davies alternative to a uniformly bright sky.

**More detail:** The Hay and Davies model splits scattered light into a uniform sky part and a brighter part around the Sun. The direct-to-outside-air light ratio sets how much follows the Sun direction, an [anisotropic](https://en.wikipedia.org/wiki/Anisotropy) sky approximation. It limits the horizon projection denominator to avoid a very large geometric ratio. This is a sky-only term, and extreme inconsistent light inputs can still give no finite result.

**How it fits:** Provide components from [erbs](#erbs) or [ineichen_perez](#ineichen_perez). Add [beam_component](#beam_component) and [ground_diffuse](#ground_diffuse) to the result.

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

**Sources:** Hay 1980 (not read); method: `docs/methods/transposition.md#hay_davies_sky_diffuse`.

### reindl_sky_diffuse

**In plain words:** Estimates scattered sky light on a sloped panel with extra brightness near the Sun and horizon. Use it as the Reindl alternative to a uniformly bright sky.

**More detail:** The Reindl model extends the Hay and Davies split with extra brightness near the horizon. The added term depends on the square root of horizontal beam light divided by total horizontal light, giving a [nonuniform sky](https://en.wikipedia.org/wiki/Anisotropy) estimate. A zero total selects a zero horizon weight, while inputs that make this square root undefined have no value. The returned sky contribution is limited to a nonnegative value.

**How it fits:** Use [hay_davies_sky_diffuse](#hay_davies_sky_diffuse) for a related model without the added horizon term. Add the separate beam from [beam_component](#beam_component) and ground reflection from [ground_diffuse](#ground_diffuse).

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

**Sources:** definition; method: `docs/methods/transposition.md#reindl_sky_diffuse`.

### perez_sky_diffuse

**In plain words:** Estimates scattered sky light on a sloped panel with the Perez 1990 model. Use it when you want the model that most solar energy programs use as the standard.

**More detail:** The Perez model splits sky light into an even part, a bright part around the Sun and a bright band at the horizon, a [nonuniform sky](https://en.wikipedia.org/wiki/Anisotropy). Two brightness factors come from the sky clearness and the sky brightness, with coefficients that depend on one of eight clearness bins. The result jumps where the clearness crosses a bin bound; this is a property of the model. A sum below 0 gives 0, and a DHI of 0 gives 0.

**How it fits:** Use [perez_components](#perez_components) to see the three parts. Compare with [reindl_sky_diffuse](#reindl_sky_diffuse) and [hay_davies_sky_diffuse](#hay_davies_sky_diffuse). Add [beam_component](#beam_component) and [ground_diffuse](#ground_diffuse) separately.

**Inputs:**

- `surface_tilt`: degrees; surface slope; [0, 180].
- `surface_azimuth`: degrees eastward from north; surface direction; [-360, 360].
- `solar_zenith`: degrees from vertical; Sun position; [0, 180].
- `solar_azimuth`: degrees eastward from north; Sun direction; [-360, 360].
- `dni`: W/m²; direct sunlight on a surface facing the Sun; at least 0.
- `dhi`: W/m²; scattered sunlight on a horizontal surface; at least 0.
- `dni_extra`: W/m²; direct sunlight outside the atmosphere; greater than 0.
- `airmass_absolute`: no unit; air mass corrected for pressure; at least 0.

**Result:** Sky diffuse irradiance on the panel, in W/m².

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses the Perez 1990 sky-light model (Sandia PV Performance Modeling Collaborative page "Perez Sky Diffuse Model").

**Sources:** definition; method: `docs/methods/transposition.md#perez_sky_diffuse`.

**Example:** `perez_sky_diffuse(0.0, 180.0, 40.0, 180.0, 800.0, 100.0, 1361.0, 1.3)` returns 100.0 (a flat panel sees all of the DHI).

### perez_components

**In plain words:** Gives the three parts of the Perez sky light on a sloped panel: even, around the Sun and at the horizon.

**More detail:** The parts of a [nonuniform sky](https://en.wikipedia.org/wiki/Anisotropy) are not clamped, so a part, or their sum, can be below 0. [perez_sky_diffuse](#perez_sky_diffuse) adds them and clamps the sum at 0. All parts are 0 when DHI is 0. The parts jump where the clearness crosses a bin bound.

**How it fits:** Use it to see which part drives the result of [perez_sky_diffuse](#perez_sky_diffuse).

**Inputs:**

- `surface_tilt`: degrees; surface slope; [0, 180].
- `surface_azimuth`: degrees eastward from north; surface direction; [-360, 360].
- `solar_zenith`: degrees from vertical; Sun position; [0, 180].
- `solar_azimuth`: degrees eastward from north; Sun direction; [-360, 360].
- `dni`: W/m²; direct sunlight on a surface facing the Sun; at least 0.
- `dhi`: W/m²; scattered sunlight on a horizontal surface; at least 0.
- `dni_extra`: W/m²; direct sunlight outside the atmosphere; greater than 0.
- `airmass_absolute`: no unit; air mass corrected for pressure; at least 0.

**Result:** The isotropic, circumsolar and horizon parts, in W/m².

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses the Perez 1990 sky-light model. In the Excel add-in, the function is `SOLAR.PEREZ_COMPONENTS`; it returns the three parts in three cells of one row. It has no uncertain form in the Excel add-in, because the C library has none for this function.

**Sources:** definition; method: `docs/methods/transposition.md#perez_components`.

**Example:** `perez_components(0.0, 180.0, 40.0, 180.0, 800.0, 100.0, 1361.0, 1.3)` returns parts that add up to 100.0.

### klucher_sky_diffuse

**In plain words:** Estimates scattered sky light on a sloped panel with uneven sky brightness. Use it as the Klucher alternative to a uniformly bright sky.

**More detail:** The Klucher model starts with a uniformly bright sky and adjusts it for brighter regions near the horizon and Sun. The scattered-to-total ratio controls the strength of these [nonuniform sky](https://en.wikipedia.org/wiki/Anisotropy) corrections. A zero total turns off those corrections, and the returned sky contribution is limited to a nonnegative value.

**How it fits:** This is an alternative to [isotropic_sky_diffuse](#isotropic_sky_diffuse) when GHI and DHI are known. Add [beam_component](#beam_component) and [ground_diffuse](#ground_diffuse) separately.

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

**Sources:** definition; method: `docs/methods/transposition.md#klucher_sky_diffuse`.

### king_sky_diffuse

**In plain words:** Estimates scattered sky light on a sloped panel with a correction based on Sun height. Use it as the King alternative to a uniformly bright sky.

**More detail:** The King model adds a fitted term to the uniform-sky contribution using total horizontal sunlight, panel slope and Sun zenith. This empirical correction estimates extra [sky irradiance](https://en.wikipedia.org/wiki/Diffuse_sky_radiation) without needing the Sun’s compass direction. The calculation uses double precision internally and limits the result to a nonnegative value.

**How it fits:** Compare this with [isotropic_sky_diffuse](#isotropic_sky_diffuse) or the direction-dependent [hay_davies_sky_diffuse](#hay_davies_sky_diffuse). Add [beam_component](#beam_component) and [ground_diffuse](#ground_diffuse) for total panel light.

**Inputs:**

- `surface_tilt`: degrees; surface slope; [0, 180].
- `solar_zenith`: degrees from vertical; Sun position; [0, 180].
- `ghi`: W/m²; all sunlight on a horizontal surface; at least 0.
- `dhi`: W/m²; scattered sunlight on a horizontal surface; at least 0.

**Result:** Sky diffuse irradiance on the panel, in the input irradiance unit.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses the King sky-light model.

**Sources:** definition; method: `docs/methods/transposition.md#king_sky_diffuse`.

## Light entry losses

Module: `iam`.

### ashrae_iam

**In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the ASHRAE model to adjust direct light for this loss.

**More detail:** The ASHRAE fit reduces light entry as the ray turns away from the panel’s outward direction. It uses the inverse [incidence-angle cosine](https://en.wikipedia.org/wiki/Angle_of_incidence_(optics)) and the supplied loss coefficient, with a half-angle form that preserves small losses near straight-on entry. The factor is limited below by zero and is zero for light at or behind the surface.

**How it fits:** Obtain the entry angle from [cos_angle_of_incidence](#cos_angle_of_incidence) using [acos](#acos) and [degrees](#degrees). Compare with [martin_ruiz_iam](#martin_ruiz_iam) or [physical_iam](#physical_iam) for other loss assumptions.

**Inputs:**

- `aoi`: degrees from the surface normal; light entry angle; [0, 180].
- `b0`: dimensionless; angle-loss coefficient; at least 0.

**Result:** IAM, dimensionless; zero at AOI at least 90 degrees.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses the ASHRAE light-entry fit based on the incidence angle cosine.

**Sources:** definition; method: `docs/methods/iam.md#ashrae_iam`.

### martin_ruiz_iam

**In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the Martin and Ruiz model to adjust direct light for this loss.

**More detail:** The Martin and Ruiz fit describes entry loss with an exponential curve controlled by the supplied coefficient. It uses [exponential minus one](https://en.wikipedia.org/wiki/Exponential_function) operations to avoid subtracting nearly equal numbers. The factor is one at straight-on entry and zero at or behind the surface; the coefficient must be positive.

**How it fits:** Use this factor with the direct contribution from [beam_component](#beam_component). [ashrae_iam](#ashrae_iam) is a simpler empirical alternative, while [physical_iam](#physical_iam) uses material properties.

**Inputs:**

- `aoi`: degrees from the surface normal; light entry angle; [0, 180].
- `a_r`: dimensionless; angle-loss coefficient; greater than 0.

**Result:** IAM, dimensionless; zero at AOI at least 90 degrees.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses the Martin and Ruiz angle-loss model.

**Sources:** Martin 2001 (not read); method: `docs/methods/iam.md#martin_ruiz_iam`.

### physical_iam

**In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the physical glass model to adjust direct light for this loss.

**More detail:** The model calculates light reflected at the glass surface with the [Fresnel equations](https://en.wikipedia.org/wiki/Fresnel_equations) and light absorbed inside the glass with the [Beer–Lambert law](https://en.wikipedia.org/wiki/Beer%E2%80%93Lambert_law). It compares entry at the supplied angle with straight-on entry to return a relative factor. A stable ratio avoids a small-angle division problem, and light at or behind the surface gives zero. The model describes the supplied glass layer rather than every layer of a real panel.

**How it fits:** Apply the factor to the beam from [beam_component](#beam_component). Use [martin_ruiz_iam](#martin_ruiz_iam) when fitted angle-loss data are available instead of material properties.

**Inputs:**

- `aoi`: degrees from the surface normal; light entry angle; [0, 180].
- `n`: dimensionless; glass refractive index; at least 1.
- `extinction`: 1/m; glass light absorption rate; at least 0.
- `thickness`: m; glass thickness; at least 0.

**Result:** IAM, dimensionless; zero at AOI at least 90 degrees.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Combines Fresnel reflection at glass surfaces with Beer–Lambert absorption within the glass.

**Sources:** derived in this repository; method: `docs/methods/iam.md#physical_iam`.

### schlick_iam

**In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the Schlick model to adjust direct light for this loss.

**More detail:** The [Schlick approximation](https://en.wikipedia.org/wiki/Schlick%27s_approximation) describes the angular change in light entry with a fifth power of one minus the incidence cosine. The implementation forms that small difference from a half-angle sine to retain small changes near straight-on entry. This normalized approximation takes no glass parameters and returns zero at or behind the surface.

**How it fits:** Use this with [beam_component](#beam_component) for a simple angle-loss estimate. Choose [physical_iam](#physical_iam) when the glass properties should affect the result.

**Inputs:**

- `aoi`: degrees from the surface normal; light entry angle; [0, 180].

**Result:** IAM, dimensionless; zero at AOI at least 90 degrees.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses the Schlick angle-loss model.

**Sources:** Schlick 1994 (not read); method: `docs/methods/iam.md#schlick_iam`.

### sapm_iam

**In plain words:** Estimates how much light enters a panel when sunlight strikes at an angle. Use the Sandia polynomial model to adjust direct light for this loss.

**More detail:** The Sandia fit adds powers of the entry angle multiplied by six caller-supplied [polynomial coefficients](https://en.wikipedia.org/wiki/Polynomial). It evaluates the polynomial by nesting multiplication and addition, then limits negative results to zero. The fit is not capped at one, and the code returns zero at or behind the surface regardless of the fitted polynomial.

**How it fits:** Use this when your panel has fitted angle-loss coefficients. [table_iam](#table_iam) accepts measured angle-factor pairs instead, and either factor can adjust [beam_component](#beam_component).

**Inputs:**

- `aoi`: degrees from the surface normal; light entry angle; [0, 180].
- `b`: six coefficients, all finite; coefficient i has units degrees raised to -i.

**Result:** IAM, dimensionless; zero at AOI at least 90 degrees.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Evaluates the six supplied Sandia coefficients as a polynomial in the incidence angle.

**Sources:** Kratochvil 2004 (not read); method: `docs/methods/iam.md#sapm_iam`.

### table_iam

**In plain words:** Finds an angle loss factor from your own measurements. Use it when you have a table for the panel instead of model coefficients.

**More detail:** The calculation finds the two table angles around the requested angle and joins their factors with a straight line, called [linear interpolation](https://en.wikipedia.org/wiki/Linear_interpolation). Outside the table span it keeps the nearest endpoint value. Unlike the analytic loss models, it does not automatically give zero for angles at or beyond the surface, so the caller’s table sets that behavior.

**How it fits:** Use [sapm_iam](#sapm_iam) for fitted polynomial coefficients or [physical_iam](#physical_iam) for glass properties. The table factor can adjust the beam returned by [beam_component](#beam_component).

**Inputs:**

- `aoi`: degrees from the surface normal; light entry angle; [0, 180].
- `angles`: degrees; at least two strictly increasing table angles in [0, 90].
- `values`: dimensionless; one finite nonnegative loss factor per angle.

**Result:** IAM, dimensionless; uses the first or last value outside the table angle span, including beyond 90 degrees.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses straight-line interpolation between adjacent table points.

**Sources:** definition; method: `docs/methods/iam.md#table_iam`.

## Panel and cell temperature

Module: `cell_temperature`.

### sandia_module_temperature

**In plain words:** Estimates how hot the panel back will get in sunlight. Use it to account for sunlight heating and wind cooling.

**More detail:** The Sandia fit adds a light-driven temperature rise to the surrounding air temperature. An [exponential](https://en.wikipedia.org/wiki/Exponential_function) of the supplied wind fit sets the rise per unit of panel sunlight. Zero sunlight leaves the panel at air temperature, and the coefficients must suit the panel and mounting arrangement; input validation does not establish their physical accuracy.

**How it fits:** Use panel sunlight formed from [beam_component](#beam_component), [isotropic_sky_diffuse](#isotropic_sky_diffuse) and [ground_diffuse](#ground_diffuse). [sandia_cell_temperature](#sandia_cell_temperature) adds the cell-to-module temperature difference.

**Inputs:**

- `poa_global`: W/m²; all sunlight on the panel; at least 0.
- `temp_air`: °C; surrounding air temperature; any finite value.
- `wind_speed`: m/s; wind speed; at least 0.
- `a`: logarithmic fit coefficient; any finite value; a + b × wind_speed is dimensionless.
- `b`: s/m; wind fit coefficient; any finite value.

**Result:** Temperature in °C.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses the Sandia module model.

**Sources:** Kratochvil 2004 (not read); method: `docs/methods/cell_temperature.md#sandia_module_temperature`.

### sandia_cell_temperature

**In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating and wind cooling.

**More detail:** The calculation starts with the Sandia module temperature and adds a cell temperature rise proportional to panel sunlight. This is a fitted [photovoltaic module](https://en.wikipedia.org/wiki/Solar_panel) temperature model, with the supplied offset defined at the stated reference irradiance. Its temperature offset has no relation to the time correction used for Sun position.

**How it fits:** This calls [sandia_module_temperature](#sandia_module_temperature) internally. Compare with [pvsyst_temperature](#pvsyst_temperature) when you have heat-loss and efficiency parameters instead of Sandia coefficients.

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

**Sources:** Kratochvil 2004 (not read); method: `docs/methods/cell_temperature.md#sandia_cell_temperature`.

### faiman_temperature

**In plain words:** Estimates how hot the panel will get in sunlight. Use it to account for sunlight heating and wind cooling.

**More detail:** The Faiman model balances incoming panel sunlight against heat lost to the surroundings. It divides that sunlight by a still-air heat-loss term plus a wind-dependent term, a simple [heat transfer](https://en.wikipedia.org/wiki/Heat_transfer) approximation. Zero sunlight returns air temperature, and the positive still-air term keeps calm-wind inputs usable. The caller must choose heat-loss coefficients suitable for the panel and mounting.

**How it fits:** Use panel light assembled from [beam_component](#beam_component) and the sky and ground terms. [pvsyst_temperature](#pvsyst_temperature) also accounts for absorbed light and electrical conversion, and [faiman_temperature_batch](#faiman_temperature_batch) handles several records.

**Inputs:**

- `poa_global`: W/m²; all sunlight on the panel; at least 0.
- `temp_air`: °C; surrounding air temperature; any finite value.
- `wind_speed`: m/s; wind speed; at least 0.
- `u0`: W/(m²·K); heat loss without wind; greater than 0.
- `u1`: W/(m²·K) per m/s; added heat loss from wind; at least 0.

**Result:** Temperature in °C.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses the Faiman heat-loss model.

**Sources:** Faiman 2008 (not read); method: `docs/methods/cell_temperature.md#faiman_temperature`.

### pvsyst_temperature

**In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating and wind cooling.

**More detail:** The PVsyst balance keeps the absorbed share of panel sunlight that does not become electricity. It divides that heat input by a still-air term plus a wind-dependent [heat transfer](https://en.wikipedia.org/wiki/Heat_transfer) term, then adds air temperature. Absorption and efficiency are fractions, and the fitted cooling terms depend on the mounting conditions. Zero absorption or zero sunlight gives air temperature.

**How it fits:** [faiman_temperature](#faiman_temperature) offers a simpler heat-loss model. Use [pvsyst_temperature_batch](#pvsyst_temperature_batch) for several records with shared coefficients.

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

**Sources:** derived in this repository; method: `docs/methods/cell_temperature.md#pvsyst_temperature`.

### ross_temperature

**In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating with a panel temperature rating.

**More detail:** The Ross model scales the panel’s temperature rise directly with sunlight using its rated nominal operating cell temperature. It compares the rating with the reference air temperature at the stated reference [irradiance](https://en.wikipedia.org/wiki/Irradiance). There is no wind input, so the estimate cannot represent changes in cooling as wind varies.

**How it fits:** [noct_simple_temperature](#noct_simple_temperature) adds an efficiency and absorption correction. Use [ross_temperature_batch](#ross_temperature_batch) for several records or [faiman_temperature](#faiman_temperature) when wind effects matter.

**Inputs:**

- `poa_global`: W/m²; all sunlight on the panel; at least 0.
- `temp_air`: °C; surrounding air temperature; any finite value.
- `noct`: °C; nominal operating cell temperature; greater than 20, with a finite difference from 20.

**Result:** Temperature in °C.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses the Ross NOCT model.

**Sources:** derived in this repository; method: `docs/methods/cell_temperature.md#ross_temperature`.

### desoto_parameters

**In plain words:** Calculates the five circuit values of a solar module at the sunlight and cell temperature you give.

**More detail:** The De Soto model scales the photocurrent with irradiance, moves the diode current and ideality factor with temperature, and raises the shunt resistance as the light falls. The silicon values 1.121 eV and -0.0002677 per K are common; you give both. The model is the [equivalent circuit](https://en.wikipedia.org/wiki/Solar_cell#Equivalent_circuit_of_a_solar_cell) of a cell with one diode.

**How it fits:** The result feeds [max_power_point](#max_power_point), [current_at_voltage](#current_at_voltage) and the other circuit functions. [faiman_temperature](#faiman_temperature) can give `t_cell`.

**Inputs:**

- `s`: W/m²; effective irradiance, with the air mass modifier; at least 0.
- `t_cell`: °C; cell temperature; above -273.15.
- `alpha_sc`: A/K; short-circuit current temperature coefficient.
- `a_ref`: V; ideality factor at 25 °C; greater than 0.
- `il_ref`: A; photocurrent at 1000 W/m² and 25 °C; at least 0.
- `i0_ref`: A; saturation current at reference; greater than 0.
- `rsh_ref`: ohm; shunt resistance at reference; greater than 0, infinite allowed.
- `rs`: ohm; series resistance; at least 0.
- `eg_ref`: eV; band gap at 25 °C; greater than 0.
- `deg_dt`: 1/K; band gap temperature coefficient.

**Result:** A record with `il` (A), `i0` (A), `a` (V), `rs` (ohm) and `rsh` (ohm; infinite at zero irradiance).

**It fails when:** An input breaks its stated rule, or a calculated result is not finite. The photocurrent must not fall below 0.

**Method:** Uses the De Soto five-parameter equations.

**Sources:** definition; method: `docs/methods/single_diode.md#desoto_parameters`.

**Example:** `desoto_parameters(1000.0, 25.0, 0.003, 1.8, 6.0, 1e-10, 300.0, 0.3, 1.121, -0.0002677)` returns `il` 6.0 and `rsh` 300.0.

**Languages:** Rust, C and the languages over it, Go, Ada, JavaScript (WebAssembly) and the Excel add-in. Every language has this function.

### current_at_voltage

**In plain words:** Calculates the current a solar module gives at a terminal voltage.

**More detail:** It solves the single-diode circuit equation for the diode voltage with a bracketed Newton step, so it always ends. Above the open-circuit voltage the current is negative. The model is the [equivalent circuit](https://en.wikipedia.org/wiki/Solar_cell#Equivalent_circuit_of_a_solar_cell) of a cell with one diode.

**How it fits:** [voltage_at_current](#voltage_at_current) is the inverse. [short_circuit_current](#short_circuit_current) is the value at 0 V.

**Inputs:**

- `v`: V; terminal voltage; at least 0.
- `il`: A; photocurrent; at least 0.
- `i0`: A; diode saturation current; greater than 0.
- `a`: V; modified ideality factor; greater than 0.
- `rs`: ohm; series resistance; at least 0.
- `rsh`: ohm; shunt resistance; greater than 0, infinite allowed.

**Result:** Current in A.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Solves `I = IL - I0 (exp((V + I Rs)/a) - 1) - (V + I Rs)/Rsh` by its diode voltage.

**Sources:** definition; method: `docs/methods/single_diode.md#current_at_voltage`.

**Example:** `current_at_voltage(0.0, 6.0, 1e-10, 1.8, 0.0, f64::INFINITY)` returns 6.0.

**Languages:** Rust, C and the languages over it, Go, Ada, JavaScript (WebAssembly) and the Excel add-in. Every language has this function.

### voltage_at_current

**In plain words:** Calculates the voltage a solar module gives at a current.

**More detail:** It solves the circuit equation for the diode voltage, then subtracts the drop over the series resistance. The model is the [equivalent circuit](https://en.wikipedia.org/wiki/Solar_cell#Equivalent_circuit_of_a_solar_cell) of a cell with one diode.

**How it fits:** [current_at_voltage](#current_at_voltage) is the inverse. [open_circuit_voltage](#open_circuit_voltage) is the value at 0 A.

**Inputs:**

- `i`: A; current; from 0 to `il`.
- `il`: A; photocurrent; at least 0.
- `i0`: A; diode saturation current; greater than 0.
- `a`: V; modified ideality factor; greater than 0.
- `rs`: ohm; series resistance; at least 0.
- `rsh`: ohm; shunt resistance; greater than 0, infinite allowed.

**Result:** Voltage in V.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite. `i` above `il` is an error.

**Method:** Solves the circuit equation by its diode voltage.

**Sources:** definition; method: `docs/methods/single_diode.md#voltage_at_current`.

**Example:** `voltage_at_current(0.0, 6.0, 1e-10, 1.8, 0.0, f64::INFINITY)` returns about 44.67 (that is `a ln(1 + il/i0)`).

**Languages:** Rust, C and the languages over it, Go, Ada, JavaScript (WebAssembly) and the Excel add-in. Every language has this function.

### open_circuit_voltage

**In plain words:** Calculates the voltage of a solar module with no current.

**More detail:** With no series resistance and an infinite shunt resistance it equals `a ln(1 + IL/I0)`. The model is the [equivalent circuit](https://en.wikipedia.org/wiki/Solar_cell#Equivalent_circuit_of_a_solar_cell) of a cell with one diode.

**How it fits:** [short_circuit_current](#short_circuit_current) is the other end point. [max_power_point](#max_power_point) gives both.

**Inputs:**

- `il`: A; photocurrent; at least 0.
- `i0`: A; diode saturation current; greater than 0.
- `a`: V; modified ideality factor; greater than 0.
- `rs`: ohm; series resistance; at least 0.
- `rsh`: ohm; shunt resistance; greater than 0, infinite allowed.

**Result:** Voltage in V.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Solves `I = 0` for the diode voltage.

**Sources:** definition; method: `docs/methods/single_diode.md#open_circuit_voltage`.

**Example:** `open_circuit_voltage(6.0, 1e-10, 1.8, 0.0, f64::INFINITY)` returns about 44.67.

**Languages:** Rust, C and the languages over it, Go, Ada, JavaScript (WebAssembly) and the Excel add-in. Every language has this function.

### short_circuit_current

**In plain words:** Calculates the current of a solar module with no voltage.

**More detail:** With no series resistance it equals the photocurrent. The model is the [equivalent circuit](https://en.wikipedia.org/wiki/Solar_cell#Equivalent_circuit_of_a_solar_cell) of a cell with one diode.

**How it fits:** [open_circuit_voltage](#open_circuit_voltage) is the other end point.

**Inputs:**

- `il`: A; photocurrent; at least 0.
- `i0`: A; diode saturation current; greater than 0.
- `a`: V; modified ideality factor; greater than 0.
- `rs`: ohm; series resistance; at least 0.
- `rsh`: ohm; shunt resistance; greater than 0, infinite allowed.

**Result:** Current in A.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Solves `V = 0` for the diode voltage.

**Sources:** definition; method: `docs/methods/single_diode.md#short_circuit_current`.

**Example:** `short_circuit_current(6.0, 1e-10, 1.8, 0.0, 300.0)` returns 6.0.

**Languages:** Rust, C and the languages over it, Go, Ada, JavaScript (WebAssembly) and the Excel add-in. Every language has this function.

### max_power_point

**In plain words:** Finds the voltage and current where a solar module gives the most power.

**More detail:** It solves the zero of the power slope between short circuit and open circuit. At zero photocurrent all results are 0. The model is the [equivalent circuit](https://en.wikipedia.org/wiki/Solar_cell#Equivalent_circuit_of_a_solar_cell) of a cell with one diode.

**How it fits:** [desoto_parameters](#desoto_parameters) gives the inputs.

**Inputs:**

- `il`: A; photocurrent; at least 0.
- `i0`: A; diode saturation current; greater than 0.
- `a`: V; modified ideality factor; greater than 0.
- `rs`: ohm; series resistance; at least 0.
- `rsh`: ohm; shunt resistance; greater than 0, infinite allowed.

**Result:** A record with `v_mp` (V), `i_mp` (A), `p_mp` (W), `i_sc` (A), `v_oc` (V) and `fill_factor` (`p_mp / (i_sc v_oc)`, 0 if that product is 0).

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Solves `I' V + I V' = 0` with a bracketed Newton step.

**Sources:** definition; method: `docs/methods/single_diode.md#max_power_point`.

**Example:** `max_power_point(6.0, 1e-10, 1.8, 0.3, 300.0)` gives a power above 0 and a fill factor between 0.5 and 1.

**Languages:** Rust, C and the languages over it, Go, Ada, JavaScript (WebAssembly) and the Excel add-in. Every language has this function.

### faiman_temperature_batch

**In plain words:** Estimates how hot the cells inside a panel will get in sunlight, for a list of inputs in one call. Use it to account for sunlight heating with a panel temperature rating.

**More detail:** The batch call repeats the same temperature model for each matching set of inputs and writes into caller-provided output space. It keeps a separate success or error for each record rather than dropping a failed record. All lists and the output must have equal lengths; a length mismatch stops the call before any output is written. The [floating-point](https://en.wikipedia.org/wiki/Floating-point_arithmetic) input rules and result units are the same as the single call.

**How it fits:** Use [faiman_temperature](#faiman_temperature) for one record and the coefficient meanings. [pvsyst_temperature_batch](#pvsyst_temperature_batch) offers another batch temperature model.

**Inputs:**

- Lists of `poa_global`, `temp_air`, `wind_speed` with the same length, and the fixed values of `faiman_temperature`. The rules are those of the single call.

**Result:** A list of temperatures in °C, or the error of `faiman_temperature` for each entry. A list with a wrong length gives a length error and no result.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Runs `faiman_temperature` on each entry. The Rust library only.

### pvsyst_temperature_batch

**In plain words:** Estimates how hot the cells inside a panel will get in sunlight, for a list of inputs in one call. Use it to account for sunlight heating with a panel temperature rating.

**More detail:** The batch call repeats the same temperature model for each matching set of inputs and writes into caller-provided output space. It keeps a separate success or error for each record rather than dropping a failed record. All lists and the output must have equal lengths; a length mismatch stops the call before any output is written. The [floating-point](https://en.wikipedia.org/wiki/Floating-point_arithmetic) input rules and result units are the same as the single call.

**How it fits:** Use [pvsyst_temperature](#pvsyst_temperature) for one record and the coefficient meanings. [faiman_temperature_batch](#faiman_temperature_batch) offers another batch temperature model.

**Inputs:**

- Lists of `poa_global`, `temp_air`, `wind_speed` with the same length, and the fixed values of `pvsyst_temperature`. The rules are those of the single call.

**Result:** A list of temperatures in °C, or the error of `pvsyst_temperature` for each entry. A list with a wrong length gives a length error and no result.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Runs `pvsyst_temperature` on each entry. The Rust library only.

### ross_temperature_batch

**In plain words:** Estimates how hot the cells inside a panel will get in sunlight, for a list of inputs in one call. Use it to account for sunlight heating with a panel temperature rating.

**More detail:** The batch call repeats the same temperature model for each matching set of inputs and writes into caller-provided output space. It keeps a separate success or error for each record rather than dropping a failed record. All lists and the output must have equal lengths; a length mismatch stops the call before any output is written. The [floating-point](https://en.wikipedia.org/wiki/Floating-point_arithmetic) input rules and result units are the same as the single call.

**How it fits:** Use [ross_temperature](#ross_temperature) for one record and the coefficient meanings. [faiman_temperature_batch](#faiman_temperature_batch) offers another batch temperature model.

**Inputs:**

- Lists of `poa_global`, `temp_air` with the same length, and the fixed values of `ross_temperature`. The rules are those of the single call.

**Result:** A list of temperatures in °C, or the error of `ross_temperature` for each entry. A list with a wrong length gives a length error and no result.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Runs `ross_temperature` on each entry. The Rust library only.

### noct_simple_temperature

**In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating with a panel temperature rating.

**More detail:** This model starts with the nominal-rating temperature rise and scales it with panel sunlight. It reduces that rise by the electrical efficiency relative to the combined light transmission and absorption, a simplified [heat balance](https://en.wikipedia.org/wiki/Heat_transfer). It has no wind input, and efficiency larger than the combined optical fraction can produce a result below air temperature even though both inputs pass their individual checks.

**How it fits:** [ross_temperature](#ross_temperature) omits the efficiency correction. Use [pvsyst_temperature](#pvsyst_temperature) for a wind-dependent heat balance.

**Inputs:**

- `poa_global`: W/m²; all sunlight on the panel; at least 0.
- `temp_air`: °C; surrounding air temperature; any finite value.
- `noct`: °C; nominal operating cell temperature; greater than 20, with a finite difference from 20.
- `module_efficiency`: dimensionless; fraction converted to electricity; [0, 1).
- `transmittance_absorptance`: dimensionless; combined glass transmission and cell absorption; [T::MIN_POSITIVE, 1].

**Result:** Temperature in °C.

**It fails when:** An input breaks its stated rule, or a calculated result is not finite.

**Method:** Uses the simple NOCT heat balance.

**Sources:** derived in this repository; method: `docs/methods/cell_temperature.md#noct_simple_temperature`.

### generic_linear_temperature

**In plain words:** Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating and wind cooling.

**More detail:** This model subtracts the electrical conversion fraction from the absorbed sunlight fraction to estimate heat input. It divides that input by still-air cooling plus wind-dependent cooling and adds the air temperature, forming a linear [heat balance](https://en.wikipedia.org/wiki/Heat_transfer). The two fractions are checked separately, so efficiency greater than absorption can give a temperature below the surrounding air.

**How it fits:** Compare with [pvsyst_temperature](#pvsyst_temperature), which multiplies absorption by the fraction not converted to electricity. [faiman_temperature](#faiman_temperature) uses the full panel irradiance as its heat input.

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

**Sources:** derived in this repository; method: `docs/methods/cell_temperature.md#generic_linear_temperature`.

## Numbers with an uncertainty (position and Sun functions)

Each function below also has a `_u` form that takes one measured number (value and standard deviation) for each input, and a `_propagate` form that takes arrays and gives the full gradient. The value is the same as the plain result. A nominal point within 2 standard deviations of a corner gives the result with a near-limit warning. At a jump, the output that jumps is unavailable with a reason; the other outputs are normal; a function with one output gives an error.

- `hour_angle_u`: jump where the angle wraps at -180 and 180 degrees (the call gives an error within 2 standard deviations of it).
- `analytic_sun_position_u`: the cosine clamp is a corner (near-limit warning); the azimuth is unavailable near north where it wraps by 360 degrees; the zenith stays available.
- `sunset_hour_angle_u`: the edges of polar day and polar night are corners (near-limit warning).
- `daily_extraterrestrial_horizontal_u`: the edges of polar day and polar night and the clamp at 0 are corners (near-limit warning).
- `spa_geocentric_u`: the angle wraps (heliocentric longitude, right ascension, sidereal time) and the equation-of-time shift of 1440 minutes are jumps; only the outputs that cross them are unavailable.
- `solar_position_u`: the wraps of the hour angle and azimuth and the switch of refraction at the horizon are jumps; only the outputs that cross them are unavailable. The site is a `SiteU` with a measured number for each field.
- `sun_rise_transit_set_u`: an event that moves to another day is unavailable; the limit of polar day or night is a corner (near-limit warning).

## Number operations (`Float`)

These methods support custom calculations with `f32` and `f64`.
They return values directly and do not return the model error type.
They accept NaN and infinity; the domain notes below describe useful real-number results.

### from_f64

**In plain words:** Converts a number to your selected precision. Use it to create a value in generic code.

**More detail:** The conversion stores the nearest representable value in the selected [floating-point format](https://en.wikipedia.org/wiki/Floating-point_arithmetic). Converting to the narrower format can round away low digits or turn a very large value into infinity. Halfway cases choose the value with an even final stored bit; converting to the same format leaves the value unchanged.

**How it fits:** Use [to_f64](#to_f64) for the reverse conversion. Constants created this way can supply generic calculations such as [powf](#powf).

**Inputs:** `v`: f64 number, no fixed unit; any floating-point value.

**Result:** Nearest value of the selected type; a large value can become infinity.

**It fails when:** Never returns an error.

**Method:** Rounds to nearest, with ties to even.

### to_f64

**In plain words:** Converts a number to double precision. Use it to pass a value to a calculation that requires f64.

**More detail:** The conversion expresses the input in the wider [floating-point format](https://en.wikipedia.org/wiki/Floating-point_arithmetic). Every finite value of the narrower format is exactly representable in the wider one, so widening introduces no new rounding. It cannot recover digits already lost in an earlier calculation.

**How it fits:** [from_f64](#from_f64) converts in the other direction. Widening before a calculation such as [exp](#exp) can give it more working precision.

**Inputs:** `self`: f32 or f64 number, no fixed unit; any floating-point value.

**Result:** Same value as f64; finite conversion is exact.

**It fails when:** Never returns an error.

**Method:** Widens f32 or keeps f64.

### abs

**In plain words:** Removes the sign of a number. Use it to compare the size of an error.

**More detail:** The [absolute value](https://en.wikipedia.org/wiki/Absolute_value) measures distance from zero by clearing the sign. It leaves positive magnitudes unchanged and turns negative zero into positive zero. Infinity stays infinite, while an undefined number remains undefined.

**How it fits:** Use this to measure a difference before comparing it with a tolerance using [max](#max). Call [is_finite](#is_finite) if the difference must be an ordinary finite number.

**Inputs:** `self`: number, any unit; any floating-point value.

**Result:** Magnitude in the input unit.

**It fails when:** NaN gives NaN.

**Method:** Uses the libm absolute-value operation.

### min

**In plain words:** Chooses the smaller of two numbers. Use it to apply an upper limit.

**More detail:** The comparison chooses the smaller value to place an upper bound on a calculation. It uses a direct [floating-point](https://en.wikipedia.org/wiki/Floating-point_arithmetic) comparison rather than a special rule that always ignores NaN. If the first input is NaN or the values compare equal, it selects the second input, including that input’s zero sign.

**How it fits:** Use [max](#max) to apply a lower bound. Validate numbers with [is_finite](#is_finite) first when NaN must be rejected rather than selected around.

**Inputs:** `self`, `other`: numbers in the same unit; any floating-point values.

**Result:** Smaller value; other if self is NaN or values compare equal; a NaN other gives NaN.

**It fails when:** Never returns an error; NaN follows the stated selection rule.

**Method:** Compares the two values.

### max

**In plain words:** Chooses the larger of two numbers. Use it to apply a lower limit.

**More detail:** The comparison chooses the larger value to place a lower bound on a calculation. It uses a direct [floating-point](https://en.wikipedia.org/wiki/Floating-point_arithmetic) comparison, so equal values and a NaN first input select the second input. A NaN second input is returned, and the selected input’s zero sign is kept.

**How it fits:** Combine this with [min](#min) to limit a value at both ends. Use [is_nan](#is_nan) when the caller needs to handle undefined numbers explicitly.

**Inputs:** `self`, `other`: numbers in the same unit; any floating-point values.

**Result:** Larger value; other if self is NaN or values compare equal; a NaN other gives NaN.

**It fails when:** Never returns an error; NaN follows the stated selection rule.

**Method:** Compares the two values.

### floor

**In plain words:** Rounds down to a whole number. Use it to find the start of a counted interval.

**More detail:** The [floor function](https://en.wikipedia.org/wiki/Floor_and_ceiling_functions) moves a number down to the nearest integer value. For negative nonintegers it moves away from zero, so it differs from simply dropping the fractional part. The result stays in the floating-point type; no integer conversion or integer range check is performed.

**How it fits:** [julian_day](#julian_day) uses whole-day counting, and time calculations also use floor to wrap cycles. Apply [is_finite](#is_finite) before using a floor result as a finite count.

**Inputs:** `self`: number, no fixed unit; any floating-point value.

**Result:** Greatest integer value no greater than the input, in the same unit.

**It fails when:** NaN gives NaN; infinity stays infinite.

**Method:** Uses libm floor.

### sqrt

**In plain words:** Finds a number whose square is the input. Use it to recover a length from its squared value.

**More detail:** The [square root](https://en.wikipedia.org/wiki/Square_root) reverses squaring for a nonnegative magnitude. Positive infinity stays infinite and signed zero keeps its sign. Negative nonzero inputs return NaN directly rather than a model error.

**How it fits:** [powf](#powf) handles general powers. The square root also appears in [reindl_sky_diffuse](#reindl_sky_diffuse) when estimating the horizon brightness weight.

**Inputs:** `self`: number in a squared unit; at least 0 for a real result.

**Result:** Square root, in the square-root unit.

**It fails when:** A negative nonzero input or NaN gives NaN.

**Method:** Uses libm square root.

### powf

**In plain words:** Raises a number to a chosen power. Use it for a power-based model.

**More detail:** The operation evaluates a base raised to a real-valued exponent, called [exponentiation](https://en.wikipedia.org/wiki/Exponentiation). Negative bases need a suitable integer exponent for a real result. Very large or very small results can exceed the stored range, producing infinity or losing a tiny value to zero.

**How it fits:** Use [sqrt](#sqrt) for a square root and [exp](#exp) for powers of the natural growth base. Check the result with [is_finite](#is_finite) if range errors matter.

**Inputs:** `self`: base, unit chosen by the calculation; `e`: dimensionless exponent; any floating-point values, subject to the real-number power domain.

**Result:** Power result; units are the base unit raised to e.

**It fails when:** A negative base with a noninteger exponent gives NaN; zero with a negative exponent can give infinity; overflow can give infinity.

**Method:** Uses libm power.

### exp

**In plain words:** Finds the growth factor for a given amount of exponential growth. Use it for growth or decay models.

**More detail:** The [exponential function](https://en.wikipedia.org/wiki/Exponential_function) turns an amount of continuous growth or decay into a multiplier. A zero input gives one, positive inputs grow the multiplier and negative inputs shrink it toward zero. Large inputs can exceed the number format’s range, while very negative inputs can lose the tiny result to zero.

**How it fits:** [ln](#ln) reverses this operation for positive finite values. Use [exp_m1](#exp_m1) when the quantity needed is the small change from one.

**Inputs:** `self`: dimensionless exponent; any floating-point value.

**Result:** Dimensionless exponential value.

**It fails when:** NaN gives NaN; overflow gives infinity.

**Method:** Uses libm exponential.

### exp_m1

**In plain words:** Finds a small exponential change without losing the small difference. Use it when a growth factor is close to one.

**More detail:** This operation computes the [exponential function](https://en.wikipedia.org/wiki/Exponential_function) minus one without first rounding a value close to one. That retains small changes which a separate exponential and subtraction can lose. It improves numerical accuracy for small inputs, but large positive inputs can still overflow.

**How it fits:** Use [exp](#exp) when you need the full multiplier. [martin_ruiz_iam](#martin_ruiz_iam) uses this stable difference for small angle-loss terms.

**Inputs:** `self`: dimensionless exponent; any floating-point value.

**Result:** Dimensionless exponential value minus one.

**It fails when:** NaN gives NaN; overflow gives infinity.

**Method:** Uses libm expm1.

### ln

**In plain words:** Finds the exponent that produces a positive number with natural exponential growth. Use it to reverse an exponential calculation.

**More detail:** The [natural logarithm](https://en.wikipedia.org/wiki/Natural_logarithm) gives the continuous-growth exponent for a positive multiplier. It maps one to zero and turns multiplication of positive numbers into addition of their logarithms. Zero gives negative infinity and negative inputs give NaN, so useful finite results need positive finite inputs.

**How it fits:** [exp](#exp) performs the inverse growth calculation. Use [ln_1p](#ln_1p) when your multiplier is supplied as a small change from one.

**Inputs:** `self`: dimensionless number; greater than 0 for a finite result.

**Result:** Dimensionless natural logarithm.

**It fails when:** Negative input gives NaN; zero gives negative infinity; NaN gives NaN.

**Method:** Uses libm natural logarithm.

### ln_1p

**In plain words:** Finds the natural logarithm after adding one to a small change. Use it when that change is close to zero.

**More detail:** This operation finds the [natural logarithm](https://en.wikipedia.org/wiki/Natural_logarithm) of one plus the input without first rounding that sum. It preserves small changes that adding to one can hide. The input must be greater than minus one for a finite real result, and the operation returns special values directly outside that useful domain.

**How it fits:** This is the small-change companion to [ln](#ln). [exp_m1](#exp_m1) reverses it mathematically, subject to floating-point rounding.

**Inputs:** `self`: dimensionless change; greater than -1 for a finite result.

**Result:** Dimensionless natural logarithm of one plus the input.

**It fails when:** Input below -1 gives NaN; -1 gives negative infinity; NaN gives NaN.

**Method:** Uses libm log1p.

### sin

**In plain words:** Finds the sine of an angle. Use it to calculate direction or slope from an angle in radians.

**More detail:** The [sine](https://en.wikipedia.org/wiki/Sine_and_cosine) gives the signed vertical coordinate of a point on a unit circle. It accepts radians and returns a value between minus one and one for finite inputs. Converting or forming a very large angle can already lose the small directional detail before this operation runs.

**How it fits:** Use [radians](#radians) for degree inputs. [asin](#asin) recovers a principal angle, while [cos](#cos) gives the other circle coordinate.

**Inputs:** `self`: angle in radians; any finite value.

**Result:** Dimensionless angle ratio.

**It fails when:** NaN or infinite input gives NaN; tangent grows very large near odd quarter turns.

**Method:** Uses libm sine.

### cos

**In plain words:** Finds the cosine of an angle. Use it to calculate direction or slope from an angle in radians.

**More detail:** The [cosine](https://en.wikipedia.org/wiki/Sine_and_cosine) gives the horizontal coordinate of a point on a unit circle and measures directional alignment. It accepts radians and returns a value between minus one and one for finite inputs. A very large input angle can carry less useful directional precision because its stored spacing is large.

**How it fits:** Use [radians](#radians) before passing degree angles. [acos](#acos) reverses the principal-angle relation, as needed when converting [cos_angle_of_incidence](#cos_angle_of_incidence) into an entry angle.

**Inputs:** `self`: angle in radians; any finite value.

**Result:** Dimensionless angle ratio.

**It fails when:** NaN or infinite input gives NaN; tangent grows very large near odd quarter turns.

**Method:** Uses libm cosine.

### tan

**In plain words:** Finds the tangent of an angle. Use it to calculate direction or slope from an angle in radians.

**More detail:** The [tangent](https://en.wikipedia.org/wiki/Trigonometric_functions) is the sine divided by the cosine of a radian angle. It describes a slope and becomes very large near angles where the cosine vanishes. Near those directions small angle errors can make large slope changes, even when the result is finite.

**How it fits:** [atan](#atan) recovers a principal angle from a slope. Use [atan2](#atan2) with separate direction components to retain the direction’s quadrant.

**Inputs:** `self`: angle in radians; any finite value.

**Result:** Dimensionless angle ratio.

**It fails when:** NaN or infinite input gives NaN; tangent grows very large near odd quarter turns.

**Method:** Uses libm tangent.

### asin

**In plain words:** Finds an angle from its sine. Use it to turn a direction ratio into an angle.

**More detail:** The [inverse sine](https://en.wikipedia.org/wiki/Inverse_trigonometric_functions) chooses the angle between minus a quarter turn and a quarter turn whose sine matches the input. It returns radians and needs an input between minus one and one for a real result. Rounding outside that range gives NaN, so callers must deliberately bound values when the geometry warrants it.

**How it fits:** [sin](#sin) gives the forward relation. Use [degrees](#degrees) to express the returned angle in the units used by the solar model functions.

**Inputs:** `self`: dimensionless ratio; [-1, 1].

**Result:** Angle in radians; [-π/2, π/2].

**It fails when:** NaN gives NaN. A value outside [-1, 1] gives NaN.

**Method:** Uses libm inverse sine.

### acos

**In plain words:** Finds an angle from its cosine. Use it to turn a direction ratio into an angle.

**More detail:** The [inverse cosine](https://en.wikipedia.org/wiki/Inverse_trigonometric_functions) chooses the angle between zero and a half turn whose cosine matches the input. It returns radians and needs an input between minus one and one. Near either end, small errors in the cosine can cause larger angle errors, so finite output alone does not establish angular accuracy.

**How it fits:** Convert [cos_angle_of_incidence](#cos_angle_of_incidence) with this operation and then [degrees](#degrees) for the entry angle used by loss models. [cos](#cos) is the forward relation.

**Inputs:** `self`: dimensionless ratio; [-1, 1].

**Result:** Angle in radians; [0, π].

**It fails when:** NaN gives NaN. A value outside [-1, 1] gives NaN.

**Method:** Uses libm inverse cosine.

### atan

**In plain words:** Finds an angle from its tangent. Use it to turn a direction ratio into an angle.

**More detail:** The [inverse tangent](https://en.wikipedia.org/wiki/Inverse_trigonometric_functions) turns a slope into a principal radian angle between minus a quarter turn and a quarter turn. Any finite slope has a finite result, and infinite slopes reach the endpoint angles. A slope alone does not tell which of two opposite directions was intended.

**How it fits:** Use [tan](#tan) for the forward slope calculation. Use [atan2](#atan2) when you have both signed direction components and need the full quadrant.

**Inputs:** `self`: dimensionless ratio; any floating-point value.

**Result:** Angle in radians; [-π/2, π/2].

**It fails when:** NaN gives NaN. Infinite inputs give the corresponding ±π/2 limit.

**Method:** Uses libm inverse tangent.

### atan2

**In plain words:** Finds a direction from two coordinates. Use it when the direction can lie in any quarter of a circle.

**More detail:** The [two-argument inverse tangent](https://en.wikipedia.org/wiki/Atan2) reads the angle of a point from its separate horizontal and vertical components. It keeps the signs of both components to choose the correct quadrant within the stated radian interval. Signed zeros determine the axis convention, so a zero vector has a returned numerical angle but no unique physical direction.

**How it fits:** [atan](#atan) handles a slope without full quadrant information. Convert this result with [degrees](#degrees) when using the library’s degree-based geometry.

**Inputs:** `self`: y coordinate; `x`: x coordinate; same unit, any floating-point values.

**Result:** Angle in radians in [-π, π], with signed-zero conventions.

**It fails when:** A NaN coordinate gives NaN.

**Method:** Uses libm two-argument inverse tangent.

### radians

**In plain words:** Changes an angle from degrees to radians. Use it before the Float angle operations.

**More detail:** The conversion multiplies degrees by the stored ratio of pi to a half turn. A [radian](https://en.wikipedia.org/wiki/Radian) measures an angle by arc length divided by circle radius. The multiplication can round, and it does not wrap an angle into a single turn or check a model’s allowed range.

**How it fits:** Convert before calling [sin](#sin), [cos](#cos) or [tan](#tan). [degrees](#degrees) performs the opposite unit conversion.

**Inputs:** `self`: degrees; any floating-point value.

**Result:** Angle in radians.

**It fails when:** NaN gives NaN; infinite input stays infinite.

**Method:** Multiplies by the degrees-to-radians constant.

### degrees

**In plain words:** Changes an angle from radians to degrees. Use it to read a calculated angle in degrees.

**More detail:** The conversion multiplies radians by the stored ratio of a half turn to pi. It expresses the same direction in [degrees](https://en.wikipedia.org/wiki/Degree_(angle)) without wrapping it into a compass interval. The multiplication can round or overflow for an extremely large input.

**How it fits:** Use this after [acos](#acos) or [atan2](#atan2) when a model expects degrees. [radians](#radians) converts in the other direction.

**Inputs:** `self`: radians; any floating-point value.

**Result:** Angle in degrees.

**It fails when:** NaN gives NaN; overflow can give infinity.

**Method:** Multiplies by the radians-to-degrees constant.

### is_nan

**In plain words:** Checks whether a value marks an undefined number. Use it to detect a failed raw number operation.

**More detail:** This test identifies NaN, the [floating-point](https://en.wikipedia.org/wiki/Floating-point_arithmetic) marker for an undefined numerical result. It returns a boolean rather than trying equality, because NaN does not compare equal to itself. Infinity is not NaN and therefore gives false.

**How it fits:** Use [is_finite](#is_finite) when both NaN and infinity must be rejected. This test can help interpret domain failures from [sqrt](#sqrt) or [ln](#ln).

**Inputs:** `self`: number, any unit; any floating-point value.

**Result:** Boolean: true for NaN.

**It fails when:** Never fails.

**Method:** Uses the floating-point NaN test.

### is_finite

**In plain words:** Checks whether a value is an ordinary bounded number. Use it before you accept a raw calculation result.

**More detail:** This test accepts ordinary stored numbers, including signed zero and very small nonzero values. It rejects both infinity and NaN in the [floating-point format](https://en.wikipedia.org/wiki/Floating-point_arithmetic). A finite result can still be rounded or physically unsuitable, so this check does not establish a model’s range or accuracy.

**How it fits:** Use [is_nan](#is_nan) to distinguish undefined results from infinities. This broader check is useful after [powf](#powf) or [exp](#exp) when a calculation can overflow.

**Inputs:** `self`: number, any unit; any floating-point value.

**Result:** Boolean: false for NaN and infinity.

**It fails when:** Never fails.

**Method:** Uses the floating-point finiteness test.

## Numbers with an uncertainty in Java

This section is optional. Use it when your inputs have a known error. Plain calls do not change.

In Java, each in-scope function has a plain call and an uncertain call with the same name. The plain call takes `double` (or `float`) and returns a number. The uncertain call takes a `Measured` (value and standard deviation) for each input and returns an `UncertainResult` with `value()`, `stdDev()`, `gradient()` and `warnings()`.

```java
double plain = Solar.faimanTemperature(800.0, 25.0, 2.0, 25.0, 6.84);
UncertainResult measured = Solar.faimanTemperature(
    new Measured(800.0, 40.0), new Measured(25.0, 0.5), Measured.exact(2.0),
    Measured.exact(25.0), Measured.exact(6.84));
```

`measured.value()` equals `plain`. Near a corner or an input limit the result has a `near_limit` warning. At a jump, or where the C function gives an error, the call throws `SolarException` with the reason and the input.

## Numbers with an uncertainty, function by function

Each function below has an uncertain form with the same name (Rust: the `_u` suffix). It takes one measured number (value, `std_dev`) for each input, in the order of the plain call. The value of the result equals the plain result. A nominal value within 2 standard deviations of an input limit gives a result with a `near_limit` warning that names the input. A corner gives the result with the larger `+/-` and the same warning. At a jump the output is unavailable and the call gives the reason. Functions that are not in this list (`julian_day`, the `_batch` functions, `sapm_iam` and `table_iam`) take plain numbers only. For the method, read the [guide on numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

- `sandia_module_temperature`: limits that give a warning: poa_global in [0, the largest number]; wind_speed in [0, the largest number]; temp_air finite; a finite; b finite. No corner and no jump: one formula on the whole range.
- `sandia_cell_temperature`: limits that give a warning: poa_global in [0, the largest number]; wind_speed in [0, the largest number]; temp_air finite; a finite; b finite; delta_t finite. No corner and no jump: one formula on the whole range.
- `faiman_temperature`: limits that give a warning: poa_global in [0, the largest number]; wind_speed in [0, the largest number]; u1 in [0, the largest number]; temp_air finite. No corner and no jump: one formula on the whole range.
- `pvsyst_temperature`: limits that give a warning: poa_global in [0, the largest number]; wind_speed in [0, the largest number]; u_v in [0, the largest number]; alpha_absorption in [0, 1]; temp_air finite. No corner and no jump: one formula on the whole range.
- `ross_temperature`: limits that give a warning: poa_global in [0, the largest number]; temp_air finite. No corner and no jump: one formula on the whole range.
- `noct_simple_temperature`: limits that give a warning: poa_global in [0, the largest number]; transmittance_absorptance in [the smallest positive number, 1,]; temp_air finite. No corner and no jump: one formula on the whole range.
- `generic_linear_temperature`: limits that give a warning: poa_global in [0, the largest number]; wind_speed in [0, the largest number]; du_wind in [0, the largest number]; absorptance in [the smallest positive number, 1]; temp_air finite. No corner and no jump: one formula on the whole range.
- `haurwitz_ghi`: limits that give a warning: see the function doc. Corners and jumps: zenith >= 90: the formula to 0: corner or jump, step not yet calculated; the call gives a warning or marks the output unavailable.
- `ineichen_perez`: limits that give a warning: zenith in [0, T::from_f64(180.0]; linke_turbidity in [1, the largest number]; altitude in [T::from_f64(-1000.0), T::from_f64(10000.0]. Corners and jumps: zenith >= 90: the formula to 0; dni2 <= dni1 branch: corner or jump, step not yet calculated; the call gives a warning or marks the output unavailable.
- `clearness_index`: limits that give a warning: ghi in [0, the largest number]; zenith in [0, T::from_f64(180.0]. Corners and jumps: cos(zenith) floor 0.065; kt capped at 1: corner or jump, step not yet calculated; the call gives a warning or marks the output unavailable.
- `erbs_diffuse_fraction`: limits that give a warning: clearness_index in [0, 1]. Corners and jumps: kt = 0.22: 1 - 0.09 kt to the quartic: corner (warning); kt = 0.8: the quartic to the constant 0.165: corner (warning).
- `erbs`: limits that give a warning: see the function doc. Corners and jumps: zenith >= 87: the split to the fraction-only branch: corner or jump, step not yet calculated; the call gives a warning or marks the output unavailable.
- `boland_diffuse_fraction`: limits that give a warning: clearness_index in [0, 1]; a finite; b finite. No corner and no jump: one formula on the whole range.
- `boland`: limits that give a warning: see the function doc. No corner and no jump: one formula on the whole range.
- `orgill_hollands_diffuse_fraction`: limits that give a warning: clearness_index in [0, 1]. Corners and jumps: kt = 0.35: 1 - 0.249 kt to 1.557 - 1.84 kt: corner (warning); kt = 0.75: 1.557 - 1.84 kt to the constant 0.177: corner (warning).
- `orgill_hollands`: limits that give a warning: see the function doc. No corner and no jump: one formula on the whole range.
- `closure_dni`: limits that give a warning: ghi in [0, the largest number]; dhi in [0, ghi]; zenith in [0, T::from_f64(180.0]. Corners and jumps: zenith >= 90 branch: corner or jump, step not yet calculated; the call gives a warning or marks the output unavailable.
- `closure_ghi`: limits that give a warning: dni in [0, the largest number]; dhi in [0, the largest number]; zenith in [0, T::from_f64(180.0]. Corners and jumps: cos(zenith) clamped at 0: corner or jump, step not yet calculated; the call gives a warning or marks the output unavailable.
- `closure_dhi`: limits that give a warning: ghi in [0, the largest number]; dni in [0, the largest number]; zenith in [0, T::from_f64(180.0]. Corners and jumps: cos(zenith) clamped at 0; negative dhi branch: corner or jump, step not yet calculated; the call gives a warning or marks the output unavailable.
- `clearsky_index`: limits that give a warning: ghi in [0, the largest number]; clearsky_ghi in [0, the largest number]. Corners and jumps: ratio capped at max_index: corner or jump, step not yet calculated; the call gives a warning or marks the output unavailable.
- `delta_t`: limits that give a warning: year in [T::from_f64(-2000.0), T::from_f64(6000.0]. Corners and jumps: polynomial pieces at the year edges (-500, 500, 1600, 1700, 1800, 1860, 1900, 1920, 1941, 1961, 1986, 2005, 2050, 2150): corner or jump, step not yet calculated; the call gives a warning or marks the output unavailable.
- `cos_angle_of_incidence`: limits that give a warning: surface_tilt in [0, d180]; surface_azimuth in [-d360, d360]; solar_zenith in [0, d180]; solar_azimuth in [-d360, d360]. Corners and jumps: result clamped to [-1, 1]: corner or jump, step not yet calculated; the call gives a warning or marks the output unavailable.
- `relative_air_mass`: limits that give a warning: zenith in [0, T::from_f64(180.0]. Corners and jumps: zenith > 90 is an error (the domain edge): corner or jump, step not yet calculated; the call gives a warning or marks the output unavailable.
- `absolute_air_mass`: limits that give a warning: see the function doc. No corner and no jump: one formula on the whole range.
- `extraterrestrial_irradiance`: limits that give a warning: see the function doc. No corner and no jump: one formula on the whole range.
- `tracker_ideal_rotation`: limits that give a warning: see the function doc. No corner and no jump: one formula on the whole range.
- `tracker_rotation`: limits that give a warning: max_angle in [0, T::from_f64(90.0]; gcr in [0, 1]. Corners and jumps: zenith >= 90; backtrack when ratio < 1; clamp at max_angle: corner or jump, step not yet calculated; the call gives a warning or marks the output unavailable.
- `tracker_surface`: limits that give a warning: rotation in [T::from_f64(-180.0), T::from_f64(180.0]; axis_azimuth in [-d360, d360]. Corners and jumps: azimuth wrap at 0 and 360: corner or jump, step not yet calculated; the call gives a warning or marks the output unavailable.
- `profile_angle`: limits that give a warning: solar_zenith in [0, T::from_f64(180.0]; solar_azimuth in [-d360, d360]; surface_azimuth in [-d360, d360]. Corners and jumps: zenith > 90 is an error; cos(z) clamped at 0: corner or jump, step not yet calculated; the call gives a warning or marks the output unavailable.
- `masking_angle`: limits that give a warning: surface_tilt in [0, T::from_f64(90.0]; gcr in [0, 1]; slant_height in [0, 1]. No corner and no jump: one formula on the whole range.
- `row_shaded_fraction`: limits that give a warning: profile_angle in [0, T::from_f64(180.0]; surface_tilt in [0, T::from_f64(90.0]; gcr in [0, 1]. Corners and jumps: sum >= 180 or 0 branch; result clamped to [0, 1]: corner or jump, step not yet calculated; the call gives a warning or marks the output unavailable.
- `masked_sky_view_factor`: limits that give a warning: surface_tilt in [0, T::from_f64(90.0]; masking_angle in [0, T::from_f64(90.0]. No corner and no jump: one formula on the whole range.
- `ashrae_iam`: limits that give a warning: aoi in [0, T::from_f64(180.0]; b0 in [0, the largest number]. Corners and jumps: aoi >= 90 branch; result clamped at 0: corner or jump, step not yet calculated; the call gives a warning or marks the output unavailable.
- `martin_ruiz_iam`: limits that give a warning: aoi in [0, T::from_f64(180.0]. Corners and jumps: aoi >= 90 branch: corner or jump, step not yet calculated; the call gives a warning or marks the output unavailable.
- `physical_iam`: limits that give a warning: aoi in [0, T::from_f64(180.0]; n in [1, the largest number]; extinction in [0, the largest number]; thickness in [0, the largest number]. Corners and jumps: aoi >= 90 branch: corner or jump, step not yet calculated; the call gives a warning or marks the output unavailable.
- `schlick_iam`: limits that give a warning: aoi in [0, T::from_f64(180.0]. Corners and jumps: aoi >= 90 branch: corner or jump, step not yet calculated; the call gives a warning or marks the output unavailable.
- `solar_position`: limits that give a warning: see the function doc. Corners and jumps: topocentric hour angle and azimuth wrap: jump (output unavailable); refraction switches on at -(0.26667 + refraction): jump (output unavailable).
- `sun_rise_transit_set`: limits that give a warning: jd_0h_ut in [990_557.5, 3_912_880.5]. Corners and jumps: event moves to the next or previous day: jump (output unavailable).
- `hour_angle`: limits that give a warning: see the function doc. Corners and jumps: angle wraps at -180 and 180: jump (output unavailable).
- `analytic_sun_position`: limits that give a warning: see the function doc. Corners and jumps: cosine clamped to [-1, 1]: corner (warning); azimuth wraps at north (sin h = 0, south < 0): jump (output unavailable).
- `sunset_hour_angle`: limits that give a warning: see the function doc. Corners and jumps: polar day and night branches: corner (warning).
- `daily_extraterrestrial_horizontal`: limits that give a warning: see the function doc. Corners and jumps: polar day and night branches: corner (warning); integral clamped at 0: corner (warning).
- `spa_geocentric`: limits that give a warning: jd in [990_557.5, 3_912_880.5]; delta_t in [-8000.0, 8000.0]. Corners and jumps: longitude, right ascension and sidereal time wrap: jump (output unavailable); equation of time changes by 1440 minutes beyond +-20: jump (output unavailable).
- `spa_topocentric`: limits that give a warning: right_ascension finite; apparent_sidereal_time finite. No corner and no jump: one formula on the whole range.
- `unix_to_julian_day`: limits that give a warning: seconds finite. No corner and no jump: one formula on the whole range.
- `isotropic_sky_diffuse`: limits that give a warning: surface_tilt in [0, T::from_f64(180.0]; dhi in [0, the largest number]. No corner and no jump: one formula on the whole range.
- `ground_diffuse`: limits that give a warning: surface_tilt in [0, T::from_f64(180.0]; ghi in [0, the largest number]; albedo in [0, 1]. No corner and no jump: one formula on the whole range.
- `beam_component`: limits that give a warning: dni in [0, the largest number]. Corners and jumps: cos(aoi) clamped at 0: corner or jump, step not yet calculated; the call gives a warning or marks the output unavailable.
- `hay_davies_sky_diffuse`: limits that give a warning: dni in [0, the largest number]; dhi in [0, the largest number]. Corners and jumps: cos(zenith) floor 0.01745; cos(aoi) clamped at 0: corner or jump, step not yet calculated; the call gives a warning or marks the output unavailable.
- `reindl_sky_diffuse`: limits that give a warning: dni in [0, the largest number]; ghi in [0, the largest number]; dhi in [0, the largest number]. Corners and jumps: cos(zenith) floor 0.01745; result clamped at 0: corner or jump, step not yet calculated; the call gives a warning or marks the output unavailable.
- `klucher_sky_diffuse`: limits that give a warning: ghi in [0, the largest number]; dhi in [0, the largest number]. Corners and jumps: result clamped at 0: corner or jump, step not yet calculated; the call gives a warning or marks the output unavailable.
- `king_sky_diffuse`: limits that give a warning: see the function doc. Corners and jumps: result clamped at 0: corner or jump, step not yet calculated; the call gives a warning or marks the output unavailable.
- `airmass_kasten1966`: limits that give a warning: zenith in [0, 90]. No corner and no jump: one formula on the whole range. The C library has `rm_solar_airmass_kasten1966_u` and `rm_solar_airmass_kasten1966_propagate` (and the `_f32` forms) for it.
- `perez_components`: limits that give a warning: dni, dhi and airmass_absolute in [0, the largest number]. Corners and jumps: the clamps of the cosine, of F1, of the cosine of the zenith are corners; each bound of the sky clearness bins is a jump, and the outputs are unavailable with a reason when a bound is within 2 standard deviations. The C library has `rm_solar_perez_components_u` and `rm_solar_perez_components_propagate` (`f64` only) for it.

### call_batch

**In plain words:** Runs one function of the bulk table on many rows of numbers (f64) with one call. Use it when you have a large table and do not want one call for each row.

**More detail:** The call goes over each row, takes the inputs of that row, and runs the plain function on them. A bad row gets NaN and a code that is not 0, and the next rows still run. This is a form of [batch processing](https://en.wikipedia.org/wiki/Batch_processing).

**How it fits:** Use [call_batch_f32](#call_batch_f32) for single precision. Find the number of a function with [function_by_name](#function_by_name).

**Inputs:** The number of the function, one array for each input of the function (an array of length 1 is used for every row), the result array and the status array.

**Result:** The results and one status code for each row; 0 is a good row.

**It fails when:** The function is unknown or an array has a wrong length. A bad row does not fail the call: it has NaN and a code that is not 0.

**Method:** Each row uses the plain function of the same name. Sources: a bulk call has no formula of its own; each row is the plain function, so the sources are those of that function (see its own entry and spec/bulk.yaml).

**Sources:** definition; method: `docs/methods/bulk.md#call_batch`.

**Example:** `println!("{:?}", ricemath_solar::bulk::function_by_name("ross_temperature").map(|f| f.id));` prints Some(5).

Read the [guide to bulk data](../guide/bulk-data.md) for examples, status codes and threads.

### call_batch_f32

**In plain words:** Runs one function of the bulk table on many rows of numbers (f32) with one call. Use it when your table is in single precision.

**More detail:** It works as the f64 call, with single precision numbers. Each row has the bits of the plain function in [single precision](https://en.wikipedia.org/wiki/Single-precision_floating-point_format). A bad row gets NaN and a code that is not 0.

**How it fits:** Use [call_batch](#call_batch) for double precision. Find the number of a function with [function_by_id](#function_by_id).

**Inputs:** The number of the function, one array for each input of the function (an array of length 1 is used for every row), the result array and the status array.

**Result:** The results and one status code for each row; 0 is a good row.

**It fails when:** The function is unknown or an array has a wrong length. A bad row does not fail the call: it has NaN and a code that is not 0.

**Method:** Each row uses the plain function of the same name. Sources: a bulk call has no formula of its own; each row is the plain function, so the sources are those of that function (see its own entry and spec/bulk.yaml).

**Sources:** definition; method: `docs/methods/bulk.md#call_batch_f32`.

**Example:** `println!("{:?}", ricemath_solar::bulk::function_by_name("ross_temperature").map(|f| f.inputs.len()));` prints Some(3).

### call_batch_stats

**In plain words:** Runs one function of the bulk table on many rows (f64) and, in the same pass, makes statistics of the results: count, failed rows, mean, standard deviation, smallest and largest with their row, rows below and above limits, a histogram, and a summary for each group. The result column can be left out, so a very large table needs no storage for it.

**More detail:** Each row has the result of the plain function, and the statistics are made as [running statistics](https://en.wikipedia.org/wiki/Algorithms_for_calculating_variance) in one pass. A failed row is counted and left out of every other statistic. The statistics describe the results of the formula, not the uncertainty of the inputs. A percentile from a histogram is a range between two bin edges. A first row number lets a file in chunks keep the row numbers of the whole file, and the same statistics continue over the chunks. Two statistics of the same form from parts of the rows can be merged, so each thread can do a part.

**How it fits:** Use [call_batch](#call_batch) when you need only the results. Use [call_batch_stats_f32](#call_batch_stats_f32) for single precision, and C users call `rm_solar_bulk_call_stats`. Python users give the keywords `summary`, `limits`, `histogram`, `groups`, `values`, `first_row` and `statistics` to `call_array` or `call_batch`; sources are those of this function.

**Inputs:** The number of the function, one array for each input, an optional result array, the status array, the number of the first row, and the statistics to fill (`BulkStatistics`).

**Result:** The status codes, the results if an array is given, and the filled statistics.

**It fails when:** The function is unknown, an array has a wrong length, or a group number is out of range. Nothing is written then.

**Method:** The mean and the sum of squares use a one-value update and a pairwise merge that this repository derives (docs/methods/bulk.md).

**Sources:** Welford 1962 (not read); Chan 1983 (not read); method: `docs/methods/bulk.md#call_batch_stats`.

**C:** `rm_solar_bulk_call_stats` (and `_f32`) is the C form, with a pointer to a `rm_solar_bulk_stats` whose first field is its own size (NULL means no statistics); `rm_solar_bulk_stats_merge` merges two structures. It calls this function, so the method and the Sources are the same. The statistics describe the results of the formula, not the uncertainty of the inputs; a failed row is counted and left out; a percentile from a histogram is a range between two bin edges. See `docs/c-api.md`.

**Example:** `println!("{:?}", ricemath_solar::bulk::function_by_name("ross_temperature").map(|f| f.outputs.len()));` prints Some(1).

### call_batch_stats_f32

**In plain words:** The single precision form of [call_batch_stats](#call_batch_stats). Use it when your table is in f32.

**More detail:** Each result is widened to f64 (exact) for the [running statistics](https://en.wikipedia.org/wiki/Algorithms_for_calculating_variance). The rules of the f64 form apply.

**How it fits:** Use [call_batch_stats](#call_batch_stats) for double precision.

**Inputs:** As the f64 form, with f32 arrays.

**Result:** The status codes, the results if an array is given, and the filled statistics.

**It fails when:** As the f64 form.

**Method:** Same as [call_batch_stats](#call_batch_stats).

**Example:** `println!("{:?}", ricemath_solar::bulk::function_by_name("ross_temperature").map(|f| f.inputs.len()));` prints Some(3).

### function_by_id

**In plain words:** Finds a function of the bulk table by its number. Use it to read the input names of a function.

**More detail:** The table is a list of functions, each with a number, a name and the names of its inputs and results. The call looks for the number in the list, like a [lookup table](https://en.wikipedia.org/wiki/Lookup_table). It gives nothing when no function has the number.

**How it fits:** Use [function_by_name](#function_by_name) to look up by name. Pass the number to [call_batch](#call_batch).

**Inputs:** The number of the function, one array for each input of the function (an array of length 1 is used for every row), the result array and the status array.

**Result:** The results and one status code for each row; 0 is a good row.

**It fails when:** The function is unknown or an array has a wrong length. A bad row does not fail the call: it has NaN and a code that is not 0.

**Method:** Each row uses the plain function of the same name. Sources: a bulk call has no formula of its own; each row is the plain function, so the sources are those of that function (see its own entry and spec/bulk.yaml).

**Sources:** definition; method: `docs/methods/bulk.md#function_by_id`.

**Example:** `println!("{:?}", ricemath_solar::bulk::function_by_id(1).map(|f| f.id));` prints Some(1).

### function_by_name

**In plain words:** Finds a function of the bulk table by its name. Use it to get the number that a bulk call needs.

**More detail:** The table is a list of functions, each with a number, a name and the names of its inputs and results. The call looks for the name in the list, like a [lookup table](https://en.wikipedia.org/wiki/Lookup_table). It gives nothing when no function has the name.

**How it fits:** Use [function_by_id](#function_by_id) to look up by number. Pass the number to [call_batch](#call_batch).

**Inputs:** The number of the function, one array for each input of the function (an array of length 1 is used for every row), the result array and the status array.

**Result:** The results and one status code for each row; 0 is a good row.

**It fails when:** The function is unknown or an array has a wrong length. A bad row does not fail the call: it has NaN and a code that is not 0.

**Method:** Each row uses the plain function of the same name. Sources: a bulk call has no formula of its own; each row is the plain function, so the sources are those of that function (see its own entry and spec/bulk.yaml).

**Sources:** definition; method: `docs/methods/bulk.md#function_by_name`.

**Example:** `println!("{:?}", ricemath_solar::bulk::function_by_name("nothing").map(|f| f.id));` prints None.

## Whole tasks in one call

### panel_energy_day

**In plain words:** Gives the clear-sky energy that one panel receives in one day, in one record. Use it when you want the answer for a whole task and not the small functions one by one.

**More detail:** For each step of the day the call finds the Sun, the clear-sky sunlight, and the parts on the tilted plane (direct, sky diffuse and ground reflected), like the [solar irradiance](https://en.wikipedia.org/wiki/Solar_irradiance) of a day. It adds the steps and gives energies in Wh/m2, the peak, the hours of sun and the output of the panel in kWh. It is a clear sky only: no clouds, no temperature, wiring or inverter loss. A real day gives less. Available in Rust, C, WebAssembly, Python, Java, MATLAB and both Excel add-ins.

**How it fits:** It calls [solar_position](#solar_position), [ineichen_perez](#ineichen_perez), [beam_component](#beam_component), [hay_davies_sky_diffuse](#hay_davies_sky_diffuse) and [ground_diffuse](#ground_diffuse). There is no form for uncertain numbers; to see the effect of `linke_turbidity`, call two times with the value plus and minus its standard deviation.

**Inputs:** The date, the offset from UTC in hours, the site, the panel (tilt, azimuth, area in m2, efficiency), the sky (Linke turbidity, albedo, solar constant in W/m2, delta_t in s) and the number of steps (24 to 86400).

**Result:** `beam`, `sky_diffuse`, `ground_reflected`, `plane_energy`, `horizontal_energy` (Wh/m2), `peak_irradiance` (W/m2), `peak_hour`, `sun_hours` and `output_kwh`.

**It fails when:** An input is outside its range, NaN or infinite; the error names the argument. A polar night is not an error: the energies are 0 and `peak_hour` is None.

**Method:** The parts are the plain functions named above. Sources: those functions (see their entries and spec/whole_task.yaml).

**Sources:** definition; method: `docs/methods/whole_task.md#panel_energy_day`.

**Language bindings:** Fortran uses `rm_solar_panel_energy_day`; R and Perl use `panel_energy_day`. Perl returns a hash; R returns a named numeric vector. Both expose `has_peak_hour` to identify polar night. Go exposes the component calculations separately (see docs/language-coverage.md).

**Example:** For latitude 48, longitude 11, 2026-06-21, tilt 30, azimuth 180, Linke turbidity 3 and 1440 steps, `plane_energy` is about 8262.16 Wh/m2 and `output_kwh` is about 16.52 for 10 m2 at 0.2.

**Bulk call in other languages**

R, MATLAB, Go, JavaScript (WebAssembly), Java, C# and Fortran also have a bulk call for a whole column, with the same table, status codes and rule for an input of length 1. Statistics of the results in the same call are done in Rust, C, Perl, Python, R, MATLAB, Go, JavaScript, Java, C# and Fortran; Ada, Perl, COBOL and Excel list them as missing. Read the [guide to bulk data](../guide/bulk-data.md) for each language.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-solar/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-solar/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
