# Generated from capi/include/ricemath_solar.h. One call per C function. A function with an uncertain form first checks its arguments for a classed value (see uncertain.R).

julian_day <- function(year, month, day) .Call(C_julian_day, year, month, day)
unix_to_julian_day <- function(seconds) {
  if (is.object(seconds)) { r <- .uncertain_call("unix_to_julian_day", list(seconds = seconds), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_unix_to_julian_day, seconds)
}
spa_geocentric <- function(jd, delta_t) {
  if (is.object(jd) || is.object(delta_t)) { r <- .uncertain_call("spa_geocentric", list(jd = jd, delta_t = delta_t), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_spa_geocentric, jd, delta_t)
}
spa_topocentric <- function(geocentric, site) .Call(C_spa_topocentric, geocentric, site)
solar_position <- function(jd, delta_t, site) {
  if (is.object(jd) || is.object(delta_t) || is.list(site) || is.object(site)) { r <- .uncertain_call("solar_position", list(jd = jd, delta_t = delta_t, site = site), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_solar_position, jd, delta_t, site)
}
cos_angle_of_incidence <- function(surface_tilt, surface_azimuth, solar_zenith, solar_azimuth) {
  if (is.object(surface_tilt) || is.object(surface_azimuth) || is.object(solar_zenith) || is.object(solar_azimuth)) { r <- .uncertain_call("cos_angle_of_incidence", list(surface_tilt = surface_tilt, surface_azimuth = surface_azimuth, solar_zenith = solar_zenith, solar_azimuth = solar_azimuth), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_cos_angle_of_incidence, surface_tilt, surface_azimuth, solar_zenith, solar_azimuth)
}
relative_air_mass <- function(zenith) {
  if (is.object(zenith)) { r <- .uncertain_call("relative_air_mass", list(zenith = zenith), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_relative_air_mass, zenith)
}
absolute_air_mass <- function(relative_air_mass, pressure) {
  if (is.object(relative_air_mass) || is.object(pressure)) { r <- .uncertain_call("absolute_air_mass", list(relative_air_mass = relative_air_mass, pressure = pressure), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_absolute_air_mass, relative_air_mass, pressure)
}
extraterrestrial_irradiance <- function(day_of_year, solar_constant) {
  if (is.object(day_of_year) || is.object(solar_constant)) { r <- .uncertain_call("extraterrestrial_irradiance", list(day_of_year = day_of_year, solar_constant = solar_constant), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_extraterrestrial_irradiance, day_of_year, solar_constant)
}
haurwitz_ghi <- function(zenith) {
  if (is.object(zenith)) { r <- .uncertain_call("haurwitz_ghi", list(zenith = zenith), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_haurwitz_ghi, zenith)
}
ineichen_perez <- function(zenith, air_mass, linke_turbidity, altitude, dni_extra) {
  if (is.object(zenith) || is.object(air_mass) || is.object(linke_turbidity) || is.object(altitude) || is.object(dni_extra)) { r <- .uncertain_call("ineichen_perez", list(zenith = zenith, air_mass = air_mass, linke_turbidity = linke_turbidity, altitude = altitude, dni_extra = dni_extra), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_ineichen_perez, zenith, air_mass, linke_turbidity, altitude, dni_extra)
}
clearness_index <- function(ghi, zenith, dni_extra) {
  if (is.object(ghi) || is.object(zenith) || is.object(dni_extra)) { r <- .uncertain_call("clearness_index", list(ghi = ghi, zenith = zenith, dni_extra = dni_extra), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_clearness_index, ghi, zenith, dni_extra)
}
erbs_diffuse_fraction <- function(clearness_index) {
  if (is.object(clearness_index)) { r <- .uncertain_call("erbs_diffuse_fraction", list(clearness_index = clearness_index), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_erbs_diffuse_fraction, clearness_index)
}
erbs <- function(ghi, zenith, dni_extra) {
  if (is.object(ghi) || is.object(zenith) || is.object(dni_extra)) { r <- .uncertain_call("erbs", list(ghi = ghi, zenith = zenith, dni_extra = dni_extra), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_erbs, ghi, zenith, dni_extra)
}
isotropic_sky_diffuse <- function(surface_tilt, dhi) {
  if (is.object(surface_tilt) || is.object(dhi)) { r <- .uncertain_call("isotropic_sky_diffuse", list(surface_tilt = surface_tilt, dhi = dhi), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_isotropic_sky_diffuse, surface_tilt, dhi)
}
ground_diffuse <- function(surface_tilt, ghi, albedo) {
  if (is.object(surface_tilt) || is.object(ghi) || is.object(albedo)) { r <- .uncertain_call("ground_diffuse", list(surface_tilt = surface_tilt, ghi = ghi, albedo = albedo), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_ground_diffuse, surface_tilt, ghi, albedo)
}
beam_component <- function(surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni) {
  if (is.object(surface_tilt) || is.object(surface_azimuth) || is.object(solar_zenith) || is.object(solar_azimuth) || is.object(dni)) { r <- .uncertain_call("beam_component", list(surface_tilt = surface_tilt, surface_azimuth = surface_azimuth, solar_zenith = solar_zenith, solar_azimuth = solar_azimuth, dni = dni), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_beam_component, surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni)
}
hay_davies_sky_diffuse <- function(surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni, dhi, dni_extra) {
  if (is.object(surface_tilt) || is.object(surface_azimuth) || is.object(solar_zenith) || is.object(solar_azimuth) || is.object(dni) || is.object(dhi) || is.object(dni_extra)) { r <- .uncertain_call("hay_davies_sky_diffuse", list(surface_tilt = surface_tilt, surface_azimuth = surface_azimuth, solar_zenith = solar_zenith, solar_azimuth = solar_azimuth, dni = dni, dhi = dhi, dni_extra = dni_extra), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_hay_davies_sky_diffuse, surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni, dhi, dni_extra)
}
ashrae_iam <- function(aoi, b0) {
  if (is.object(aoi) || is.object(b0)) { r <- .uncertain_call("ashrae_iam", list(aoi = aoi, b0 = b0), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_ashrae_iam, aoi, b0)
}
martin_ruiz_iam <- function(aoi, a_r) {
  if (is.object(aoi) || is.object(a_r)) { r <- .uncertain_call("martin_ruiz_iam", list(aoi = aoi, a_r = a_r), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_martin_ruiz_iam, aoi, a_r)
}
physical_iam <- function(aoi, n, extinction, thickness) {
  if (is.object(aoi) || is.object(n) || is.object(extinction) || is.object(thickness)) { r <- .uncertain_call("physical_iam", list(aoi = aoi, n = n, extinction = extinction, thickness = thickness), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_physical_iam, aoi, n, extinction, thickness)
}
sandia_module_temperature <- function(poa_global, temp_air, wind_speed, a, b) {
  if (is.object(poa_global) || is.object(temp_air) || is.object(wind_speed) || is.object(a) || is.object(b)) { r <- .uncertain_call("sandia_module_temperature", list(poa_global = poa_global, temp_air = temp_air, wind_speed = wind_speed, a = a, b = b), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_sandia_module_temperature, poa_global, temp_air, wind_speed, a, b)
}
sandia_cell_temperature <- function(poa_global, temp_air, wind_speed, a, b, delta_t) {
  if (is.object(poa_global) || is.object(temp_air) || is.object(wind_speed) || is.object(a) || is.object(b) || is.object(delta_t)) { r <- .uncertain_call("sandia_cell_temperature", list(poa_global = poa_global, temp_air = temp_air, wind_speed = wind_speed, a = a, b = b, delta_t = delta_t), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_sandia_cell_temperature, poa_global, temp_air, wind_speed, a, b, delta_t)
}
faiman_temperature <- function(poa_global, temp_air, wind_speed, u0, u1) {
  if (is.object(poa_global) || is.object(temp_air) || is.object(wind_speed) || is.object(u0) || is.object(u1)) { r <- .uncertain_call("faiman_temperature", list(poa_global = poa_global, temp_air = temp_air, wind_speed = wind_speed, u0 = u0, u1 = u1), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_faiman_temperature, poa_global, temp_air, wind_speed, u0, u1)
}
pvsyst_temperature <- function(poa_global, temp_air, wind_speed, u_c, u_v, module_efficiency, alpha_absorption) {
  if (is.object(poa_global) || is.object(temp_air) || is.object(wind_speed) || is.object(u_c) || is.object(u_v) || is.object(module_efficiency) || is.object(alpha_absorption)) { r <- .uncertain_call("pvsyst_temperature", list(poa_global = poa_global, temp_air = temp_air, wind_speed = wind_speed, u_c = u_c, u_v = u_v, module_efficiency = module_efficiency, alpha_absorption = alpha_absorption), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_pvsyst_temperature, poa_global, temp_air, wind_speed, u_c, u_v, module_efficiency, alpha_absorption)
}
ross_temperature <- function(poa_global, temp_air, noct) {
  if (is.object(poa_global) || is.object(temp_air) || is.object(noct)) { r <- .uncertain_call("ross_temperature", list(poa_global = poa_global, temp_air = temp_air, noct = noct), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_ross_temperature, poa_global, temp_air, noct)
}
noct_simple_temperature <- function(poa_global, temp_air, noct, module_efficiency, transmittance_absorptance) {
  if (is.object(poa_global) || is.object(temp_air) || is.object(noct) || is.object(module_efficiency) || is.object(transmittance_absorptance)) { r <- .uncertain_call("noct_simple_temperature", list(poa_global = poa_global, temp_air = temp_air, noct = noct, module_efficiency = module_efficiency, transmittance_absorptance = transmittance_absorptance), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_noct_simple_temperature, poa_global, temp_air, noct, module_efficiency, transmittance_absorptance)
}
generic_linear_temperature <- function(poa_global, temp_air, wind_speed, u_const, du_wind, module_efficiency, absorptance) {
  if (is.object(poa_global) || is.object(temp_air) || is.object(wind_speed) || is.object(u_const) || is.object(du_wind) || is.object(module_efficiency) || is.object(absorptance)) { r <- .uncertain_call("generic_linear_temperature", list(poa_global = poa_global, temp_air = temp_air, wind_speed = wind_speed, u_const = u_const, du_wind = du_wind, module_efficiency = module_efficiency, absorptance = absorptance), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_generic_linear_temperature, poa_global, temp_air, wind_speed, u_const, du_wind, module_efficiency, absorptance)
}
boland_diffuse_fraction <- function(clearness_index, a, b) {
  if (is.object(clearness_index) || is.object(a) || is.object(b)) { r <- .uncertain_call("boland_diffuse_fraction", list(clearness_index = clearness_index, a = a, b = b), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_boland_diffuse_fraction, clearness_index, a, b)
}
boland <- function(ghi, zenith, dni_extra, a, b) {
  if (is.object(ghi) || is.object(zenith) || is.object(dni_extra) || is.object(a) || is.object(b)) { r <- .uncertain_call("boland", list(ghi = ghi, zenith = zenith, dni_extra = dni_extra, a = a, b = b), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_boland, ghi, zenith, dni_extra, a, b)
}
orgill_hollands_diffuse_fraction <- function(clearness_index) {
  if (is.object(clearness_index)) { r <- .uncertain_call("orgill_hollands_diffuse_fraction", list(clearness_index = clearness_index), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_orgill_hollands_diffuse_fraction, clearness_index)
}
orgill_hollands <- function(ghi, zenith, dni_extra) {
  if (is.object(ghi) || is.object(zenith) || is.object(dni_extra)) { r <- .uncertain_call("orgill_hollands", list(ghi = ghi, zenith = zenith, dni_extra = dni_extra), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_orgill_hollands, ghi, zenith, dni_extra)
}
closure_dni <- function(ghi, dhi, zenith) {
  if (is.object(ghi) || is.object(dhi) || is.object(zenith)) { r <- .uncertain_call("closure_dni", list(ghi = ghi, dhi = dhi, zenith = zenith), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_closure_dni, ghi, dhi, zenith)
}
closure_ghi <- function(dni, dhi, zenith) {
  if (is.object(dni) || is.object(dhi) || is.object(zenith)) { r <- .uncertain_call("closure_ghi", list(dni = dni, dhi = dhi, zenith = zenith), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_closure_ghi, dni, dhi, zenith)
}
closure_dhi <- function(ghi, dni, zenith) {
  if (is.object(ghi) || is.object(dni) || is.object(zenith)) { r <- .uncertain_call("closure_dhi", list(ghi = ghi, dni = dni, zenith = zenith), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_closure_dhi, ghi, dni, zenith)
}
clearsky_index <- function(ghi, clearsky_ghi, max_index) {
  if (is.object(ghi) || is.object(clearsky_ghi) || is.object(max_index)) { r <- .uncertain_call("clearsky_index", list(ghi = ghi, clearsky_ghi = clearsky_ghi, max_index = max_index), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_clearsky_index, ghi, clearsky_ghi, max_index)
}
tracker_ideal_rotation <- function(solar_zenith, solar_azimuth, axis_tilt, axis_azimuth) {
  if (is.object(solar_zenith) || is.object(solar_azimuth) || is.object(axis_tilt) || is.object(axis_azimuth)) { r <- .uncertain_call("tracker_ideal_rotation", list(solar_zenith = solar_zenith, solar_azimuth = solar_azimuth, axis_tilt = axis_tilt, axis_azimuth = axis_azimuth), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_tracker_ideal_rotation, solar_zenith, solar_azimuth, axis_tilt, axis_azimuth)
}
profile_angle <- function(solar_zenith, solar_azimuth, surface_azimuth) {
  if (is.object(solar_zenith) || is.object(solar_azimuth) || is.object(surface_azimuth)) { r <- .uncertain_call("profile_angle", list(solar_zenith = solar_zenith, solar_azimuth = solar_azimuth, surface_azimuth = surface_azimuth), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_profile_angle, solar_zenith, solar_azimuth, surface_azimuth)
}
masking_angle <- function(surface_tilt, gcr, slant_height) {
  if (is.object(surface_tilt) || is.object(gcr) || is.object(slant_height)) { r <- .uncertain_call("masking_angle", list(surface_tilt = surface_tilt, gcr = gcr, slant_height = slant_height), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_masking_angle, surface_tilt, gcr, slant_height)
}
row_shaded_fraction <- function(profile_angle, surface_tilt, gcr) {
  if (is.object(profile_angle) || is.object(surface_tilt) || is.object(gcr)) { r <- .uncertain_call("row_shaded_fraction", list(profile_angle = profile_angle, surface_tilt = surface_tilt, gcr = gcr), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_row_shaded_fraction, profile_angle, surface_tilt, gcr)
}
masked_sky_view_factor <- function(surface_tilt, masking_angle) {
  if (is.object(surface_tilt) || is.object(masking_angle)) { r <- .uncertain_call("masked_sky_view_factor", list(surface_tilt = surface_tilt, masking_angle = masking_angle), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_masked_sky_view_factor, surface_tilt, masking_angle)
}
tracker_rotation <- function(solar_zenith, solar_azimuth, axis_tilt, axis_azimuth, max_angle, gcr, backtrack) {
  if (is.object(solar_zenith) || is.object(solar_azimuth) || is.object(axis_tilt) || is.object(axis_azimuth) || is.object(max_angle) || is.object(gcr) || is.object(backtrack)) { r <- .uncertain_call("tracker_rotation", list(solar_zenith = solar_zenith, solar_azimuth = solar_azimuth, axis_tilt = axis_tilt, axis_azimuth = axis_azimuth, max_angle = max_angle, gcr = gcr, backtrack = backtrack), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_tracker_rotation, solar_zenith, solar_azimuth, axis_tilt, axis_azimuth, max_angle, gcr, backtrack)
}
tracker_surface <- function(rotation, axis_tilt, axis_azimuth) {
  if (is.object(rotation) || is.object(axis_tilt) || is.object(axis_azimuth)) { r <- .uncertain_call("tracker_surface", list(rotation = rotation, axis_tilt = axis_tilt, axis_azimuth = axis_azimuth), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_tracker_surface, rotation, axis_tilt, axis_azimuth)
}
schlick_iam <- function(aoi) {
  if (is.object(aoi)) { r <- .uncertain_call("schlick_iam", list(aoi = aoi), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_schlick_iam, aoi)
}
hour_angle <- function(hours_ut, longitude, equation_of_time) {
  if (is.object(hours_ut) || is.object(longitude) || is.object(equation_of_time)) { r <- .uncertain_call("hour_angle", list(hours_ut = hours_ut, longitude = longitude, equation_of_time = equation_of_time), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_hour_angle, hours_ut, longitude, equation_of_time)
}
sunset_hour_angle <- function(latitude, declination) {
  if (is.object(latitude) || is.object(declination)) { r <- .uncertain_call("sunset_hour_angle", list(latitude = latitude, declination = declination), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_sunset_hour_angle, latitude, declination)
}
daily_extraterrestrial_horizontal <- function(latitude, declination, dni_extra) {
  if (is.object(latitude) || is.object(declination) || is.object(dni_extra)) { r <- .uncertain_call("daily_extraterrestrial_horizontal", list(latitude = latitude, declination = declination, dni_extra = dni_extra), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_daily_extraterrestrial_horizontal, latitude, declination, dni_extra)
}
reindl_sky_diffuse <- function(surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni, ghi, dhi, dni_extra) {
  if (is.object(surface_tilt) || is.object(surface_azimuth) || is.object(solar_zenith) || is.object(solar_azimuth) || is.object(dni) || is.object(ghi) || is.object(dhi) || is.object(dni_extra)) { r <- .uncertain_call("reindl_sky_diffuse", list(surface_tilt = surface_tilt, surface_azimuth = surface_azimuth, solar_zenith = solar_zenith, solar_azimuth = solar_azimuth, dni = dni, ghi = ghi, dhi = dhi, dni_extra = dni_extra), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_reindl_sky_diffuse, surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni, ghi, dhi, dni_extra)
}
klucher_sky_diffuse <- function(surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, ghi, dhi) {
  if (is.object(surface_tilt) || is.object(surface_azimuth) || is.object(solar_zenith) || is.object(solar_azimuth) || is.object(ghi) || is.object(dhi)) { r <- .uncertain_call("klucher_sky_diffuse", list(surface_tilt = surface_tilt, surface_azimuth = surface_azimuth, solar_zenith = solar_zenith, solar_azimuth = solar_azimuth, ghi = ghi, dhi = dhi), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_klucher_sky_diffuse, surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, ghi, dhi)
}
king_sky_diffuse <- function(surface_tilt, solar_zenith, ghi, dhi) {
  if (is.object(surface_tilt) || is.object(solar_zenith) || is.object(ghi) || is.object(dhi)) { r <- .uncertain_call("king_sky_diffuse", list(surface_tilt = surface_tilt, solar_zenith = solar_zenith, ghi = ghi, dhi = dhi), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_king_sky_diffuse, surface_tilt, solar_zenith, ghi, dhi)
}
sun_rise_transit_set <- function(jd_0h_ut, delta_t, site) {
  if (is.object(jd_0h_ut) || is.object(delta_t) || is.list(site) || is.object(site)) { r <- .uncertain_call("sun_rise_transit_set", list(jd_0h_ut = jd_0h_ut, delta_t = delta_t, site = site), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_sun_rise_transit_set, jd_0h_ut, delta_t, site)
}
analytic_sun_position <- function(latitude, declination, hour_angle) {
  if (is.object(latitude) || is.object(declination) || is.object(hour_angle)) { r <- .uncertain_call("analytic_sun_position", list(latitude = latitude, declination = declination, hour_angle = hour_angle), parent.frame()); if (!identical(r, .plain_args)) return(r) }
  .Call(C_analytic_sun_position, latitude, declination, hour_angle)
}
sapm_iam <- function(aoi, b) .Call(C_sapm_iam, aoi, b)
table_iam <- function(aoi, angles, values) .Call(C_table_iam, aoi, angles, values)

ricemath_version <- function() .Call(C_version)
