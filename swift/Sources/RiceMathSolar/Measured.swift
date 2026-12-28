// DO NOT EDIT: written by tools/gen_swift.py from the C headers.
// Change the headers or the generator, then run the generator again.

import CRiceMathSolar

/// Calls `rm_solar_cos_angle_of_incidence_u`.
public func cosAngleOfIncidence(surfaceTilt: Measured, surfaceAzimuth: Measured, solarZenith: Measured, solarAzimuth: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_solar_error_detail()
    let code = rm_solar_cos_angle_of_incidence_u(surfaceTilt.c, surfaceAzimuth.c, solarZenith.c, solarAzimuth.c, &out, &detail)
    try check(code, detail)
    return MeasuredOut(out)
}

/// Calls `rm_solar_cos_angle_of_incidence_f32_u`.
public func cosAngleOfIncidence(surfaceTilt: MeasuredF32, surfaceAzimuth: MeasuredF32, solarZenith: MeasuredF32, solarAzimuth: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    var detail = rm_solar_error_detail()
    let code = rm_solar_cos_angle_of_incidence_f32_u(surfaceTilt.c, surfaceAzimuth.c, solarZenith.c, solarAzimuth.c, &out, &detail)
    try check(code, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_solar_relative_air_mass_u`.
public func relativeAirMass(zenith: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_solar_error_detail()
    let code = rm_solar_relative_air_mass_u(zenith.c, &out, &detail)
    try check(code, detail)
    return MeasuredOut(out)
}

/// Calls `rm_solar_relative_air_mass_f32_u`.
public func relativeAirMass(zenith: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    var detail = rm_solar_error_detail()
    let code = rm_solar_relative_air_mass_f32_u(zenith.c, &out, &detail)
    try check(code, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_solar_absolute_air_mass_u`.
public func absoluteAirMass(relativeAirMass: Measured, pressure: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_solar_error_detail()
    let code = rm_solar_absolute_air_mass_u(relativeAirMass.c, pressure.c, &out, &detail)
    try check(code, detail)
    return MeasuredOut(out)
}

/// Calls `rm_solar_absolute_air_mass_f32_u`.
public func absoluteAirMass(relativeAirMass: MeasuredF32, pressure: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    var detail = rm_solar_error_detail()
    let code = rm_solar_absolute_air_mass_f32_u(relativeAirMass.c, pressure.c, &out, &detail)
    try check(code, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_solar_extraterrestrial_irradiance_u`.
public func extraterrestrialIrradiance(dayOfYear: Measured, solarConstant: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_solar_error_detail()
    let code = rm_solar_extraterrestrial_irradiance_u(dayOfYear.c, solarConstant.c, &out, &detail)
    try check(code, detail)
    return MeasuredOut(out)
}

/// Calls `rm_solar_extraterrestrial_irradiance_f32_u`.
public func extraterrestrialIrradiance(dayOfYear: MeasuredF32, solarConstant: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    var detail = rm_solar_error_detail()
    let code = rm_solar_extraterrestrial_irradiance_f32_u(dayOfYear.c, solarConstant.c, &out, &detail)
    try check(code, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_solar_haurwitz_ghi_u`.
public func haurwitzGhi(zenith: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_solar_error_detail()
    let code = rm_solar_haurwitz_ghi_u(zenith.c, &out, &detail)
    try check(code, detail)
    return MeasuredOut(out)
}

/// Calls `rm_solar_haurwitz_ghi_f32_u`.
public func haurwitzGhi(zenith: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    var detail = rm_solar_error_detail()
    let code = rm_solar_haurwitz_ghi_f32_u(zenith.c, &out, &detail)
    try check(code, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_solar_ineichen_perez_u`.
public func ineichenPerez(zenith: Measured, airMass: Measured, linkeTurbidity: Measured, altitude: Measured, dniExtra: Measured) throws -> ComponentsMeasuredOut {
    var out = rm_solar_components_measured_out()
    var detail = rm_solar_error_detail()
    let code = rm_solar_ineichen_perez_u(zenith.c, airMass.c, linkeTurbidity.c, altitude.c, dniExtra.c, &out, &detail)
    try check(code, detail)
    return ComponentsMeasuredOut(out)
}

/// Calls `rm_solar_ineichen_perez_f32_u`.
public func ineichenPerez(zenith: MeasuredF32, airMass: MeasuredF32, linkeTurbidity: MeasuredF32, altitude: MeasuredF32, dniExtra: MeasuredF32) throws -> ComponentsMeasuredOutF32 {
    var out = rm_solar_components_measured_out_f32()
    var detail = rm_solar_error_detail()
    let code = rm_solar_ineichen_perez_f32_u(zenith.c, airMass.c, linkeTurbidity.c, altitude.c, dniExtra.c, &out, &detail)
    try check(code, detail)
    return ComponentsMeasuredOutF32(out)
}

/// Calls `rm_solar_clearness_index_u`.
public func clearnessIndex(ghi: Measured, zenith: Measured, dniExtra: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_solar_error_detail()
    let code = rm_solar_clearness_index_u(ghi.c, zenith.c, dniExtra.c, &out, &detail)
    try check(code, detail)
    return MeasuredOut(out)
}

/// Calls `rm_solar_clearness_index_f32_u`.
public func clearnessIndex(ghi: MeasuredF32, zenith: MeasuredF32, dniExtra: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    var detail = rm_solar_error_detail()
    let code = rm_solar_clearness_index_f32_u(ghi.c, zenith.c, dniExtra.c, &out, &detail)
    try check(code, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_solar_erbs_diffuse_fraction_u`.
public func erbsDiffuseFraction(clearnessIndex: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_solar_error_detail()
    let code = rm_solar_erbs_diffuse_fraction_u(clearnessIndex.c, &out, &detail)
    try check(code, detail)
    return MeasuredOut(out)
}

/// Calls `rm_solar_erbs_diffuse_fraction_f32_u`.
public func erbsDiffuseFraction(clearnessIndex: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    var detail = rm_solar_error_detail()
    let code = rm_solar_erbs_diffuse_fraction_f32_u(clearnessIndex.c, &out, &detail)
    try check(code, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_solar_erbs_u`.
public func erbs(ghi: Measured, zenith: Measured, dniExtra: Measured) throws -> ComponentsMeasuredOut {
    var out = rm_solar_components_measured_out()
    var detail = rm_solar_error_detail()
    let code = rm_solar_erbs_u(ghi.c, zenith.c, dniExtra.c, &out, &detail)
    try check(code, detail)
    return ComponentsMeasuredOut(out)
}

/// Calls `rm_solar_erbs_f32_u`.
public func erbs(ghi: MeasuredF32, zenith: MeasuredF32, dniExtra: MeasuredF32) throws -> ComponentsMeasuredOutF32 {
    var out = rm_solar_components_measured_out_f32()
    var detail = rm_solar_error_detail()
    let code = rm_solar_erbs_f32_u(ghi.c, zenith.c, dniExtra.c, &out, &detail)
    try check(code, detail)
    return ComponentsMeasuredOutF32(out)
}

/// Calls `rm_solar_isotropic_sky_diffuse_u`.
public func isotropicSkyDiffuse(surfaceTilt: Measured, dhi: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_solar_error_detail()
    let code = rm_solar_isotropic_sky_diffuse_u(surfaceTilt.c, dhi.c, &out, &detail)
    try check(code, detail)
    return MeasuredOut(out)
}

/// Calls `rm_solar_isotropic_sky_diffuse_f32_u`.
public func isotropicSkyDiffuse(surfaceTilt: MeasuredF32, dhi: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    var detail = rm_solar_error_detail()
    let code = rm_solar_isotropic_sky_diffuse_f32_u(surfaceTilt.c, dhi.c, &out, &detail)
    try check(code, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_solar_ground_diffuse_u`.
public func groundDiffuse(surfaceTilt: Measured, ghi: Measured, albedo: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_solar_error_detail()
    let code = rm_solar_ground_diffuse_u(surfaceTilt.c, ghi.c, albedo.c, &out, &detail)
    try check(code, detail)
    return MeasuredOut(out)
}

/// Calls `rm_solar_ground_diffuse_f32_u`.
public func groundDiffuse(surfaceTilt: MeasuredF32, ghi: MeasuredF32, albedo: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    var detail = rm_solar_error_detail()
    let code = rm_solar_ground_diffuse_f32_u(surfaceTilt.c, ghi.c, albedo.c, &out, &detail)
    try check(code, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_solar_beam_component_u`.
public func beamComponent(surfaceTilt: Measured, surfaceAzimuth: Measured, solarZenith: Measured, solarAzimuth: Measured, dni: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_solar_error_detail()
    let code = rm_solar_beam_component_u(surfaceTilt.c, surfaceAzimuth.c, solarZenith.c, solarAzimuth.c, dni.c, &out, &detail)
    try check(code, detail)
    return MeasuredOut(out)
}

/// Calls `rm_solar_beam_component_f32_u`.
public func beamComponent(surfaceTilt: MeasuredF32, surfaceAzimuth: MeasuredF32, solarZenith: MeasuredF32, solarAzimuth: MeasuredF32, dni: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    var detail = rm_solar_error_detail()
    let code = rm_solar_beam_component_f32_u(surfaceTilt.c, surfaceAzimuth.c, solarZenith.c, solarAzimuth.c, dni.c, &out, &detail)
    try check(code, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_solar_hay_davies_sky_diffuse_u`.
public func hayDaviesSkyDiffuse(surfaceTilt: Measured, surfaceAzimuth: Measured, solarZenith: Measured, solarAzimuth: Measured, dni: Measured, dhi: Measured, dniExtra: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_solar_error_detail()
    let code = rm_solar_hay_davies_sky_diffuse_u(surfaceTilt.c, surfaceAzimuth.c, solarZenith.c, solarAzimuth.c, dni.c, dhi.c, dniExtra.c, &out, &detail)
    try check(code, detail)
    return MeasuredOut(out)
}

/// Calls `rm_solar_hay_davies_sky_diffuse_f32_u`.
public func hayDaviesSkyDiffuse(surfaceTilt: MeasuredF32, surfaceAzimuth: MeasuredF32, solarZenith: MeasuredF32, solarAzimuth: MeasuredF32, dni: MeasuredF32, dhi: MeasuredF32, dniExtra: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    var detail = rm_solar_error_detail()
    let code = rm_solar_hay_davies_sky_diffuse_f32_u(surfaceTilt.c, surfaceAzimuth.c, solarZenith.c, solarAzimuth.c, dni.c, dhi.c, dniExtra.c, &out, &detail)
    try check(code, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_solar_ashrae_iam_u`.
public func ashraeIam(aoi: Measured, b0: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_solar_error_detail()
    let code = rm_solar_ashrae_iam_u(aoi.c, b0.c, &out, &detail)
    try check(code, detail)
    return MeasuredOut(out)
}

/// Calls `rm_solar_ashrae_iam_f32_u`.
public func ashraeIam(aoi: MeasuredF32, b0: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    var detail = rm_solar_error_detail()
    let code = rm_solar_ashrae_iam_f32_u(aoi.c, b0.c, &out, &detail)
    try check(code, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_solar_martin_ruiz_iam_u`.
public func martinRuizIam(aoi: Measured, aR: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_solar_error_detail()
    let code = rm_solar_martin_ruiz_iam_u(aoi.c, aR.c, &out, &detail)
    try check(code, detail)
    return MeasuredOut(out)
}

/// Calls `rm_solar_martin_ruiz_iam_f32_u`.
public func martinRuizIam(aoi: MeasuredF32, aR: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    var detail = rm_solar_error_detail()
    let code = rm_solar_martin_ruiz_iam_f32_u(aoi.c, aR.c, &out, &detail)
    try check(code, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_solar_physical_iam_u`.
public func physicalIam(aoi: Measured, n: Measured, extinction: Measured, thickness: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_solar_error_detail()
    let code = rm_solar_physical_iam_u(aoi.c, n.c, extinction.c, thickness.c, &out, &detail)
    try check(code, detail)
    return MeasuredOut(out)
}

/// Calls `rm_solar_physical_iam_f32_u`.
public func physicalIam(aoi: MeasuredF32, n: MeasuredF32, extinction: MeasuredF32, thickness: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    var detail = rm_solar_error_detail()
    let code = rm_solar_physical_iam_f32_u(aoi.c, n.c, extinction.c, thickness.c, &out, &detail)
    try check(code, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_solar_sandia_module_temperature_u`.
public func sandiaModuleTemperature(poaGlobal: Measured, tempAir: Measured, windSpeed: Measured, a: Measured, b: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_solar_error_detail()
    let code = rm_solar_sandia_module_temperature_u(poaGlobal.c, tempAir.c, windSpeed.c, a.c, b.c, &out, &detail)
    try check(code, detail)
    return MeasuredOut(out)
}

/// Calls `rm_solar_sandia_module_temperature_f32_u`.
public func sandiaModuleTemperature(poaGlobal: MeasuredF32, tempAir: MeasuredF32, windSpeed: MeasuredF32, a: MeasuredF32, b: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    var detail = rm_solar_error_detail()
    let code = rm_solar_sandia_module_temperature_f32_u(poaGlobal.c, tempAir.c, windSpeed.c, a.c, b.c, &out, &detail)
    try check(code, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_solar_sandia_cell_temperature_u`.
public func sandiaCellTemperature(poaGlobal: Measured, tempAir: Measured, windSpeed: Measured, a: Measured, b: Measured, deltaT: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_solar_error_detail()
    let code = rm_solar_sandia_cell_temperature_u(poaGlobal.c, tempAir.c, windSpeed.c, a.c, b.c, deltaT.c, &out, &detail)
    try check(code, detail)
    return MeasuredOut(out)
}

/// Calls `rm_solar_sandia_cell_temperature_f32_u`.
public func sandiaCellTemperature(poaGlobal: MeasuredF32, tempAir: MeasuredF32, windSpeed: MeasuredF32, a: MeasuredF32, b: MeasuredF32, deltaT: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    var detail = rm_solar_error_detail()
    let code = rm_solar_sandia_cell_temperature_f32_u(poaGlobal.c, tempAir.c, windSpeed.c, a.c, b.c, deltaT.c, &out, &detail)
    try check(code, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_solar_faiman_temperature_u`.
public func faimanTemperature(poaGlobal: Measured, tempAir: Measured, windSpeed: Measured, u0: Measured, u1: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_solar_error_detail()
    let code = rm_solar_faiman_temperature_u(poaGlobal.c, tempAir.c, windSpeed.c, u0.c, u1.c, &out, &detail)
    try check(code, detail)
    return MeasuredOut(out)
}

/// Calls `rm_solar_faiman_temperature_f32_u`.
public func faimanTemperature(poaGlobal: MeasuredF32, tempAir: MeasuredF32, windSpeed: MeasuredF32, u0: MeasuredF32, u1: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    var detail = rm_solar_error_detail()
    let code = rm_solar_faiman_temperature_f32_u(poaGlobal.c, tempAir.c, windSpeed.c, u0.c, u1.c, &out, &detail)
    try check(code, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_solar_pvsyst_temperature_u`.
public func pvsystTemperature(poaGlobal: Measured, tempAir: Measured, windSpeed: Measured, uC: Measured, uV: Measured, moduleEfficiency: Measured, alphaAbsorption: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_solar_error_detail()
    let code = rm_solar_pvsyst_temperature_u(poaGlobal.c, tempAir.c, windSpeed.c, uC.c, uV.c, moduleEfficiency.c, alphaAbsorption.c, &out, &detail)
    try check(code, detail)
    return MeasuredOut(out)
}

/// Calls `rm_solar_pvsyst_temperature_f32_u`.
public func pvsystTemperature(poaGlobal: MeasuredF32, tempAir: MeasuredF32, windSpeed: MeasuredF32, uC: MeasuredF32, uV: MeasuredF32, moduleEfficiency: MeasuredF32, alphaAbsorption: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    var detail = rm_solar_error_detail()
    let code = rm_solar_pvsyst_temperature_f32_u(poaGlobal.c, tempAir.c, windSpeed.c, uC.c, uV.c, moduleEfficiency.c, alphaAbsorption.c, &out, &detail)
    try check(code, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_solar_delta_t_u`.
public func deltaT(year: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_solar_error_detail()
    let code = rm_solar_delta_t_u(year.c, &out, &detail)
    try check(code, detail)
    return MeasuredOut(out)
}

/// Calls `rm_solar_delta_t_f32_u`.
public func deltaT(year: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    var detail = rm_solar_error_detail()
    let code = rm_solar_delta_t_f32_u(year.c, &out, &detail)
    try check(code, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_solar_ross_temperature_u`.
public func rossTemperature(poaGlobal: Measured, tempAir: Measured, noct: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_solar_error_detail()
    let code = rm_solar_ross_temperature_u(poaGlobal.c, tempAir.c, noct.c, &out, &detail)
    try check(code, detail)
    return MeasuredOut(out)
}

/// Calls `rm_solar_ross_temperature_f32_u`.
public func rossTemperature(poaGlobal: MeasuredF32, tempAir: MeasuredF32, noct: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    var detail = rm_solar_error_detail()
    let code = rm_solar_ross_temperature_f32_u(poaGlobal.c, tempAir.c, noct.c, &out, &detail)
    try check(code, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_solar_noct_simple_temperature_u`.
public func noctSimpleTemperature(poaGlobal: Measured, tempAir: Measured, noct: Measured, moduleEfficiency: Measured, transmittanceAbsorptance: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_solar_error_detail()
    let code = rm_solar_noct_simple_temperature_u(poaGlobal.c, tempAir.c, noct.c, moduleEfficiency.c, transmittanceAbsorptance.c, &out, &detail)
    try check(code, detail)
    return MeasuredOut(out)
}

/// Calls `rm_solar_noct_simple_temperature_f32_u`.
public func noctSimpleTemperature(poaGlobal: MeasuredF32, tempAir: MeasuredF32, noct: MeasuredF32, moduleEfficiency: MeasuredF32, transmittanceAbsorptance: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    var detail = rm_solar_error_detail()
    let code = rm_solar_noct_simple_temperature_f32_u(poaGlobal.c, tempAir.c, noct.c, moduleEfficiency.c, transmittanceAbsorptance.c, &out, &detail)
    try check(code, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_solar_generic_linear_temperature_u`.
public func genericLinearTemperature(poaGlobal: Measured, tempAir: Measured, windSpeed: Measured, uConst: Measured, duWind: Measured, moduleEfficiency: Measured, absorptance: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_solar_error_detail()
    let code = rm_solar_generic_linear_temperature_u(poaGlobal.c, tempAir.c, windSpeed.c, uConst.c, duWind.c, moduleEfficiency.c, absorptance.c, &out, &detail)
    try check(code, detail)
    return MeasuredOut(out)
}

/// Calls `rm_solar_generic_linear_temperature_f32_u`.
public func genericLinearTemperature(poaGlobal: MeasuredF32, tempAir: MeasuredF32, windSpeed: MeasuredF32, uConst: MeasuredF32, duWind: MeasuredF32, moduleEfficiency: MeasuredF32, absorptance: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    var detail = rm_solar_error_detail()
    let code = rm_solar_generic_linear_temperature_f32_u(poaGlobal.c, tempAir.c, windSpeed.c, uConst.c, duWind.c, moduleEfficiency.c, absorptance.c, &out, &detail)
    try check(code, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_solar_boland_diffuse_fraction_u`.
public func bolandDiffuseFraction(clearnessIndex: Measured, a: Measured, b: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_solar_error_detail()
    let code = rm_solar_boland_diffuse_fraction_u(clearnessIndex.c, a.c, b.c, &out, &detail)
    try check(code, detail)
    return MeasuredOut(out)
}

/// Calls `rm_solar_boland_diffuse_fraction_f32_u`.
public func bolandDiffuseFraction(clearnessIndex: MeasuredF32, a: MeasuredF32, b: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    var detail = rm_solar_error_detail()
    let code = rm_solar_boland_diffuse_fraction_f32_u(clearnessIndex.c, a.c, b.c, &out, &detail)
    try check(code, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_solar_boland_u`.
public func boland(ghi: Measured, zenith: Measured, dniExtra: Measured, a: Measured, b: Measured) throws -> ComponentsMeasuredOut {
    var out = rm_solar_components_measured_out()
    var detail = rm_solar_error_detail()
    let code = rm_solar_boland_u(ghi.c, zenith.c, dniExtra.c, a.c, b.c, &out, &detail)
    try check(code, detail)
    return ComponentsMeasuredOut(out)
}

/// Calls `rm_solar_boland_f32_u`.
public func boland(ghi: MeasuredF32, zenith: MeasuredF32, dniExtra: MeasuredF32, a: MeasuredF32, b: MeasuredF32) throws -> ComponentsMeasuredOutF32 {
    var out = rm_solar_components_measured_out_f32()
    var detail = rm_solar_error_detail()
    let code = rm_solar_boland_f32_u(ghi.c, zenith.c, dniExtra.c, a.c, b.c, &out, &detail)
    try check(code, detail)
    return ComponentsMeasuredOutF32(out)
}

/// Calls `rm_solar_orgill_hollands_diffuse_fraction_u`.
public func orgillHollandsDiffuseFraction(clearnessIndex: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_solar_error_detail()
    let code = rm_solar_orgill_hollands_diffuse_fraction_u(clearnessIndex.c, &out, &detail)
    try check(code, detail)
    return MeasuredOut(out)
}

/// Calls `rm_solar_orgill_hollands_diffuse_fraction_f32_u`.
public func orgillHollandsDiffuseFraction(clearnessIndex: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    var detail = rm_solar_error_detail()
    let code = rm_solar_orgill_hollands_diffuse_fraction_f32_u(clearnessIndex.c, &out, &detail)
    try check(code, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_solar_orgill_hollands_u`.
public func orgillHollands(ghi: Measured, zenith: Measured, dniExtra: Measured) throws -> ComponentsMeasuredOut {
    var out = rm_solar_components_measured_out()
    var detail = rm_solar_error_detail()
    let code = rm_solar_orgill_hollands_u(ghi.c, zenith.c, dniExtra.c, &out, &detail)
    try check(code, detail)
    return ComponentsMeasuredOut(out)
}

/// Calls `rm_solar_orgill_hollands_f32_u`.
public func orgillHollands(ghi: MeasuredF32, zenith: MeasuredF32, dniExtra: MeasuredF32) throws -> ComponentsMeasuredOutF32 {
    var out = rm_solar_components_measured_out_f32()
    var detail = rm_solar_error_detail()
    let code = rm_solar_orgill_hollands_f32_u(ghi.c, zenith.c, dniExtra.c, &out, &detail)
    try check(code, detail)
    return ComponentsMeasuredOutF32(out)
}

/// Calls `rm_solar_closure_dni_u`.
public func closureDni(ghi: Measured, dhi: Measured, zenith: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_solar_error_detail()
    let code = rm_solar_closure_dni_u(ghi.c, dhi.c, zenith.c, &out, &detail)
    try check(code, detail)
    return MeasuredOut(out)
}

/// Calls `rm_solar_closure_dni_f32_u`.
public func closureDni(ghi: MeasuredF32, dhi: MeasuredF32, zenith: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    var detail = rm_solar_error_detail()
    let code = rm_solar_closure_dni_f32_u(ghi.c, dhi.c, zenith.c, &out, &detail)
    try check(code, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_solar_closure_ghi_u`.
public func closureGhi(dni: Measured, dhi: Measured, zenith: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_solar_error_detail()
    let code = rm_solar_closure_ghi_u(dni.c, dhi.c, zenith.c, &out, &detail)
    try check(code, detail)
    return MeasuredOut(out)
}

/// Calls `rm_solar_closure_ghi_f32_u`.
public func closureGhi(dni: MeasuredF32, dhi: MeasuredF32, zenith: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    var detail = rm_solar_error_detail()
    let code = rm_solar_closure_ghi_f32_u(dni.c, dhi.c, zenith.c, &out, &detail)
    try check(code, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_solar_closure_dhi_u`.
public func closureDhi(ghi: Measured, dni: Measured, zenith: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_solar_error_detail()
    let code = rm_solar_closure_dhi_u(ghi.c, dni.c, zenith.c, &out, &detail)
    try check(code, detail)
    return MeasuredOut(out)
}

/// Calls `rm_solar_closure_dhi_f32_u`.
public func closureDhi(ghi: MeasuredF32, dni: MeasuredF32, zenith: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    var detail = rm_solar_error_detail()
    let code = rm_solar_closure_dhi_f32_u(ghi.c, dni.c, zenith.c, &out, &detail)
    try check(code, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_solar_clearsky_index_u`.
public func clearskyIndex(ghi: Measured, clearskyGhi: Measured, maxIndex: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_solar_error_detail()
    let code = rm_solar_clearsky_index_u(ghi.c, clearskyGhi.c, maxIndex.c, &out, &detail)
    try check(code, detail)
    return MeasuredOut(out)
}

/// Calls `rm_solar_clearsky_index_f32_u`.
public func clearskyIndex(ghi: MeasuredF32, clearskyGhi: MeasuredF32, maxIndex: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    var detail = rm_solar_error_detail()
    let code = rm_solar_clearsky_index_f32_u(ghi.c, clearskyGhi.c, maxIndex.c, &out, &detail)
    try check(code, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_solar_tracker_ideal_rotation_u`.
public func trackerIdealRotation(solarZenith: Measured, solarAzimuth: Measured, axisTilt: Measured, axisAzimuth: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_solar_error_detail()
    let code = rm_solar_tracker_ideal_rotation_u(solarZenith.c, solarAzimuth.c, axisTilt.c, axisAzimuth.c, &out, &detail)
    try check(code, detail)
    return MeasuredOut(out)
}

/// Calls `rm_solar_tracker_ideal_rotation_f32_u`.
public func trackerIdealRotation(solarZenith: MeasuredF32, solarAzimuth: MeasuredF32, axisTilt: MeasuredF32, axisAzimuth: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    var detail = rm_solar_error_detail()
    let code = rm_solar_tracker_ideal_rotation_f32_u(solarZenith.c, solarAzimuth.c, axisTilt.c, axisAzimuth.c, &out, &detail)
    try check(code, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_solar_profile_angle_u`.
public func profileAngle(solarZenith: Measured, solarAzimuth: Measured, surfaceAzimuth: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_solar_error_detail()
    let code = rm_solar_profile_angle_u(solarZenith.c, solarAzimuth.c, surfaceAzimuth.c, &out, &detail)
    try check(code, detail)
    return MeasuredOut(out)
}

/// Calls `rm_solar_profile_angle_f32_u`.
public func profileAngle(solarZenith: MeasuredF32, solarAzimuth: MeasuredF32, surfaceAzimuth: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    var detail = rm_solar_error_detail()
    let code = rm_solar_profile_angle_f32_u(solarZenith.c, solarAzimuth.c, surfaceAzimuth.c, &out, &detail)
    try check(code, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_solar_masking_angle_u`.
public func maskingAngle(surfaceTilt: Measured, gcr: Measured, slantHeight: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_solar_error_detail()
    let code = rm_solar_masking_angle_u(surfaceTilt.c, gcr.c, slantHeight.c, &out, &detail)
    try check(code, detail)
    return MeasuredOut(out)
}

/// Calls `rm_solar_masking_angle_f32_u`.
public func maskingAngle(surfaceTilt: MeasuredF32, gcr: MeasuredF32, slantHeight: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    var detail = rm_solar_error_detail()
    let code = rm_solar_masking_angle_f32_u(surfaceTilt.c, gcr.c, slantHeight.c, &out, &detail)
    try check(code, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_solar_row_shaded_fraction_u`.
public func rowShadedFraction(profileAngle: Measured, surfaceTilt: Measured, gcr: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_solar_error_detail()
    let code = rm_solar_row_shaded_fraction_u(profileAngle.c, surfaceTilt.c, gcr.c, &out, &detail)
    try check(code, detail)
    return MeasuredOut(out)
}

/// Calls `rm_solar_row_shaded_fraction_f32_u`.
public func rowShadedFraction(profileAngle: MeasuredF32, surfaceTilt: MeasuredF32, gcr: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    var detail = rm_solar_error_detail()
    let code = rm_solar_row_shaded_fraction_f32_u(profileAngle.c, surfaceTilt.c, gcr.c, &out, &detail)
    try check(code, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_solar_masked_sky_view_factor_u`.
public func maskedSkyViewFactor(surfaceTilt: Measured, maskingAngle: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_solar_error_detail()
    let code = rm_solar_masked_sky_view_factor_u(surfaceTilt.c, maskingAngle.c, &out, &detail)
    try check(code, detail)
    return MeasuredOut(out)
}

/// Calls `rm_solar_masked_sky_view_factor_f32_u`.
public func maskedSkyViewFactor(surfaceTilt: MeasuredF32, maskingAngle: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    var detail = rm_solar_error_detail()
    let code = rm_solar_masked_sky_view_factor_f32_u(surfaceTilt.c, maskingAngle.c, &out, &detail)
    try check(code, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_solar_schlick_iam_u`.
public func schlickIam(aoi: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_solar_error_detail()
    let code = rm_solar_schlick_iam_u(aoi.c, &out, &detail)
    try check(code, detail)
    return MeasuredOut(out)
}

/// Calls `rm_solar_schlick_iam_f32_u`.
public func schlickIam(aoi: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    var detail = rm_solar_error_detail()
    let code = rm_solar_schlick_iam_f32_u(aoi.c, &out, &detail)
    try check(code, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_solar_hour_angle_u`.
public func hourAngle(hoursUt: Measured, longitude: Measured, equationOfTime: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_solar_error_detail()
    let code = rm_solar_hour_angle_u(hoursUt.c, longitude.c, equationOfTime.c, &out, &detail)
    try check(code, detail)
    return MeasuredOut(out)
}

/// Calls `rm_solar_hour_angle_f32_u`.
public func hourAngle(hoursUt: MeasuredF32, longitude: MeasuredF32, equationOfTime: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    var detail = rm_solar_error_detail()
    let code = rm_solar_hour_angle_f32_u(hoursUt.c, longitude.c, equationOfTime.c, &out, &detail)
    try check(code, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_solar_sunset_hour_angle_u`.
public func sunsetHourAngle(latitude: Measured, declination: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_solar_error_detail()
    let code = rm_solar_sunset_hour_angle_u(latitude.c, declination.c, &out, &detail)
    try check(code, detail)
    return MeasuredOut(out)
}

/// Calls `rm_solar_sunset_hour_angle_f32_u`.
public func sunsetHourAngle(latitude: MeasuredF32, declination: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    var detail = rm_solar_error_detail()
    let code = rm_solar_sunset_hour_angle_f32_u(latitude.c, declination.c, &out, &detail)
    try check(code, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_solar_daily_extraterrestrial_horizontal_u`.
public func dailyExtraterrestrialHorizontal(latitude: Measured, declination: Measured, dniExtra: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_solar_error_detail()
    let code = rm_solar_daily_extraterrestrial_horizontal_u(latitude.c, declination.c, dniExtra.c, &out, &detail)
    try check(code, detail)
    return MeasuredOut(out)
}

/// Calls `rm_solar_daily_extraterrestrial_horizontal_f32_u`.
public func dailyExtraterrestrialHorizontal(latitude: MeasuredF32, declination: MeasuredF32, dniExtra: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    var detail = rm_solar_error_detail()
    let code = rm_solar_daily_extraterrestrial_horizontal_f32_u(latitude.c, declination.c, dniExtra.c, &out, &detail)
    try check(code, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_solar_reindl_sky_diffuse_u`.
public func reindlSkyDiffuse(surfaceTilt: Measured, surfaceAzimuth: Measured, solarZenith: Measured, solarAzimuth: Measured, dni: Measured, ghi: Measured, dhi: Measured, dniExtra: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_solar_error_detail()
    let code = rm_solar_reindl_sky_diffuse_u(surfaceTilt.c, surfaceAzimuth.c, solarZenith.c, solarAzimuth.c, dni.c, ghi.c, dhi.c, dniExtra.c, &out, &detail)
    try check(code, detail)
    return MeasuredOut(out)
}

/// Calls `rm_solar_reindl_sky_diffuse_f32_u`.
public func reindlSkyDiffuse(surfaceTilt: MeasuredF32, surfaceAzimuth: MeasuredF32, solarZenith: MeasuredF32, solarAzimuth: MeasuredF32, dni: MeasuredF32, ghi: MeasuredF32, dhi: MeasuredF32, dniExtra: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    var detail = rm_solar_error_detail()
    let code = rm_solar_reindl_sky_diffuse_f32_u(surfaceTilt.c, surfaceAzimuth.c, solarZenith.c, solarAzimuth.c, dni.c, ghi.c, dhi.c, dniExtra.c, &out, &detail)
    try check(code, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_solar_perez_sky_diffuse_u`.
public func perezSkyDiffuse(surfaceTilt: Measured, surfaceAzimuth: Measured, solarZenith: Measured, solarAzimuth: Measured, dni: Measured, dhi: Measured, dniExtra: Measured, airmassAbsolute: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_solar_error_detail()
    let code = rm_solar_perez_sky_diffuse_u(surfaceTilt.c, surfaceAzimuth.c, solarZenith.c, solarAzimuth.c, dni.c, dhi.c, dniExtra.c, airmassAbsolute.c, &out, &detail)
    try check(code, detail)
    return MeasuredOut(out)
}

/// Calls `rm_solar_perez_sky_diffuse_f32_u`.
public func perezSkyDiffuse(surfaceTilt: MeasuredF32, surfaceAzimuth: MeasuredF32, solarZenith: MeasuredF32, solarAzimuth: MeasuredF32, dni: MeasuredF32, dhi: MeasuredF32, dniExtra: MeasuredF32, airmassAbsolute: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    var detail = rm_solar_error_detail()
    let code = rm_solar_perez_sky_diffuse_f32_u(surfaceTilt.c, surfaceAzimuth.c, solarZenith.c, solarAzimuth.c, dni.c, dhi.c, dniExtra.c, airmassAbsolute.c, &out, &detail)
    try check(code, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_solar_klucher_sky_diffuse_u`.
public func klucherSkyDiffuse(surfaceTilt: Measured, surfaceAzimuth: Measured, solarZenith: Measured, solarAzimuth: Measured, ghi: Measured, dhi: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_solar_error_detail()
    let code = rm_solar_klucher_sky_diffuse_u(surfaceTilt.c, surfaceAzimuth.c, solarZenith.c, solarAzimuth.c, ghi.c, dhi.c, &out, &detail)
    try check(code, detail)
    return MeasuredOut(out)
}

/// Calls `rm_solar_klucher_sky_diffuse_f32_u`.
public func klucherSkyDiffuse(surfaceTilt: MeasuredF32, surfaceAzimuth: MeasuredF32, solarZenith: MeasuredF32, solarAzimuth: MeasuredF32, ghi: MeasuredF32, dhi: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    var detail = rm_solar_error_detail()
    let code = rm_solar_klucher_sky_diffuse_f32_u(surfaceTilt.c, surfaceAzimuth.c, solarZenith.c, solarAzimuth.c, ghi.c, dhi.c, &out, &detail)
    try check(code, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_solar_king_sky_diffuse_u`.
public func kingSkyDiffuse(surfaceTilt: Measured, solarZenith: Measured, ghi: Measured, dhi: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_solar_error_detail()
    let code = rm_solar_king_sky_diffuse_u(surfaceTilt.c, solarZenith.c, ghi.c, dhi.c, &out, &detail)
    try check(code, detail)
    return MeasuredOut(out)
}

/// Calls `rm_solar_king_sky_diffuse_f32_u`.
public func kingSkyDiffuse(surfaceTilt: MeasuredF32, solarZenith: MeasuredF32, ghi: MeasuredF32, dhi: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    var detail = rm_solar_error_detail()
    let code = rm_solar_king_sky_diffuse_f32_u(surfaceTilt.c, solarZenith.c, ghi.c, dhi.c, &out, &detail)
    try check(code, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_solar_unix_to_julian_day_u`.
public func unixToJulianDay(seconds: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_solar_error_detail()
    let code = rm_solar_unix_to_julian_day_u(seconds.c, &out, &detail)
    try check(code, detail)
    return MeasuredOut(out)
}

/// Calls `rm_solar_tracker_rotation_u`.
public func trackerRotation(solarZenith: Measured, solarAzimuth: Measured, axisTilt: Measured, axisAzimuth: Measured, maxAngle: Measured, gcr: Measured, backtrack: Bool) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_solar_error_detail()
    let code = rm_solar_tracker_rotation_u(solarZenith.c, solarAzimuth.c, axisTilt.c, axisAzimuth.c, maxAngle.c, gcr.c, (backtrack ? 1 : 0), &out, &detail)
    try check(code, detail)
    return MeasuredOut(out)
}

/// Calls `rm_solar_tracker_rotation_f32_u`.
public func trackerRotation(solarZenith: MeasuredF32, solarAzimuth: MeasuredF32, axisTilt: MeasuredF32, axisAzimuth: MeasuredF32, maxAngle: MeasuredF32, gcr: MeasuredF32, backtrack: Bool) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    var detail = rm_solar_error_detail()
    let code = rm_solar_tracker_rotation_f32_u(solarZenith.c, solarAzimuth.c, axisTilt.c, axisAzimuth.c, maxAngle.c, gcr.c, (backtrack ? 1 : 0), &out, &detail)
    try check(code, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_solar_analytic_sun_position_u`.
public func analyticSunPosition(latitude: Measured, declination: Measured, hourAngle: Measured) throws -> AnalyticPositionMeasuredOut {
    var out = rm_solar_analytic_position_measured_out()
    var detail = rm_solar_error_detail()
    let code = rm_solar_analytic_sun_position_u(latitude.c, declination.c, hourAngle.c, &out, &detail)
    try check(code, detail)
    return AnalyticPositionMeasuredOut(out)
}

/// Calls `rm_solar_analytic_sun_position_f32_u`.
public func analyticSunPosition(latitude: MeasuredF32, declination: MeasuredF32, hourAngle: MeasuredF32) throws -> AnalyticPositionMeasuredOutF32 {
    var out = rm_solar_analytic_position_measured_out_f32()
    var detail = rm_solar_error_detail()
    let code = rm_solar_analytic_sun_position_f32_u(latitude.c, declination.c, hourAngle.c, &out, &detail)
    try check(code, detail)
    return AnalyticPositionMeasuredOutF32(out)
}

/// Calls `rm_solar_tracker_surface_u`.
public func trackerSurface(rotation: Measured, axisTilt: Measured, axisAzimuth: Measured) throws -> SurfaceOrientationMeasuredOut {
    var out = rm_solar_surface_orientation_measured_out()
    var detail = rm_solar_error_detail()
    let code = rm_solar_tracker_surface_u(rotation.c, axisTilt.c, axisAzimuth.c, &out, &detail)
    try check(code, detail)
    return SurfaceOrientationMeasuredOut(out)
}

/// Calls `rm_solar_tracker_surface_f32_u`.
public func trackerSurface(rotation: MeasuredF32, axisTilt: MeasuredF32, axisAzimuth: MeasuredF32) throws -> SurfaceOrientationMeasuredOutF32 {
    var out = rm_solar_surface_orientation_measured_out_f32()
    var detail = rm_solar_error_detail()
    let code = rm_solar_tracker_surface_f32_u(rotation.c, axisTilt.c, axisAzimuth.c, &out, &detail)
    try check(code, detail)
    return SurfaceOrientationMeasuredOutF32(out)
}

/// Calls `rm_solar_airmass_kasten1966_u`.
public func airmassKasten1966(zenith: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_solar_error_detail()
    let code = rm_solar_airmass_kasten1966_u(zenith.c, &out, &detail)
    try check(code, detail)
    return MeasuredOut(out)
}

/// Calls `rm_solar_airmass_kasten1966_f32_u`.
public func airmassKasten1966(zenith: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    var detail = rm_solar_error_detail()
    let code = rm_solar_airmass_kasten1966_f32_u(zenith.c, &out, &detail)
    try check(code, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_solar_perez_components_u`.
public func perezComponents(surfaceTilt: Measured, surfaceAzimuth: Measured, solarZenith: Measured, solarAzimuth: Measured, dni: Measured, dhi: Measured, dniExtra: Measured, airmassAbsolute: Measured) throws -> PerezPartsMeasuredOut {
    var out = rm_solar_perez_parts_measured_out()
    var detail = rm_solar_error_detail()
    let code = rm_solar_perez_components_u(surfaceTilt.c, surfaceAzimuth.c, solarZenith.c, solarAzimuth.c, dni.c, dhi.c, dniExtra.c, airmassAbsolute.c, &out, &detail)
    try check(code, detail)
    return PerezPartsMeasuredOut(out)
}

/// Calls `rm_solar_spa_geocentric_u`.
public func spaGeocentric(jd: Measured, deltaT: Measured) throws -> GeocentricMeasuredOut {
    var out = rm_solar_geocentric_measured_out()
    var detail = rm_solar_error_detail()
    let code = rm_solar_spa_geocentric_u(jd.c, deltaT.c, &out, &detail)
    try check(code, detail)
    return GeocentricMeasuredOut(out)
}

/// Calls `rm_solar_solar_position_u`.
public func solarPosition(jd: Measured, deltaT: Measured, site: SiteMeasured) throws -> TopocentricMeasuredOut {
    var c_site = site.c
    var out = rm_solar_topocentric_measured_out()
    var detail = rm_solar_error_detail()
    let code = rm_solar_solar_position_u(jd.c, deltaT.c, &c_site, &out, &detail)
    try check(code, detail)
    return TopocentricMeasuredOut(out)
}

/// Calls `rm_solar_spa_topocentric_u`.
public func spaTopocentric(geocentric: GeocentricMeasured, site: SiteMeasured) throws -> TopocentricMeasuredOut {
    var c_geocentric = geocentric.c
    var c_site = site.c
    var out = rm_solar_topocentric_measured_out()
    var detail = rm_solar_error_detail()
    let code = rm_solar_spa_topocentric_u(&c_geocentric, &c_site, &out, &detail)
    try check(code, detail)
    return TopocentricMeasuredOut(out)
}

/// Calls `rm_solar_sun_rise_transit_set_u`.
public func sunRiseTransitSet(jd0hUt: Measured, deltaT: Measured, site: SiteMeasured) throws -> SunTimesMeasuredOut {
    var c_site = site.c
    var out = rm_solar_sun_times_measured_out()
    var detail = rm_solar_error_detail()
    let code = rm_solar_sun_rise_transit_set_u(jd0hUt.c, deltaT.c, &c_site, &out, &detail)
    try check(code, detail)
    return SunTimesMeasuredOut(out)
}
