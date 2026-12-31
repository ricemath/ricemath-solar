\name{ricemathsolar}
\alias{ricemathsolar}
\alias{ricemath_version}
\alias{julian_day}
\alias{unix_to_julian_day}
\alias{spa_geocentric}
\alias{spa_topocentric}
\alias{solar_position}
\alias{cos_angle_of_incidence}
\alias{relative_air_mass}
\alias{absolute_air_mass}
\alias{extraterrestrial_irradiance}
\alias{haurwitz_ghi}
\alias{ineichen_perez}
\alias{perez_sky_diffuse}
\alias{perez_components}
\alias{desoto_parameters}
\alias{current_at_voltage}
\alias{voltage_at_current}
\alias{open_circuit_voltage}
\alias{short_circuit_current}
\alias{max_power_point}
\alias{clearness_index}
\alias{erbs_diffuse_fraction}
\alias{erbs}
\alias{isotropic_sky_diffuse}
\alias{ground_diffuse}
\alias{beam_component}
\alias{hay_davies_sky_diffuse}
\alias{ashrae_iam}
\alias{martin_ruiz_iam}
\alias{physical_iam}
\alias{sandia_module_temperature}
\alias{sandia_cell_temperature}
\alias{faiman_temperature}
\alias{pvsyst_temperature}
\alias{ross_temperature}
\alias{noct_simple_temperature}
\alias{generic_linear_temperature}
\alias{boland_diffuse_fraction}
\alias{boland}
\alias{orgill_hollands_diffuse_fraction}
\alias{orgill_hollands}
\alias{closure_dni}
\alias{closure_ghi}
\alias{closure_dhi}
\alias{clearsky_index}
\alias{airmass_kasten1966}
\alias{disc_kn}
\alias{disc}
\alias{tracker_ideal_rotation}
\alias{profile_angle}
\alias{masking_angle}
\alias{row_shaded_fraction}
\alias{masked_sky_view_factor}
\alias{tracker_rotation}
\alias{tracker_surface}
\alias{schlick_iam}
\alias{hour_angle}
\alias{sunset_hour_angle}
\alias{daily_extraterrestrial_horizontal}
\alias{reindl_sky_diffuse}
\alias{klucher_sky_diffuse}
\alias{king_sky_diffuse}
\alias{panel_energy_day}
\alias{sun_rise_transit_set}
\alias{analytic_sun_position}
\alias{sapm_iam}
\alias{table_iam}
\title{Sun position, clear-sky light, panel light and panel temperature}
\description{Each function takes numbers in degrees, W/m2 and degrees Celsius and returns a number or a named numeric vector. A bad input raises an R error.}
\usage{
ricemath_version()
julian_day(year, month, day)
unix_to_julian_day(seconds)
spa_geocentric(jd, delta_t)
spa_topocentric(geocentric, site)
solar_position(jd, delta_t, site)
cos_angle_of_incidence(surface_tilt, surface_azimuth, solar_zenith, solar_azimuth)
relative_air_mass(zenith)
absolute_air_mass(relative_air_mass, pressure)
extraterrestrial_irradiance(day_of_year, solar_constant)
haurwitz_ghi(zenith)
ineichen_perez(zenith, air_mass, linke_turbidity, altitude, dni_extra)
perez_sky_diffuse(surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni, dhi, dni_extra, airmass_absolute)
perez_components(surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni, dhi, dni_extra, airmass_absolute)
desoto_parameters(s, t_cell, alpha_sc, a_ref, il_ref, i0_ref, rsh_ref, rs, eg_ref, deg_dt)
current_at_voltage(v, il, i0, a, rs, rsh)
voltage_at_current(i, il, i0, a, rs, rsh)
open_circuit_voltage(il, i0, a, rs, rsh)
short_circuit_current(il, i0, a, rs, rsh)
max_power_point(il, i0, a, rs, rsh)
clearness_index(ghi, zenith, dni_extra)
erbs_diffuse_fraction(clearness_index)
erbs(ghi, zenith, dni_extra)
isotropic_sky_diffuse(surface_tilt, dhi)
ground_diffuse(surface_tilt, ghi, albedo)
beam_component(surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni)
hay_davies_sky_diffuse(surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni, dhi, dni_extra)
ashrae_iam(aoi, b0)
martin_ruiz_iam(aoi, a_r)
physical_iam(aoi, n, extinction, thickness)
sandia_module_temperature(poa_global, temp_air, wind_speed, a, b)
sandia_cell_temperature(poa_global, temp_air, wind_speed, a, b, delta_t)
faiman_temperature(poa_global, temp_air, wind_speed, u0, u1)
pvsyst_temperature(poa_global, temp_air, wind_speed, u_c, u_v, module_efficiency, alpha_absorption)
ross_temperature(poa_global, temp_air, noct)
noct_simple_temperature(poa_global, temp_air, noct, module_efficiency, transmittance_absorptance)
generic_linear_temperature(poa_global, temp_air, wind_speed, u_const, du_wind, module_efficiency, absorptance)
boland_diffuse_fraction(clearness_index, a, b)
boland(ghi, zenith, dni_extra, a, b)
orgill_hollands_diffuse_fraction(clearness_index)
orgill_hollands(ghi, zenith, dni_extra)
closure_dni(ghi, dhi, zenith)
closure_ghi(dni, dhi, zenith)
closure_dhi(ghi, dni, zenith)
clearsky_index(ghi, clearsky_ghi, max_index)
airmass_kasten1966(zenith)
disc_kn(kt, airmass)
disc(ghi, zenith, i0_normal, airmass_absolute)
tracker_ideal_rotation(solar_zenith, solar_azimuth, axis_tilt, axis_azimuth)
profile_angle(solar_zenith, solar_azimuth, surface_azimuth)
masking_angle(surface_tilt, gcr, slant_height)
row_shaded_fraction(profile_angle, surface_tilt, gcr)
masked_sky_view_factor(surface_tilt, masking_angle)
tracker_rotation(solar_zenith, solar_azimuth, axis_tilt, axis_azimuth, max_angle, gcr, backtrack)
tracker_surface(rotation, axis_tilt, axis_azimuth)
schlick_iam(aoi)
hour_angle(hours_ut, longitude, equation_of_time)
sunset_hour_angle(latitude, declination)
daily_extraterrestrial_horizontal(latitude, declination, dni_extra)
reindl_sky_diffuse(surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni, ghi, dhi, dni_extra)
klucher_sky_diffuse(surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, ghi, dhi)
king_sky_diffuse(surface_tilt, solar_zenith, ghi, dhi)
sun_rise_transit_set(jd_0h_ut, delta_t, site)
panel_energy_day(year, month, day, utc_offset_hours, site, panel, sky, steps)
analytic_sun_position(latitude, declination, hour_angle)
sapm_iam(aoi, b)
table_iam(aoi, angles, values)
}
\value{A number, or a named numeric vector for a function with several results.}
\examples{
haurwitz_ghi(30)
}
