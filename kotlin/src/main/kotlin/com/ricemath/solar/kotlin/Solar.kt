// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.
// Change the Java package or the generator, then run the generator again.

package com.ricemath.solar.kotlin

import com.ricemath.solar.Solar as JavaSolar

/**
 * Calls rm_solar_julian_day.
 *
 * C function: `rm_solar_julian_day`.
 * @param year year; see the user page for units and ranges
 * @param month month; see the user page for units and ranges
 * @param day day; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun julianDay(year: Int, month: Int, day: Double): Double =
    JavaSolar.julianDay(year, month, day)

/**
 * Calls rm_solar_unix_to_julian_day.
 *
 * C function: `rm_solar_unix_to_julian_day`.
 * @param seconds seconds; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun unixToJulianDay(seconds: Double): Double =
    JavaSolar.unixToJulianDay(seconds)

/**
 * Calls rm_solar_spa_geocentric.
 *
 * C function: `rm_solar_spa_geocentric`.
 * @param jd jd; see the user page for units and ranges
 * @param deltaT delta t; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun spaGeocentric(jd: Double, deltaT: Double): Geocentric =
    JavaSolar.spaGeocentric(jd, deltaT)

/**
 * Calls rm_solar_spa_topocentric.
 *
 * C function: `rm_solar_spa_topocentric`.
 * @param geocentric geocentric; see the user page for units and ranges
 * @param site site; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun spaTopocentric(geocentric: Geocentric, site: Site): Topocentric =
    JavaSolar.spaTopocentric(geocentric, site)

/**
 * Calls rm_solar_solar_position.
 *
 * C function: `rm_solar_solar_position`.
 * @param jd jd; see the user page for units and ranges
 * @param deltaT delta t; see the user page for units and ranges
 * @param site site; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun solarPosition(jd: Double, deltaT: Double, site: Site): Topocentric =
    JavaSolar.solarPosition(jd, deltaT, site)

/**
 * Calls rm_solar_panel_energy_day: the clear-sky energy of a panel in one local day, in one record.
 *
 * C function: `rm_solar_panel_energy_day`.
 * @param year year; see the user page for units and ranges
 * @param month month; see the user page for units and ranges
 * @param day day; see the user page for units and ranges
 * @param utcOffsetHours local time minus UTC in hours
 * @param site site; see the user page for units and ranges
 * @param panel panel; see the user page for units and ranges
 * @param sky clear sky; see the user page for units and ranges
 * @param steps steps in the day, 24 to 86400
 * @return the calculated record, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun panelEnergyDay(year: Int, month: Int, day: Int, utcOffsetHours: Double, site: Site, panel: Panel, sky: ClearSky, steps: Int): PanelEnergyDay =
    JavaSolar.panelEnergyDay(year, month, day, utcOffsetHours, site, panel, sky, steps)

/**
 * Calls rm_solar_cos_angle_of_incidence.
 *
 * C function: `rm_solar_cos_angle_of_incidence`.
 * @param surfaceTilt surface tilt; see the user page for units and ranges
 * @param surfaceAzimuth surface azimuth; see the user page for units and ranges
 * @param solarZenith solar zenith; see the user page for units and ranges
 * @param solarAzimuth solar azimuth; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun cosAngleOfIncidence(surfaceTilt: Double, surfaceAzimuth: Double, solarZenith: Double, solarAzimuth: Double): Double =
    JavaSolar.cosAngleOfIncidence(surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth)

/**
 * Calls rm_solar_cos_angle_of_incidence_f32.
 *
 * C function: `rm_solar_cos_angle_of_incidence_f32`.
 * @param surfaceTilt surface tilt; see the user page for units and ranges
 * @param surfaceAzimuth surface azimuth; see the user page for units and ranges
 * @param solarZenith solar zenith; see the user page for units and ranges
 * @param solarAzimuth solar azimuth; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun cosAngleOfIncidence(surfaceTilt: Float, surfaceAzimuth: Float, solarZenith: Float, solarAzimuth: Float): Float =
    JavaSolar.cosAngleOfIncidence(surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth)

/**
 * Calls rm_solar_relative_air_mass.
 *
 * C function: `rm_solar_relative_air_mass`.
 * @param zenith zenith; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun relativeAirMass(zenith: Double): Double =
    JavaSolar.relativeAirMass(zenith)

/**
 * Calls rm_solar_relative_air_mass_f32.
 *
 * C function: `rm_solar_relative_air_mass_f32`.
 * @param zenith zenith; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun relativeAirMass(zenith: Float): Float =
    JavaSolar.relativeAirMass(zenith)

/**
 * Calls rm_solar_absolute_air_mass.
 *
 * C function: `rm_solar_absolute_air_mass`.
 * @param relativeAirMass relative air mass; see the user page for units and ranges
 * @param pressure pressure; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun absoluteAirMass(relativeAirMass: Double, pressure: Double): Double =
    JavaSolar.absoluteAirMass(relativeAirMass, pressure)

/**
 * Calls rm_solar_absolute_air_mass_f32.
 *
 * C function: `rm_solar_absolute_air_mass_f32`.
 * @param relativeAirMass relative air mass; see the user page for units and ranges
 * @param pressure pressure; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun absoluteAirMass(relativeAirMass: Float, pressure: Float): Float =
    JavaSolar.absoluteAirMass(relativeAirMass, pressure)

/**
 * Calls rm_solar_extraterrestrial_irradiance.
 *
 * C function: `rm_solar_extraterrestrial_irradiance`.
 * @param dayOfYear day of year; see the user page for units and ranges
 * @param solarConstant solar constant; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun extraterrestrialIrradiance(dayOfYear: Double, solarConstant: Double): Double =
    JavaSolar.extraterrestrialIrradiance(dayOfYear, solarConstant)

/**
 * Calls rm_solar_extraterrestrial_irradiance_f32.
 *
 * C function: `rm_solar_extraterrestrial_irradiance_f32`.
 * @param dayOfYear day of year; see the user page for units and ranges
 * @param solarConstant solar constant; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun extraterrestrialIrradiance(dayOfYear: Float, solarConstant: Float): Float =
    JavaSolar.extraterrestrialIrradiance(dayOfYear, solarConstant)

/**
 * Calls rm_solar_haurwitz_ghi.
 *
 * C function: `rm_solar_haurwitz_ghi`.
 * @param zenith zenith; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun haurwitzGhi(zenith: Double): Double =
    JavaSolar.haurwitzGhi(zenith)

/**
 * Calls rm_solar_haurwitz_ghi_f32.
 *
 * C function: `rm_solar_haurwitz_ghi_f32`.
 * @param zenith zenith; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun haurwitzGhi(zenith: Float): Float =
    JavaSolar.haurwitzGhi(zenith)

/**
 * Calls rm_solar_ineichen_perez.
 *
 * C function: `rm_solar_ineichen_perez`.
 * @param zenith zenith; see the user page for units and ranges
 * @param airMass air mass; see the user page for units and ranges
 * @param linkeTurbidity linke turbidity; see the user page for units and ranges
 * @param altitude altitude; see the user page for units and ranges
 * @param dniExtra dni extra; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun ineichenPerez(zenith: Double, airMass: Double, linkeTurbidity: Double, altitude: Double, dniExtra: Double): Components =
    JavaSolar.ineichenPerez(zenith, airMass, linkeTurbidity, altitude, dniExtra)

/**
 * Calls rm_solar_ineichen_perez_f32.
 *
 * C function: `rm_solar_ineichen_perez_f32`.
 * @param zenith zenith; see the user page for units and ranges
 * @param airMass air mass; see the user page for units and ranges
 * @param linkeTurbidity linke turbidity; see the user page for units and ranges
 * @param altitude altitude; see the user page for units and ranges
 * @param dniExtra dni extra; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun ineichenPerez(zenith: Float, airMass: Float, linkeTurbidity: Float, altitude: Float, dniExtra: Float): ComponentsF32 =
    JavaSolar.ineichenPerez(zenith, airMass, linkeTurbidity, altitude, dniExtra)

/**
 * Calls rm_solar_clearness_index.
 *
 * C function: `rm_solar_clearness_index`.
 * @param ghi ghi; see the user page for units and ranges
 * @param zenith zenith; see the user page for units and ranges
 * @param dniExtra dni extra; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun clearnessIndex(ghi: Double, zenith: Double, dniExtra: Double): Double =
    JavaSolar.clearnessIndex(ghi, zenith, dniExtra)

/**
 * Calls rm_solar_clearness_index_f32.
 *
 * C function: `rm_solar_clearness_index_f32`.
 * @param ghi ghi; see the user page for units and ranges
 * @param zenith zenith; see the user page for units and ranges
 * @param dniExtra dni extra; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun clearnessIndex(ghi: Float, zenith: Float, dniExtra: Float): Float =
    JavaSolar.clearnessIndex(ghi, zenith, dniExtra)

/**
 * Calls rm_solar_airmass_kasten1966.
 *
 * C function: `rm_solar_airmass_kasten1966`.
 * @param zenith zenith; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun airmassKasten1966(zenith: Double): Double =
    JavaSolar.airmassKasten1966(zenith)

/**
 * Calls rm_solar_airmass_kasten1966_f32.
 *
 * C function: `rm_solar_airmass_kasten1966_f32`.
 * @param zenith zenith; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun airmassKasten1966(zenith: Float): Float =
    JavaSolar.airmassKasten1966(zenith)

/**
 * Calls rm_solar_disc_kn.
 *
 * C function: `rm_solar_disc_kn`.
 * @param kt kt; see the user page for units and ranges
 * @param airmass airmass; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun discKn(kt: Double, airmass: Double): Double =
    JavaSolar.discKn(kt, airmass)

/**
 * Calls rm_solar_disc_kn_f32.
 *
 * C function: `rm_solar_disc_kn_f32`.
 * @param kt kt; see the user page for units and ranges
 * @param airmass airmass; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun discKn(kt: Float, airmass: Float): Float =
    JavaSolar.discKn(kt, airmass)

/**
 * Calls rm_solar_disc.
 *
 * C function: `rm_solar_disc`.
 * @param ghi ghi; see the user page for units and ranges
 * @param zenith zenith; see the user page for units and ranges
 * @param i0Normal i0 normal; see the user page for units and ranges
 * @param airmassAbsolute airmass absolute; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun disc(ghi: Double, zenith: Double, i0Normal: Double, airmassAbsolute: Double): Double =
    JavaSolar.disc(ghi, zenith, i0Normal, airmassAbsolute)

/**
 * Calls rm_solar_disc_f32.
 *
 * C function: `rm_solar_disc_f32`.
 * @param ghi ghi; see the user page for units and ranges
 * @param zenith zenith; see the user page for units and ranges
 * @param i0Normal i0 normal; see the user page for units and ranges
 * @param airmassAbsolute airmass absolute; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun disc(ghi: Float, zenith: Float, i0Normal: Float, airmassAbsolute: Float): Float =
    JavaSolar.disc(ghi, zenith, i0Normal, airmassAbsolute)

/**
 * Calls rm_solar_erbs_diffuse_fraction.
 *
 * C function: `rm_solar_erbs_diffuse_fraction`.
 * @param clearnessIndex clearness index; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun erbsDiffuseFraction(clearnessIndex: Double): Double =
    JavaSolar.erbsDiffuseFraction(clearnessIndex)

/**
 * Calls rm_solar_erbs_diffuse_fraction_f32.
 *
 * C function: `rm_solar_erbs_diffuse_fraction_f32`.
 * @param clearnessIndex clearness index; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun erbsDiffuseFraction(clearnessIndex: Float): Float =
    JavaSolar.erbsDiffuseFraction(clearnessIndex)

/**
 * Calls rm_solar_erbs.
 *
 * C function: `rm_solar_erbs`.
 * @param ghi ghi; see the user page for units and ranges
 * @param zenith zenith; see the user page for units and ranges
 * @param dniExtra dni extra; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun erbs(ghi: Double, zenith: Double, dniExtra: Double): Components =
    JavaSolar.erbs(ghi, zenith, dniExtra)

/**
 * Calls rm_solar_erbs_f32.
 *
 * C function: `rm_solar_erbs_f32`.
 * @param ghi ghi; see the user page for units and ranges
 * @param zenith zenith; see the user page for units and ranges
 * @param dniExtra dni extra; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun erbs(ghi: Float, zenith: Float, dniExtra: Float): ComponentsF32 =
    JavaSolar.erbs(ghi, zenith, dniExtra)

/**
 * Calls rm_solar_isotropic_sky_diffuse.
 *
 * C function: `rm_solar_isotropic_sky_diffuse`.
 * @param surfaceTilt surface tilt; see the user page for units and ranges
 * @param dhi dhi; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun isotropicSkyDiffuse(surfaceTilt: Double, dhi: Double): Double =
    JavaSolar.isotropicSkyDiffuse(surfaceTilt, dhi)

/**
 * Calls rm_solar_isotropic_sky_diffuse_f32.
 *
 * C function: `rm_solar_isotropic_sky_diffuse_f32`.
 * @param surfaceTilt surface tilt; see the user page for units and ranges
 * @param dhi dhi; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun isotropicSkyDiffuse(surfaceTilt: Float, dhi: Float): Float =
    JavaSolar.isotropicSkyDiffuse(surfaceTilt, dhi)

/**
 * Calls rm_solar_ground_diffuse.
 *
 * C function: `rm_solar_ground_diffuse`.
 * @param surfaceTilt surface tilt; see the user page for units and ranges
 * @param ghi ghi; see the user page for units and ranges
 * @param albedo albedo; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun groundDiffuse(surfaceTilt: Double, ghi: Double, albedo: Double): Double =
    JavaSolar.groundDiffuse(surfaceTilt, ghi, albedo)

/**
 * Calls rm_solar_ground_diffuse_f32.
 *
 * C function: `rm_solar_ground_diffuse_f32`.
 * @param surfaceTilt surface tilt; see the user page for units and ranges
 * @param ghi ghi; see the user page for units and ranges
 * @param albedo albedo; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun groundDiffuse(surfaceTilt: Float, ghi: Float, albedo: Float): Float =
    JavaSolar.groundDiffuse(surfaceTilt, ghi, albedo)

/**
 * Calls rm_solar_beam_component.
 *
 * C function: `rm_solar_beam_component`.
 * @param surfaceTilt surface tilt; see the user page for units and ranges
 * @param surfaceAzimuth surface azimuth; see the user page for units and ranges
 * @param solarZenith solar zenith; see the user page for units and ranges
 * @param solarAzimuth solar azimuth; see the user page for units and ranges
 * @param dni dni; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun beamComponent(surfaceTilt: Double, surfaceAzimuth: Double, solarZenith: Double, solarAzimuth: Double, dni: Double): Double =
    JavaSolar.beamComponent(surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, dni)

/**
 * Calls rm_solar_beam_component_f32.
 *
 * C function: `rm_solar_beam_component_f32`.
 * @param surfaceTilt surface tilt; see the user page for units and ranges
 * @param surfaceAzimuth surface azimuth; see the user page for units and ranges
 * @param solarZenith solar zenith; see the user page for units and ranges
 * @param solarAzimuth solar azimuth; see the user page for units and ranges
 * @param dni dni; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun beamComponent(surfaceTilt: Float, surfaceAzimuth: Float, solarZenith: Float, solarAzimuth: Float, dni: Float): Float =
    JavaSolar.beamComponent(surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, dni)

/**
 * Calls rm_solar_hay_davies_sky_diffuse.
 *
 * C function: `rm_solar_hay_davies_sky_diffuse`.
 * @param surfaceTilt surface tilt; see the user page for units and ranges
 * @param surfaceAzimuth surface azimuth; see the user page for units and ranges
 * @param solarZenith solar zenith; see the user page for units and ranges
 * @param solarAzimuth solar azimuth; see the user page for units and ranges
 * @param dni dni; see the user page for units and ranges
 * @param dhi dhi; see the user page for units and ranges
 * @param dniExtra dni extra; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun hayDaviesSkyDiffuse(surfaceTilt: Double, surfaceAzimuth: Double, solarZenith: Double, solarAzimuth: Double, dni: Double, dhi: Double, dniExtra: Double): Double =
    JavaSolar.hayDaviesSkyDiffuse(surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, dni, dhi, dniExtra)

/**
 * Calls rm_solar_hay_davies_sky_diffuse_f32.
 *
 * C function: `rm_solar_hay_davies_sky_diffuse_f32`.
 * @param surfaceTilt surface tilt; see the user page for units and ranges
 * @param surfaceAzimuth surface azimuth; see the user page for units and ranges
 * @param solarZenith solar zenith; see the user page for units and ranges
 * @param solarAzimuth solar azimuth; see the user page for units and ranges
 * @param dni dni; see the user page for units and ranges
 * @param dhi dhi; see the user page for units and ranges
 * @param dniExtra dni extra; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun hayDaviesSkyDiffuse(surfaceTilt: Float, surfaceAzimuth: Float, solarZenith: Float, solarAzimuth: Float, dni: Float, dhi: Float, dniExtra: Float): Float =
    JavaSolar.hayDaviesSkyDiffuse(surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, dni, dhi, dniExtra)

/**
 * Calls rm_solar_ashrae_iam.
 *
 * C function: `rm_solar_ashrae_iam`.
 * @param aoi aoi; see the user page for units and ranges
 * @param b0 b0; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun ashraeIam(aoi: Double, b0: Double): Double =
    JavaSolar.ashraeIam(aoi, b0)

/**
 * Calls rm_solar_ashrae_iam_f32.
 *
 * C function: `rm_solar_ashrae_iam_f32`.
 * @param aoi aoi; see the user page for units and ranges
 * @param b0 b0; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun ashraeIam(aoi: Float, b0: Float): Float =
    JavaSolar.ashraeIam(aoi, b0)

/**
 * Calls rm_solar_martin_ruiz_iam.
 *
 * C function: `rm_solar_martin_ruiz_iam`.
 * @param aoi aoi; see the user page for units and ranges
 * @param aR a r; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun martinRuizIam(aoi: Double, aR: Double): Double =
    JavaSolar.martinRuizIam(aoi, aR)

/**
 * Calls rm_solar_martin_ruiz_iam_f32.
 *
 * C function: `rm_solar_martin_ruiz_iam_f32`.
 * @param aoi aoi; see the user page for units and ranges
 * @param aR a r; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun martinRuizIam(aoi: Float, aR: Float): Float =
    JavaSolar.martinRuizIam(aoi, aR)

/**
 * Calls rm_solar_physical_iam.
 *
 * C function: `rm_solar_physical_iam`.
 * @param aoi aoi; see the user page for units and ranges
 * @param n n; see the user page for units and ranges
 * @param extinction extinction; see the user page for units and ranges
 * @param thickness thickness; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun physicalIam(aoi: Double, n: Double, extinction: Double, thickness: Double): Double =
    JavaSolar.physicalIam(aoi, n, extinction, thickness)

/**
 * Calls rm_solar_physical_iam_f32.
 *
 * C function: `rm_solar_physical_iam_f32`.
 * @param aoi aoi; see the user page for units and ranges
 * @param n n; see the user page for units and ranges
 * @param extinction extinction; see the user page for units and ranges
 * @param thickness thickness; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun physicalIam(aoi: Float, n: Float, extinction: Float, thickness: Float): Float =
    JavaSolar.physicalIam(aoi, n, extinction, thickness)

/**
 * Calls rm_solar_sandia_module_temperature.
 *
 * C function: `rm_solar_sandia_module_temperature`.
 * @param poaGlobal poa global; see the user page for units and ranges
 * @param tempAir temp air; see the user page for units and ranges
 * @param windSpeed wind speed; see the user page for units and ranges
 * @param a a; see the user page for units and ranges
 * @param b b; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun sandiaModuleTemperature(poaGlobal: Double, tempAir: Double, windSpeed: Double, a: Double, b: Double): Double =
    JavaSolar.sandiaModuleTemperature(poaGlobal, tempAir, windSpeed, a, b)

/**
 * Calls rm_solar_sandia_module_temperature_f32.
 *
 * C function: `rm_solar_sandia_module_temperature_f32`.
 * @param poaGlobal poa global; see the user page for units and ranges
 * @param tempAir temp air; see the user page for units and ranges
 * @param windSpeed wind speed; see the user page for units and ranges
 * @param a a; see the user page for units and ranges
 * @param b b; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun sandiaModuleTemperature(poaGlobal: Float, tempAir: Float, windSpeed: Float, a: Float, b: Float): Float =
    JavaSolar.sandiaModuleTemperature(poaGlobal, tempAir, windSpeed, a, b)

/**
 * Calls rm_solar_sandia_cell_temperature.
 *
 * C function: `rm_solar_sandia_cell_temperature`.
 * @param poaGlobal poa global; see the user page for units and ranges
 * @param tempAir temp air; see the user page for units and ranges
 * @param windSpeed wind speed; see the user page for units and ranges
 * @param a a; see the user page for units and ranges
 * @param b b; see the user page for units and ranges
 * @param deltaT delta t; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun sandiaCellTemperature(poaGlobal: Double, tempAir: Double, windSpeed: Double, a: Double, b: Double, deltaT: Double): Double =
    JavaSolar.sandiaCellTemperature(poaGlobal, tempAir, windSpeed, a, b, deltaT)

/**
 * Calls rm_solar_sandia_cell_temperature_f32.
 *
 * C function: `rm_solar_sandia_cell_temperature_f32`.
 * @param poaGlobal poa global; see the user page for units and ranges
 * @param tempAir temp air; see the user page for units and ranges
 * @param windSpeed wind speed; see the user page for units and ranges
 * @param a a; see the user page for units and ranges
 * @param b b; see the user page for units and ranges
 * @param deltaT delta t; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun sandiaCellTemperature(poaGlobal: Float, tempAir: Float, windSpeed: Float, a: Float, b: Float, deltaT: Float): Float =
    JavaSolar.sandiaCellTemperature(poaGlobal, tempAir, windSpeed, a, b, deltaT)

/**
 * Calls rm_solar_faiman_temperature.
 *
 * C function: `rm_solar_faiman_temperature`.
 * @param poaGlobal poa global; see the user page for units and ranges
 * @param tempAir temp air; see the user page for units and ranges
 * @param windSpeed wind speed; see the user page for units and ranges
 * @param u0 u0; see the user page for units and ranges
 * @param u1 u1; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun faimanTemperature(poaGlobal: Double, tempAir: Double, windSpeed: Double, u0: Double, u1: Double): Double =
    JavaSolar.faimanTemperature(poaGlobal, tempAir, windSpeed, u0, u1)

/**
 * Calls rm_solar_faiman_temperature_f32.
 *
 * C function: `rm_solar_faiman_temperature_f32`.
 * @param poaGlobal poa global; see the user page for units and ranges
 * @param tempAir temp air; see the user page for units and ranges
 * @param windSpeed wind speed; see the user page for units and ranges
 * @param u0 u0; see the user page for units and ranges
 * @param u1 u1; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun faimanTemperature(poaGlobal: Float, tempAir: Float, windSpeed: Float, u0: Float, u1: Float): Float =
    JavaSolar.faimanTemperature(poaGlobal, tempAir, windSpeed, u0, u1)

/**
 * Calls rm_solar_pvsyst_temperature.
 *
 * C function: `rm_solar_pvsyst_temperature`.
 * @param poaGlobal poa global; see the user page for units and ranges
 * @param tempAir temp air; see the user page for units and ranges
 * @param windSpeed wind speed; see the user page for units and ranges
 * @param uC u c; see the user page for units and ranges
 * @param uV u v; see the user page for units and ranges
 * @param moduleEfficiency module efficiency; see the user page for units and ranges
 * @param alphaAbsorption alpha absorption; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun pvsystTemperature(poaGlobal: Double, tempAir: Double, windSpeed: Double, uC: Double, uV: Double, moduleEfficiency: Double, alphaAbsorption: Double): Double =
    JavaSolar.pvsystTemperature(poaGlobal, tempAir, windSpeed, uC, uV, moduleEfficiency, alphaAbsorption)

/**
 * Calls rm_solar_pvsyst_temperature_f32.
 *
 * C function: `rm_solar_pvsyst_temperature_f32`.
 * @param poaGlobal poa global; see the user page for units and ranges
 * @param tempAir temp air; see the user page for units and ranges
 * @param windSpeed wind speed; see the user page for units and ranges
 * @param uC u c; see the user page for units and ranges
 * @param uV u v; see the user page for units and ranges
 * @param moduleEfficiency module efficiency; see the user page for units and ranges
 * @param alphaAbsorption alpha absorption; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun pvsystTemperature(poaGlobal: Float, tempAir: Float, windSpeed: Float, uC: Float, uV: Float, moduleEfficiency: Float, alphaAbsorption: Float): Float =
    JavaSolar.pvsystTemperature(poaGlobal, tempAir, windSpeed, uC, uV, moduleEfficiency, alphaAbsorption)

/**
 * Calls rm_solar_ross_temperature.
 *
 * C function: `rm_solar_ross_temperature`.
 * @param poaGlobal poa global; see the user page for units and ranges
 * @param tempAir temp air; see the user page for units and ranges
 * @param noct noct; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun rossTemperature(poaGlobal: Double, tempAir: Double, noct: Double): Double =
    JavaSolar.rossTemperature(poaGlobal, tempAir, noct)

/**
 * Calls rm_solar_ross_temperature_f32.
 *
 * C function: `rm_solar_ross_temperature_f32`.
 * @param poaGlobal poa global; see the user page for units and ranges
 * @param tempAir temp air; see the user page for units and ranges
 * @param noct noct; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun rossTemperature(poaGlobal: Float, tempAir: Float, noct: Float): Float =
    JavaSolar.rossTemperature(poaGlobal, tempAir, noct)

/**
 * Calls rm_solar_noct_simple_temperature.
 *
 * C function: `rm_solar_noct_simple_temperature`.
 * @param poaGlobal poa global; see the user page for units and ranges
 * @param tempAir temp air; see the user page for units and ranges
 * @param noct noct; see the user page for units and ranges
 * @param moduleEfficiency module efficiency; see the user page for units and ranges
 * @param transmittanceAbsorptance transmittance absorptance; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun noctSimpleTemperature(poaGlobal: Double, tempAir: Double, noct: Double, moduleEfficiency: Double, transmittanceAbsorptance: Double): Double =
    JavaSolar.noctSimpleTemperature(poaGlobal, tempAir, noct, moduleEfficiency, transmittanceAbsorptance)

/**
 * Calls rm_solar_noct_simple_temperature_f32.
 *
 * C function: `rm_solar_noct_simple_temperature_f32`.
 * @param poaGlobal poa global; see the user page for units and ranges
 * @param tempAir temp air; see the user page for units and ranges
 * @param noct noct; see the user page for units and ranges
 * @param moduleEfficiency module efficiency; see the user page for units and ranges
 * @param transmittanceAbsorptance transmittance absorptance; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun noctSimpleTemperature(poaGlobal: Float, tempAir: Float, noct: Float, moduleEfficiency: Float, transmittanceAbsorptance: Float): Float =
    JavaSolar.noctSimpleTemperature(poaGlobal, tempAir, noct, moduleEfficiency, transmittanceAbsorptance)

/**
 * Calls rm_solar_generic_linear_temperature.
 *
 * C function: `rm_solar_generic_linear_temperature`.
 * @param poaGlobal poa global; see the user page for units and ranges
 * @param tempAir temp air; see the user page for units and ranges
 * @param windSpeed wind speed; see the user page for units and ranges
 * @param uConst u const; see the user page for units and ranges
 * @param duWind du wind; see the user page for units and ranges
 * @param moduleEfficiency module efficiency; see the user page for units and ranges
 * @param absorptance absorptance; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun genericLinearTemperature(poaGlobal: Double, tempAir: Double, windSpeed: Double, uConst: Double, duWind: Double, moduleEfficiency: Double, absorptance: Double): Double =
    JavaSolar.genericLinearTemperature(poaGlobal, tempAir, windSpeed, uConst, duWind, moduleEfficiency, absorptance)

/**
 * Calls rm_solar_generic_linear_temperature_f32.
 *
 * C function: `rm_solar_generic_linear_temperature_f32`.
 * @param poaGlobal poa global; see the user page for units and ranges
 * @param tempAir temp air; see the user page for units and ranges
 * @param windSpeed wind speed; see the user page for units and ranges
 * @param uConst u const; see the user page for units and ranges
 * @param duWind du wind; see the user page for units and ranges
 * @param moduleEfficiency module efficiency; see the user page for units and ranges
 * @param absorptance absorptance; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun genericLinearTemperature(poaGlobal: Float, tempAir: Float, windSpeed: Float, uConst: Float, duWind: Float, moduleEfficiency: Float, absorptance: Float): Float =
    JavaSolar.genericLinearTemperature(poaGlobal, tempAir, windSpeed, uConst, duWind, moduleEfficiency, absorptance)

/**
 * Calls rm_solar_boland_diffuse_fraction.
 *
 * C function: `rm_solar_boland_diffuse_fraction`.
 * @param clearnessIndex clearness index; see the user page for units and ranges
 * @param a a; see the user page for units and ranges
 * @param b b; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun bolandDiffuseFraction(clearnessIndex: Double, a: Double, b: Double): Double =
    JavaSolar.bolandDiffuseFraction(clearnessIndex, a, b)

/**
 * Calls rm_solar_boland_diffuse_fraction_f32.
 *
 * C function: `rm_solar_boland_diffuse_fraction_f32`.
 * @param clearnessIndex clearness index; see the user page for units and ranges
 * @param a a; see the user page for units and ranges
 * @param b b; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun bolandDiffuseFraction(clearnessIndex: Float, a: Float, b: Float): Float =
    JavaSolar.bolandDiffuseFraction(clearnessIndex, a, b)

/**
 * Calls rm_solar_boland.
 *
 * C function: `rm_solar_boland`.
 * @param ghi ghi; see the user page for units and ranges
 * @param zenith zenith; see the user page for units and ranges
 * @param dniExtra dni extra; see the user page for units and ranges
 * @param a a; see the user page for units and ranges
 * @param b b; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun boland(ghi: Double, zenith: Double, dniExtra: Double, a: Double, b: Double): Components =
    JavaSolar.boland(ghi, zenith, dniExtra, a, b)

/**
 * Calls rm_solar_boland_f32.
 *
 * C function: `rm_solar_boland_f32`.
 * @param ghi ghi; see the user page for units and ranges
 * @param zenith zenith; see the user page for units and ranges
 * @param dniExtra dni extra; see the user page for units and ranges
 * @param a a; see the user page for units and ranges
 * @param b b; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun boland(ghi: Float, zenith: Float, dniExtra: Float, a: Float, b: Float): ComponentsF32 =
    JavaSolar.boland(ghi, zenith, dniExtra, a, b)

/**
 * Calls rm_solar_orgill_hollands_diffuse_fraction.
 *
 * C function: `rm_solar_orgill_hollands_diffuse_fraction`.
 * @param clearnessIndex clearness index; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun orgillHollandsDiffuseFraction(clearnessIndex: Double): Double =
    JavaSolar.orgillHollandsDiffuseFraction(clearnessIndex)

/**
 * Calls rm_solar_orgill_hollands_diffuse_fraction_f32.
 *
 * C function: `rm_solar_orgill_hollands_diffuse_fraction_f32`.
 * @param clearnessIndex clearness index; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun orgillHollandsDiffuseFraction(clearnessIndex: Float): Float =
    JavaSolar.orgillHollandsDiffuseFraction(clearnessIndex)

/**
 * Calls rm_solar_orgill_hollands.
 *
 * C function: `rm_solar_orgill_hollands`.
 * @param ghi ghi; see the user page for units and ranges
 * @param zenith zenith; see the user page for units and ranges
 * @param dniExtra dni extra; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun orgillHollands(ghi: Double, zenith: Double, dniExtra: Double): Components =
    JavaSolar.orgillHollands(ghi, zenith, dniExtra)

/**
 * Calls rm_solar_orgill_hollands_f32.
 *
 * C function: `rm_solar_orgill_hollands_f32`.
 * @param ghi ghi; see the user page for units and ranges
 * @param zenith zenith; see the user page for units and ranges
 * @param dniExtra dni extra; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun orgillHollands(ghi: Float, zenith: Float, dniExtra: Float): ComponentsF32 =
    JavaSolar.orgillHollands(ghi, zenith, dniExtra)

/**
 * Calls rm_solar_closure_dni.
 *
 * C function: `rm_solar_closure_dni`.
 * @param ghi ghi; see the user page for units and ranges
 * @param dhi dhi; see the user page for units and ranges
 * @param zenith zenith; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun closureDni(ghi: Double, dhi: Double, zenith: Double): Double =
    JavaSolar.closureDni(ghi, dhi, zenith)

/**
 * Calls rm_solar_closure_dni_f32.
 *
 * C function: `rm_solar_closure_dni_f32`.
 * @param ghi ghi; see the user page for units and ranges
 * @param dhi dhi; see the user page for units and ranges
 * @param zenith zenith; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun closureDni(ghi: Float, dhi: Float, zenith: Float): Float =
    JavaSolar.closureDni(ghi, dhi, zenith)

/**
 * Calls rm_solar_closure_ghi.
 *
 * C function: `rm_solar_closure_ghi`.
 * @param dni dni; see the user page for units and ranges
 * @param dhi dhi; see the user page for units and ranges
 * @param zenith zenith; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun closureGhi(dni: Double, dhi: Double, zenith: Double): Double =
    JavaSolar.closureGhi(dni, dhi, zenith)

/**
 * Calls rm_solar_closure_ghi_f32.
 *
 * C function: `rm_solar_closure_ghi_f32`.
 * @param dni dni; see the user page for units and ranges
 * @param dhi dhi; see the user page for units and ranges
 * @param zenith zenith; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun closureGhi(dni: Float, dhi: Float, zenith: Float): Float =
    JavaSolar.closureGhi(dni, dhi, zenith)

/**
 * Calls rm_solar_closure_dhi.
 *
 * C function: `rm_solar_closure_dhi`.
 * @param ghi ghi; see the user page for units and ranges
 * @param dni dni; see the user page for units and ranges
 * @param zenith zenith; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun closureDhi(ghi: Double, dni: Double, zenith: Double): Double =
    JavaSolar.closureDhi(ghi, dni, zenith)

/**
 * Calls rm_solar_closure_dhi_f32.
 *
 * C function: `rm_solar_closure_dhi_f32`.
 * @param ghi ghi; see the user page for units and ranges
 * @param dni dni; see the user page for units and ranges
 * @param zenith zenith; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun closureDhi(ghi: Float, dni: Float, zenith: Float): Float =
    JavaSolar.closureDhi(ghi, dni, zenith)

/**
 * Calls rm_solar_clearsky_index.
 *
 * C function: `rm_solar_clearsky_index`.
 * @param ghi ghi; see the user page for units and ranges
 * @param clearskyGhi clearsky ghi; see the user page for units and ranges
 * @param maxIndex max index; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun clearskyIndex(ghi: Double, clearskyGhi: Double, maxIndex: Double): Double =
    JavaSolar.clearskyIndex(ghi, clearskyGhi, maxIndex)

/**
 * Calls rm_solar_clearsky_index_f32.
 *
 * C function: `rm_solar_clearsky_index_f32`.
 * @param ghi ghi; see the user page for units and ranges
 * @param clearskyGhi clearsky ghi; see the user page for units and ranges
 * @param maxIndex max index; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun clearskyIndex(ghi: Float, clearskyGhi: Float, maxIndex: Float): Float =
    JavaSolar.clearskyIndex(ghi, clearskyGhi, maxIndex)

/**
 * Calls rm_solar_tracker_ideal_rotation.
 *
 * C function: `rm_solar_tracker_ideal_rotation`.
 * @param solarZenith solar zenith; see the user page for units and ranges
 * @param solarAzimuth solar azimuth; see the user page for units and ranges
 * @param axisTilt axis tilt; see the user page for units and ranges
 * @param axisAzimuth axis azimuth; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun trackerIdealRotation(solarZenith: Double, solarAzimuth: Double, axisTilt: Double, axisAzimuth: Double): Double =
    JavaSolar.trackerIdealRotation(solarZenith, solarAzimuth, axisTilt, axisAzimuth)

/**
 * Calls rm_solar_tracker_ideal_rotation_f32.
 *
 * C function: `rm_solar_tracker_ideal_rotation_f32`.
 * @param solarZenith solar zenith; see the user page for units and ranges
 * @param solarAzimuth solar azimuth; see the user page for units and ranges
 * @param axisTilt axis tilt; see the user page for units and ranges
 * @param axisAzimuth axis azimuth; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun trackerIdealRotation(solarZenith: Float, solarAzimuth: Float, axisTilt: Float, axisAzimuth: Float): Float =
    JavaSolar.trackerIdealRotation(solarZenith, solarAzimuth, axisTilt, axisAzimuth)

/**
 * Calls rm_solar_profile_angle.
 *
 * C function: `rm_solar_profile_angle`.
 * @param solarZenith solar zenith; see the user page for units and ranges
 * @param solarAzimuth solar azimuth; see the user page for units and ranges
 * @param surfaceAzimuth surface azimuth; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun profileAngle(solarZenith: Double, solarAzimuth: Double, surfaceAzimuth: Double): Double =
    JavaSolar.profileAngle(solarZenith, solarAzimuth, surfaceAzimuth)

/**
 * Calls rm_solar_profile_angle_f32.
 *
 * C function: `rm_solar_profile_angle_f32`.
 * @param solarZenith solar zenith; see the user page for units and ranges
 * @param solarAzimuth solar azimuth; see the user page for units and ranges
 * @param surfaceAzimuth surface azimuth; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun profileAngle(solarZenith: Float, solarAzimuth: Float, surfaceAzimuth: Float): Float =
    JavaSolar.profileAngle(solarZenith, solarAzimuth, surfaceAzimuth)

/**
 * Calls rm_solar_masking_angle.
 *
 * C function: `rm_solar_masking_angle`.
 * @param surfaceTilt surface tilt; see the user page for units and ranges
 * @param gcr gcr; see the user page for units and ranges
 * @param slantHeight slant height; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun maskingAngle(surfaceTilt: Double, gcr: Double, slantHeight: Double): Double =
    JavaSolar.maskingAngle(surfaceTilt, gcr, slantHeight)

/**
 * Calls rm_solar_masking_angle_f32.
 *
 * C function: `rm_solar_masking_angle_f32`.
 * @param surfaceTilt surface tilt; see the user page for units and ranges
 * @param gcr gcr; see the user page for units and ranges
 * @param slantHeight slant height; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun maskingAngle(surfaceTilt: Float, gcr: Float, slantHeight: Float): Float =
    JavaSolar.maskingAngle(surfaceTilt, gcr, slantHeight)

/**
 * Calls rm_solar_row_shaded_fraction.
 *
 * C function: `rm_solar_row_shaded_fraction`.
 * @param profileAngle profile angle; see the user page for units and ranges
 * @param surfaceTilt surface tilt; see the user page for units and ranges
 * @param gcr gcr; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun rowShadedFraction(profileAngle: Double, surfaceTilt: Double, gcr: Double): Double =
    JavaSolar.rowShadedFraction(profileAngle, surfaceTilt, gcr)

/**
 * Calls rm_solar_row_shaded_fraction_f32.
 *
 * C function: `rm_solar_row_shaded_fraction_f32`.
 * @param profileAngle profile angle; see the user page for units and ranges
 * @param surfaceTilt surface tilt; see the user page for units and ranges
 * @param gcr gcr; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun rowShadedFraction(profileAngle: Float, surfaceTilt: Float, gcr: Float): Float =
    JavaSolar.rowShadedFraction(profileAngle, surfaceTilt, gcr)

/**
 * Calls rm_solar_masked_sky_view_factor.
 *
 * C function: `rm_solar_masked_sky_view_factor`.
 * @param surfaceTilt surface tilt; see the user page for units and ranges
 * @param maskingAngle masking angle; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun maskedSkyViewFactor(surfaceTilt: Double, maskingAngle: Double): Double =
    JavaSolar.maskedSkyViewFactor(surfaceTilt, maskingAngle)

/**
 * Calls rm_solar_masked_sky_view_factor_f32.
 *
 * C function: `rm_solar_masked_sky_view_factor_f32`.
 * @param surfaceTilt surface tilt; see the user page for units and ranges
 * @param maskingAngle masking angle; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun maskedSkyViewFactor(surfaceTilt: Float, maskingAngle: Float): Float =
    JavaSolar.maskedSkyViewFactor(surfaceTilt, maskingAngle)

/**
 * Calls rm_solar_tracker_rotation.
 *
 * C function: `rm_solar_tracker_rotation`.
 * @param solarZenith solar zenith; see the user page for units and ranges
 * @param solarAzimuth solar azimuth; see the user page for units and ranges
 * @param axisTilt axis tilt; see the user page for units and ranges
 * @param axisAzimuth axis azimuth; see the user page for units and ranges
 * @param maxAngle max angle; see the user page for units and ranges
 * @param gcr gcr; see the user page for units and ranges
 * @param backtrack backtrack; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun trackerRotation(solarZenith: Double, solarAzimuth: Double, axisTilt: Double, axisAzimuth: Double, maxAngle: Double, gcr: Double, backtrack: Int): Double =
    JavaSolar.trackerRotation(solarZenith, solarAzimuth, axisTilt, axisAzimuth, maxAngle, gcr, backtrack)

/**
 * Calls rm_solar_tracker_surface.
 *
 * C function: `rm_solar_tracker_surface`.
 * @param rotation rotation; see the user page for units and ranges
 * @param axisTilt axis tilt; see the user page for units and ranges
 * @param axisAzimuth axis azimuth; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun trackerSurface(rotation: Double, axisTilt: Double, axisAzimuth: Double): SurfaceOrientation =
    JavaSolar.trackerSurface(rotation, axisTilt, axisAzimuth)

/**
 * Calls rm_solar_tracker_rotation_f32.
 *
 * C function: `rm_solar_tracker_rotation_f32`.
 * @param solarZenith solar zenith; see the user page for units and ranges
 * @param solarAzimuth solar azimuth; see the user page for units and ranges
 * @param axisTilt axis tilt; see the user page for units and ranges
 * @param axisAzimuth axis azimuth; see the user page for units and ranges
 * @param maxAngle max angle; see the user page for units and ranges
 * @param gcr gcr; see the user page for units and ranges
 * @param backtrack backtrack; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun trackerRotation(solarZenith: Float, solarAzimuth: Float, axisTilt: Float, axisAzimuth: Float, maxAngle: Float, gcr: Float, backtrack: Int): Float =
    JavaSolar.trackerRotation(solarZenith, solarAzimuth, axisTilt, axisAzimuth, maxAngle, gcr, backtrack)

/**
 * Calls rm_solar_tracker_surface_f32.
 *
 * C function: `rm_solar_tracker_surface_f32`.
 * @param rotation rotation; see the user page for units and ranges
 * @param axisTilt axis tilt; see the user page for units and ranges
 * @param axisAzimuth axis azimuth; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun trackerSurface(rotation: Float, axisTilt: Float, axisAzimuth: Float): SurfaceOrientationF32 =
    JavaSolar.trackerSurface(rotation, axisTilt, axisAzimuth)

/**
 * Calls rm_solar_schlick_iam.
 *
 * C function: `rm_solar_schlick_iam`.
 * @param aoi aoi; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun schlickIam(aoi: Double): Double =
    JavaSolar.schlickIam(aoi)

/**
 * Calls rm_solar_schlick_iam_f32.
 *
 * C function: `rm_solar_schlick_iam_f32`.
 * @param aoi aoi; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun schlickIam(aoi: Float): Float =
    JavaSolar.schlickIam(aoi)

/**
 * Calls rm_solar_hour_angle.
 *
 * C function: `rm_solar_hour_angle`.
 * @param hoursUt hours ut; see the user page for units and ranges
 * @param longitude longitude; see the user page for units and ranges
 * @param equationOfTime equation of time; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun hourAngle(hoursUt: Double, longitude: Double, equationOfTime: Double): Double =
    JavaSolar.hourAngle(hoursUt, longitude, equationOfTime)

/**
 * Calls rm_solar_hour_angle_f32.
 *
 * C function: `rm_solar_hour_angle_f32`.
 * @param hoursUt hours ut; see the user page for units and ranges
 * @param longitude longitude; see the user page for units and ranges
 * @param equationOfTime equation of time; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun hourAngle(hoursUt: Float, longitude: Float, equationOfTime: Float): Float =
    JavaSolar.hourAngle(hoursUt, longitude, equationOfTime)

/**
 * Calls rm_solar_sunset_hour_angle.
 *
 * C function: `rm_solar_sunset_hour_angle`.
 * @param latitude latitude; see the user page for units and ranges
 * @param declination declination; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun sunsetHourAngle(latitude: Double, declination: Double): Double =
    JavaSolar.sunsetHourAngle(latitude, declination)

/**
 * Calls rm_solar_sunset_hour_angle_f32.
 *
 * C function: `rm_solar_sunset_hour_angle_f32`.
 * @param latitude latitude; see the user page for units and ranges
 * @param declination declination; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun sunsetHourAngle(latitude: Float, declination: Float): Float =
    JavaSolar.sunsetHourAngle(latitude, declination)

/**
 * Calls rm_solar_daily_extraterrestrial_horizontal.
 *
 * C function: `rm_solar_daily_extraterrestrial_horizontal`.
 * @param latitude latitude; see the user page for units and ranges
 * @param declination declination; see the user page for units and ranges
 * @param dniExtra dni extra; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun dailyExtraterrestrialHorizontal(latitude: Double, declination: Double, dniExtra: Double): Double =
    JavaSolar.dailyExtraterrestrialHorizontal(latitude, declination, dniExtra)

/**
 * Calls rm_solar_daily_extraterrestrial_horizontal_f32.
 *
 * C function: `rm_solar_daily_extraterrestrial_horizontal_f32`.
 * @param latitude latitude; see the user page for units and ranges
 * @param declination declination; see the user page for units and ranges
 * @param dniExtra dni extra; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun dailyExtraterrestrialHorizontal(latitude: Float, declination: Float, dniExtra: Float): Float =
    JavaSolar.dailyExtraterrestrialHorizontal(latitude, declination, dniExtra)

/**
 * Calls rm_solar_reindl_sky_diffuse.
 *
 * C function: `rm_solar_reindl_sky_diffuse`.
 * @param surfaceTilt surface tilt; see the user page for units and ranges
 * @param surfaceAzimuth surface azimuth; see the user page for units and ranges
 * @param solarZenith solar zenith; see the user page for units and ranges
 * @param solarAzimuth solar azimuth; see the user page for units and ranges
 * @param dni dni; see the user page for units and ranges
 * @param ghi ghi; see the user page for units and ranges
 * @param dhi dhi; see the user page for units and ranges
 * @param dniExtra dni extra; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun reindlSkyDiffuse(surfaceTilt: Double, surfaceAzimuth: Double, solarZenith: Double, solarAzimuth: Double, dni: Double, ghi: Double, dhi: Double, dniExtra: Double): Double =
    JavaSolar.reindlSkyDiffuse(surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, dni, ghi, dhi, dniExtra)

/**
 * Calls rm_solar_reindl_sky_diffuse_f32.
 *
 * C function: `rm_solar_reindl_sky_diffuse_f32`.
 * @param surfaceTilt surface tilt; see the user page for units and ranges
 * @param surfaceAzimuth surface azimuth; see the user page for units and ranges
 * @param solarZenith solar zenith; see the user page for units and ranges
 * @param solarAzimuth solar azimuth; see the user page for units and ranges
 * @param dni dni; see the user page for units and ranges
 * @param ghi ghi; see the user page for units and ranges
 * @param dhi dhi; see the user page for units and ranges
 * @param dniExtra dni extra; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun reindlSkyDiffuse(surfaceTilt: Float, surfaceAzimuth: Float, solarZenith: Float, solarAzimuth: Float, dni: Float, ghi: Float, dhi: Float, dniExtra: Float): Float =
    JavaSolar.reindlSkyDiffuse(surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, dni, ghi, dhi, dniExtra)

/**
 * Calls rm_solar_perez_sky_diffuse.
 *
 * C function: `rm_solar_perez_sky_diffuse`.
 * @param surfaceTilt surface tilt in degrees, 0 to 180
 * @param surfaceAzimuth surface azimuth in degrees, -360 to 360
 * @param solarZenith solar zenith in degrees, 0 to 180
 * @param solarAzimuth solar azimuth in degrees, -360 to 360
 * @param dni direct normal irradiance in W/m2, at least 0
 * @param dhi diffuse horizontal irradiance in W/m2, at least 0
 * @param dniExtra extraterrestrial irradiance in W/m2, above 0
 * @param airmassAbsolute absolute air mass, at least 0
 * @return the sky diffuse irradiance on the tilted plane in W/m2
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun perezSkyDiffuse(surfaceTilt: Double, surfaceAzimuth: Double, solarZenith: Double, solarAzimuth: Double, dni: Double, dhi: Double, dniExtra: Double, airmassAbsolute: Double): Double =
    JavaSolar.perezSkyDiffuse(surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, dni, dhi, dniExtra, airmassAbsolute)

/**
 * Calls rm_solar_perez_components.
 *
 * C function: `rm_solar_perez_components`.
 * @param surfaceTilt surface tilt in degrees, 0 to 180
 * @param surfaceAzimuth surface azimuth in degrees, -360 to 360
 * @param solarZenith solar zenith in degrees, 0 to 180
 * @param solarAzimuth solar azimuth in degrees, -360 to 360
 * @param dni direct normal irradiance in W/m2, at least 0
 * @param dhi diffuse horizontal irradiance in W/m2, at least 0
 * @param dniExtra extraterrestrial irradiance in W/m2, above 0
 * @param airmassAbsolute absolute air mass, at least 0
 * @return the isotropic, circumsolar and horizon parts in W/m2, before the clamp at 0
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun perezComponents(surfaceTilt: Double, surfaceAzimuth: Double, solarZenith: Double, solarAzimuth: Double, dni: Double, dhi: Double, dniExtra: Double, airmassAbsolute: Double): PerezParts =
    JavaSolar.perezComponents(surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, dni, dhi, dniExtra, airmassAbsolute)

/**
 * Calls rm_solar_perez_sky_diffuse_f32.
 *
 * C function: `rm_solar_perez_sky_diffuse_f32`.
 * @param surfaceTilt surface tilt in degrees, 0 to 180
 * @param surfaceAzimuth surface azimuth in degrees, -360 to 360
 * @param solarZenith solar zenith in degrees, 0 to 180
 * @param solarAzimuth solar azimuth in degrees, -360 to 360
 * @param dni direct normal irradiance in W/m2, at least 0
 * @param dhi diffuse horizontal irradiance in W/m2, at least 0
 * @param dniExtra extraterrestrial irradiance in W/m2, above 0
 * @param airmassAbsolute absolute air mass, at least 0
 * @return the sky diffuse irradiance on the tilted plane in W/m2
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun perezSkyDiffuse(surfaceTilt: Float, surfaceAzimuth: Float, solarZenith: Float, solarAzimuth: Float, dni: Float, dhi: Float, dniExtra: Float, airmassAbsolute: Float): Float =
    JavaSolar.perezSkyDiffuse(surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, dni, dhi, dniExtra, airmassAbsolute)

/**
 * Calls rm_solar_perez_components_f32.
 *
 * C function: `rm_solar_perez_components_f32`.
 * @param surfaceTilt surface tilt in degrees, 0 to 180
 * @param surfaceAzimuth surface azimuth in degrees, -360 to 360
 * @param solarZenith solar zenith in degrees, 0 to 180
 * @param solarAzimuth solar azimuth in degrees, -360 to 360
 * @param dni direct normal irradiance in W/m2, at least 0
 * @param dhi diffuse horizontal irradiance in W/m2, at least 0
 * @param dniExtra extraterrestrial irradiance in W/m2, above 0
 * @param airmassAbsolute absolute air mass, at least 0
 * @return the isotropic, circumsolar and horizon parts in W/m2, before the clamp at 0
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun perezComponents(surfaceTilt: Float, surfaceAzimuth: Float, solarZenith: Float, solarAzimuth: Float, dni: Float, dhi: Float, dniExtra: Float, airmassAbsolute: Float): PerezPartsF32 =
    JavaSolar.perezComponents(surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, dni, dhi, dniExtra, airmassAbsolute)

/**
 * Calls rm_solar_klucher_sky_diffuse.
 *
 * C function: `rm_solar_klucher_sky_diffuse`.
 * @param surfaceTilt surface tilt; see the user page for units and ranges
 * @param surfaceAzimuth surface azimuth; see the user page for units and ranges
 * @param solarZenith solar zenith; see the user page for units and ranges
 * @param solarAzimuth solar azimuth; see the user page for units and ranges
 * @param ghi ghi; see the user page for units and ranges
 * @param dhi dhi; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun klucherSkyDiffuse(surfaceTilt: Double, surfaceAzimuth: Double, solarZenith: Double, solarAzimuth: Double, ghi: Double, dhi: Double): Double =
    JavaSolar.klucherSkyDiffuse(surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, ghi, dhi)

/**
 * Calls rm_solar_klucher_sky_diffuse_f32.
 *
 * C function: `rm_solar_klucher_sky_diffuse_f32`.
 * @param surfaceTilt surface tilt; see the user page for units and ranges
 * @param surfaceAzimuth surface azimuth; see the user page for units and ranges
 * @param solarZenith solar zenith; see the user page for units and ranges
 * @param solarAzimuth solar azimuth; see the user page for units and ranges
 * @param ghi ghi; see the user page for units and ranges
 * @param dhi dhi; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun klucherSkyDiffuse(surfaceTilt: Float, surfaceAzimuth: Float, solarZenith: Float, solarAzimuth: Float, ghi: Float, dhi: Float): Float =
    JavaSolar.klucherSkyDiffuse(surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, ghi, dhi)

/**
 * Calls rm_solar_king_sky_diffuse.
 *
 * C function: `rm_solar_king_sky_diffuse`.
 * @param surfaceTilt surface tilt; see the user page for units and ranges
 * @param solarZenith solar zenith; see the user page for units and ranges
 * @param ghi ghi; see the user page for units and ranges
 * @param dhi dhi; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun kingSkyDiffuse(surfaceTilt: Double, solarZenith: Double, ghi: Double, dhi: Double): Double =
    JavaSolar.kingSkyDiffuse(surfaceTilt, solarZenith, ghi, dhi)

/**
 * Calls rm_solar_king_sky_diffuse_f32.
 *
 * C function: `rm_solar_king_sky_diffuse_f32`.
 * @param surfaceTilt surface tilt; see the user page for units and ranges
 * @param solarZenith solar zenith; see the user page for units and ranges
 * @param ghi ghi; see the user page for units and ranges
 * @param dhi dhi; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun kingSkyDiffuse(surfaceTilt: Float, solarZenith: Float, ghi: Float, dhi: Float): Float =
    JavaSolar.kingSkyDiffuse(surfaceTilt, solarZenith, ghi, dhi)

/**
 * Calls rm_solar_sun_rise_transit_set.
 *
 * C function: `rm_solar_sun_rise_transit_set`.
 * @param jd0HUt jd 0h ut; see the user page for units and ranges
 * @param deltaT delta t; see the user page for units and ranges
 * @param site site; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun sunRiseTransitSet(jd0HUt: Double, deltaT: Double, site: Site): SunTimes =
    JavaSolar.sunRiseTransitSet(jd0HUt, deltaT, site)

/**
 * Calls rm_solar_analytic_sun_position.
 *
 * C function: `rm_solar_analytic_sun_position`.
 * @param latitude latitude; see the user page for units and ranges
 * @param declination declination; see the user page for units and ranges
 * @param hourAngle hour angle; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun analyticSunPosition(latitude: Double, declination: Double, hourAngle: Double): AnalyticPosition =
    JavaSolar.analyticSunPosition(latitude, declination, hourAngle)

/**
 * Calls rm_solar_sapm_iam.
 *
 * C function: `rm_solar_sapm_iam`.
 * @param aoi aoi; see the user page for units and ranges
 * @param b b; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun sapmIam(aoi: Double, b: DoubleArray): Double =
    JavaSolar.sapmIam(aoi, b)

/**
 * Calls rm_solar_table_iam.
 *
 * C function: `rm_solar_table_iam`.
 * @param aoi aoi; see the user page for units and ranges
 * @param angles angles; see the user page for units and ranges
 * @param values values; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun tableIam(aoi: Double, angles: DoubleArray, values: DoubleArray): Double =
    JavaSolar.tableIam(aoi, angles, values)

/**
 * Calls rm_solar_analytic_sun_position_f32.
 *
 * C function: `rm_solar_analytic_sun_position_f32`.
 * @param latitude latitude; see the user page for units and ranges
 * @param declination declination; see the user page for units and ranges
 * @param hourAngle hour angle; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun analyticSunPosition(latitude: Float, declination: Float, hourAngle: Float): AnalyticPositionF32 =
    JavaSolar.analyticSunPosition(latitude, declination, hourAngle)

/**
 * Calls rm_solar_sapm_iam_f32.
 *
 * C function: `rm_solar_sapm_iam_f32`.
 * @param aoi aoi; see the user page for units and ranges
 * @param b b; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun sapmIam(aoi: Float, b: FloatArray): Float =
    JavaSolar.sapmIam(aoi, b)

/**
 * Calls rm_solar_table_iam_f32.
 *
 * C function: `rm_solar_table_iam_f32`.
 * @param aoi aoi; see the user page for units and ranges
 * @param angles angles; see the user page for units and ranges
 * @param values values; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun tableIam(aoi: Float, angles: FloatArray, values: FloatArray): Float =
    JavaSolar.tableIam(aoi, angles, values)

/**
 * Decode an existing C status without returning a numeric status.
 *
 * C function: `rm_solar_error_kind`.
 * @param code a C status
 * @return the error kind
 */
fun errorKind(code: Int): com.ricemath.solar.SolarException.Kind =
    JavaSolar.errorKind(code)

/**
 * Name an existing C status.
 *
 * C function: `rm_solar_error_kind_name`.
 * @param code a C status
 * @return the native error kind name
 */
fun errorKindName(code: Int): String =
    JavaSolar.errorKindName(code)

/**
 * Calls rm_solar_delta_t.
 *
 * C function: `rm_solar_delta_t`.
 * @param year decimal year in [-2000, 6000]; see the user page
 * @return delta-T (TT minus UT) in seconds
 * @throws SolarException if the year is out of range or not finite
 */
fun deltaT(year: Double): Double =
    JavaSolar.deltaT(year)

/**
 * Calls rm_solar_delta_t_f32.
 *
 * C function: `rm_solar_delta_t_f32`.
 * @param year decimal year in [-2000, 6000]; see the user page
 * @return delta-T (TT minus UT) in seconds
 * @throws SolarException if the year is out of range or not finite
 */
fun deltaT(year: Float): Float =
    JavaSolar.deltaT(year)

/**
 * Return the native library version.
 *
 * C function: `rm_solar_version`.
 * @return version string
 */
fun version(): String =
    JavaSolar.version()

/**
 * Calls unixToJulianDay with measured arguments and propagates their standard deviations.
 *
 * C function: `rm_solar_unix_to_julian_day_u`.
 * @param seconds measured seconds, value and standard deviation
 * @return the value of the plain call with its standard deviation, gradient and warnings
 * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
 */
fun unixToJulianDay(seconds: Measured): UncertainResult =
    JavaSolar.unixToJulianDay(seconds)

/**
 * Calls cosAngleOfIncidence with measured arguments and propagates their standard deviations.
 *
 * C function: `rm_solar_cos_angle_of_incidence_u`.
 * @param surfaceTilt measured surfaceTilt, value and standard deviation
 * @param surfaceAzimuth measured surfaceAzimuth, value and standard deviation
 * @param solarZenith measured solarZenith, value and standard deviation
 * @param solarAzimuth measured solarAzimuth, value and standard deviation
 * @return the value of the plain call with its standard deviation, gradient and warnings
 * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
 */
fun cosAngleOfIncidence(surfaceTilt: Measured, surfaceAzimuth: Measured, solarZenith: Measured, solarAzimuth: Measured): UncertainResult =
    JavaSolar.cosAngleOfIncidence(surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth)

/**
 * Calls relativeAirMass with measured arguments and propagates their standard deviations.
 *
 * C function: `rm_solar_relative_air_mass_u`.
 * @param zenith measured zenith, value and standard deviation
 * @return the value of the plain call with its standard deviation, gradient and warnings
 * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
 */
fun relativeAirMass(zenith: Measured): UncertainResult =
    JavaSolar.relativeAirMass(zenith)

/**
 * Calls airmassKasten1966 with measured arguments and propagates their standard deviations.
 *
 * C function: `rm_solar_airmass_kasten1966_u`.
 * @param zenith measured zenith, value and standard deviation
 * @return the value of the plain call with its standard deviation, gradient and warnings
 * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
 */
fun airmassKasten1966(zenith: Measured): UncertainResult =
    JavaSolar.airmassKasten1966(zenith)

/**
 * Calls absoluteAirMass with measured arguments and propagates their standard deviations.
 *
 * C function: `rm_solar_absolute_air_mass_u`.
 * @param relativeAirMass measured relativeAirMass, value and standard deviation
 * @param pressure measured pressure, value and standard deviation
 * @return the value of the plain call with its standard deviation, gradient and warnings
 * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
 */
fun absoluteAirMass(relativeAirMass: Measured, pressure: Measured): UncertainResult =
    JavaSolar.absoluteAirMass(relativeAirMass, pressure)

/**
 * Calls extraterrestrialIrradiance with measured arguments and propagates their standard deviations.
 *
 * C function: `rm_solar_extraterrestrial_irradiance_u`.
 * @param dayOfYear measured dayOfYear, value and standard deviation
 * @param solarConstant measured solarConstant, value and standard deviation
 * @return the value of the plain call with its standard deviation, gradient and warnings
 * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
 */
fun extraterrestrialIrradiance(dayOfYear: Measured, solarConstant: Measured): UncertainResult =
    JavaSolar.extraterrestrialIrradiance(dayOfYear, solarConstant)

/**
 * Calls haurwitzGhi with measured arguments and propagates their standard deviations.
 *
 * C function: `rm_solar_haurwitz_ghi_u`.
 * @param zenith measured zenith, value and standard deviation
 * @return the value of the plain call with its standard deviation, gradient and warnings
 * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
 */
fun haurwitzGhi(zenith: Measured): UncertainResult =
    JavaSolar.haurwitzGhi(zenith)

/**
 * Calls clearnessIndex with measured arguments and propagates their standard deviations.
 *
 * C function: `rm_solar_clearness_index_u`.
 * @param ghi measured ghi, value and standard deviation
 * @param zenith measured zenith, value and standard deviation
 * @param dniExtra measured dniExtra, value and standard deviation
 * @return the value of the plain call with its standard deviation, gradient and warnings
 * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
 */
fun clearnessIndex(ghi: Measured, zenith: Measured, dniExtra: Measured): UncertainResult =
    JavaSolar.clearnessIndex(ghi, zenith, dniExtra)

/**
 * Calls erbsDiffuseFraction with measured arguments and propagates their standard deviations.
 *
 * C function: `rm_solar_erbs_diffuse_fraction_u`.
 * @param clearnessIndex measured clearnessIndex, value and standard deviation
 * @return the value of the plain call with its standard deviation, gradient and warnings
 * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
 */
fun erbsDiffuseFraction(clearnessIndex: Measured): UncertainResult =
    JavaSolar.erbsDiffuseFraction(clearnessIndex)

/**
 * Calls isotropicSkyDiffuse with measured arguments and propagates their standard deviations.
 *
 * C function: `rm_solar_isotropic_sky_diffuse_u`.
 * @param surfaceTilt measured surfaceTilt, value and standard deviation
 * @param dhi measured dhi, value and standard deviation
 * @return the value of the plain call with its standard deviation, gradient and warnings
 * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
 */
fun isotropicSkyDiffuse(surfaceTilt: Measured, dhi: Measured): UncertainResult =
    JavaSolar.isotropicSkyDiffuse(surfaceTilt, dhi)

/**
 * Calls groundDiffuse with measured arguments and propagates their standard deviations.
 *
 * C function: `rm_solar_ground_diffuse_u`.
 * @param surfaceTilt measured surfaceTilt, value and standard deviation
 * @param ghi measured ghi, value and standard deviation
 * @param albedo measured albedo, value and standard deviation
 * @return the value of the plain call with its standard deviation, gradient and warnings
 * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
 */
fun groundDiffuse(surfaceTilt: Measured, ghi: Measured, albedo: Measured): UncertainResult =
    JavaSolar.groundDiffuse(surfaceTilt, ghi, albedo)

/**
 * Calls beamComponent with measured arguments and propagates their standard deviations.
 *
 * C function: `rm_solar_beam_component_u`.
 * @param surfaceTilt measured surfaceTilt, value and standard deviation
 * @param surfaceAzimuth measured surfaceAzimuth, value and standard deviation
 * @param solarZenith measured solarZenith, value and standard deviation
 * @param solarAzimuth measured solarAzimuth, value and standard deviation
 * @param dni measured dni, value and standard deviation
 * @return the value of the plain call with its standard deviation, gradient and warnings
 * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
 */
fun beamComponent(surfaceTilt: Measured, surfaceAzimuth: Measured, solarZenith: Measured, solarAzimuth: Measured, dni: Measured): UncertainResult =
    JavaSolar.beamComponent(surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, dni)

/**
 * Calls hayDaviesSkyDiffuse with measured arguments and propagates their standard deviations.
 *
 * C function: `rm_solar_hay_davies_sky_diffuse_u`.
 * @param surfaceTilt measured surfaceTilt, value and standard deviation
 * @param surfaceAzimuth measured surfaceAzimuth, value and standard deviation
 * @param solarZenith measured solarZenith, value and standard deviation
 * @param solarAzimuth measured solarAzimuth, value and standard deviation
 * @param dni measured dni, value and standard deviation
 * @param dhi measured dhi, value and standard deviation
 * @param dniExtra measured dniExtra, value and standard deviation
 * @return the value of the plain call with its standard deviation, gradient and warnings
 * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
 */
fun hayDaviesSkyDiffuse(surfaceTilt: Measured, surfaceAzimuth: Measured, solarZenith: Measured, solarAzimuth: Measured, dni: Measured, dhi: Measured, dniExtra: Measured): UncertainResult =
    JavaSolar.hayDaviesSkyDiffuse(surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, dni, dhi, dniExtra)

/**
 * Calls ashraeIam with measured arguments and propagates their standard deviations.
 *
 * C function: `rm_solar_ashrae_iam_u`.
 * @param aoi measured aoi, value and standard deviation
 * @param b0 measured b0, value and standard deviation
 * @return the value of the plain call with its standard deviation, gradient and warnings
 * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
 */
fun ashraeIam(aoi: Measured, b0: Measured): UncertainResult =
    JavaSolar.ashraeIam(aoi, b0)

/**
 * Calls martinRuizIam with measured arguments and propagates their standard deviations.
 *
 * C function: `rm_solar_martin_ruiz_iam_u`.
 * @param aoi measured aoi, value and standard deviation
 * @param aR measured aR, value and standard deviation
 * @return the value of the plain call with its standard deviation, gradient and warnings
 * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
 */
fun martinRuizIam(aoi: Measured, aR: Measured): UncertainResult =
    JavaSolar.martinRuizIam(aoi, aR)

/**
 * Calls physicalIam with measured arguments and propagates their standard deviations.
 *
 * C function: `rm_solar_physical_iam_u`.
 * @param aoi measured aoi, value and standard deviation
 * @param n measured n, value and standard deviation
 * @param extinction measured extinction, value and standard deviation
 * @param thickness measured thickness, value and standard deviation
 * @return the value of the plain call with its standard deviation, gradient and warnings
 * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
 */
fun physicalIam(aoi: Measured, n: Measured, extinction: Measured, thickness: Measured): UncertainResult =
    JavaSolar.physicalIam(aoi, n, extinction, thickness)

/**
 * Calls sandiaModuleTemperature with measured arguments and propagates their standard deviations.
 *
 * C function: `rm_solar_sandia_module_temperature_u`.
 * @param poaGlobal measured poaGlobal, value and standard deviation
 * @param tempAir measured tempAir, value and standard deviation
 * @param windSpeed measured windSpeed, value and standard deviation
 * @param a measured a, value and standard deviation
 * @param b measured b, value and standard deviation
 * @return the value of the plain call with its standard deviation, gradient and warnings
 * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
 */
fun sandiaModuleTemperature(poaGlobal: Measured, tempAir: Measured, windSpeed: Measured, a: Measured, b: Measured): UncertainResult =
    JavaSolar.sandiaModuleTemperature(poaGlobal, tempAir, windSpeed, a, b)

/**
 * Calls sandiaCellTemperature with measured arguments and propagates their standard deviations.
 *
 * C function: `rm_solar_sandia_cell_temperature_u`.
 * @param poaGlobal measured poaGlobal, value and standard deviation
 * @param tempAir measured tempAir, value and standard deviation
 * @param windSpeed measured windSpeed, value and standard deviation
 * @param a measured a, value and standard deviation
 * @param b measured b, value and standard deviation
 * @param deltaT measured deltaT, value and standard deviation
 * @return the value of the plain call with its standard deviation, gradient and warnings
 * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
 */
fun sandiaCellTemperature(poaGlobal: Measured, tempAir: Measured, windSpeed: Measured, a: Measured, b: Measured, deltaT: Measured): UncertainResult =
    JavaSolar.sandiaCellTemperature(poaGlobal, tempAir, windSpeed, a, b, deltaT)

/**
 * Calls faimanTemperature with measured arguments and propagates their standard deviations.
 *
 * C function: `rm_solar_faiman_temperature_u`.
 * @param poaGlobal measured poaGlobal, value and standard deviation
 * @param tempAir measured tempAir, value and standard deviation
 * @param windSpeed measured windSpeed, value and standard deviation
 * @param u0 measured u0, value and standard deviation
 * @param u1 measured u1, value and standard deviation
 * @return the value of the plain call with its standard deviation, gradient and warnings
 * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
 */
fun faimanTemperature(poaGlobal: Measured, tempAir: Measured, windSpeed: Measured, u0: Measured, u1: Measured): UncertainResult =
    JavaSolar.faimanTemperature(poaGlobal, tempAir, windSpeed, u0, u1)

/**
 * Calls pvsystTemperature with measured arguments and propagates their standard deviations.
 *
 * C function: `rm_solar_pvsyst_temperature_u`.
 * @param poaGlobal measured poaGlobal, value and standard deviation
 * @param tempAir measured tempAir, value and standard deviation
 * @param windSpeed measured windSpeed, value and standard deviation
 * @param uC measured uC, value and standard deviation
 * @param uV measured uV, value and standard deviation
 * @param moduleEfficiency measured moduleEfficiency, value and standard deviation
 * @param alphaAbsorption measured alphaAbsorption, value and standard deviation
 * @return the value of the plain call with its standard deviation, gradient and warnings
 * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
 */
fun pvsystTemperature(poaGlobal: Measured, tempAir: Measured, windSpeed: Measured, uC: Measured, uV: Measured, moduleEfficiency: Measured, alphaAbsorption: Measured): UncertainResult =
    JavaSolar.pvsystTemperature(poaGlobal, tempAir, windSpeed, uC, uV, moduleEfficiency, alphaAbsorption)

/**
 * Calls rossTemperature with measured arguments and propagates their standard deviations.
 *
 * C function: `rm_solar_ross_temperature_u`.
 * @param poaGlobal measured poaGlobal, value and standard deviation
 * @param tempAir measured tempAir, value and standard deviation
 * @param noct measured noct, value and standard deviation
 * @return the value of the plain call with its standard deviation, gradient and warnings
 * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
 */
fun rossTemperature(poaGlobal: Measured, tempAir: Measured, noct: Measured): UncertainResult =
    JavaSolar.rossTemperature(poaGlobal, tempAir, noct)

/**
 * Calls noctSimpleTemperature with measured arguments and propagates their standard deviations.
 *
 * C function: `rm_solar_noct_simple_temperature_u`.
 * @param poaGlobal measured poaGlobal, value and standard deviation
 * @param tempAir measured tempAir, value and standard deviation
 * @param noct measured noct, value and standard deviation
 * @param moduleEfficiency measured moduleEfficiency, value and standard deviation
 * @param transmittanceAbsorptance measured transmittanceAbsorptance, value and standard deviation
 * @return the value of the plain call with its standard deviation, gradient and warnings
 * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
 */
fun noctSimpleTemperature(poaGlobal: Measured, tempAir: Measured, noct: Measured, moduleEfficiency: Measured, transmittanceAbsorptance: Measured): UncertainResult =
    JavaSolar.noctSimpleTemperature(poaGlobal, tempAir, noct, moduleEfficiency, transmittanceAbsorptance)

/**
 * Calls genericLinearTemperature with measured arguments and propagates their standard deviations.
 *
 * C function: `rm_solar_generic_linear_temperature_u`.
 * @param poaGlobal measured poaGlobal, value and standard deviation
 * @param tempAir measured tempAir, value and standard deviation
 * @param windSpeed measured windSpeed, value and standard deviation
 * @param uConst measured uConst, value and standard deviation
 * @param duWind measured duWind, value and standard deviation
 * @param moduleEfficiency measured moduleEfficiency, value and standard deviation
 * @param absorptance measured absorptance, value and standard deviation
 * @return the value of the plain call with its standard deviation, gradient and warnings
 * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
 */
fun genericLinearTemperature(poaGlobal: Measured, tempAir: Measured, windSpeed: Measured, uConst: Measured, duWind: Measured, moduleEfficiency: Measured, absorptance: Measured): UncertainResult =
    JavaSolar.genericLinearTemperature(poaGlobal, tempAir, windSpeed, uConst, duWind, moduleEfficiency, absorptance)

/**
 * Calls bolandDiffuseFraction with measured arguments and propagates their standard deviations.
 *
 * C function: `rm_solar_boland_diffuse_fraction_u`.
 * @param clearnessIndex measured clearnessIndex, value and standard deviation
 * @param a measured a, value and standard deviation
 * @param b measured b, value and standard deviation
 * @return the value of the plain call with its standard deviation, gradient and warnings
 * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
 */
fun bolandDiffuseFraction(clearnessIndex: Measured, a: Measured, b: Measured): UncertainResult =
    JavaSolar.bolandDiffuseFraction(clearnessIndex, a, b)

/**
 * Calls orgillHollandsDiffuseFraction with measured arguments and propagates their standard deviations.
 *
 * C function: `rm_solar_orgill_hollands_diffuse_fraction_u`.
 * @param clearnessIndex measured clearnessIndex, value and standard deviation
 * @return the value of the plain call with its standard deviation, gradient and warnings
 * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
 */
fun orgillHollandsDiffuseFraction(clearnessIndex: Measured): UncertainResult =
    JavaSolar.orgillHollandsDiffuseFraction(clearnessIndex)

/**
 * Calls closureDni with measured arguments and propagates their standard deviations.
 *
 * C function: `rm_solar_closure_dni_u`.
 * @param ghi measured ghi, value and standard deviation
 * @param dhi measured dhi, value and standard deviation
 * @param zenith measured zenith, value and standard deviation
 * @return the value of the plain call with its standard deviation, gradient and warnings
 * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
 */
fun closureDni(ghi: Measured, dhi: Measured, zenith: Measured): UncertainResult =
    JavaSolar.closureDni(ghi, dhi, zenith)

/**
 * Calls closureGhi with measured arguments and propagates their standard deviations.
 *
 * C function: `rm_solar_closure_ghi_u`.
 * @param dni measured dni, value and standard deviation
 * @param dhi measured dhi, value and standard deviation
 * @param zenith measured zenith, value and standard deviation
 * @return the value of the plain call with its standard deviation, gradient and warnings
 * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
 */
fun closureGhi(dni: Measured, dhi: Measured, zenith: Measured): UncertainResult =
    JavaSolar.closureGhi(dni, dhi, zenith)

/**
 * Calls closureDhi with measured arguments and propagates their standard deviations.
 *
 * C function: `rm_solar_closure_dhi_u`.
 * @param ghi measured ghi, value and standard deviation
 * @param dni measured dni, value and standard deviation
 * @param zenith measured zenith, value and standard deviation
 * @return the value of the plain call with its standard deviation, gradient and warnings
 * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
 */
fun closureDhi(ghi: Measured, dni: Measured, zenith: Measured): UncertainResult =
    JavaSolar.closureDhi(ghi, dni, zenith)

/**
 * Calls clearskyIndex with measured arguments and propagates their standard deviations.
 *
 * C function: `rm_solar_clearsky_index_u`.
 * @param ghi measured ghi, value and standard deviation
 * @param clearskyGhi measured clearskyGhi, value and standard deviation
 * @param maxIndex measured maxIndex, value and standard deviation
 * @return the value of the plain call with its standard deviation, gradient and warnings
 * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
 */
fun clearskyIndex(ghi: Measured, clearskyGhi: Measured, maxIndex: Measured): UncertainResult =
    JavaSolar.clearskyIndex(ghi, clearskyGhi, maxIndex)

/**
 * Calls trackerIdealRotation with measured arguments and propagates their standard deviations.
 *
 * C function: `rm_solar_tracker_ideal_rotation_u`.
 * @param solarZenith measured solarZenith, value and standard deviation
 * @param solarAzimuth measured solarAzimuth, value and standard deviation
 * @param axisTilt measured axisTilt, value and standard deviation
 * @param axisAzimuth measured axisAzimuth, value and standard deviation
 * @return the value of the plain call with its standard deviation, gradient and warnings
 * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
 */
fun trackerIdealRotation(solarZenith: Measured, solarAzimuth: Measured, axisTilt: Measured, axisAzimuth: Measured): UncertainResult =
    JavaSolar.trackerIdealRotation(solarZenith, solarAzimuth, axisTilt, axisAzimuth)

/**
 * Calls profileAngle with measured arguments and propagates their standard deviations.
 *
 * C function: `rm_solar_profile_angle_u`.
 * @param solarZenith measured solarZenith, value and standard deviation
 * @param solarAzimuth measured solarAzimuth, value and standard deviation
 * @param surfaceAzimuth measured surfaceAzimuth, value and standard deviation
 * @return the value of the plain call with its standard deviation, gradient and warnings
 * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
 */
fun profileAngle(solarZenith: Measured, solarAzimuth: Measured, surfaceAzimuth: Measured): UncertainResult =
    JavaSolar.profileAngle(solarZenith, solarAzimuth, surfaceAzimuth)

/**
 * Calls maskingAngle with measured arguments and propagates their standard deviations.
 *
 * C function: `rm_solar_masking_angle_u`.
 * @param surfaceTilt measured surfaceTilt, value and standard deviation
 * @param gcr measured gcr, value and standard deviation
 * @param slantHeight measured slantHeight, value and standard deviation
 * @return the value of the plain call with its standard deviation, gradient and warnings
 * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
 */
fun maskingAngle(surfaceTilt: Measured, gcr: Measured, slantHeight: Measured): UncertainResult =
    JavaSolar.maskingAngle(surfaceTilt, gcr, slantHeight)

/**
 * Calls rowShadedFraction with measured arguments and propagates their standard deviations.
 *
 * C function: `rm_solar_row_shaded_fraction_u`.
 * @param profileAngle measured profileAngle, value and standard deviation
 * @param surfaceTilt measured surfaceTilt, value and standard deviation
 * @param gcr measured gcr, value and standard deviation
 * @return the value of the plain call with its standard deviation, gradient and warnings
 * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
 */
fun rowShadedFraction(profileAngle: Measured, surfaceTilt: Measured, gcr: Measured): UncertainResult =
    JavaSolar.rowShadedFraction(profileAngle, surfaceTilt, gcr)

/**
 * Calls maskedSkyViewFactor with measured arguments and propagates their standard deviations.
 *
 * C function: `rm_solar_masked_sky_view_factor_u`.
 * @param surfaceTilt measured surfaceTilt, value and standard deviation
 * @param maskingAngle measured maskingAngle, value and standard deviation
 * @return the value of the plain call with its standard deviation, gradient and warnings
 * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
 */
fun maskedSkyViewFactor(surfaceTilt: Measured, maskingAngle: Measured): UncertainResult =
    JavaSolar.maskedSkyViewFactor(surfaceTilt, maskingAngle)

/**
 * Calls schlickIam with measured arguments and propagates their standard deviations.
 *
 * C function: `rm_solar_schlick_iam_u`.
 * @param aoi measured aoi, value and standard deviation
 * @return the value of the plain call with its standard deviation, gradient and warnings
 * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
 */
fun schlickIam(aoi: Measured): UncertainResult =
    JavaSolar.schlickIam(aoi)

/**
 * Calls hourAngle with measured arguments and propagates their standard deviations.
 *
 * C function: `rm_solar_hour_angle_u`.
 * @param hoursUt measured hoursUt, value and standard deviation
 * @param longitude measured longitude, value and standard deviation
 * @param equationOfTime measured equationOfTime, value and standard deviation
 * @return the value of the plain call with its standard deviation, gradient and warnings
 * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
 */
fun hourAngle(hoursUt: Measured, longitude: Measured, equationOfTime: Measured): UncertainResult =
    JavaSolar.hourAngle(hoursUt, longitude, equationOfTime)

/**
 * Calls sunsetHourAngle with measured arguments and propagates their standard deviations.
 *
 * C function: `rm_solar_sunset_hour_angle_u`.
 * @param latitude measured latitude, value and standard deviation
 * @param declination measured declination, value and standard deviation
 * @return the value of the plain call with its standard deviation, gradient and warnings
 * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
 */
fun sunsetHourAngle(latitude: Measured, declination: Measured): UncertainResult =
    JavaSolar.sunsetHourAngle(latitude, declination)

/**
 * Calls dailyExtraterrestrialHorizontal with measured arguments and propagates their standard deviations.
 *
 * C function: `rm_solar_daily_extraterrestrial_horizontal_u`.
 * @param latitude measured latitude, value and standard deviation
 * @param declination measured declination, value and standard deviation
 * @param dniExtra measured dniExtra, value and standard deviation
 * @return the value of the plain call with its standard deviation, gradient and warnings
 * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
 */
fun dailyExtraterrestrialHorizontal(latitude: Measured, declination: Measured, dniExtra: Measured): UncertainResult =
    JavaSolar.dailyExtraterrestrialHorizontal(latitude, declination, dniExtra)

/**
 * Calls reindlSkyDiffuse with measured arguments and propagates their standard deviations.
 *
 * C function: `rm_solar_reindl_sky_diffuse_u`.
 * @param surfaceTilt measured surfaceTilt, value and standard deviation
 * @param surfaceAzimuth measured surfaceAzimuth, value and standard deviation
 * @param solarZenith measured solarZenith, value and standard deviation
 * @param solarAzimuth measured solarAzimuth, value and standard deviation
 * @param dni measured dni, value and standard deviation
 * @param ghi measured ghi, value and standard deviation
 * @param dhi measured dhi, value and standard deviation
 * @param dniExtra measured dniExtra, value and standard deviation
 * @return the value of the plain call with its standard deviation, gradient and warnings
 * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
 */
fun reindlSkyDiffuse(surfaceTilt: Measured, surfaceAzimuth: Measured, solarZenith: Measured, solarAzimuth: Measured, dni: Measured, ghi: Measured, dhi: Measured, dniExtra: Measured): UncertainResult =
    JavaSolar.reindlSkyDiffuse(surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, dni, ghi, dhi, dniExtra)

/**
 * Calls klucherSkyDiffuse with measured arguments and propagates their standard deviations.
 *
 * C function: `rm_solar_klucher_sky_diffuse_u`.
 * @param surfaceTilt measured surfaceTilt, value and standard deviation
 * @param surfaceAzimuth measured surfaceAzimuth, value and standard deviation
 * @param solarZenith measured solarZenith, value and standard deviation
 * @param solarAzimuth measured solarAzimuth, value and standard deviation
 * @param ghi measured ghi, value and standard deviation
 * @param dhi measured dhi, value and standard deviation
 * @return the value of the plain call with its standard deviation, gradient and warnings
 * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
 */
fun klucherSkyDiffuse(surfaceTilt: Measured, surfaceAzimuth: Measured, solarZenith: Measured, solarAzimuth: Measured, ghi: Measured, dhi: Measured): UncertainResult =
    JavaSolar.klucherSkyDiffuse(surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, ghi, dhi)

/**
 * Calls kingSkyDiffuse with measured arguments and propagates their standard deviations.
 *
 * C function: `rm_solar_king_sky_diffuse_u`.
 * @param surfaceTilt measured surfaceTilt, value and standard deviation
 * @param solarZenith measured solarZenith, value and standard deviation
 * @param ghi measured ghi, value and standard deviation
 * @param dhi measured dhi, value and standard deviation
 * @return the value of the plain call with its standard deviation, gradient and warnings
 * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
 */
fun kingSkyDiffuse(surfaceTilt: Measured, solarZenith: Measured, ghi: Measured, dhi: Measured): UncertainResult =
    JavaSolar.kingSkyDiffuse(surfaceTilt, solarZenith, ghi, dhi)

/**
 * Calls deltaT with measured arguments and propagates their standard deviations.
 *
 * C function: `rm_solar_delta_t_u`.
 * @param year measured year, value and standard deviation
 * @return the value of the plain call with its standard deviation, gradient and warnings
 * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
 */
fun deltaT(year: Measured): UncertainResult =
    JavaSolar.deltaT(year)

/**
 * Calls rm_solar_desoto_parameters.
 *
 * C function: `rm_solar_desoto_parameters`.
 * @param s s; see the user page for units and ranges
 * @param tCell t_cell; see the user page for units and ranges
 * @param alphaSc alpha_sc; see the user page for units and ranges
 * @param aRef a_ref; see the user page for units and ranges
 * @param ilRef il_ref; see the user page for units and ranges
 * @param i0Ref i0_ref; see the user page for units and ranges
 * @param rshRef rsh_ref; see the user page for units and ranges
 * @param rs rs; see the user page for units and ranges
 * @param egRef eg_ref; see the user page for units and ranges
 * @param degDt deg_dt; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun desotoParameters(s: Double, tCell: Double, alphaSc: Double, aRef: Double, ilRef: Double, i0Ref: Double, rshRef: Double, rs: Double, egRef: Double, degDt: Double): DesotoParameters =
    JavaSolar.desotoParameters(s, tCell, alphaSc, aRef, ilRef, i0Ref, rshRef, rs, egRef, degDt)

/**
 * Calls rm_solar_desoto_parameters_f32.
 *
 * C function: `rm_solar_desoto_parameters_f32`.
 * @param s s; see the user page for units and ranges
 * @param tCell t_cell; see the user page for units and ranges
 * @param alphaSc alpha_sc; see the user page for units and ranges
 * @param aRef a_ref; see the user page for units and ranges
 * @param ilRef il_ref; see the user page for units and ranges
 * @param i0Ref i0_ref; see the user page for units and ranges
 * @param rshRef rsh_ref; see the user page for units and ranges
 * @param rs rs; see the user page for units and ranges
 * @param egRef eg_ref; see the user page for units and ranges
 * @param degDt deg_dt; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun desotoParameters(s: Float, tCell: Float, alphaSc: Float, aRef: Float, ilRef: Float, i0Ref: Float, rshRef: Float, rs: Float, egRef: Float, degDt: Float): DesotoParametersF32 =
    JavaSolar.desotoParameters(s, tCell, alphaSc, aRef, ilRef, i0Ref, rshRef, rs, egRef, degDt)

/**
 * Calls rm_solar_current_at_voltage.
 *
 * C function: `rm_solar_current_at_voltage`.
 * @param v v; see the user page for units and ranges
 * @param il il; see the user page for units and ranges
 * @param i0 i0; see the user page for units and ranges
 * @param a a; see the user page for units and ranges
 * @param rs rs; see the user page for units and ranges
 * @param rsh rsh; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun currentAtVoltage(v: Double, il: Double, i0: Double, a: Double, rs: Double, rsh: Double): Double =
    JavaSolar.currentAtVoltage(v, il, i0, a, rs, rsh)

/**
 * Calls rm_solar_current_at_voltage_f32.
 *
 * C function: `rm_solar_current_at_voltage_f32`.
 * @param v v; see the user page for units and ranges
 * @param il il; see the user page for units and ranges
 * @param i0 i0; see the user page for units and ranges
 * @param a a; see the user page for units and ranges
 * @param rs rs; see the user page for units and ranges
 * @param rsh rsh; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun currentAtVoltage(v: Float, il: Float, i0: Float, a: Float, rs: Float, rsh: Float): Float =
    JavaSolar.currentAtVoltage(v, il, i0, a, rs, rsh)

/**
 * Calls rm_solar_voltage_at_current.
 *
 * C function: `rm_solar_voltage_at_current`.
 * @param i i; see the user page for units and ranges
 * @param il il; see the user page for units and ranges
 * @param i0 i0; see the user page for units and ranges
 * @param a a; see the user page for units and ranges
 * @param rs rs; see the user page for units and ranges
 * @param rsh rsh; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun voltageAtCurrent(i: Double, il: Double, i0: Double, a: Double, rs: Double, rsh: Double): Double =
    JavaSolar.voltageAtCurrent(i, il, i0, a, rs, rsh)

/**
 * Calls rm_solar_voltage_at_current_f32.
 *
 * C function: `rm_solar_voltage_at_current_f32`.
 * @param i i; see the user page for units and ranges
 * @param il il; see the user page for units and ranges
 * @param i0 i0; see the user page for units and ranges
 * @param a a; see the user page for units and ranges
 * @param rs rs; see the user page for units and ranges
 * @param rsh rsh; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun voltageAtCurrent(i: Float, il: Float, i0: Float, a: Float, rs: Float, rsh: Float): Float =
    JavaSolar.voltageAtCurrent(i, il, i0, a, rs, rsh)

/**
 * Calls rm_solar_open_circuit_voltage.
 *
 * C function: `rm_solar_open_circuit_voltage`.
 * @param il il; see the user page for units and ranges
 * @param i0 i0; see the user page for units and ranges
 * @param a a; see the user page for units and ranges
 * @param rs rs; see the user page for units and ranges
 * @param rsh rsh; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun openCircuitVoltage(il: Double, i0: Double, a: Double, rs: Double, rsh: Double): Double =
    JavaSolar.openCircuitVoltage(il, i0, a, rs, rsh)

/**
 * Calls rm_solar_open_circuit_voltage_f32.
 *
 * C function: `rm_solar_open_circuit_voltage_f32`.
 * @param il il; see the user page for units and ranges
 * @param i0 i0; see the user page for units and ranges
 * @param a a; see the user page for units and ranges
 * @param rs rs; see the user page for units and ranges
 * @param rsh rsh; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun openCircuitVoltage(il: Float, i0: Float, a: Float, rs: Float, rsh: Float): Float =
    JavaSolar.openCircuitVoltage(il, i0, a, rs, rsh)

/**
 * Calls rm_solar_short_circuit_current.
 *
 * C function: `rm_solar_short_circuit_current`.
 * @param il il; see the user page for units and ranges
 * @param i0 i0; see the user page for units and ranges
 * @param a a; see the user page for units and ranges
 * @param rs rs; see the user page for units and ranges
 * @param rsh rsh; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun shortCircuitCurrent(il: Double, i0: Double, a: Double, rs: Double, rsh: Double): Double =
    JavaSolar.shortCircuitCurrent(il, i0, a, rs, rsh)

/**
 * Calls rm_solar_short_circuit_current_f32.
 *
 * C function: `rm_solar_short_circuit_current_f32`.
 * @param il il; see the user page for units and ranges
 * @param i0 i0; see the user page for units and ranges
 * @param a a; see the user page for units and ranges
 * @param rs rs; see the user page for units and ranges
 * @param rsh rsh; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun shortCircuitCurrent(il: Float, i0: Float, a: Float, rs: Float, rsh: Float): Float =
    JavaSolar.shortCircuitCurrent(il, i0, a, rs, rsh)

/**
 * Calls rm_solar_max_power_point.
 *
 * C function: `rm_solar_max_power_point`.
 * @param il il; see the user page for units and ranges
 * @param i0 i0; see the user page for units and ranges
 * @param a a; see the user page for units and ranges
 * @param rs rs; see the user page for units and ranges
 * @param rsh rsh; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun maxPowerPoint(il: Double, i0: Double, a: Double, rs: Double, rsh: Double): MaxPowerPoint =
    JavaSolar.maxPowerPoint(il, i0, a, rs, rsh)

/**
 * Calls rm_solar_max_power_point_f32.
 *
 * C function: `rm_solar_max_power_point_f32`.
 * @param il il; see the user page for units and ranges
 * @param i0 i0; see the user page for units and ranges
 * @param a a; see the user page for units and ranges
 * @param rs rs; see the user page for units and ranges
 * @param rsh rsh; see the user page for units and ranges
 * @return the calculated value, copied into Java memory
 * @throws SolarException if the native library rejects an input or cannot produce a value
 */
fun maxPowerPoint(il: Float, i0: Float, a: Float, rs: Float, rsh: Float): MaxPowerPointF32 =
    JavaSolar.maxPowerPoint(il, i0, a, rs, rsh)
