/* Wrappers for the f32 calls: each float input is read through a pointer (generated). */
/* GnuCOBOL passes BY VALUE floats as doubles, which the C float parameter cannot read. */
#include "ricemath_solar.h"

int32_t rmcob_cos_angle_of_incidence_f32(const float *surface_tilt, const float *surface_azimuth, const float *solar_zenith, const float *solar_azimuth, float *out, rm_solar_error_detail *detail);

int32_t rmcob_cos_angle_of_incidence_f32(const float *surface_tilt, const float *surface_azimuth, const float *solar_zenith, const float *solar_azimuth, float *out, rm_solar_error_detail *detail)
{
    return rm_solar_cos_angle_of_incidence_f32(*surface_tilt, *surface_azimuth, *solar_zenith, *solar_azimuth, out, detail);
}

int32_t rmcob_relative_air_mass_f32(const float *zenith, float *out, rm_solar_error_detail *detail);

int32_t rmcob_relative_air_mass_f32(const float *zenith, float *out, rm_solar_error_detail *detail)
{
    return rm_solar_relative_air_mass_f32(*zenith, out, detail);
}

int32_t rmcob_absolute_air_mass_f32(const float *relative_air_mass, const float *pressure, float *out, rm_solar_error_detail *detail);

int32_t rmcob_absolute_air_mass_f32(const float *relative_air_mass, const float *pressure, float *out, rm_solar_error_detail *detail)
{
    return rm_solar_absolute_air_mass_f32(*relative_air_mass, *pressure, out, detail);
}

int32_t rmcob_extraterrestrial_irradiance_f32(const float *day_of_year, const float *solar_constant, float *out, rm_solar_error_detail *detail);

int32_t rmcob_extraterrestrial_irradiance_f32(const float *day_of_year, const float *solar_constant, float *out, rm_solar_error_detail *detail)
{
    return rm_solar_extraterrestrial_irradiance_f32(*day_of_year, *solar_constant, out, detail);
}

int32_t rmcob_haurwitz_ghi_f32(const float *zenith, float *out, rm_solar_error_detail *detail);

int32_t rmcob_haurwitz_ghi_f32(const float *zenith, float *out, rm_solar_error_detail *detail)
{
    return rm_solar_haurwitz_ghi_f32(*zenith, out, detail);
}

int32_t rmcob_ineichen_perez_f32(const float *zenith, const float *air_mass, const float *linke_turbidity, const float *altitude, const float *dni_extra, rm_solar_components_f32 *out, rm_solar_error_detail *detail);

int32_t rmcob_ineichen_perez_f32(const float *zenith, const float *air_mass, const float *linke_turbidity, const float *altitude, const float *dni_extra, rm_solar_components_f32 *out, rm_solar_error_detail *detail)
{
    return rm_solar_ineichen_perez_f32(*zenith, *air_mass, *linke_turbidity, *altitude, *dni_extra, out, detail);
}

int32_t rmcob_clearness_index_f32(const float *ghi, const float *zenith, const float *dni_extra, float *out, rm_solar_error_detail *detail);

int32_t rmcob_clearness_index_f32(const float *ghi, const float *zenith, const float *dni_extra, float *out, rm_solar_error_detail *detail)
{
    return rm_solar_clearness_index_f32(*ghi, *zenith, *dni_extra, out, detail);
}

int32_t rmcob_airmass_kasten1966_f32(const float *zenith, float *out, rm_solar_error_detail *detail);

int32_t rmcob_airmass_kasten1966_f32(const float *zenith, float *out, rm_solar_error_detail *detail)
{
    return rm_solar_airmass_kasten1966_f32(*zenith, out, detail);
}

int32_t rmcob_disc_kn_f32(const float *kt, const float *airmass, float *out, rm_solar_error_detail *detail);

int32_t rmcob_disc_kn_f32(const float *kt, const float *airmass, float *out, rm_solar_error_detail *detail)
{
    return rm_solar_disc_kn_f32(*kt, *airmass, out, detail);
}

int32_t rmcob_disc_f32(const float *ghi, const float *zenith, const float *i0_normal, const float *airmass_absolute, float *out, rm_solar_error_detail *detail);

int32_t rmcob_disc_f32(const float *ghi, const float *zenith, const float *i0_normal, const float *airmass_absolute, float *out, rm_solar_error_detail *detail)
{
    return rm_solar_disc_f32(*ghi, *zenith, *i0_normal, *airmass_absolute, out, detail);
}

int32_t rmcob_erbs_diffuse_fraction_f32(const float *clearness_index, float *out, rm_solar_error_detail *detail);

int32_t rmcob_erbs_diffuse_fraction_f32(const float *clearness_index, float *out, rm_solar_error_detail *detail)
{
    return rm_solar_erbs_diffuse_fraction_f32(*clearness_index, out, detail);
}

int32_t rmcob_erbs_f32(const float *ghi, const float *zenith, const float *dni_extra, rm_solar_components_f32 *out, rm_solar_error_detail *detail);

int32_t rmcob_erbs_f32(const float *ghi, const float *zenith, const float *dni_extra, rm_solar_components_f32 *out, rm_solar_error_detail *detail)
{
    return rm_solar_erbs_f32(*ghi, *zenith, *dni_extra, out, detail);
}

int32_t rmcob_isotropic_sky_diffuse_f32(const float *surface_tilt, const float *dhi, float *out, rm_solar_error_detail *detail);

int32_t rmcob_isotropic_sky_diffuse_f32(const float *surface_tilt, const float *dhi, float *out, rm_solar_error_detail *detail)
{
    return rm_solar_isotropic_sky_diffuse_f32(*surface_tilt, *dhi, out, detail);
}

int32_t rmcob_ground_diffuse_f32(const float *surface_tilt, const float *ghi, const float *albedo, float *out, rm_solar_error_detail *detail);

int32_t rmcob_ground_diffuse_f32(const float *surface_tilt, const float *ghi, const float *albedo, float *out, rm_solar_error_detail *detail)
{
    return rm_solar_ground_diffuse_f32(*surface_tilt, *ghi, *albedo, out, detail);
}

int32_t rmcob_beam_component_f32(const float *surface_tilt, const float *surface_azimuth, const float *solar_zenith, const float *solar_azimuth, const float *dni, float *out, rm_solar_error_detail *detail);

int32_t rmcob_beam_component_f32(const float *surface_tilt, const float *surface_azimuth, const float *solar_zenith, const float *solar_azimuth, const float *dni, float *out, rm_solar_error_detail *detail)
{
    return rm_solar_beam_component_f32(*surface_tilt, *surface_azimuth, *solar_zenith, *solar_azimuth, *dni, out, detail);
}

int32_t rmcob_hay_davies_sky_diffuse_f32(const float *surface_tilt, const float *surface_azimuth, const float *solar_zenith, const float *solar_azimuth, const float *dni, const float *dhi, const float *dni_extra, float *out, rm_solar_error_detail *detail);

int32_t rmcob_hay_davies_sky_diffuse_f32(const float *surface_tilt, const float *surface_azimuth, const float *solar_zenith, const float *solar_azimuth, const float *dni, const float *dhi, const float *dni_extra, float *out, rm_solar_error_detail *detail)
{
    return rm_solar_hay_davies_sky_diffuse_f32(*surface_tilt, *surface_azimuth, *solar_zenith, *solar_azimuth, *dni, *dhi, *dni_extra, out, detail);
}

int32_t rmcob_ashrae_iam_f32(const float *aoi, const float *b0, float *out, rm_solar_error_detail *detail);

int32_t rmcob_ashrae_iam_f32(const float *aoi, const float *b0, float *out, rm_solar_error_detail *detail)
{
    return rm_solar_ashrae_iam_f32(*aoi, *b0, out, detail);
}

int32_t rmcob_martin_ruiz_iam_f32(const float *aoi, const float *a_r, float *out, rm_solar_error_detail *detail);

int32_t rmcob_martin_ruiz_iam_f32(const float *aoi, const float *a_r, float *out, rm_solar_error_detail *detail)
{
    return rm_solar_martin_ruiz_iam_f32(*aoi, *a_r, out, detail);
}

int32_t rmcob_physical_iam_f32(const float *aoi, const float *n, const float *extinction, const float *thickness, float *out, rm_solar_error_detail *detail);

int32_t rmcob_physical_iam_f32(const float *aoi, const float *n, const float *extinction, const float *thickness, float *out, rm_solar_error_detail *detail)
{
    return rm_solar_physical_iam_f32(*aoi, *n, *extinction, *thickness, out, detail);
}

int32_t rmcob_sandia_module_temperature_f32(const float *poa_global, const float *temp_air, const float *wind_speed, const float *a, const float *b, float *out, rm_solar_error_detail *detail);

int32_t rmcob_sandia_module_temperature_f32(const float *poa_global, const float *temp_air, const float *wind_speed, const float *a, const float *b, float *out, rm_solar_error_detail *detail)
{
    return rm_solar_sandia_module_temperature_f32(*poa_global, *temp_air, *wind_speed, *a, *b, out, detail);
}

int32_t rmcob_sandia_cell_temperature_f32(const float *poa_global, const float *temp_air, const float *wind_speed, const float *a, const float *b, const float *delta_t, float *out, rm_solar_error_detail *detail);

int32_t rmcob_sandia_cell_temperature_f32(const float *poa_global, const float *temp_air, const float *wind_speed, const float *a, const float *b, const float *delta_t, float *out, rm_solar_error_detail *detail)
{
    return rm_solar_sandia_cell_temperature_f32(*poa_global, *temp_air, *wind_speed, *a, *b, *delta_t, out, detail);
}

int32_t rmcob_faiman_temperature_f32(const float *poa_global, const float *temp_air, const float *wind_speed, const float *u0, const float *u1, float *out, rm_solar_error_detail *detail);

int32_t rmcob_faiman_temperature_f32(const float *poa_global, const float *temp_air, const float *wind_speed, const float *u0, const float *u1, float *out, rm_solar_error_detail *detail)
{
    return rm_solar_faiman_temperature_f32(*poa_global, *temp_air, *wind_speed, *u0, *u1, out, detail);
}

int32_t rmcob_pvsyst_temperature_f32(const float *poa_global, const float *temp_air, const float *wind_speed, const float *u_c, const float *u_v, const float *module_efficiency, const float *alpha_absorption, float *out, rm_solar_error_detail *detail);

int32_t rmcob_pvsyst_temperature_f32(const float *poa_global, const float *temp_air, const float *wind_speed, const float *u_c, const float *u_v, const float *module_efficiency, const float *alpha_absorption, float *out, rm_solar_error_detail *detail)
{
    return rm_solar_pvsyst_temperature_f32(*poa_global, *temp_air, *wind_speed, *u_c, *u_v, *module_efficiency, *alpha_absorption, out, detail);
}

int32_t rmcob_delta_t_f32(const float *year, float *out, rm_solar_error_detail *detail);

int32_t rmcob_delta_t_f32(const float *year, float *out, rm_solar_error_detail *detail)
{
    return rm_solar_delta_t_f32(*year, out, detail);
}

int32_t rmcob_desoto_parameters_f32(const float *s, const float *t_cell, const float *alpha_sc, const float *a_ref, const float *il_ref, const float *i0_ref, const float *rsh_ref, const float *rs, const float *eg_ref, const float *deg_dt, rm_solar_desoto_f32 *out, rm_solar_error_detail *detail);

int32_t rmcob_desoto_parameters_f32(const float *s, const float *t_cell, const float *alpha_sc, const float *a_ref, const float *il_ref, const float *i0_ref, const float *rsh_ref, const float *rs, const float *eg_ref, const float *deg_dt, rm_solar_desoto_f32 *out, rm_solar_error_detail *detail)
{
    return rm_solar_desoto_parameters_f32(*s, *t_cell, *alpha_sc, *a_ref, *il_ref, *i0_ref, *rsh_ref, *rs, *eg_ref, *deg_dt, out, detail);
}

int32_t rmcob_current_at_voltage_f32(const float *v, const float *il, const float *i0, const float *a, const float *rs, const float *rsh, float *out, rm_solar_error_detail *detail);

int32_t rmcob_current_at_voltage_f32(const float *v, const float *il, const float *i0, const float *a, const float *rs, const float *rsh, float *out, rm_solar_error_detail *detail)
{
    return rm_solar_current_at_voltage_f32(*v, *il, *i0, *a, *rs, *rsh, out, detail);
}

int32_t rmcob_voltage_at_current_f32(const float *i, const float *il, const float *i0, const float *a, const float *rs, const float *rsh, float *out, rm_solar_error_detail *detail);

int32_t rmcob_voltage_at_current_f32(const float *i, const float *il, const float *i0, const float *a, const float *rs, const float *rsh, float *out, rm_solar_error_detail *detail)
{
    return rm_solar_voltage_at_current_f32(*i, *il, *i0, *a, *rs, *rsh, out, detail);
}

int32_t rmcob_open_circuit_voltage_f32(const float *il, const float *i0, const float *a, const float *rs, const float *rsh, float *out, rm_solar_error_detail *detail);

int32_t rmcob_open_circuit_voltage_f32(const float *il, const float *i0, const float *a, const float *rs, const float *rsh, float *out, rm_solar_error_detail *detail)
{
    return rm_solar_open_circuit_voltage_f32(*il, *i0, *a, *rs, *rsh, out, detail);
}

int32_t rmcob_short_circuit_current_f32(const float *il, const float *i0, const float *a, const float *rs, const float *rsh, float *out, rm_solar_error_detail *detail);

int32_t rmcob_short_circuit_current_f32(const float *il, const float *i0, const float *a, const float *rs, const float *rsh, float *out, rm_solar_error_detail *detail)
{
    return rm_solar_short_circuit_current_f32(*il, *i0, *a, *rs, *rsh, out, detail);
}

int32_t rmcob_max_power_point_f32(const float *il, const float *i0, const float *a, const float *rs, const float *rsh, rm_solar_max_power_f32 *out, rm_solar_error_detail *detail);

int32_t rmcob_max_power_point_f32(const float *il, const float *i0, const float *a, const float *rs, const float *rsh, rm_solar_max_power_f32 *out, rm_solar_error_detail *detail)
{
    return rm_solar_max_power_point_f32(*il, *i0, *a, *rs, *rsh, out, detail);
}

int32_t rmcob_ross_temperature_f32(const float *poa_global, const float *temp_air, const float *noct, float *out, rm_solar_error_detail *detail);

int32_t rmcob_ross_temperature_f32(const float *poa_global, const float *temp_air, const float *noct, float *out, rm_solar_error_detail *detail)
{
    return rm_solar_ross_temperature_f32(*poa_global, *temp_air, *noct, out, detail);
}

int32_t rmcob_noct_simple_temperature_f32(const float *poa_global, const float *temp_air, const float *noct, const float *module_efficiency, const float *transmittance_absorptance, float *out, rm_solar_error_detail *detail);

int32_t rmcob_noct_simple_temperature_f32(const float *poa_global, const float *temp_air, const float *noct, const float *module_efficiency, const float *transmittance_absorptance, float *out, rm_solar_error_detail *detail)
{
    return rm_solar_noct_simple_temperature_f32(*poa_global, *temp_air, *noct, *module_efficiency, *transmittance_absorptance, out, detail);
}

int32_t rmcob_generic_linear_temperature_f32(const float *poa_global, const float *temp_air, const float *wind_speed, const float *u_const, const float *du_wind, const float *module_efficiency, const float *absorptance, float *out, rm_solar_error_detail *detail);

int32_t rmcob_generic_linear_temperature_f32(const float *poa_global, const float *temp_air, const float *wind_speed, const float *u_const, const float *du_wind, const float *module_efficiency, const float *absorptance, float *out, rm_solar_error_detail *detail)
{
    return rm_solar_generic_linear_temperature_f32(*poa_global, *temp_air, *wind_speed, *u_const, *du_wind, *module_efficiency, *absorptance, out, detail);
}

int32_t rmcob_boland_diffuse_fraction_f32(const float *clearness_index, const float *a, const float *b, float *out, rm_solar_error_detail *detail);

int32_t rmcob_boland_diffuse_fraction_f32(const float *clearness_index, const float *a, const float *b, float *out, rm_solar_error_detail *detail)
{
    return rm_solar_boland_diffuse_fraction_f32(*clearness_index, *a, *b, out, detail);
}

int32_t rmcob_boland_f32(const float *ghi, const float *zenith, const float *dni_extra, const float *a, const float *b, rm_solar_components_f32 *out, rm_solar_error_detail *detail);

int32_t rmcob_boland_f32(const float *ghi, const float *zenith, const float *dni_extra, const float *a, const float *b, rm_solar_components_f32 *out, rm_solar_error_detail *detail)
{
    return rm_solar_boland_f32(*ghi, *zenith, *dni_extra, *a, *b, out, detail);
}

int32_t rmcob_orgill_hollands_diffuse_fraction_f32(const float *clearness_index, float *out, rm_solar_error_detail *detail);

int32_t rmcob_orgill_hollands_diffuse_fraction_f32(const float *clearness_index, float *out, rm_solar_error_detail *detail)
{
    return rm_solar_orgill_hollands_diffuse_fraction_f32(*clearness_index, out, detail);
}

int32_t rmcob_orgill_hollands_f32(const float *ghi, const float *zenith, const float *dni_extra, rm_solar_components_f32 *out, rm_solar_error_detail *detail);

int32_t rmcob_orgill_hollands_f32(const float *ghi, const float *zenith, const float *dni_extra, rm_solar_components_f32 *out, rm_solar_error_detail *detail)
{
    return rm_solar_orgill_hollands_f32(*ghi, *zenith, *dni_extra, out, detail);
}

int32_t rmcob_closure_dni_f32(const float *ghi, const float *dhi, const float *zenith, float *out, rm_solar_error_detail *detail);

int32_t rmcob_closure_dni_f32(const float *ghi, const float *dhi, const float *zenith, float *out, rm_solar_error_detail *detail)
{
    return rm_solar_closure_dni_f32(*ghi, *dhi, *zenith, out, detail);
}

int32_t rmcob_closure_ghi_f32(const float *dni, const float *dhi, const float *zenith, float *out, rm_solar_error_detail *detail);

int32_t rmcob_closure_ghi_f32(const float *dni, const float *dhi, const float *zenith, float *out, rm_solar_error_detail *detail)
{
    return rm_solar_closure_ghi_f32(*dni, *dhi, *zenith, out, detail);
}

int32_t rmcob_closure_dhi_f32(const float *ghi, const float *dni, const float *zenith, float *out, rm_solar_error_detail *detail);

int32_t rmcob_closure_dhi_f32(const float *ghi, const float *dni, const float *zenith, float *out, rm_solar_error_detail *detail)
{
    return rm_solar_closure_dhi_f32(*ghi, *dni, *zenith, out, detail);
}

int32_t rmcob_clearsky_index_f32(const float *ghi, const float *clearsky_ghi, const float *max_index, float *out, rm_solar_error_detail *detail);

int32_t rmcob_clearsky_index_f32(const float *ghi, const float *clearsky_ghi, const float *max_index, float *out, rm_solar_error_detail *detail)
{
    return rm_solar_clearsky_index_f32(*ghi, *clearsky_ghi, *max_index, out, detail);
}

int32_t rmcob_tracker_ideal_rotation_f32(const float *solar_zenith, const float *solar_azimuth, const float *axis_tilt, const float *axis_azimuth, float *out, rm_solar_error_detail *detail);

int32_t rmcob_tracker_ideal_rotation_f32(const float *solar_zenith, const float *solar_azimuth, const float *axis_tilt, const float *axis_azimuth, float *out, rm_solar_error_detail *detail)
{
    return rm_solar_tracker_ideal_rotation_f32(*solar_zenith, *solar_azimuth, *axis_tilt, *axis_azimuth, out, detail);
}

int32_t rmcob_profile_angle_f32(const float *solar_zenith, const float *solar_azimuth, const float *surface_azimuth, float *out, rm_solar_error_detail *detail);

int32_t rmcob_profile_angle_f32(const float *solar_zenith, const float *solar_azimuth, const float *surface_azimuth, float *out, rm_solar_error_detail *detail)
{
    return rm_solar_profile_angle_f32(*solar_zenith, *solar_azimuth, *surface_azimuth, out, detail);
}

int32_t rmcob_masking_angle_f32(const float *surface_tilt, const float *gcr, const float *slant_height, float *out, rm_solar_error_detail *detail);

int32_t rmcob_masking_angle_f32(const float *surface_tilt, const float *gcr, const float *slant_height, float *out, rm_solar_error_detail *detail)
{
    return rm_solar_masking_angle_f32(*surface_tilt, *gcr, *slant_height, out, detail);
}

int32_t rmcob_row_shaded_fraction_f32(const float *profile_angle, const float *surface_tilt, const float *gcr, float *out, rm_solar_error_detail *detail);

int32_t rmcob_row_shaded_fraction_f32(const float *profile_angle, const float *surface_tilt, const float *gcr, float *out, rm_solar_error_detail *detail)
{
    return rm_solar_row_shaded_fraction_f32(*profile_angle, *surface_tilt, *gcr, out, detail);
}

int32_t rmcob_masked_sky_view_factor_f32(const float *surface_tilt, const float *masking_angle, float *out, rm_solar_error_detail *detail);

int32_t rmcob_masked_sky_view_factor_f32(const float *surface_tilt, const float *masking_angle, float *out, rm_solar_error_detail *detail)
{
    return rm_solar_masked_sky_view_factor_f32(*surface_tilt, *masking_angle, out, detail);
}

int32_t rmcob_tracker_rotation_f32(const float *solar_zenith, const float *solar_azimuth, const float *axis_tilt, const float *axis_azimuth, const float *max_angle, const float *gcr, int32_t backtrack, float *out, rm_solar_error_detail *detail);

int32_t rmcob_tracker_rotation_f32(const float *solar_zenith, const float *solar_azimuth, const float *axis_tilt, const float *axis_azimuth, const float *max_angle, const float *gcr, int32_t backtrack, float *out, rm_solar_error_detail *detail)
{
    return rm_solar_tracker_rotation_f32(*solar_zenith, *solar_azimuth, *axis_tilt, *axis_azimuth, *max_angle, *gcr, backtrack, out, detail);
}

int32_t rmcob_tracker_surface_f32(const float *rotation, const float *axis_tilt, const float *axis_azimuth, rm_solar_surface_orientation_f32 *out, rm_solar_error_detail *detail);

int32_t rmcob_tracker_surface_f32(const float *rotation, const float *axis_tilt, const float *axis_azimuth, rm_solar_surface_orientation_f32 *out, rm_solar_error_detail *detail)
{
    return rm_solar_tracker_surface_f32(*rotation, *axis_tilt, *axis_azimuth, out, detail);
}

int32_t rmcob_schlick_iam_f32(const float *aoi, float *out, rm_solar_error_detail *detail);

int32_t rmcob_schlick_iam_f32(const float *aoi, float *out, rm_solar_error_detail *detail)
{
    return rm_solar_schlick_iam_f32(*aoi, out, detail);
}

int32_t rmcob_hour_angle_f32(const float *hours_ut, const float *longitude, const float *equation_of_time, float *out, rm_solar_error_detail *detail);

int32_t rmcob_hour_angle_f32(const float *hours_ut, const float *longitude, const float *equation_of_time, float *out, rm_solar_error_detail *detail)
{
    return rm_solar_hour_angle_f32(*hours_ut, *longitude, *equation_of_time, out, detail);
}

int32_t rmcob_sunset_hour_angle_f32(const float *latitude, const float *declination, float *out, rm_solar_error_detail *detail);

int32_t rmcob_sunset_hour_angle_f32(const float *latitude, const float *declination, float *out, rm_solar_error_detail *detail)
{
    return rm_solar_sunset_hour_angle_f32(*latitude, *declination, out, detail);
}

int32_t rmcob_daily_extraterrestrial_horizontal_f32(const float *latitude, const float *declination, const float *dni_extra, float *out, rm_solar_error_detail *detail);

int32_t rmcob_daily_extraterrestrial_horizontal_f32(const float *latitude, const float *declination, const float *dni_extra, float *out, rm_solar_error_detail *detail)
{
    return rm_solar_daily_extraterrestrial_horizontal_f32(*latitude, *declination, *dni_extra, out, detail);
}

int32_t rmcob_reindl_sky_diffuse_f32(const float *surface_tilt, const float *surface_azimuth, const float *solar_zenith, const float *solar_azimuth, const float *dni, const float *ghi, const float *dhi, const float *dni_extra, float *out, rm_solar_error_detail *detail);

int32_t rmcob_reindl_sky_diffuse_f32(const float *surface_tilt, const float *surface_azimuth, const float *solar_zenith, const float *solar_azimuth, const float *dni, const float *ghi, const float *dhi, const float *dni_extra, float *out, rm_solar_error_detail *detail)
{
    return rm_solar_reindl_sky_diffuse_f32(*surface_tilt, *surface_azimuth, *solar_zenith, *solar_azimuth, *dni, *ghi, *dhi, *dni_extra, out, detail);
}

int32_t rmcob_perez_sky_diffuse_f32(const float *surface_tilt, const float *surface_azimuth, const float *solar_zenith, const float *solar_azimuth, const float *dni, const float *dhi, const float *dni_extra, const float *airmass_absolute, float *out, rm_solar_error_detail *detail);

int32_t rmcob_perez_sky_diffuse_f32(const float *surface_tilt, const float *surface_azimuth, const float *solar_zenith, const float *solar_azimuth, const float *dni, const float *dhi, const float *dni_extra, const float *airmass_absolute, float *out, rm_solar_error_detail *detail)
{
    return rm_solar_perez_sky_diffuse_f32(*surface_tilt, *surface_azimuth, *solar_zenith, *solar_azimuth, *dni, *dhi, *dni_extra, *airmass_absolute, out, detail);
}

int32_t rmcob_perez_components_f32(const float *surface_tilt, const float *surface_azimuth, const float *solar_zenith, const float *solar_azimuth, const float *dni, const float *dhi, const float *dni_extra, const float *airmass_absolute, rm_solar_perez_parts_f32 *out, rm_solar_error_detail *detail);

int32_t rmcob_perez_components_f32(const float *surface_tilt, const float *surface_azimuth, const float *solar_zenith, const float *solar_azimuth, const float *dni, const float *dhi, const float *dni_extra, const float *airmass_absolute, rm_solar_perez_parts_f32 *out, rm_solar_error_detail *detail)
{
    return rm_solar_perez_components_f32(*surface_tilt, *surface_azimuth, *solar_zenith, *solar_azimuth, *dni, *dhi, *dni_extra, *airmass_absolute, out, detail);
}

int32_t rmcob_klucher_sky_diffuse_f32(const float *surface_tilt, const float *surface_azimuth, const float *solar_zenith, const float *solar_azimuth, const float *ghi, const float *dhi, float *out, rm_solar_error_detail *detail);

int32_t rmcob_klucher_sky_diffuse_f32(const float *surface_tilt, const float *surface_azimuth, const float *solar_zenith, const float *solar_azimuth, const float *ghi, const float *dhi, float *out, rm_solar_error_detail *detail)
{
    return rm_solar_klucher_sky_diffuse_f32(*surface_tilt, *surface_azimuth, *solar_zenith, *solar_azimuth, *ghi, *dhi, out, detail);
}

int32_t rmcob_king_sky_diffuse_f32(const float *surface_tilt, const float *solar_zenith, const float *ghi, const float *dhi, float *out, rm_solar_error_detail *detail);

int32_t rmcob_king_sky_diffuse_f32(const float *surface_tilt, const float *solar_zenith, const float *ghi, const float *dhi, float *out, rm_solar_error_detail *detail)
{
    return rm_solar_king_sky_diffuse_f32(*surface_tilt, *solar_zenith, *ghi, *dhi, out, detail);
}

int32_t rmcob_analytic_sun_position_f32(const float *latitude, const float *declination, const float *hour_angle, rm_solar_analytic_position_f32 *out, rm_solar_error_detail *detail);

int32_t rmcob_analytic_sun_position_f32(const float *latitude, const float *declination, const float *hour_angle, rm_solar_analytic_position_f32 *out, rm_solar_error_detail *detail)
{
    return rm_solar_analytic_sun_position_f32(*latitude, *declination, *hour_angle, out, detail);
}

int32_t rmcob_sapm_iam_f32(const float *aoi, const float *b, float *out, rm_solar_error_detail *detail);

int32_t rmcob_sapm_iam_f32(const float *aoi, const float *b, float *out, rm_solar_error_detail *detail)
{
    return rm_solar_sapm_iam_f32(*aoi, b, out, detail);
}

int32_t rmcob_table_iam_f32(const float *aoi, const float *angles, uint32_t angles_len, const float *values, uint32_t values_len, float *out, rm_solar_error_detail *detail);

int32_t rmcob_table_iam_f32(const float *aoi, const float *angles, uint32_t angles_len, const float *values, uint32_t values_len, float *out, rm_solar_error_detail *detail)
{
    return rm_solar_table_iam_f32(*aoi, angles, angles_len, values, values_len, out, detail);
}
