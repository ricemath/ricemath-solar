# Solar calculation guides

Compute solar position in degrees, irradiance in W/m² and photovoltaic temperature in °C with the task guides below.

## What you can compute

These task groups follow the [README](../../README.md).

- [Convert calendar dates and Unix time to Julian day](julian-day-from-calendar-date.md): Convert calendar dates or Unix seconds to Julian day with the crate's calendar convention.
- [Compute solar zenith, azimuth and equation of time with SPA](solar-position-spa.md): Use Reda and Andreas SPA with a site and caller-supplied delta-T.
- [Compute incidence angle, air mass and extraterrestrial irradiance](air-mass-and-extraterrestrial-irradiance.md): Compute incidence cosine, Kasten and Young optical air mass and Spencer extraterrestrial DNI.
- [Compute clear-sky GHI, DNI and DHI](clear-sky-irradiance.md): Choose Haurwitz GHI or Ineichen and Perez clear-sky components.
- [Decompose global horizontal irradiance with Erbs](erbs-irradiance-decomposition.md): Estimate DNI and DHI from GHI with the Erbs, Klein and Duffie correlation.
- [Transpose irradiance to a tilted plane](irradiance-on-a-tilted-plane.md): Sum beam, ground reflection and isotropic or Hay-Davies sky diffuse irradiance.
- [Compute incidence angle modifiers](incidence-angle-modifiers.md): Choose ASHRAE, Martin and Ruiz, or physical Fresnel and Beer–Lambert angular losses.
- [Find sunrise, sunset and day length](sunrise-sunset-and-day-length.md): Get sunrise, transit and sunset as UT day fractions, with the delta-T estimate they need.
- [Compute photovoltaic module and cell temperature](photovoltaic-cell-temperature.md): Use Sandia, Faiman or PVsyst with caller-supplied thermal coefficients.

## Which function do I need?

| Question or synonym | Root function(s) | Guide |
|---|---|---|
| How do I convert a calendar date, UTC timestamp or Unix epoch seconds to Julian day (JD)? | `julian_day`, `unix_to_julian_day` | [Julian day](julian-day-from-calendar-date.md) |
| Where is the Sun: solar position, zenith, elevation or compass azimuth? | `solar_position` | [SPA solar position](solar-position-spa.md) |
| How do I get equation of time, declination or geocentric coordinates, or reuse them across sites? | `spa_geocentric`, `spa_topocentric` | [SPA stages](solar-position-spa.md) |
| What is the angle-of-incidence (AOI) cosine on a panel? | `cos_angle_of_incidence` | [Beam geometry](air-mass-and-extraterrestrial-irradiance.md) |
| What is optical air mass (AM), relative or pressure-corrected absolute? | `relative_air_mass`, `absolute_air_mass` | [Kasten and Young air mass](air-mass-and-extraterrestrial-irradiance.md) |
| What is extraterrestrial radiation or top-of-atmosphere direct normal irradiance? | `extraterrestrial_irradiance` | [Spencer irradiance](air-mass-and-extraterrestrial-irradiance.md) |
| What is cloud-free or clear-sky global horizontal irradiance (GHI)? | `haurwitz_ghi` | [Haurwitz clear sky](clear-sky-irradiance.md) |
| How do I estimate clear-sky direct normal (DNI) and diffuse horizontal irradiance (DHI)? | `ineichen_perez` | [Ineichen and Perez clear sky](clear-sky-irradiance.md) |
| I have measured GHI; how do I split direct and diffuse radiation, or find clearness index and diffuse fraction? | `erbs`, `clearness_index`, `erbs_diffuse_fraction` | [Erbs decomposition](erbs-irradiance-decomposition.md) |
| How much irradiance reaches a tilted panel or plane of array (POA)? | `beam_component`, `isotropic_sky_diffuse`, `hay_davies_sky_diffuse`, `ground_diffuse` | [Tilted-plane transposition](irradiance-on-a-tilted-plane.md) |
| How do I estimate incidence angle modifier (IAM), angular transmission or optical angular losses? | `ashrae_iam`, `martin_ruiz_iam`, `physical_iam` | [Incidence angle modifiers](incidence-angle-modifiers.md) |
| When are sunrise, solar noon and sunset, or how long is the day? | `sun_rise_transit_set`, `sunset_hour_angle`, `delta_t` | [Sunrise and sunset](sunrise-sunset-and-day-length.md) |
| How hot is a PV module or solar cell given irradiance, air temperature and wind? | `sandia_module_temperature`, `sandia_cell_temperature`, `faiman_temperature`, `pvsyst_temperature` | [PV module and cell temperature](photovoltaic-cell-temperature.md) |

All README task groups have pages. Each page gives input units, ranges, errors, validation limits and a runnable example. The [README function table](../../README.md#find-a-function-by-quantity) also lists every root function. The [specifications](../../spec/) and [validation report](../validation-report.json) define the supported domains and numerical checks.
