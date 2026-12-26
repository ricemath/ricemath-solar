//! The exports of the `_u` and `_f32_u` functions. Each line is read by `tools/gen_capi.py`.
use super::{AnglesOut, CompOut, MOut, Meas, PerezOut, SurfOut, call_u};
use crate::RmSolarErrorDetail;
use ricemath_solar as solar;
#[rustfmt::skip]
measured!(rm_solar_cos_angle_of_incidence_u, rm_solar_cos_angle_of_incidence_f32_u, MOut, solar::geometry::cos_angle_of_incidence_u, surface_tilt, surface_azimuth, solar_zenith, solar_azimuth);
#[rustfmt::skip]
measured!(rm_solar_relative_air_mass_u, rm_solar_relative_air_mass_f32_u, MOut, solar::geometry::relative_air_mass_u, zenith);
#[rustfmt::skip]
measured!(rm_solar_absolute_air_mass_u, rm_solar_absolute_air_mass_f32_u, MOut, solar::geometry::absolute_air_mass_u, relative_air_mass, pressure);
#[rustfmt::skip]
measured!(rm_solar_extraterrestrial_irradiance_u, rm_solar_extraterrestrial_irradiance_f32_u, MOut, solar::geometry::extraterrestrial_irradiance_u, day_of_year, solar_constant);
#[rustfmt::skip]
measured!(rm_solar_haurwitz_ghi_u, rm_solar_haurwitz_ghi_f32_u, MOut, solar::clearsky::haurwitz_ghi_u, zenith);
#[rustfmt::skip]
measured!(rm_solar_ineichen_perez_u, rm_solar_ineichen_perez_f32_u, CompOut, solar::clearsky::ineichen_perez_u, zenith, air_mass, linke_turbidity, altitude, dni_extra);
#[rustfmt::skip]
measured!(rm_solar_clearness_index_u, rm_solar_clearness_index_f32_u, MOut, solar::decomposition::clearness_index_u, ghi, zenith, dni_extra);
#[rustfmt::skip]
measured!(rm_solar_erbs_diffuse_fraction_u, rm_solar_erbs_diffuse_fraction_f32_u, MOut, solar::decomposition::erbs_diffuse_fraction_u, clearness_index);
#[rustfmt::skip]
measured!(rm_solar_erbs_u, rm_solar_erbs_f32_u, CompOut, solar::decomposition::erbs_u, ghi, zenith, dni_extra);
#[rustfmt::skip]
measured!(rm_solar_isotropic_sky_diffuse_u, rm_solar_isotropic_sky_diffuse_f32_u, MOut, solar::transposition::isotropic_sky_diffuse_u, surface_tilt, dhi);
#[rustfmt::skip]
measured!(rm_solar_ground_diffuse_u, rm_solar_ground_diffuse_f32_u, MOut, solar::transposition::ground_diffuse_u, surface_tilt, ghi, albedo);
#[rustfmt::skip]
measured!(rm_solar_beam_component_u, rm_solar_beam_component_f32_u, MOut, solar::transposition::beam_component_u, surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni);
#[rustfmt::skip]
measured!(rm_solar_hay_davies_sky_diffuse_u, rm_solar_hay_davies_sky_diffuse_f32_u, MOut, solar::transposition::hay_davies_sky_diffuse_u, surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni, dhi, dni_extra);
#[rustfmt::skip]
measured!(rm_solar_ashrae_iam_u, rm_solar_ashrae_iam_f32_u, MOut, solar::iam::ashrae_iam_u, aoi, b0);
#[rustfmt::skip]
measured!(rm_solar_martin_ruiz_iam_u, rm_solar_martin_ruiz_iam_f32_u, MOut, solar::iam::martin_ruiz_iam_u, aoi, a_r);
#[rustfmt::skip]
measured!(rm_solar_physical_iam_u, rm_solar_physical_iam_f32_u, MOut, solar::iam::physical_iam_u, aoi, n, extinction, thickness);
#[rustfmt::skip]
measured!(rm_solar_sandia_module_temperature_u, rm_solar_sandia_module_temperature_f32_u, MOut, solar::cell_temperature::sandia_module_temperature_u, poa_global, temp_air, wind_speed, a, b);
#[rustfmt::skip]
measured!(rm_solar_sandia_cell_temperature_u, rm_solar_sandia_cell_temperature_f32_u, MOut, solar::cell_temperature::sandia_cell_temperature_u, poa_global, temp_air, wind_speed, a, b, delta_t);
#[rustfmt::skip]
measured!(rm_solar_faiman_temperature_u, rm_solar_faiman_temperature_f32_u, MOut, solar::cell_temperature::faiman_temperature_u, poa_global, temp_air, wind_speed, u0, u1);
#[rustfmt::skip]
measured!(rm_solar_pvsyst_temperature_u, rm_solar_pvsyst_temperature_f32_u, MOut, solar::cell_temperature::pvsyst_temperature_u, poa_global, temp_air, wind_speed, u_c, u_v, module_efficiency, alpha_absorption);
#[rustfmt::skip]
measured!(rm_solar_delta_t_u, rm_solar_delta_t_f32_u, MOut, solar::delta_t::delta_t_u, year);
#[rustfmt::skip]
measured!(rm_solar_ross_temperature_u, rm_solar_ross_temperature_f32_u, MOut, solar::cell_temperature::ross_temperature_u, poa_global, temp_air, noct);
#[rustfmt::skip]
measured!(rm_solar_noct_simple_temperature_u, rm_solar_noct_simple_temperature_f32_u, MOut, solar::cell_temperature::noct_simple_temperature_u, poa_global, temp_air, noct, module_efficiency, transmittance_absorptance);
#[rustfmt::skip]
measured!(rm_solar_generic_linear_temperature_u, rm_solar_generic_linear_temperature_f32_u, MOut, solar::cell_temperature::generic_linear_temperature_u, poa_global, temp_air, wind_speed, u_const, du_wind, module_efficiency, absorptance);
#[rustfmt::skip]
measured!(rm_solar_boland_diffuse_fraction_u, rm_solar_boland_diffuse_fraction_f32_u, MOut, solar::decomposition::boland_diffuse_fraction_u, clearness_index, a, b);
#[rustfmt::skip]
measured!(rm_solar_boland_u, rm_solar_boland_f32_u, CompOut, solar::decomposition::boland_u, ghi, zenith, dni_extra, a, b);
#[rustfmt::skip]
measured!(rm_solar_orgill_hollands_diffuse_fraction_u, rm_solar_orgill_hollands_diffuse_fraction_f32_u, MOut, solar::decomposition::orgill_hollands_diffuse_fraction_u, clearness_index);
#[rustfmt::skip]
measured!(rm_solar_orgill_hollands_u, rm_solar_orgill_hollands_f32_u, CompOut, solar::decomposition::orgill_hollands_u, ghi, zenith, dni_extra);
#[rustfmt::skip]
measured!(rm_solar_closure_dni_u, rm_solar_closure_dni_f32_u, MOut, solar::decomposition::closure_dni_u, ghi, dhi, zenith);
#[rustfmt::skip]
measured!(rm_solar_closure_ghi_u, rm_solar_closure_ghi_f32_u, MOut, solar::decomposition::closure_ghi_u, dni, dhi, zenith);
#[rustfmt::skip]
measured!(rm_solar_closure_dhi_u, rm_solar_closure_dhi_f32_u, MOut, solar::decomposition::closure_dhi_u, ghi, dni, zenith);
#[rustfmt::skip]
measured!(rm_solar_clearsky_index_u, rm_solar_clearsky_index_f32_u, MOut, solar::decomposition::clearsky_index_u, ghi, clearsky_ghi, max_index);
#[rustfmt::skip]
measured!(rm_solar_tracker_ideal_rotation_u, rm_solar_tracker_ideal_rotation_f32_u, MOut, solar::geometry::tracker_ideal_rotation_u, solar_zenith, solar_azimuth, axis_tilt, axis_azimuth);
#[rustfmt::skip]
measured!(rm_solar_profile_angle_u, rm_solar_profile_angle_f32_u, MOut, solar::geometry::profile_angle_u, solar_zenith, solar_azimuth, surface_azimuth);
#[rustfmt::skip]
measured!(rm_solar_masking_angle_u, rm_solar_masking_angle_f32_u, MOut, solar::geometry::masking_angle_u, surface_tilt, gcr, slant_height);
#[rustfmt::skip]
measured!(rm_solar_row_shaded_fraction_u, rm_solar_row_shaded_fraction_f32_u, MOut, solar::geometry::row_shaded_fraction_u, profile_angle, surface_tilt, gcr);
#[rustfmt::skip]
measured!(rm_solar_masked_sky_view_factor_u, rm_solar_masked_sky_view_factor_f32_u, MOut, solar::geometry::masked_sky_view_factor_u, surface_tilt, masking_angle);
#[rustfmt::skip]
measured!(rm_solar_schlick_iam_u, rm_solar_schlick_iam_f32_u, MOut, solar::iam::schlick_iam_u, aoi);
#[rustfmt::skip]
measured!(rm_solar_hour_angle_u, rm_solar_hour_angle_f32_u, MOut, solar::position::hour_angle_u, hours_ut, longitude, equation_of_time);
#[rustfmt::skip]
measured!(rm_solar_sunset_hour_angle_u, rm_solar_sunset_hour_angle_f32_u, MOut, solar::position::sunset_hour_angle_u, latitude, declination);
#[rustfmt::skip]
measured!(rm_solar_daily_extraterrestrial_horizontal_u, rm_solar_daily_extraterrestrial_horizontal_f32_u, MOut, solar::position::daily_extraterrestrial_horizontal_u, latitude, declination, dni_extra);
#[rustfmt::skip]
measured!(rm_solar_reindl_sky_diffuse_u, rm_solar_reindl_sky_diffuse_f32_u, MOut, solar::transposition::reindl_sky_diffuse_u, surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni, ghi, dhi, dni_extra);
#[rustfmt::skip]
measured!(rm_solar_perez_sky_diffuse_u, rm_solar_perez_sky_diffuse_f32_u, MOut, solar::transposition::perez_sky_diffuse_u, surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni, dhi, dni_extra, airmass_absolute);
#[rustfmt::skip]
measured!(rm_solar_klucher_sky_diffuse_u, rm_solar_klucher_sky_diffuse_f32_u, MOut, solar::transposition::klucher_sky_diffuse_u, surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, ghi, dhi);
#[rustfmt::skip]
measured!(rm_solar_king_sky_diffuse_u, rm_solar_king_sky_diffuse_f32_u, MOut, solar::transposition::king_sky_diffuse_u, surface_tilt, solar_zenith, ghi, dhi);
#[rustfmt::skip]
measured!(@f64 rm_solar_unix_to_julian_day_u, MOut, solar::time::unix_to_julian_day_u, seconds);
#[rustfmt::skip]
measured!(rm_solar_tracker_rotation_u, rm_solar_tracker_rotation_f32_u, MOut, solar::geometry::tracker_rotation_u, solar_zenith, solar_azimuth, axis_tilt, axis_azimuth, max_angle, gcr; backtrack);
#[rustfmt::skip]
measured!(rm_solar_analytic_sun_position_u, rm_solar_analytic_sun_position_f32_u, AnglesOut, solar::position::analytic_sun_position_u, latitude, declination, hour_angle);
#[rustfmt::skip]
measured!(rm_solar_tracker_surface_u, rm_solar_tracker_surface_f32_u, SurfOut, solar::geometry::tracker_surface_u, rotation, axis_tilt, axis_azimuth);
#[rustfmt::skip]
measured!(rm_solar_airmass_kasten1966_u, rm_solar_airmass_kasten1966_f32_u, MOut, solar::decomposition::airmass_kasten1966_u, zenith);
#[rustfmt::skip]
measured!(@f64 rm_solar_perez_components_u, PerezOut, solar::transposition::perez_components_u, surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni, dhi, dni_extra, airmass_absolute);
