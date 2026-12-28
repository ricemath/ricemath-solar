// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.
// Change the Java package or the generator, then run the generator again.

package com.ricemath.solar.kotlin

import com.ricemath.solar.Uncertain as JavaUncertain

/**
 * Propagates uncertainty through unixToJulianDay with rm_solar_unix_to_julian_day_propagate.
 *
 * C function: `rm_solar_unix_to_julian_day_propagate`.
 * @param values nominal inputs in plain order
 * @param stdDevs standard deviations, 0 for an exact input
 * @param corr row-major correlation matrix, or null for the identity
 * @return the measured result
 */
fun unixToJulianDayPropagate(values: DoubleArray, stdDevs: DoubleArray, corr: DoubleArray? = null): UncertainResult =
    JavaUncertain.unixToJulianDayPropagate(values, stdDevs, corr)

/**
 * Propagates uncertainty through cosAngleOfIncidence with rm_solar_cos_angle_of_incidence_propagate.
 *
 * C function: `rm_solar_cos_angle_of_incidence_propagate`.
 * @param values nominal inputs in plain order
 * @param stdDevs standard deviations, 0 for an exact input
 * @param corr row-major correlation matrix, or null for the identity
 * @return the measured result
 */
fun cosAngleOfIncidencePropagate(values: DoubleArray, stdDevs: DoubleArray, corr: DoubleArray? = null): UncertainResult =
    JavaUncertain.cosAngleOfIncidencePropagate(values, stdDevs, corr)

/**
 * Propagates uncertainty through relativeAirMass with rm_solar_relative_air_mass_propagate.
 *
 * C function: `rm_solar_relative_air_mass_propagate`.
 * @param values nominal inputs in plain order
 * @param stdDevs standard deviations, 0 for an exact input
 * @param corr row-major correlation matrix, or null for the identity
 * @return the measured result
 */
fun relativeAirMassPropagate(values: DoubleArray, stdDevs: DoubleArray, corr: DoubleArray? = null): UncertainResult =
    JavaUncertain.relativeAirMassPropagate(values, stdDevs, corr)

/**
 * Propagates uncertainty through airmassKasten1966 with rm_solar_airmass_kasten1966_propagate.
 *
 * C function: `rm_solar_airmass_kasten1966_propagate`.
 * @param values nominal inputs in plain order
 * @param stdDevs standard deviations, 0 for an exact input
 * @param corr row-major correlation matrix, or null for the identity
 * @return the measured result
 */
fun airmassKasten1966Propagate(values: DoubleArray, stdDevs: DoubleArray, corr: DoubleArray? = null): UncertainResult =
    JavaUncertain.airmassKasten1966Propagate(values, stdDevs, corr)

/**
 * Propagates uncertainty through absoluteAirMass with rm_solar_absolute_air_mass_propagate.
 *
 * C function: `rm_solar_absolute_air_mass_propagate`.
 * @param values nominal inputs in plain order
 * @param stdDevs standard deviations, 0 for an exact input
 * @param corr row-major correlation matrix, or null for the identity
 * @return the measured result
 */
fun absoluteAirMassPropagate(values: DoubleArray, stdDevs: DoubleArray, corr: DoubleArray? = null): UncertainResult =
    JavaUncertain.absoluteAirMassPropagate(values, stdDevs, corr)

/**
 * Propagates uncertainty through extraterrestrialIrradiance with rm_solar_extraterrestrial_irradiance_propagate.
 *
 * C function: `rm_solar_extraterrestrial_irradiance_propagate`.
 * @param values nominal inputs in plain order
 * @param stdDevs standard deviations, 0 for an exact input
 * @param corr row-major correlation matrix, or null for the identity
 * @return the measured result
 */
fun extraterrestrialIrradiancePropagate(values: DoubleArray, stdDevs: DoubleArray, corr: DoubleArray? = null): UncertainResult =
    JavaUncertain.extraterrestrialIrradiancePropagate(values, stdDevs, corr)

/**
 * Propagates uncertainty through haurwitzGhi with rm_solar_haurwitz_ghi_propagate.
 *
 * C function: `rm_solar_haurwitz_ghi_propagate`.
 * @param values nominal inputs in plain order
 * @param stdDevs standard deviations, 0 for an exact input
 * @param corr row-major correlation matrix, or null for the identity
 * @return the measured result
 */
fun haurwitzGhiPropagate(values: DoubleArray, stdDevs: DoubleArray, corr: DoubleArray? = null): UncertainResult =
    JavaUncertain.haurwitzGhiPropagate(values, stdDevs, corr)

/**
 * Propagates uncertainty through clearnessIndex with rm_solar_clearness_index_propagate.
 *
 * C function: `rm_solar_clearness_index_propagate`.
 * @param values nominal inputs in plain order
 * @param stdDevs standard deviations, 0 for an exact input
 * @param corr row-major correlation matrix, or null for the identity
 * @return the measured result
 */
fun clearnessIndexPropagate(values: DoubleArray, stdDevs: DoubleArray, corr: DoubleArray? = null): UncertainResult =
    JavaUncertain.clearnessIndexPropagate(values, stdDevs, corr)

/**
 * Propagates uncertainty through erbsDiffuseFraction with rm_solar_erbs_diffuse_fraction_propagate.
 *
 * C function: `rm_solar_erbs_diffuse_fraction_propagate`.
 * @param values nominal inputs in plain order
 * @param stdDevs standard deviations, 0 for an exact input
 * @param corr row-major correlation matrix, or null for the identity
 * @return the measured result
 */
fun erbsDiffuseFractionPropagate(values: DoubleArray, stdDevs: DoubleArray, corr: DoubleArray? = null): UncertainResult =
    JavaUncertain.erbsDiffuseFractionPropagate(values, stdDevs, corr)

/**
 * Propagates uncertainty through isotropicSkyDiffuse with rm_solar_isotropic_sky_diffuse_propagate.
 *
 * C function: `rm_solar_isotropic_sky_diffuse_propagate`.
 * @param values nominal inputs in plain order
 * @param stdDevs standard deviations, 0 for an exact input
 * @param corr row-major correlation matrix, or null for the identity
 * @return the measured result
 */
fun isotropicSkyDiffusePropagate(values: DoubleArray, stdDevs: DoubleArray, corr: DoubleArray? = null): UncertainResult =
    JavaUncertain.isotropicSkyDiffusePropagate(values, stdDevs, corr)

/**
 * Propagates uncertainty through groundDiffuse with rm_solar_ground_diffuse_propagate.
 *
 * C function: `rm_solar_ground_diffuse_propagate`.
 * @param values nominal inputs in plain order
 * @param stdDevs standard deviations, 0 for an exact input
 * @param corr row-major correlation matrix, or null for the identity
 * @return the measured result
 */
fun groundDiffusePropagate(values: DoubleArray, stdDevs: DoubleArray, corr: DoubleArray? = null): UncertainResult =
    JavaUncertain.groundDiffusePropagate(values, stdDevs, corr)

/**
 * Propagates uncertainty through beamComponent with rm_solar_beam_component_propagate.
 *
 * C function: `rm_solar_beam_component_propagate`.
 * @param values nominal inputs in plain order
 * @param stdDevs standard deviations, 0 for an exact input
 * @param corr row-major correlation matrix, or null for the identity
 * @return the measured result
 */
fun beamComponentPropagate(values: DoubleArray, stdDevs: DoubleArray, corr: DoubleArray? = null): UncertainResult =
    JavaUncertain.beamComponentPropagate(values, stdDevs, corr)

/**
 * Propagates uncertainty through hayDaviesSkyDiffuse with rm_solar_hay_davies_sky_diffuse_propagate.
 *
 * C function: `rm_solar_hay_davies_sky_diffuse_propagate`.
 * @param values nominal inputs in plain order
 * @param stdDevs standard deviations, 0 for an exact input
 * @param corr row-major correlation matrix, or null for the identity
 * @return the measured result
 */
fun hayDaviesSkyDiffusePropagate(values: DoubleArray, stdDevs: DoubleArray, corr: DoubleArray? = null): UncertainResult =
    JavaUncertain.hayDaviesSkyDiffusePropagate(values, stdDevs, corr)

/**
 * Propagates uncertainty through ashraeIam with rm_solar_ashrae_iam_propagate.
 *
 * C function: `rm_solar_ashrae_iam_propagate`.
 * @param values nominal inputs in plain order
 * @param stdDevs standard deviations, 0 for an exact input
 * @param corr row-major correlation matrix, or null for the identity
 * @return the measured result
 */
fun ashraeIamPropagate(values: DoubleArray, stdDevs: DoubleArray, corr: DoubleArray? = null): UncertainResult =
    JavaUncertain.ashraeIamPropagate(values, stdDevs, corr)

/**
 * Propagates uncertainty through martinRuizIam with rm_solar_martin_ruiz_iam_propagate.
 *
 * C function: `rm_solar_martin_ruiz_iam_propagate`.
 * @param values nominal inputs in plain order
 * @param stdDevs standard deviations, 0 for an exact input
 * @param corr row-major correlation matrix, or null for the identity
 * @return the measured result
 */
fun martinRuizIamPropagate(values: DoubleArray, stdDevs: DoubleArray, corr: DoubleArray? = null): UncertainResult =
    JavaUncertain.martinRuizIamPropagate(values, stdDevs, corr)

/**
 * Propagates uncertainty through physicalIam with rm_solar_physical_iam_propagate.
 *
 * C function: `rm_solar_physical_iam_propagate`.
 * @param values nominal inputs in plain order
 * @param stdDevs standard deviations, 0 for an exact input
 * @param corr row-major correlation matrix, or null for the identity
 * @return the measured result
 */
fun physicalIamPropagate(values: DoubleArray, stdDevs: DoubleArray, corr: DoubleArray? = null): UncertainResult =
    JavaUncertain.physicalIamPropagate(values, stdDevs, corr)

/**
 * Propagates uncertainty through sandiaModuleTemperature with rm_solar_sandia_module_temperature_propagate.
 *
 * C function: `rm_solar_sandia_module_temperature_propagate`.
 * @param values nominal inputs in plain order
 * @param stdDevs standard deviations, 0 for an exact input
 * @param corr row-major correlation matrix, or null for the identity
 * @return the measured result
 */
fun sandiaModuleTemperaturePropagate(values: DoubleArray, stdDevs: DoubleArray, corr: DoubleArray? = null): UncertainResult =
    JavaUncertain.sandiaModuleTemperaturePropagate(values, stdDevs, corr)

/**
 * Propagates uncertainty through sandiaCellTemperature with rm_solar_sandia_cell_temperature_propagate.
 *
 * C function: `rm_solar_sandia_cell_temperature_propagate`.
 * @param values nominal inputs in plain order
 * @param stdDevs standard deviations, 0 for an exact input
 * @param corr row-major correlation matrix, or null for the identity
 * @return the measured result
 */
fun sandiaCellTemperaturePropagate(values: DoubleArray, stdDevs: DoubleArray, corr: DoubleArray? = null): UncertainResult =
    JavaUncertain.sandiaCellTemperaturePropagate(values, stdDevs, corr)

/**
 * Propagates uncertainty through faimanTemperature with rm_solar_faiman_temperature_propagate.
 *
 * C function: `rm_solar_faiman_temperature_propagate`.
 * @param values nominal inputs in plain order
 * @param stdDevs standard deviations, 0 for an exact input
 * @param corr row-major correlation matrix, or null for the identity
 * @return the measured result
 */
fun faimanTemperaturePropagate(values: DoubleArray, stdDevs: DoubleArray, corr: DoubleArray? = null): UncertainResult =
    JavaUncertain.faimanTemperaturePropagate(values, stdDevs, corr)

/**
 * Propagates uncertainty through pvsystTemperature with rm_solar_pvsyst_temperature_propagate.
 *
 * C function: `rm_solar_pvsyst_temperature_propagate`.
 * @param values nominal inputs in plain order
 * @param stdDevs standard deviations, 0 for an exact input
 * @param corr row-major correlation matrix, or null for the identity
 * @return the measured result
 */
fun pvsystTemperaturePropagate(values: DoubleArray, stdDevs: DoubleArray, corr: DoubleArray? = null): UncertainResult =
    JavaUncertain.pvsystTemperaturePropagate(values, stdDevs, corr)

/**
 * Propagates uncertainty through rossTemperature with rm_solar_ross_temperature_propagate.
 *
 * C function: `rm_solar_ross_temperature_propagate`.
 * @param values nominal inputs in plain order
 * @param stdDevs standard deviations, 0 for an exact input
 * @param corr row-major correlation matrix, or null for the identity
 * @return the measured result
 */
fun rossTemperaturePropagate(values: DoubleArray, stdDevs: DoubleArray, corr: DoubleArray? = null): UncertainResult =
    JavaUncertain.rossTemperaturePropagate(values, stdDevs, corr)

/**
 * Propagates uncertainty through noctSimpleTemperature with rm_solar_noct_simple_temperature_propagate.
 *
 * C function: `rm_solar_noct_simple_temperature_propagate`.
 * @param values nominal inputs in plain order
 * @param stdDevs standard deviations, 0 for an exact input
 * @param corr row-major correlation matrix, or null for the identity
 * @return the measured result
 */
fun noctSimpleTemperaturePropagate(values: DoubleArray, stdDevs: DoubleArray, corr: DoubleArray? = null): UncertainResult =
    JavaUncertain.noctSimpleTemperaturePropagate(values, stdDevs, corr)

/**
 * Propagates uncertainty through genericLinearTemperature with rm_solar_generic_linear_temperature_propagate.
 *
 * C function: `rm_solar_generic_linear_temperature_propagate`.
 * @param values nominal inputs in plain order
 * @param stdDevs standard deviations, 0 for an exact input
 * @param corr row-major correlation matrix, or null for the identity
 * @return the measured result
 */
fun genericLinearTemperaturePropagate(values: DoubleArray, stdDevs: DoubleArray, corr: DoubleArray? = null): UncertainResult =
    JavaUncertain.genericLinearTemperaturePropagate(values, stdDevs, corr)

/**
 * Propagates uncertainty through bolandDiffuseFraction with rm_solar_boland_diffuse_fraction_propagate.
 *
 * C function: `rm_solar_boland_diffuse_fraction_propagate`.
 * @param values nominal inputs in plain order
 * @param stdDevs standard deviations, 0 for an exact input
 * @param corr row-major correlation matrix, or null for the identity
 * @return the measured result
 */
fun bolandDiffuseFractionPropagate(values: DoubleArray, stdDevs: DoubleArray, corr: DoubleArray? = null): UncertainResult =
    JavaUncertain.bolandDiffuseFractionPropagate(values, stdDevs, corr)

/**
 * Propagates uncertainty through orgillHollandsDiffuseFraction with rm_solar_orgill_hollands_diffuse_fraction_propagate.
 *
 * C function: `rm_solar_orgill_hollands_diffuse_fraction_propagate`.
 * @param values nominal inputs in plain order
 * @param stdDevs standard deviations, 0 for an exact input
 * @param corr row-major correlation matrix, or null for the identity
 * @return the measured result
 */
fun orgillHollandsDiffuseFractionPropagate(values: DoubleArray, stdDevs: DoubleArray, corr: DoubleArray? = null): UncertainResult =
    JavaUncertain.orgillHollandsDiffuseFractionPropagate(values, stdDevs, corr)

/**
 * Propagates uncertainty through closureDni with rm_solar_closure_dni_propagate.
 *
 * C function: `rm_solar_closure_dni_propagate`.
 * @param values nominal inputs in plain order
 * @param stdDevs standard deviations, 0 for an exact input
 * @param corr row-major correlation matrix, or null for the identity
 * @return the measured result
 */
fun closureDniPropagate(values: DoubleArray, stdDevs: DoubleArray, corr: DoubleArray? = null): UncertainResult =
    JavaUncertain.closureDniPropagate(values, stdDevs, corr)

/**
 * Propagates uncertainty through closureGhi with rm_solar_closure_ghi_propagate.
 *
 * C function: `rm_solar_closure_ghi_propagate`.
 * @param values nominal inputs in plain order
 * @param stdDevs standard deviations, 0 for an exact input
 * @param corr row-major correlation matrix, or null for the identity
 * @return the measured result
 */
fun closureGhiPropagate(values: DoubleArray, stdDevs: DoubleArray, corr: DoubleArray? = null): UncertainResult =
    JavaUncertain.closureGhiPropagate(values, stdDevs, corr)

/**
 * Propagates uncertainty through closureDhi with rm_solar_closure_dhi_propagate.
 *
 * C function: `rm_solar_closure_dhi_propagate`.
 * @param values nominal inputs in plain order
 * @param stdDevs standard deviations, 0 for an exact input
 * @param corr row-major correlation matrix, or null for the identity
 * @return the measured result
 */
fun closureDhiPropagate(values: DoubleArray, stdDevs: DoubleArray, corr: DoubleArray? = null): UncertainResult =
    JavaUncertain.closureDhiPropagate(values, stdDevs, corr)

/**
 * Propagates uncertainty through clearskyIndex with rm_solar_clearsky_index_propagate.
 *
 * C function: `rm_solar_clearsky_index_propagate`.
 * @param values nominal inputs in plain order
 * @param stdDevs standard deviations, 0 for an exact input
 * @param corr row-major correlation matrix, or null for the identity
 * @return the measured result
 */
fun clearskyIndexPropagate(values: DoubleArray, stdDevs: DoubleArray, corr: DoubleArray? = null): UncertainResult =
    JavaUncertain.clearskyIndexPropagate(values, stdDevs, corr)

/**
 * Propagates uncertainty through trackerIdealRotation with rm_solar_tracker_ideal_rotation_propagate.
 *
 * C function: `rm_solar_tracker_ideal_rotation_propagate`.
 * @param values nominal inputs in plain order
 * @param stdDevs standard deviations, 0 for an exact input
 * @param corr row-major correlation matrix, or null for the identity
 * @return the measured result
 */
fun trackerIdealRotationPropagate(values: DoubleArray, stdDevs: DoubleArray, corr: DoubleArray? = null): UncertainResult =
    JavaUncertain.trackerIdealRotationPropagate(values, stdDevs, corr)

/**
 * Propagates uncertainty through profileAngle with rm_solar_profile_angle_propagate.
 *
 * C function: `rm_solar_profile_angle_propagate`.
 * @param values nominal inputs in plain order
 * @param stdDevs standard deviations, 0 for an exact input
 * @param corr row-major correlation matrix, or null for the identity
 * @return the measured result
 */
fun profileAnglePropagate(values: DoubleArray, stdDevs: DoubleArray, corr: DoubleArray? = null): UncertainResult =
    JavaUncertain.profileAnglePropagate(values, stdDevs, corr)

/**
 * Propagates uncertainty through maskingAngle with rm_solar_masking_angle_propagate.
 *
 * C function: `rm_solar_masking_angle_propagate`.
 * @param values nominal inputs in plain order
 * @param stdDevs standard deviations, 0 for an exact input
 * @param corr row-major correlation matrix, or null for the identity
 * @return the measured result
 */
fun maskingAnglePropagate(values: DoubleArray, stdDevs: DoubleArray, corr: DoubleArray? = null): UncertainResult =
    JavaUncertain.maskingAnglePropagate(values, stdDevs, corr)

/**
 * Propagates uncertainty through rowShadedFraction with rm_solar_row_shaded_fraction_propagate.
 *
 * C function: `rm_solar_row_shaded_fraction_propagate`.
 * @param values nominal inputs in plain order
 * @param stdDevs standard deviations, 0 for an exact input
 * @param corr row-major correlation matrix, or null for the identity
 * @return the measured result
 */
fun rowShadedFractionPropagate(values: DoubleArray, stdDevs: DoubleArray, corr: DoubleArray? = null): UncertainResult =
    JavaUncertain.rowShadedFractionPropagate(values, stdDevs, corr)

/**
 * Propagates uncertainty through maskedSkyViewFactor with rm_solar_masked_sky_view_factor_propagate.
 *
 * C function: `rm_solar_masked_sky_view_factor_propagate`.
 * @param values nominal inputs in plain order
 * @param stdDevs standard deviations, 0 for an exact input
 * @param corr row-major correlation matrix, or null for the identity
 * @return the measured result
 */
fun maskedSkyViewFactorPropagate(values: DoubleArray, stdDevs: DoubleArray, corr: DoubleArray? = null): UncertainResult =
    JavaUncertain.maskedSkyViewFactorPropagate(values, stdDevs, corr)

/**
 * Propagates uncertainty through schlickIam with rm_solar_schlick_iam_propagate.
 *
 * C function: `rm_solar_schlick_iam_propagate`.
 * @param values nominal inputs in plain order
 * @param stdDevs standard deviations, 0 for an exact input
 * @param corr row-major correlation matrix, or null for the identity
 * @return the measured result
 */
fun schlickIamPropagate(values: DoubleArray, stdDevs: DoubleArray, corr: DoubleArray? = null): UncertainResult =
    JavaUncertain.schlickIamPropagate(values, stdDevs, corr)

/**
 * Propagates uncertainty through hourAngle with rm_solar_hour_angle_propagate.
 *
 * C function: `rm_solar_hour_angle_propagate`.
 * @param values nominal inputs in plain order
 * @param stdDevs standard deviations, 0 for an exact input
 * @param corr row-major correlation matrix, or null for the identity
 * @return the measured result
 */
fun hourAnglePropagate(values: DoubleArray, stdDevs: DoubleArray, corr: DoubleArray? = null): UncertainResult =
    JavaUncertain.hourAnglePropagate(values, stdDevs, corr)

/**
 * Propagates uncertainty through sunsetHourAngle with rm_solar_sunset_hour_angle_propagate.
 *
 * C function: `rm_solar_sunset_hour_angle_propagate`.
 * @param values nominal inputs in plain order
 * @param stdDevs standard deviations, 0 for an exact input
 * @param corr row-major correlation matrix, or null for the identity
 * @return the measured result
 */
fun sunsetHourAnglePropagate(values: DoubleArray, stdDevs: DoubleArray, corr: DoubleArray? = null): UncertainResult =
    JavaUncertain.sunsetHourAnglePropagate(values, stdDevs, corr)

/**
 * Propagates uncertainty through dailyExtraterrestrialHorizontal with rm_solar_daily_extraterrestrial_horizontal_propagate.
 *
 * C function: `rm_solar_daily_extraterrestrial_horizontal_propagate`.
 * @param values nominal inputs in plain order
 * @param stdDevs standard deviations, 0 for an exact input
 * @param corr row-major correlation matrix, or null for the identity
 * @return the measured result
 */
fun dailyExtraterrestrialHorizontalPropagate(values: DoubleArray, stdDevs: DoubleArray, corr: DoubleArray? = null): UncertainResult =
    JavaUncertain.dailyExtraterrestrialHorizontalPropagate(values, stdDevs, corr)

/**
 * Propagates uncertainty through reindlSkyDiffuse with rm_solar_reindl_sky_diffuse_propagate.
 *
 * C function: `rm_solar_reindl_sky_diffuse_propagate`.
 * @param values nominal inputs in plain order
 * @param stdDevs standard deviations, 0 for an exact input
 * @param corr row-major correlation matrix, or null for the identity
 * @return the measured result
 */
fun reindlSkyDiffusePropagate(values: DoubleArray, stdDevs: DoubleArray, corr: DoubleArray? = null): UncertainResult =
    JavaUncertain.reindlSkyDiffusePropagate(values, stdDevs, corr)

/**
 * Propagates uncertainty through klucherSkyDiffuse with rm_solar_klucher_sky_diffuse_propagate.
 *
 * C function: `rm_solar_klucher_sky_diffuse_propagate`.
 * @param values nominal inputs in plain order
 * @param stdDevs standard deviations, 0 for an exact input
 * @param corr row-major correlation matrix, or null for the identity
 * @return the measured result
 */
fun klucherSkyDiffusePropagate(values: DoubleArray, stdDevs: DoubleArray, corr: DoubleArray? = null): UncertainResult =
    JavaUncertain.klucherSkyDiffusePropagate(values, stdDevs, corr)

/**
 * Propagates uncertainty through kingSkyDiffuse with rm_solar_king_sky_diffuse_propagate.
 *
 * C function: `rm_solar_king_sky_diffuse_propagate`.
 * @param values nominal inputs in plain order
 * @param stdDevs standard deviations, 0 for an exact input
 * @param corr row-major correlation matrix, or null for the identity
 * @return the measured result
 */
fun kingSkyDiffusePropagate(values: DoubleArray, stdDevs: DoubleArray, corr: DoubleArray? = null): UncertainResult =
    JavaUncertain.kingSkyDiffusePropagate(values, stdDevs, corr)

/**
 * Propagates uncertainty through deltaT with rm_solar_delta_t_propagate.
 *
 * C function: `rm_solar_delta_t_propagate`.
 * @param values nominal inputs in plain order
 * @param stdDevs standard deviations, 0 for an exact input
 * @param corr row-major correlation matrix, or null for the identity
 * @return the measured result
 */
fun deltaTPropagate(values: DoubleArray, stdDevs: DoubleArray, corr: DoubleArray? = null): UncertainResult =
    JavaUncertain.deltaTPropagate(values, stdDevs, corr)
