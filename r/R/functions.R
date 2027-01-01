# Generated from capi/include/ricemath_solar.h. One call per C function. A function with an uncertain form first checks its arguments for a classed value (see uncertain.R).

julian_day <- function(year, month, day) .Call(C_julian_day, year, month, day)
unix_to_julian_day <- function(seconds) {
  if (is.list(seconds) || is.object(seconds)) { r <- .uncertain_call("unix_to_julian_day", list(seconds = seconds), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_unix_to_julian_day, seconds)
}
spa_geocentric <- function(jd, delta_t) {
  if (is.list(jd) || is.object(jd) || is.list(delta_t) || is.object(delta_t)) { r <- .uncertain_call("spa_geocentric", list(jd = jd, delta_t = delta_t), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_spa_geocentric, jd, delta_t)
}
spa_topocentric <- function(geocentric, site) .Call(C_spa_topocentric, geocentric, site)
solar_position <- function(jd, delta_t, site) {
  if (is.list(jd) || is.object(jd) || is.list(delta_t) || is.object(delta_t) || is.list(site) || is.object(site)) { r <- .uncertain_call("solar_position", list(jd = jd, delta_t = delta_t, site = site), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_solar_position, jd, delta_t, site)
}
cos_angle_of_incidence <- function(surface_tilt, surface_azimuth, solar_zenith, solar_azimuth) {
  if (is.list(surface_tilt) || is.object(surface_tilt) || is.list(surface_azimuth) || is.object(surface_azimuth) || is.list(solar_zenith) || is.object(solar_zenith) || is.list(solar_azimuth) || is.object(solar_azimuth)) { r <- .uncertain_call("cos_angle_of_incidence", list(surface_tilt = surface_tilt, surface_azimuth = surface_azimuth, solar_zenith = solar_zenith, solar_azimuth = solar_azimuth), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_cos_angle_of_incidence, surface_tilt, surface_azimuth, solar_zenith, solar_azimuth)
}
relative_air_mass <- function(zenith) {
  if (is.list(zenith) || is.object(zenith)) { r <- .uncertain_call("relative_air_mass", list(zenith = zenith), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_relative_air_mass, zenith)
}
absolute_air_mass <- function(relative_air_mass, pressure) {
  if (is.list(relative_air_mass) || is.object(relative_air_mass) || is.list(pressure) || is.object(pressure)) { r <- .uncertain_call("absolute_air_mass", list(relative_air_mass = relative_air_mass, pressure = pressure), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_absolute_air_mass, relative_air_mass, pressure)
}
extraterrestrial_irradiance <- function(day_of_year, solar_constant) {
  if (is.list(day_of_year) || is.object(day_of_year) || is.list(solar_constant) || is.object(solar_constant)) { r <- .uncertain_call("extraterrestrial_irradiance", list(day_of_year = day_of_year, solar_constant = solar_constant), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_extraterrestrial_irradiance, day_of_year, solar_constant)
}
haurwitz_ghi <- function(zenith) {
  if (is.list(zenith) || is.object(zenith)) { r <- .uncertain_call("haurwitz_ghi", list(zenith = zenith), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_haurwitz_ghi, zenith)
}
ineichen_perez <- function(zenith, air_mass, linke_turbidity, altitude, dni_extra) {
  if (is.list(zenith) || is.object(zenith) || is.list(air_mass) || is.object(air_mass) || is.list(linke_turbidity) || is.object(linke_turbidity) || is.list(altitude) || is.object(altitude) || is.list(dni_extra) || is.object(dni_extra)) { r <- .uncertain_call("ineichen_perez", list(zenith = zenith, air_mass = air_mass, linke_turbidity = linke_turbidity, altitude = altitude, dni_extra = dni_extra), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_ineichen_perez, zenith, air_mass, linke_turbidity, altitude, dni_extra)
}
clearness_index <- function(ghi, zenith, dni_extra) {
  if (is.list(ghi) || is.object(ghi) || is.list(zenith) || is.object(zenith) || is.list(dni_extra) || is.object(dni_extra)) { r <- .uncertain_call("clearness_index", list(ghi = ghi, zenith = zenith, dni_extra = dni_extra), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_clearness_index, ghi, zenith, dni_extra)
}
erbs_diffuse_fraction <- function(clearness_index) {
  if (is.list(clearness_index) || is.object(clearness_index)) { r <- .uncertain_call("erbs_diffuse_fraction", list(clearness_index = clearness_index), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_erbs_diffuse_fraction, clearness_index)
}
erbs <- function(ghi, zenith, dni_extra) {
  if (is.list(ghi) || is.object(ghi) || is.list(zenith) || is.object(zenith) || is.list(dni_extra) || is.object(dni_extra)) { r <- .uncertain_call("erbs", list(ghi = ghi, zenith = zenith, dni_extra = dni_extra), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_erbs, ghi, zenith, dni_extra)
}
isotropic_sky_diffuse <- function(surface_tilt, dhi) {
  if (is.list(surface_tilt) || is.object(surface_tilt) || is.list(dhi) || is.object(dhi)) { r <- .uncertain_call("isotropic_sky_diffuse", list(surface_tilt = surface_tilt, dhi = dhi), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_isotropic_sky_diffuse, surface_tilt, dhi)
}
ground_diffuse <- function(surface_tilt, ghi, albedo) {
  if (is.list(surface_tilt) || is.object(surface_tilt) || is.list(ghi) || is.object(ghi) || is.list(albedo) || is.object(albedo)) { r <- .uncertain_call("ground_diffuse", list(surface_tilt = surface_tilt, ghi = ghi, albedo = albedo), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_ground_diffuse, surface_tilt, ghi, albedo)
}
beam_component <- function(surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni) {
  if (is.list(surface_tilt) || is.object(surface_tilt) || is.list(surface_azimuth) || is.object(surface_azimuth) || is.list(solar_zenith) || is.object(solar_zenith) || is.list(solar_azimuth) || is.object(solar_azimuth) || is.list(dni) || is.object(dni)) { r <- .uncertain_call("beam_component", list(surface_tilt = surface_tilt, surface_azimuth = surface_azimuth, solar_zenith = solar_zenith, solar_azimuth = solar_azimuth, dni = dni), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_beam_component, surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni)
}
hay_davies_sky_diffuse <- function(surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni, dhi, dni_extra) {
  if (is.list(surface_tilt) || is.object(surface_tilt) || is.list(surface_azimuth) || is.object(surface_azimuth) || is.list(solar_zenith) || is.object(solar_zenith) || is.list(solar_azimuth) || is.object(solar_azimuth) || is.list(dni) || is.object(dni) || is.list(dhi) || is.object(dhi) || is.list(dni_extra) || is.object(dni_extra)) { r <- .uncertain_call("hay_davies_sky_diffuse", list(surface_tilt = surface_tilt, surface_azimuth = surface_azimuth, solar_zenith = solar_zenith, solar_azimuth = solar_azimuth, dni = dni, dhi = dhi, dni_extra = dni_extra), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_hay_davies_sky_diffuse, surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni, dhi, dni_extra)
}
ashrae_iam <- function(aoi, b0) {
  if (is.list(aoi) || is.object(aoi) || is.list(b0) || is.object(b0)) { r <- .uncertain_call("ashrae_iam", list(aoi = aoi, b0 = b0), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_ashrae_iam, aoi, b0)
}
martin_ruiz_iam <- function(aoi, a_r) {
  if (is.list(aoi) || is.object(aoi) || is.list(a_r) || is.object(a_r)) { r <- .uncertain_call("martin_ruiz_iam", list(aoi = aoi, a_r = a_r), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_martin_ruiz_iam, aoi, a_r)
}
physical_iam <- function(aoi, n, extinction, thickness) {
  if (is.list(aoi) || is.object(aoi) || is.list(n) || is.object(n) || is.list(extinction) || is.object(extinction) || is.list(thickness) || is.object(thickness)) { r <- .uncertain_call("physical_iam", list(aoi = aoi, n = n, extinction = extinction, thickness = thickness), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_physical_iam, aoi, n, extinction, thickness)
}
sandia_module_temperature <- function(poa_global, temp_air, wind_speed, a, b) {
  if (is.list(poa_global) || is.object(poa_global) || is.list(temp_air) || is.object(temp_air) || is.list(wind_speed) || is.object(wind_speed) || is.list(a) || is.object(a) || is.list(b) || is.object(b)) { r <- .uncertain_call("sandia_module_temperature", list(poa_global = poa_global, temp_air = temp_air, wind_speed = wind_speed, a = a, b = b), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_sandia_module_temperature, poa_global, temp_air, wind_speed, a, b)
}
sandia_cell_temperature <- function(poa_global, temp_air, wind_speed, a, b, delta_t) {
  if (is.list(poa_global) || is.object(poa_global) || is.list(temp_air) || is.object(temp_air) || is.list(wind_speed) || is.object(wind_speed) || is.list(a) || is.object(a) || is.list(b) || is.object(b) || is.list(delta_t) || is.object(delta_t)) { r <- .uncertain_call("sandia_cell_temperature", list(poa_global = poa_global, temp_air = temp_air, wind_speed = wind_speed, a = a, b = b, delta_t = delta_t), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_sandia_cell_temperature, poa_global, temp_air, wind_speed, a, b, delta_t)
}
faiman_temperature <- function(poa_global, temp_air, wind_speed, u0, u1) {
  if (is.list(poa_global) || is.object(poa_global) || is.list(temp_air) || is.object(temp_air) || is.list(wind_speed) || is.object(wind_speed) || is.list(u0) || is.object(u0) || is.list(u1) || is.object(u1)) { r <- .uncertain_call("faiman_temperature", list(poa_global = poa_global, temp_air = temp_air, wind_speed = wind_speed, u0 = u0, u1 = u1), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_faiman_temperature, poa_global, temp_air, wind_speed, u0, u1)
}
pvsyst_temperature <- function(poa_global, temp_air, wind_speed, u_c, u_v, module_efficiency, alpha_absorption) {
  if (is.list(poa_global) || is.object(poa_global) || is.list(temp_air) || is.object(temp_air) || is.list(wind_speed) || is.object(wind_speed) || is.list(u_c) || is.object(u_c) || is.list(u_v) || is.object(u_v) || is.list(module_efficiency) || is.object(module_efficiency) || is.list(alpha_absorption) || is.object(alpha_absorption)) { r <- .uncertain_call("pvsyst_temperature", list(poa_global = poa_global, temp_air = temp_air, wind_speed = wind_speed, u_c = u_c, u_v = u_v, module_efficiency = module_efficiency, alpha_absorption = alpha_absorption), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_pvsyst_temperature, poa_global, temp_air, wind_speed, u_c, u_v, module_efficiency, alpha_absorption)
}
ross_temperature <- function(poa_global, temp_air, noct) {
  if (is.list(poa_global) || is.object(poa_global) || is.list(temp_air) || is.object(temp_air) || is.list(noct) || is.object(noct)) { r <- .uncertain_call("ross_temperature", list(poa_global = poa_global, temp_air = temp_air, noct = noct), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_ross_temperature, poa_global, temp_air, noct)
}
noct_simple_temperature <- function(poa_global, temp_air, noct, module_efficiency, transmittance_absorptance) {
  if (is.list(poa_global) || is.object(poa_global) || is.list(temp_air) || is.object(temp_air) || is.list(noct) || is.object(noct) || is.list(module_efficiency) || is.object(module_efficiency) || is.list(transmittance_absorptance) || is.object(transmittance_absorptance)) { r <- .uncertain_call("noct_simple_temperature", list(poa_global = poa_global, temp_air = temp_air, noct = noct, module_efficiency = module_efficiency, transmittance_absorptance = transmittance_absorptance), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_noct_simple_temperature, poa_global, temp_air, noct, module_efficiency, transmittance_absorptance)
}
generic_linear_temperature <- function(poa_global, temp_air, wind_speed, u_const, du_wind, module_efficiency, absorptance) {
  if (is.list(poa_global) || is.object(poa_global) || is.list(temp_air) || is.object(temp_air) || is.list(wind_speed) || is.object(wind_speed) || is.list(u_const) || is.object(u_const) || is.list(du_wind) || is.object(du_wind) || is.list(module_efficiency) || is.object(module_efficiency) || is.list(absorptance) || is.object(absorptance)) { r <- .uncertain_call("generic_linear_temperature", list(poa_global = poa_global, temp_air = temp_air, wind_speed = wind_speed, u_const = u_const, du_wind = du_wind, module_efficiency = module_efficiency, absorptance = absorptance), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_generic_linear_temperature, poa_global, temp_air, wind_speed, u_const, du_wind, module_efficiency, absorptance)
}
boland_diffuse_fraction <- function(clearness_index, a, b) {
  if (is.list(clearness_index) || is.object(clearness_index) || is.list(a) || is.object(a) || is.list(b) || is.object(b)) { r <- .uncertain_call("boland_diffuse_fraction", list(clearness_index = clearness_index, a = a, b = b), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_boland_diffuse_fraction, clearness_index, a, b)
}
boland <- function(ghi, zenith, dni_extra, a, b) {
  if (is.list(ghi) || is.object(ghi) || is.list(zenith) || is.object(zenith) || is.list(dni_extra) || is.object(dni_extra) || is.list(a) || is.object(a) || is.list(b) || is.object(b)) { r <- .uncertain_call("boland", list(ghi = ghi, zenith = zenith, dni_extra = dni_extra, a = a, b = b), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_boland, ghi, zenith, dni_extra, a, b)
}
orgill_hollands_diffuse_fraction <- function(clearness_index) {
  if (is.list(clearness_index) || is.object(clearness_index)) { r <- .uncertain_call("orgill_hollands_diffuse_fraction", list(clearness_index = clearness_index), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_orgill_hollands_diffuse_fraction, clearness_index)
}
orgill_hollands <- function(ghi, zenith, dni_extra) {
  if (is.list(ghi) || is.object(ghi) || is.list(zenith) || is.object(zenith) || is.list(dni_extra) || is.object(dni_extra)) { r <- .uncertain_call("orgill_hollands", list(ghi = ghi, zenith = zenith, dni_extra = dni_extra), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_orgill_hollands, ghi, zenith, dni_extra)
}
closure_dni <- function(ghi, dhi, zenith) {
  if (is.list(ghi) || is.object(ghi) || is.list(dhi) || is.object(dhi) || is.list(zenith) || is.object(zenith)) { r <- .uncertain_call("closure_dni", list(ghi = ghi, dhi = dhi, zenith = zenith), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_closure_dni, ghi, dhi, zenith)
}
closure_ghi <- function(dni, dhi, zenith) {
  if (is.list(dni) || is.object(dni) || is.list(dhi) || is.object(dhi) || is.list(zenith) || is.object(zenith)) { r <- .uncertain_call("closure_ghi", list(dni = dni, dhi = dhi, zenith = zenith), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_closure_ghi, dni, dhi, zenith)
}
closure_dhi <- function(ghi, dni, zenith) {
  if (is.list(ghi) || is.object(ghi) || is.list(dni) || is.object(dni) || is.list(zenith) || is.object(zenith)) { r <- .uncertain_call("closure_dhi", list(ghi = ghi, dni = dni, zenith = zenith), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_closure_dhi, ghi, dni, zenith)
}
clearsky_index <- function(ghi, clearsky_ghi, max_index) {
  if (is.list(ghi) || is.object(ghi) || is.list(clearsky_ghi) || is.object(clearsky_ghi) || is.list(max_index) || is.object(max_index)) { r <- .uncertain_call("clearsky_index", list(ghi = ghi, clearsky_ghi = clearsky_ghi, max_index = max_index), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_clearsky_index, ghi, clearsky_ghi, max_index)
}
airmass_kasten1966 <- function(zenith) {
  if (is.list(zenith) || is.object(zenith)) { r <- .uncertain_call("airmass_kasten1966", list(zenith = zenith), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_airmass_kasten1966, zenith)
}
disc_kn <- function(kt, airmass) {
  .Call(C_disc_kn, kt, airmass)
}
disc <- function(ghi, zenith, i0_normal, airmass_absolute) {
  .Call(C_disc, ghi, zenith, i0_normal, airmass_absolute)
}
tracker_ideal_rotation <- function(solar_zenith, solar_azimuth, axis_tilt, axis_azimuth) {
  if (is.list(solar_zenith) || is.object(solar_zenith) || is.list(solar_azimuth) || is.object(solar_azimuth) || is.list(axis_tilt) || is.object(axis_tilt) || is.list(axis_azimuth) || is.object(axis_azimuth)) { r <- .uncertain_call("tracker_ideal_rotation", list(solar_zenith = solar_zenith, solar_azimuth = solar_azimuth, axis_tilt = axis_tilt, axis_azimuth = axis_azimuth), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_tracker_ideal_rotation, solar_zenith, solar_azimuth, axis_tilt, axis_azimuth)
}
profile_angle <- function(solar_zenith, solar_azimuth, surface_azimuth) {
  if (is.list(solar_zenith) || is.object(solar_zenith) || is.list(solar_azimuth) || is.object(solar_azimuth) || is.list(surface_azimuth) || is.object(surface_azimuth)) { r <- .uncertain_call("profile_angle", list(solar_zenith = solar_zenith, solar_azimuth = solar_azimuth, surface_azimuth = surface_azimuth), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_profile_angle, solar_zenith, solar_azimuth, surface_azimuth)
}
masking_angle <- function(surface_tilt, gcr, slant_height) {
  if (is.list(surface_tilt) || is.object(surface_tilt) || is.list(gcr) || is.object(gcr) || is.list(slant_height) || is.object(slant_height)) { r <- .uncertain_call("masking_angle", list(surface_tilt = surface_tilt, gcr = gcr, slant_height = slant_height), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_masking_angle, surface_tilt, gcr, slant_height)
}
row_shaded_fraction <- function(profile_angle, surface_tilt, gcr) {
  if (is.list(profile_angle) || is.object(profile_angle) || is.list(surface_tilt) || is.object(surface_tilt) || is.list(gcr) || is.object(gcr)) { r <- .uncertain_call("row_shaded_fraction", list(profile_angle = profile_angle, surface_tilt = surface_tilt, gcr = gcr), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_row_shaded_fraction, profile_angle, surface_tilt, gcr)
}
masked_sky_view_factor <- function(surface_tilt, masking_angle) {
  if (is.list(surface_tilt) || is.object(surface_tilt) || is.list(masking_angle) || is.object(masking_angle)) { r <- .uncertain_call("masked_sky_view_factor", list(surface_tilt = surface_tilt, masking_angle = masking_angle), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_masked_sky_view_factor, surface_tilt, masking_angle)
}
tracker_rotation <- function(solar_zenith, solar_azimuth, axis_tilt, axis_azimuth, max_angle, gcr, backtrack) {
  if (is.list(solar_zenith) || is.object(solar_zenith) || is.list(solar_azimuth) || is.object(solar_azimuth) || is.list(axis_tilt) || is.object(axis_tilt) || is.list(axis_azimuth) || is.object(axis_azimuth) || is.list(max_angle) || is.object(max_angle) || is.list(gcr) || is.object(gcr) || is.list(backtrack) || is.object(backtrack)) { r <- .uncertain_call("tracker_rotation", list(solar_zenith = solar_zenith, solar_azimuth = solar_azimuth, axis_tilt = axis_tilt, axis_azimuth = axis_azimuth, max_angle = max_angle, gcr = gcr, backtrack = backtrack), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_tracker_rotation, solar_zenith, solar_azimuth, axis_tilt, axis_azimuth, max_angle, gcr, backtrack)
}
tracker_surface <- function(rotation, axis_tilt, axis_azimuth) {
  if (is.list(rotation) || is.object(rotation) || is.list(axis_tilt) || is.object(axis_tilt) || is.list(axis_azimuth) || is.object(axis_azimuth)) { r <- .uncertain_call("tracker_surface", list(rotation = rotation, axis_tilt = axis_tilt, axis_azimuth = axis_azimuth), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_tracker_surface, rotation, axis_tilt, axis_azimuth)
}
schlick_iam <- function(aoi) {
  if (is.list(aoi) || is.object(aoi)) { r <- .uncertain_call("schlick_iam", list(aoi = aoi), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_schlick_iam, aoi)
}
hour_angle <- function(hours_ut, longitude, equation_of_time) {
  if (is.list(hours_ut) || is.object(hours_ut) || is.list(longitude) || is.object(longitude) || is.list(equation_of_time) || is.object(equation_of_time)) { r <- .uncertain_call("hour_angle", list(hours_ut = hours_ut, longitude = longitude, equation_of_time = equation_of_time), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_hour_angle, hours_ut, longitude, equation_of_time)
}
sunset_hour_angle <- function(latitude, declination) {
  if (is.list(latitude) || is.object(latitude) || is.list(declination) || is.object(declination)) { r <- .uncertain_call("sunset_hour_angle", list(latitude = latitude, declination = declination), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_sunset_hour_angle, latitude, declination)
}
daily_extraterrestrial_horizontal <- function(latitude, declination, dni_extra) {
  if (is.list(latitude) || is.object(latitude) || is.list(declination) || is.object(declination) || is.list(dni_extra) || is.object(dni_extra)) { r <- .uncertain_call("daily_extraterrestrial_horizontal", list(latitude = latitude, declination = declination, dni_extra = dni_extra), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_daily_extraterrestrial_horizontal, latitude, declination, dni_extra)
}
reindl_sky_diffuse <- function(surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni, ghi, dhi, dni_extra) {
  if (is.list(surface_tilt) || is.object(surface_tilt) || is.list(surface_azimuth) || is.object(surface_azimuth) || is.list(solar_zenith) || is.object(solar_zenith) || is.list(solar_azimuth) || is.object(solar_azimuth) || is.list(dni) || is.object(dni) || is.list(ghi) || is.object(ghi) || is.list(dhi) || is.object(dhi) || is.list(dni_extra) || is.object(dni_extra)) { r <- .uncertain_call("reindl_sky_diffuse", list(surface_tilt = surface_tilt, surface_azimuth = surface_azimuth, solar_zenith = solar_zenith, solar_azimuth = solar_azimuth, dni = dni, ghi = ghi, dhi = dhi, dni_extra = dni_extra), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_reindl_sky_diffuse, surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni, ghi, dhi, dni_extra)
}
klucher_sky_diffuse <- function(surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, ghi, dhi) {
  if (is.list(surface_tilt) || is.object(surface_tilt) || is.list(surface_azimuth) || is.object(surface_azimuth) || is.list(solar_zenith) || is.object(solar_zenith) || is.list(solar_azimuth) || is.object(solar_azimuth) || is.list(ghi) || is.object(ghi) || is.list(dhi) || is.object(dhi)) { r <- .uncertain_call("klucher_sky_diffuse", list(surface_tilt = surface_tilt, surface_azimuth = surface_azimuth, solar_zenith = solar_zenith, solar_azimuth = solar_azimuth, ghi = ghi, dhi = dhi), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_klucher_sky_diffuse, surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, ghi, dhi)
}
king_sky_diffuse <- function(surface_tilt, solar_zenith, ghi, dhi) {
  if (is.list(surface_tilt) || is.object(surface_tilt) || is.list(solar_zenith) || is.object(solar_zenith) || is.list(ghi) || is.object(ghi) || is.list(dhi) || is.object(dhi)) { r <- .uncertain_call("king_sky_diffuse", list(surface_tilt = surface_tilt, solar_zenith = solar_zenith, ghi = ghi, dhi = dhi), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_king_sky_diffuse, surface_tilt, solar_zenith, ghi, dhi)
}
sun_rise_transit_set <- function(jd_0h_ut, delta_t, site) {
  if (is.list(jd_0h_ut) || is.object(jd_0h_ut) || is.list(delta_t) || is.object(delta_t) || is.list(site) || is.object(site)) { r <- .uncertain_call("sun_rise_transit_set", list(jd_0h_ut = jd_0h_ut, delta_t = delta_t, site = site), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_sun_rise_transit_set, jd_0h_ut, delta_t, site)
}
analytic_sun_position <- function(latitude, declination, hour_angle) {
  if (is.list(latitude) || is.object(latitude) || is.list(declination) || is.object(declination) || is.list(hour_angle) || is.object(hour_angle)) { r <- .uncertain_call("analytic_sun_position", list(latitude = latitude, declination = declination, hour_angle = hour_angle), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_analytic_sun_position, latitude, declination, hour_angle)
}
sapm_iam <- function(aoi, b) .Call(C_sapm_iam, aoi, b)
table_iam <- function(aoi, angles, values) .Call(C_table_iam, aoi, angles, values)

ricemath_version <- function() .Call(C_version)
perez_sky_diffuse <- function(surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni, dhi, dni_extra, airmass_absolute) {
  if (is.list(surface_tilt) || is.object(surface_tilt) || is.list(surface_azimuth) || is.object(surface_azimuth) || is.list(solar_zenith) || is.object(solar_zenith) || is.list(solar_azimuth) || is.object(solar_azimuth) || is.list(dni) || is.object(dni) || is.list(dhi) || is.object(dhi) || is.list(dni_extra) || is.object(dni_extra) || is.list(airmass_absolute) || is.object(airmass_absolute)) { r <- .uncertain_call("perez_sky_diffuse", list(surface_tilt = surface_tilt, surface_azimuth = surface_azimuth, solar_zenith = solar_zenith, solar_azimuth = solar_azimuth, dni = dni, dhi = dhi, dni_extra = dni_extra, airmass_absolute = airmass_absolute), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_perez_sky_diffuse, surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni, dhi, dni_extra, airmass_absolute)
}
perez_components <- function(surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni, dhi, dni_extra, airmass_absolute) {
  if (is.list(surface_tilt) || is.object(surface_tilt) || is.list(surface_azimuth) || is.object(surface_azimuth) || is.list(solar_zenith) || is.object(solar_zenith) || is.list(solar_azimuth) || is.object(solar_azimuth) || is.list(dni) || is.object(dni) || is.list(dhi) || is.object(dhi) || is.list(dni_extra) || is.object(dni_extra) || is.list(airmass_absolute) || is.object(airmass_absolute)) { r <- .uncertain_call("perez_components", list(surface_tilt = surface_tilt, surface_azimuth = surface_azimuth, solar_zenith = solar_zenith, solar_azimuth = solar_azimuth, dni = dni, dhi = dhi, dni_extra = dni_extra, airmass_absolute = airmass_absolute), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_perez_components, surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni, dhi, dni_extra, airmass_absolute)
}
desoto_parameters <- function(s, t_cell, alpha_sc, a_ref, il_ref, i0_ref, rsh_ref, rs, eg_ref, deg_dt) .Call(C_desoto_parameters, s, t_cell, alpha_sc, a_ref, il_ref, i0_ref, rsh_ref, rs, eg_ref, deg_dt)
current_at_voltage <- function(v, il, i0, a, rs, rsh) .Call(C_current_at_voltage, v, il, i0, a, rs, rsh)
voltage_at_current <- function(i, il, i0, a, rs, rsh) .Call(C_voltage_at_current, i, il, i0, a, rs, rsh)
open_circuit_voltage <- function(il, i0, a, rs, rsh) .Call(C_open_circuit_voltage, il, i0, a, rs, rsh)
short_circuit_current <- function(il, i0, a, rs, rsh) .Call(C_short_circuit_current, il, i0, a, rs, rsh)
max_power_point <- function(il, i0, a, rs, rsh) .Call(C_max_power_point, il, i0, a, rs, rsh)

panel_energy_day <- function(year, month, day, utc_offset_hours, site, panel, sky, steps) .Call(C_panel_energy_day, year, month, day, utc_offset_hours, site, panel, sky, steps)
