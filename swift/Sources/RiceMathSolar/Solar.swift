// DO NOT EDIT: written by tools/gen_swift.py from the C headers.
// Change the headers or the generator, then run the generator again.

import CRiceMathSolar

/// Calls `rm_solar_julian_day`.
public func julianDay(year: Int32, month: UInt32, day: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_julian_day(year, month, day, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_unix_to_julian_day`.
public func unixToJulianDay(seconds: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_unix_to_julian_day(seconds, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_spa_geocentric`.
public func spaGeocentric(jd: Double, deltaT: Double) throws -> Geocentric {
    var out = rm_solar_geocentric()
    var detail = rm_solar_error_detail()
    let code = rm_solar_spa_geocentric(jd, deltaT, &out, &detail)
    try check(code, detail)
    return Geocentric(out)
}

/// Calls `rm_solar_spa_topocentric`.
public func spaTopocentric(geocentric: Geocentric, site: Site) throws -> Topocentric {
    var c_geocentric = geocentric.c
    var c_site = site.c
    var out = rm_solar_topocentric()
    var detail = rm_solar_error_detail()
    let code = rm_solar_spa_topocentric(&c_geocentric, &c_site, &out, &detail)
    try check(code, detail)
    return Topocentric(out)
}

/// Calls `rm_solar_solar_position`.
public func solarPosition(jd: Double, deltaT: Double, site: Site) throws -> Topocentric {
    var c_site = site.c
    var out = rm_solar_topocentric()
    var detail = rm_solar_error_detail()
    let code = rm_solar_solar_position(jd, deltaT, &c_site, &out, &detail)
    try check(code, detail)
    return Topocentric(out)
}

/// Calls `rm_solar_panel_energy_day`.
public func panelEnergyDay(year: Int32, month: UInt32, day: UInt32, utcOffsetHours: Double, site: Site, panel: Panel, sky: ClearSky, steps: UInt32) throws -> PanelEnergyDayRecord {
    var c_site = site.c
    var c_panel = panel.c
    var c_sky = sky.c
    var out = rm_solar_panel_energy_day_record()
    var detail = rm_solar_error_detail()
    let code = rm_solar_panel_energy_day(year, month, day, utcOffsetHours, &c_site, &c_panel, &c_sky, steps, &out, &detail)
    try check(code, detail)
    return PanelEnergyDayRecord(out)
}

/// Calls `rm_solar_cos_angle_of_incidence`.
public func cosAngleOfIncidence(surfaceTilt: Double, surfaceAzimuth: Double, solarZenith: Double, solarAzimuth: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_cos_angle_of_incidence(surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_cos_angle_of_incidence_f32`.
public func cosAngleOfIncidence(surfaceTilt: Float, surfaceAzimuth: Float, solarZenith: Float, solarAzimuth: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_cos_angle_of_incidence_f32(surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_relative_air_mass`.
public func relativeAirMass(zenith: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_relative_air_mass(zenith, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_relative_air_mass_f32`.
public func relativeAirMass(zenith: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_relative_air_mass_f32(zenith, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_absolute_air_mass`.
public func absoluteAirMass(relativeAirMass: Double, pressure: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_absolute_air_mass(relativeAirMass, pressure, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_absolute_air_mass_f32`.
public func absoluteAirMass(relativeAirMass: Float, pressure: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_absolute_air_mass_f32(relativeAirMass, pressure, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_extraterrestrial_irradiance`.
public func extraterrestrialIrradiance(dayOfYear: Double, solarConstant: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_extraterrestrial_irradiance(dayOfYear, solarConstant, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_extraterrestrial_irradiance_f32`.
public func extraterrestrialIrradiance(dayOfYear: Float, solarConstant: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_extraterrestrial_irradiance_f32(dayOfYear, solarConstant, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_haurwitz_ghi`.
public func haurwitzGhi(zenith: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_haurwitz_ghi(zenith, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_haurwitz_ghi_f32`.
public func haurwitzGhi(zenith: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_haurwitz_ghi_f32(zenith, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_ineichen_perez`.
public func ineichenPerez(zenith: Double, airMass: Double, linkeTurbidity: Double, altitude: Double, dniExtra: Double) throws -> Components {
    var out = rm_solar_components()
    var detail = rm_solar_error_detail()
    let code = rm_solar_ineichen_perez(zenith, airMass, linkeTurbidity, altitude, dniExtra, &out, &detail)
    try check(code, detail)
    return Components(out)
}

/// Calls `rm_solar_ineichen_perez_f32`.
public func ineichenPerez(zenith: Float, airMass: Float, linkeTurbidity: Float, altitude: Float, dniExtra: Float) throws -> ComponentsF32 {
    var out = rm_solar_components_f32()
    var detail = rm_solar_error_detail()
    let code = rm_solar_ineichen_perez_f32(zenith, airMass, linkeTurbidity, altitude, dniExtra, &out, &detail)
    try check(code, detail)
    return ComponentsF32(out)
}

/// Calls `rm_solar_clearness_index`.
public func clearnessIndex(ghi: Double, zenith: Double, dniExtra: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_clearness_index(ghi, zenith, dniExtra, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_clearness_index_f32`.
public func clearnessIndex(ghi: Float, zenith: Float, dniExtra: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_clearness_index_f32(ghi, zenith, dniExtra, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_airmass_kasten1966`.
public func airmassKasten1966(zenith: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_airmass_kasten1966(zenith, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_airmass_kasten1966_f32`.
public func airmassKasten1966(zenith: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_airmass_kasten1966_f32(zenith, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_disc_kn`.
public func discKn(kt: Double, airmass: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_disc_kn(kt, airmass, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_disc_kn_f32`.
public func discKn(kt: Float, airmass: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_disc_kn_f32(kt, airmass, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_disc`.
public func disc(ghi: Double, zenith: Double, i0Normal: Double, airmassAbsolute: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_disc(ghi, zenith, i0Normal, airmassAbsolute, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_disc_f32`.
public func disc(ghi: Float, zenith: Float, i0Normal: Float, airmassAbsolute: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_disc_f32(ghi, zenith, i0Normal, airmassAbsolute, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_erbs_diffuse_fraction`.
public func erbsDiffuseFraction(clearnessIndex: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_erbs_diffuse_fraction(clearnessIndex, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_erbs_diffuse_fraction_f32`.
public func erbsDiffuseFraction(clearnessIndex: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_erbs_diffuse_fraction_f32(clearnessIndex, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_erbs`.
public func erbs(ghi: Double, zenith: Double, dniExtra: Double) throws -> Components {
    var out = rm_solar_components()
    var detail = rm_solar_error_detail()
    let code = rm_solar_erbs(ghi, zenith, dniExtra, &out, &detail)
    try check(code, detail)
    return Components(out)
}

/// Calls `rm_solar_erbs_f32`.
public func erbs(ghi: Float, zenith: Float, dniExtra: Float) throws -> ComponentsF32 {
    var out = rm_solar_components_f32()
    var detail = rm_solar_error_detail()
    let code = rm_solar_erbs_f32(ghi, zenith, dniExtra, &out, &detail)
    try check(code, detail)
    return ComponentsF32(out)
}

/// Calls `rm_solar_isotropic_sky_diffuse`.
public func isotropicSkyDiffuse(surfaceTilt: Double, dhi: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_isotropic_sky_diffuse(surfaceTilt, dhi, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_isotropic_sky_diffuse_f32`.
public func isotropicSkyDiffuse(surfaceTilt: Float, dhi: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_isotropic_sky_diffuse_f32(surfaceTilt, dhi, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_ground_diffuse`.
public func groundDiffuse(surfaceTilt: Double, ghi: Double, albedo: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_ground_diffuse(surfaceTilt, ghi, albedo, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_ground_diffuse_f32`.
public func groundDiffuse(surfaceTilt: Float, ghi: Float, albedo: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_ground_diffuse_f32(surfaceTilt, ghi, albedo, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_beam_component`.
public func beamComponent(surfaceTilt: Double, surfaceAzimuth: Double, solarZenith: Double, solarAzimuth: Double, dni: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_beam_component(surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, dni, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_beam_component_f32`.
public func beamComponent(surfaceTilt: Float, surfaceAzimuth: Float, solarZenith: Float, solarAzimuth: Float, dni: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_beam_component_f32(surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, dni, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_hay_davies_sky_diffuse`.
public func hayDaviesSkyDiffuse(surfaceTilt: Double, surfaceAzimuth: Double, solarZenith: Double, solarAzimuth: Double, dni: Double, dhi: Double, dniExtra: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_hay_davies_sky_diffuse(surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, dni, dhi, dniExtra, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_hay_davies_sky_diffuse_f32`.
public func hayDaviesSkyDiffuse(surfaceTilt: Float, surfaceAzimuth: Float, solarZenith: Float, solarAzimuth: Float, dni: Float, dhi: Float, dniExtra: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_hay_davies_sky_diffuse_f32(surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, dni, dhi, dniExtra, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_ashrae_iam`.
public func ashraeIam(aoi: Double, b0: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_ashrae_iam(aoi, b0, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_ashrae_iam_f32`.
public func ashraeIam(aoi: Float, b0: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_ashrae_iam_f32(aoi, b0, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_martin_ruiz_iam`.
public func martinRuizIam(aoi: Double, aR: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_martin_ruiz_iam(aoi, aR, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_martin_ruiz_iam_f32`.
public func martinRuizIam(aoi: Float, aR: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_martin_ruiz_iam_f32(aoi, aR, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_physical_iam`.
public func physicalIam(aoi: Double, n: Double, extinction: Double, thickness: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_physical_iam(aoi, n, extinction, thickness, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_physical_iam_f32`.
public func physicalIam(aoi: Float, n: Float, extinction: Float, thickness: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_physical_iam_f32(aoi, n, extinction, thickness, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_sandia_module_temperature`.
public func sandiaModuleTemperature(poaGlobal: Double, tempAir: Double, windSpeed: Double, a: Double, b: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_sandia_module_temperature(poaGlobal, tempAir, windSpeed, a, b, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_sandia_module_temperature_f32`.
public func sandiaModuleTemperature(poaGlobal: Float, tempAir: Float, windSpeed: Float, a: Float, b: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_sandia_module_temperature_f32(poaGlobal, tempAir, windSpeed, a, b, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_sandia_cell_temperature`.
public func sandiaCellTemperature(poaGlobal: Double, tempAir: Double, windSpeed: Double, a: Double, b: Double, deltaT: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_sandia_cell_temperature(poaGlobal, tempAir, windSpeed, a, b, deltaT, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_sandia_cell_temperature_f32`.
public func sandiaCellTemperature(poaGlobal: Float, tempAir: Float, windSpeed: Float, a: Float, b: Float, deltaT: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_sandia_cell_temperature_f32(poaGlobal, tempAir, windSpeed, a, b, deltaT, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_faiman_temperature`.
public func faimanTemperature(poaGlobal: Double, tempAir: Double, windSpeed: Double, u0: Double, u1: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_faiman_temperature(poaGlobal, tempAir, windSpeed, u0, u1, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_faiman_temperature_f32`.
public func faimanTemperature(poaGlobal: Float, tempAir: Float, windSpeed: Float, u0: Float, u1: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_faiman_temperature_f32(poaGlobal, tempAir, windSpeed, u0, u1, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_pvsyst_temperature`.
public func pvsystTemperature(poaGlobal: Double, tempAir: Double, windSpeed: Double, uC: Double, uV: Double, moduleEfficiency: Double, alphaAbsorption: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_pvsyst_temperature(poaGlobal, tempAir, windSpeed, uC, uV, moduleEfficiency, alphaAbsorption, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_pvsyst_temperature_f32`.
public func pvsystTemperature(poaGlobal: Float, tempAir: Float, windSpeed: Float, uC: Float, uV: Float, moduleEfficiency: Float, alphaAbsorption: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_pvsyst_temperature_f32(poaGlobal, tempAir, windSpeed, uC, uV, moduleEfficiency, alphaAbsorption, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_delta_t`.
public func deltaT(year: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_delta_t(year, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_delta_t_f32`.
public func deltaT(year: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_delta_t_f32(year, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_desoto_parameters`.
public func desotoParameters(s: Double, tCell: Double, alphaSc: Double, aRef: Double, ilRef: Double, i0Ref: Double, rshRef: Double, rs: Double, egRef: Double, degDt: Double) throws -> Desoto {
    var out = rm_solar_desoto()
    var detail = rm_solar_error_detail()
    let code = rm_solar_desoto_parameters(s, tCell, alphaSc, aRef, ilRef, i0Ref, rshRef, rs, egRef, degDt, &out, &detail)
    try check(code, detail)
    return Desoto(out)
}

/// Calls `rm_solar_desoto_parameters_f32`.
public func desotoParameters(s: Float, tCell: Float, alphaSc: Float, aRef: Float, ilRef: Float, i0Ref: Float, rshRef: Float, rs: Float, egRef: Float, degDt: Float) throws -> DesotoF32 {
    var out = rm_solar_desoto_f32()
    var detail = rm_solar_error_detail()
    let code = rm_solar_desoto_parameters_f32(s, tCell, alphaSc, aRef, ilRef, i0Ref, rshRef, rs, egRef, degDt, &out, &detail)
    try check(code, detail)
    return DesotoF32(out)
}

/// Calls `rm_solar_current_at_voltage`.
public func currentAtVoltage(v: Double, il: Double, i0: Double, a: Double, rs: Double, rsh: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_current_at_voltage(v, il, i0, a, rs, rsh, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_current_at_voltage_f32`.
public func currentAtVoltage(v: Float, il: Float, i0: Float, a: Float, rs: Float, rsh: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_current_at_voltage_f32(v, il, i0, a, rs, rsh, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_voltage_at_current`.
public func voltageAtCurrent(i: Double, il: Double, i0: Double, a: Double, rs: Double, rsh: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_voltage_at_current(i, il, i0, a, rs, rsh, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_voltage_at_current_f32`.
public func voltageAtCurrent(i: Float, il: Float, i0: Float, a: Float, rs: Float, rsh: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_voltage_at_current_f32(i, il, i0, a, rs, rsh, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_open_circuit_voltage`.
public func openCircuitVoltage(il: Double, i0: Double, a: Double, rs: Double, rsh: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_open_circuit_voltage(il, i0, a, rs, rsh, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_open_circuit_voltage_f32`.
public func openCircuitVoltage(il: Float, i0: Float, a: Float, rs: Float, rsh: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_open_circuit_voltage_f32(il, i0, a, rs, rsh, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_short_circuit_current`.
public func shortCircuitCurrent(il: Double, i0: Double, a: Double, rs: Double, rsh: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_short_circuit_current(il, i0, a, rs, rsh, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_short_circuit_current_f32`.
public func shortCircuitCurrent(il: Float, i0: Float, a: Float, rs: Float, rsh: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_short_circuit_current_f32(il, i0, a, rs, rsh, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_max_power_point`.
public func maxPowerPoint(il: Double, i0: Double, a: Double, rs: Double, rsh: Double) throws -> MaxPower {
    var out = rm_solar_max_power()
    var detail = rm_solar_error_detail()
    let code = rm_solar_max_power_point(il, i0, a, rs, rsh, &out, &detail)
    try check(code, detail)
    return MaxPower(out)
}

/// Calls `rm_solar_max_power_point_f32`.
public func maxPowerPoint(il: Float, i0: Float, a: Float, rs: Float, rsh: Float) throws -> MaxPowerF32 {
    var out = rm_solar_max_power_f32()
    var detail = rm_solar_error_detail()
    let code = rm_solar_max_power_point_f32(il, i0, a, rs, rsh, &out, &detail)
    try check(code, detail)
    return MaxPowerF32(out)
}

/// Calls `rm_solar_ross_temperature`.
public func rossTemperature(poaGlobal: Double, tempAir: Double, noct: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_ross_temperature(poaGlobal, tempAir, noct, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_ross_temperature_f32`.
public func rossTemperature(poaGlobal: Float, tempAir: Float, noct: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_ross_temperature_f32(poaGlobal, tempAir, noct, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_noct_simple_temperature`.
public func noctSimpleTemperature(poaGlobal: Double, tempAir: Double, noct: Double, moduleEfficiency: Double, transmittanceAbsorptance: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_noct_simple_temperature(poaGlobal, tempAir, noct, moduleEfficiency, transmittanceAbsorptance, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_noct_simple_temperature_f32`.
public func noctSimpleTemperature(poaGlobal: Float, tempAir: Float, noct: Float, moduleEfficiency: Float, transmittanceAbsorptance: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_noct_simple_temperature_f32(poaGlobal, tempAir, noct, moduleEfficiency, transmittanceAbsorptance, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_generic_linear_temperature`.
public func genericLinearTemperature(poaGlobal: Double, tempAir: Double, windSpeed: Double, uConst: Double, duWind: Double, moduleEfficiency: Double, absorptance: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_generic_linear_temperature(poaGlobal, tempAir, windSpeed, uConst, duWind, moduleEfficiency, absorptance, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_generic_linear_temperature_f32`.
public func genericLinearTemperature(poaGlobal: Float, tempAir: Float, windSpeed: Float, uConst: Float, duWind: Float, moduleEfficiency: Float, absorptance: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_generic_linear_temperature_f32(poaGlobal, tempAir, windSpeed, uConst, duWind, moduleEfficiency, absorptance, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_boland_diffuse_fraction`.
public func bolandDiffuseFraction(clearnessIndex: Double, a: Double, b: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_boland_diffuse_fraction(clearnessIndex, a, b, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_boland_diffuse_fraction_f32`.
public func bolandDiffuseFraction(clearnessIndex: Float, a: Float, b: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_boland_diffuse_fraction_f32(clearnessIndex, a, b, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_boland`.
public func boland(ghi: Double, zenith: Double, dniExtra: Double, a: Double, b: Double) throws -> Components {
    var out = rm_solar_components()
    var detail = rm_solar_error_detail()
    let code = rm_solar_boland(ghi, zenith, dniExtra, a, b, &out, &detail)
    try check(code, detail)
    return Components(out)
}

/// Calls `rm_solar_boland_f32`.
public func boland(ghi: Float, zenith: Float, dniExtra: Float, a: Float, b: Float) throws -> ComponentsF32 {
    var out = rm_solar_components_f32()
    var detail = rm_solar_error_detail()
    let code = rm_solar_boland_f32(ghi, zenith, dniExtra, a, b, &out, &detail)
    try check(code, detail)
    return ComponentsF32(out)
}

/// Calls `rm_solar_orgill_hollands_diffuse_fraction`.
public func orgillHollandsDiffuseFraction(clearnessIndex: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_orgill_hollands_diffuse_fraction(clearnessIndex, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_orgill_hollands_diffuse_fraction_f32`.
public func orgillHollandsDiffuseFraction(clearnessIndex: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_orgill_hollands_diffuse_fraction_f32(clearnessIndex, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_orgill_hollands`.
public func orgillHollands(ghi: Double, zenith: Double, dniExtra: Double) throws -> Components {
    var out = rm_solar_components()
    var detail = rm_solar_error_detail()
    let code = rm_solar_orgill_hollands(ghi, zenith, dniExtra, &out, &detail)
    try check(code, detail)
    return Components(out)
}

/// Calls `rm_solar_orgill_hollands_f32`.
public func orgillHollands(ghi: Float, zenith: Float, dniExtra: Float) throws -> ComponentsF32 {
    var out = rm_solar_components_f32()
    var detail = rm_solar_error_detail()
    let code = rm_solar_orgill_hollands_f32(ghi, zenith, dniExtra, &out, &detail)
    try check(code, detail)
    return ComponentsF32(out)
}

/// Calls `rm_solar_closure_dni`.
public func closureDni(ghi: Double, dhi: Double, zenith: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_closure_dni(ghi, dhi, zenith, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_closure_dni_f32`.
public func closureDni(ghi: Float, dhi: Float, zenith: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_closure_dni_f32(ghi, dhi, zenith, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_closure_ghi`.
public func closureGhi(dni: Double, dhi: Double, zenith: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_closure_ghi(dni, dhi, zenith, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_closure_ghi_f32`.
public func closureGhi(dni: Float, dhi: Float, zenith: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_closure_ghi_f32(dni, dhi, zenith, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_closure_dhi`.
public func closureDhi(ghi: Double, dni: Double, zenith: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_closure_dhi(ghi, dni, zenith, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_closure_dhi_f32`.
public func closureDhi(ghi: Float, dni: Float, zenith: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_closure_dhi_f32(ghi, dni, zenith, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_clearsky_index`.
public func clearskyIndex(ghi: Double, clearskyGhi: Double, maxIndex: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_clearsky_index(ghi, clearskyGhi, maxIndex, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_clearsky_index_f32`.
public func clearskyIndex(ghi: Float, clearskyGhi: Float, maxIndex: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_clearsky_index_f32(ghi, clearskyGhi, maxIndex, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_tracker_ideal_rotation`.
public func trackerIdealRotation(solarZenith: Double, solarAzimuth: Double, axisTilt: Double, axisAzimuth: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_tracker_ideal_rotation(solarZenith, solarAzimuth, axisTilt, axisAzimuth, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_tracker_ideal_rotation_f32`.
public func trackerIdealRotation(solarZenith: Float, solarAzimuth: Float, axisTilt: Float, axisAzimuth: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_tracker_ideal_rotation_f32(solarZenith, solarAzimuth, axisTilt, axisAzimuth, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_profile_angle`.
public func profileAngle(solarZenith: Double, solarAzimuth: Double, surfaceAzimuth: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_profile_angle(solarZenith, solarAzimuth, surfaceAzimuth, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_profile_angle_f32`.
public func profileAngle(solarZenith: Float, solarAzimuth: Float, surfaceAzimuth: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_profile_angle_f32(solarZenith, solarAzimuth, surfaceAzimuth, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_masking_angle`.
public func maskingAngle(surfaceTilt: Double, gcr: Double, slantHeight: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_masking_angle(surfaceTilt, gcr, slantHeight, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_masking_angle_f32`.
public func maskingAngle(surfaceTilt: Float, gcr: Float, slantHeight: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_masking_angle_f32(surfaceTilt, gcr, slantHeight, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_row_shaded_fraction`.
public func rowShadedFraction(profileAngle: Double, surfaceTilt: Double, gcr: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_row_shaded_fraction(profileAngle, surfaceTilt, gcr, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_row_shaded_fraction_f32`.
public func rowShadedFraction(profileAngle: Float, surfaceTilt: Float, gcr: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_row_shaded_fraction_f32(profileAngle, surfaceTilt, gcr, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_masked_sky_view_factor`.
public func maskedSkyViewFactor(surfaceTilt: Double, maskingAngle: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_masked_sky_view_factor(surfaceTilt, maskingAngle, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_masked_sky_view_factor_f32`.
public func maskedSkyViewFactor(surfaceTilt: Float, maskingAngle: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_masked_sky_view_factor_f32(surfaceTilt, maskingAngle, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_tracker_rotation`.
public func trackerRotation(solarZenith: Double, solarAzimuth: Double, axisTilt: Double, axisAzimuth: Double, maxAngle: Double, gcr: Double, backtrack: Bool) throws -> Double {
    var out: Double = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_tracker_rotation(solarZenith, solarAzimuth, axisTilt, axisAzimuth, maxAngle, gcr, (backtrack ? 1 : 0), &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_tracker_surface`.
public func trackerSurface(rotation: Double, axisTilt: Double, axisAzimuth: Double) throws -> SurfaceOrientation {
    var out = rm_solar_surface_orientation()
    var detail = rm_solar_error_detail()
    let code = rm_solar_tracker_surface(rotation, axisTilt, axisAzimuth, &out, &detail)
    try check(code, detail)
    return SurfaceOrientation(out)
}

/// Calls `rm_solar_tracker_rotation_f32`.
public func trackerRotation(solarZenith: Float, solarAzimuth: Float, axisTilt: Float, axisAzimuth: Float, maxAngle: Float, gcr: Float, backtrack: Bool) throws -> Float {
    var out: Float = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_tracker_rotation_f32(solarZenith, solarAzimuth, axisTilt, axisAzimuth, maxAngle, gcr, (backtrack ? 1 : 0), &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_tracker_surface_f32`.
public func trackerSurface(rotation: Float, axisTilt: Float, axisAzimuth: Float) throws -> SurfaceOrientationF32 {
    var out = rm_solar_surface_orientation_f32()
    var detail = rm_solar_error_detail()
    let code = rm_solar_tracker_surface_f32(rotation, axisTilt, axisAzimuth, &out, &detail)
    try check(code, detail)
    return SurfaceOrientationF32(out)
}

/// Calls `rm_solar_schlick_iam`.
public func schlickIam(aoi: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_schlick_iam(aoi, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_schlick_iam_f32`.
public func schlickIam(aoi: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_schlick_iam_f32(aoi, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_hour_angle`.
public func hourAngle(hoursUt: Double, longitude: Double, equationOfTime: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_hour_angle(hoursUt, longitude, equationOfTime, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_hour_angle_f32`.
public func hourAngle(hoursUt: Float, longitude: Float, equationOfTime: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_hour_angle_f32(hoursUt, longitude, equationOfTime, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_sunset_hour_angle`.
public func sunsetHourAngle(latitude: Double, declination: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_sunset_hour_angle(latitude, declination, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_sunset_hour_angle_f32`.
public func sunsetHourAngle(latitude: Float, declination: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_sunset_hour_angle_f32(latitude, declination, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_daily_extraterrestrial_horizontal`.
public func dailyExtraterrestrialHorizontal(latitude: Double, declination: Double, dniExtra: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_daily_extraterrestrial_horizontal(latitude, declination, dniExtra, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_daily_extraterrestrial_horizontal_f32`.
public func dailyExtraterrestrialHorizontal(latitude: Float, declination: Float, dniExtra: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_daily_extraterrestrial_horizontal_f32(latitude, declination, dniExtra, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_reindl_sky_diffuse`.
public func reindlSkyDiffuse(surfaceTilt: Double, surfaceAzimuth: Double, solarZenith: Double, solarAzimuth: Double, dni: Double, ghi: Double, dhi: Double, dniExtra: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_reindl_sky_diffuse(surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, dni, ghi, dhi, dniExtra, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_reindl_sky_diffuse_f32`.
public func reindlSkyDiffuse(surfaceTilt: Float, surfaceAzimuth: Float, solarZenith: Float, solarAzimuth: Float, dni: Float, ghi: Float, dhi: Float, dniExtra: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_reindl_sky_diffuse_f32(surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, dni, ghi, dhi, dniExtra, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_perez_sky_diffuse`.
public func perezSkyDiffuse(surfaceTilt: Double, surfaceAzimuth: Double, solarZenith: Double, solarAzimuth: Double, dni: Double, dhi: Double, dniExtra: Double, airmassAbsolute: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_perez_sky_diffuse(surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, dni, dhi, dniExtra, airmassAbsolute, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_perez_sky_diffuse_f32`.
public func perezSkyDiffuse(surfaceTilt: Float, surfaceAzimuth: Float, solarZenith: Float, solarAzimuth: Float, dni: Float, dhi: Float, dniExtra: Float, airmassAbsolute: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_perez_sky_diffuse_f32(surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, dni, dhi, dniExtra, airmassAbsolute, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_perez_components`.
public func perezComponents(surfaceTilt: Double, surfaceAzimuth: Double, solarZenith: Double, solarAzimuth: Double, dni: Double, dhi: Double, dniExtra: Double, airmassAbsolute: Double) throws -> PerezParts {
    var out = rm_solar_perez_parts()
    var detail = rm_solar_error_detail()
    let code = rm_solar_perez_components(surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, dni, dhi, dniExtra, airmassAbsolute, &out, &detail)
    try check(code, detail)
    return PerezParts(out)
}

/// Calls `rm_solar_perez_components_f32`.
public func perezComponents(surfaceTilt: Float, surfaceAzimuth: Float, solarZenith: Float, solarAzimuth: Float, dni: Float, dhi: Float, dniExtra: Float, airmassAbsolute: Float) throws -> PerezPartsF32 {
    var out = rm_solar_perez_parts_f32()
    var detail = rm_solar_error_detail()
    let code = rm_solar_perez_components_f32(surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, dni, dhi, dniExtra, airmassAbsolute, &out, &detail)
    try check(code, detail)
    return PerezPartsF32(out)
}

/// Calls `rm_solar_klucher_sky_diffuse`.
public func klucherSkyDiffuse(surfaceTilt: Double, surfaceAzimuth: Double, solarZenith: Double, solarAzimuth: Double, ghi: Double, dhi: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_klucher_sky_diffuse(surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, ghi, dhi, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_klucher_sky_diffuse_f32`.
public func klucherSkyDiffuse(surfaceTilt: Float, surfaceAzimuth: Float, solarZenith: Float, solarAzimuth: Float, ghi: Float, dhi: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_klucher_sky_diffuse_f32(surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, ghi, dhi, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_king_sky_diffuse`.
public func kingSkyDiffuse(surfaceTilt: Double, solarZenith: Double, ghi: Double, dhi: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_king_sky_diffuse(surfaceTilt, solarZenith, ghi, dhi, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_king_sky_diffuse_f32`.
public func kingSkyDiffuse(surfaceTilt: Float, solarZenith: Float, ghi: Float, dhi: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_king_sky_diffuse_f32(surfaceTilt, solarZenith, ghi, dhi, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_sun_rise_transit_set`.
public func sunRiseTransitSet(jd0hUt: Double, deltaT: Double, site: Site) throws -> SunTimes {
    var c_site = site.c
    var out = rm_solar_sun_times()
    var detail = rm_solar_error_detail()
    let code = rm_solar_sun_rise_transit_set(jd0hUt, deltaT, &c_site, &out, &detail)
    try check(code, detail)
    return SunTimes(out)
}

/// Calls `rm_solar_analytic_sun_position`.
public func analyticSunPosition(latitude: Double, declination: Double, hourAngle: Double) throws -> AnalyticPosition {
    var out = rm_solar_analytic_position()
    var detail = rm_solar_error_detail()
    let code = rm_solar_analytic_sun_position(latitude, declination, hourAngle, &out, &detail)
    try check(code, detail)
    return AnalyticPosition(out)
}

/// Calls `rm_solar_sapm_iam`.
public func sapmIam(aoi: Double, b: [Double]) throws -> Double {
    guard b.count == 6 else { throw SolarError(field: "b", reason: "b needs 6 numbers") }
    var out: Double = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_sapm_iam(aoi, b, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_table_iam`.
public func tableIam(aoi: Double, angles: [Double], values: [Double]) throws -> Double {
    var out: Double = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_table_iam(aoi, angles, UInt32(truncatingIfNeeded: angles.count), values, UInt32(truncatingIfNeeded: values.count), &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_analytic_sun_position_f32`.
public func analyticSunPosition(latitude: Float, declination: Float, hourAngle: Float) throws -> AnalyticPositionF32 {
    var out = rm_solar_analytic_position_f32()
    var detail = rm_solar_error_detail()
    let code = rm_solar_analytic_sun_position_f32(latitude, declination, hourAngle, &out, &detail)
    try check(code, detail)
    return AnalyticPositionF32(out)
}

/// Calls `rm_solar_sapm_iam_f32`.
public func sapmIam(aoi: Float, b: [Float]) throws -> Float {
    var out: Float = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_sapm_iam_f32(aoi, b, &out, &detail)
    try check(code, detail)
    return out
}

/// Calls `rm_solar_table_iam_f32`.
public func tableIam(aoi: Float, angles: [Float], values: [Float]) throws -> Float {
    var out: Float = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_table_iam_f32(aoi, angles, UInt32(truncatingIfNeeded: angles.count), values, UInt32(truncatingIfNeeded: values.count), &out, &detail)
    try check(code, detail)
    return out
}
