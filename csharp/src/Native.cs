// Generated from capi/include/ricemath_solar.h.
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace RiceMath.Solar;

internal static partial class Native
{
    internal const string Library = "ricemath_solar_capi";

    [LibraryImport(Library, EntryPoint = "rm_solar_julian_day")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_julian_day(int year, uint month, double day, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_unix_to_julian_day")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_unix_to_julian_day(double seconds, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_spa_geocentric")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_spa_geocentric(double jd, double delta_t, out Geocentric result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_spa_topocentric")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_spa_topocentric(in Geocentric geocentric, in Site site, out Topocentric result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_solar_position")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_solar_position(double jd, double delta_t, in Site site, out Topocentric result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_cos_angle_of_incidence")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_cos_angle_of_incidence(double surface_tilt, double surface_azimuth, double solar_zenith, double solar_azimuth, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_cos_angle_of_incidence_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_cos_angle_of_incidence_f32(float surface_tilt, float surface_azimuth, float solar_zenith, float solar_azimuth, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_relative_air_mass")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_relative_air_mass(double zenith, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_relative_air_mass_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_relative_air_mass_f32(float zenith, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_absolute_air_mass")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_absolute_air_mass(double relative_air_mass, double pressure, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_absolute_air_mass_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_absolute_air_mass_f32(float relative_air_mass, float pressure, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_extraterrestrial_irradiance")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_extraterrestrial_irradiance(double day_of_year, double solar_constant, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_extraterrestrial_irradiance_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_extraterrestrial_irradiance_f32(float day_of_year, float solar_constant, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_haurwitz_ghi")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_haurwitz_ghi(double zenith, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_haurwitz_ghi_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_haurwitz_ghi_f32(float zenith, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_ineichen_perez")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_ineichen_perez(double zenith, double air_mass, double linke_turbidity, double altitude, double dni_extra, out Components result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_ineichen_perez_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_ineichen_perez_f32(float zenith, float air_mass, float linke_turbidity, float altitude, float dni_extra, out ComponentsF32 result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_clearness_index")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_clearness_index(double ghi, double zenith, double dni_extra, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_clearness_index_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_clearness_index_f32(float ghi, float zenith, float dni_extra, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_erbs_diffuse_fraction")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_erbs_diffuse_fraction(double clearness_index, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_erbs_diffuse_fraction_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_erbs_diffuse_fraction_f32(float clearness_index, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_airmass_kasten1966")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_airmass_kasten1966(double zenith, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_airmass_kasten1966_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_airmass_kasten1966_f32(float zenith, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_disc_kn")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_disc_kn(double kt, double airmass, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_disc_kn_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_disc_kn_f32(float kt, float airmass, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_disc")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_disc(double ghi, double zenith, double i0_normal, double airmass_absolute, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_disc_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_disc_f32(float ghi, float zenith, float i0_normal, float airmass_absolute, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_erbs")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_erbs(double ghi, double zenith, double dni_extra, out Components result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_erbs_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_erbs_f32(float ghi, float zenith, float dni_extra, out ComponentsF32 result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_isotropic_sky_diffuse")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_isotropic_sky_diffuse(double surface_tilt, double dhi, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_isotropic_sky_diffuse_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_isotropic_sky_diffuse_f32(float surface_tilt, float dhi, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_ground_diffuse")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_ground_diffuse(double surface_tilt, double ghi, double albedo, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_ground_diffuse_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_ground_diffuse_f32(float surface_tilt, float ghi, float albedo, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_beam_component")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_beam_component(double surface_tilt, double surface_azimuth, double solar_zenith, double solar_azimuth, double dni, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_beam_component_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_beam_component_f32(float surface_tilt, float surface_azimuth, float solar_zenith, float solar_azimuth, float dni, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_hay_davies_sky_diffuse")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_hay_davies_sky_diffuse(double surface_tilt, double surface_azimuth, double solar_zenith, double solar_azimuth, double dni, double dhi, double dni_extra, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_hay_davies_sky_diffuse_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_hay_davies_sky_diffuse_f32(float surface_tilt, float surface_azimuth, float solar_zenith, float solar_azimuth, float dni, float dhi, float dni_extra, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_ashrae_iam")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_ashrae_iam(double aoi, double b0, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_ashrae_iam_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_ashrae_iam_f32(float aoi, float b0, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_martin_ruiz_iam")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_martin_ruiz_iam(double aoi, double a_r, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_martin_ruiz_iam_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_martin_ruiz_iam_f32(float aoi, float a_r, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_physical_iam")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_physical_iam(double aoi, double n, double extinction, double thickness, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_physical_iam_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_physical_iam_f32(float aoi, float n, float extinction, float thickness, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_sandia_module_temperature")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_sandia_module_temperature(double poa_global, double temp_air, double wind_speed, double a, double b, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_sandia_module_temperature_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_sandia_module_temperature_f32(float poa_global, float temp_air, float wind_speed, float a, float b, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_sandia_cell_temperature")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_sandia_cell_temperature(double poa_global, double temp_air, double wind_speed, double a, double b, double delta_t, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_sandia_cell_temperature_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_sandia_cell_temperature_f32(float poa_global, float temp_air, float wind_speed, float a, float b, float delta_t, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_faiman_temperature")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_faiman_temperature(double poa_global, double temp_air, double wind_speed, double u0, double u1, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_faiman_temperature_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_faiman_temperature_f32(float poa_global, float temp_air, float wind_speed, float u0, float u1, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_pvsyst_temperature")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_pvsyst_temperature(double poa_global, double temp_air, double wind_speed, double u_c, double u_v, double module_efficiency, double alpha_absorption, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_pvsyst_temperature_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_pvsyst_temperature_f32(float poa_global, float temp_air, float wind_speed, float u_c, float u_v, float module_efficiency, float alpha_absorption, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_delta_t")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_delta_t(double year, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_delta_t_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_delta_t_f32(float year, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_ross_temperature")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_ross_temperature(double poa_global, double temp_air, double noct, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_ross_temperature_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_ross_temperature_f32(float poa_global, float temp_air, float noct, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_noct_simple_temperature")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_noct_simple_temperature(double poa_global, double temp_air, double noct, double module_efficiency, double transmittance_absorptance, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_noct_simple_temperature_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_noct_simple_temperature_f32(float poa_global, float temp_air, float noct, float module_efficiency, float transmittance_absorptance, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_generic_linear_temperature")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_generic_linear_temperature(double poa_global, double temp_air, double wind_speed, double u_const, double du_wind, double module_efficiency, double absorptance, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_generic_linear_temperature_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_generic_linear_temperature_f32(float poa_global, float temp_air, float wind_speed, float u_const, float du_wind, float module_efficiency, float absorptance, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_boland_diffuse_fraction")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_boland_diffuse_fraction(double clearness_index, double a, double b, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_boland_diffuse_fraction_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_boland_diffuse_fraction_f32(float clearness_index, float a, float b, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_boland")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_boland(double ghi, double zenith, double dni_extra, double a, double b, out Components result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_boland_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_boland_f32(float ghi, float zenith, float dni_extra, float a, float b, out ComponentsF32 result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_orgill_hollands_diffuse_fraction")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_orgill_hollands_diffuse_fraction(double clearness_index, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_orgill_hollands_diffuse_fraction_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_orgill_hollands_diffuse_fraction_f32(float clearness_index, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_orgill_hollands")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_orgill_hollands(double ghi, double zenith, double dni_extra, out Components result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_orgill_hollands_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_orgill_hollands_f32(float ghi, float zenith, float dni_extra, out ComponentsF32 result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_closure_dni")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_closure_dni(double ghi, double dhi, double zenith, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_closure_dni_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_closure_dni_f32(float ghi, float dhi, float zenith, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_closure_ghi")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_closure_ghi(double dni, double dhi, double zenith, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_closure_ghi_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_closure_ghi_f32(float dni, float dhi, float zenith, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_closure_dhi")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_closure_dhi(double ghi, double dni, double zenith, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_closure_dhi_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_closure_dhi_f32(float ghi, float dni, float zenith, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_clearsky_index")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_clearsky_index(double ghi, double clearsky_ghi, double max_index, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_clearsky_index_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_clearsky_index_f32(float ghi, float clearsky_ghi, float max_index, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_tracker_ideal_rotation")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_tracker_ideal_rotation(double solar_zenith, double solar_azimuth, double axis_tilt, double axis_azimuth, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_tracker_ideal_rotation_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_tracker_ideal_rotation_f32(float solar_zenith, float solar_azimuth, float axis_tilt, float axis_azimuth, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_profile_angle")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_profile_angle(double solar_zenith, double solar_azimuth, double surface_azimuth, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_profile_angle_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_profile_angle_f32(float solar_zenith, float solar_azimuth, float surface_azimuth, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_masking_angle")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_masking_angle(double surface_tilt, double gcr, double slant_height, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_masking_angle_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_masking_angle_f32(float surface_tilt, float gcr, float slant_height, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_row_shaded_fraction")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_row_shaded_fraction(double profile_angle, double surface_tilt, double gcr, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_row_shaded_fraction_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_row_shaded_fraction_f32(float profile_angle, float surface_tilt, float gcr, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_masked_sky_view_factor")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_masked_sky_view_factor(double surface_tilt, double masking_angle, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_masked_sky_view_factor_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_masked_sky_view_factor_f32(float surface_tilt, float masking_angle, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_tracker_rotation")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_tracker_rotation(double solar_zenith, double solar_azimuth, double axis_tilt, double axis_azimuth, double max_angle, double gcr, int backtrack, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_tracker_surface")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_tracker_surface(double rotation, double axis_tilt, double axis_azimuth, out SurfaceOrientation result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_tracker_rotation_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_tracker_rotation_f32(float solar_zenith, float solar_azimuth, float axis_tilt, float axis_azimuth, float max_angle, float gcr, int backtrack, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_tracker_surface_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_tracker_surface_f32(float rotation, float axis_tilt, float axis_azimuth, out SurfaceOrientationF32 result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_schlick_iam")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_schlick_iam(double aoi, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_schlick_iam_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_schlick_iam_f32(float aoi, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_hour_angle")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_hour_angle(double hours_ut, double longitude, double equation_of_time, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_hour_angle_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_hour_angle_f32(float hours_ut, float longitude, float equation_of_time, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_sunset_hour_angle")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_sunset_hour_angle(double latitude, double declination, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_sunset_hour_angle_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_sunset_hour_angle_f32(float latitude, float declination, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_daily_extraterrestrial_horizontal")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_daily_extraterrestrial_horizontal(double latitude, double declination, double dni_extra, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_daily_extraterrestrial_horizontal_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_daily_extraterrestrial_horizontal_f32(float latitude, float declination, float dni_extra, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_reindl_sky_diffuse")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_reindl_sky_diffuse(double surface_tilt, double surface_azimuth, double solar_zenith, double solar_azimuth, double dni, double ghi, double dhi, double dni_extra, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_reindl_sky_diffuse_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_reindl_sky_diffuse_f32(float surface_tilt, float surface_azimuth, float solar_zenith, float solar_azimuth, float dni, float ghi, float dhi, float dni_extra, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_perez_sky_diffuse")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_perez_sky_diffuse(double surface_tilt, double surface_azimuth, double solar_zenith, double solar_azimuth, double dni, double dhi, double dni_extra, double airmass_absolute, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_perez_sky_diffuse_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_perez_sky_diffuse_f32(float surface_tilt, float surface_azimuth, float solar_zenith, float solar_azimuth, float dni, float dhi, float dni_extra, float airmass_absolute, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_perez_components")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_perez_components(double surface_tilt, double surface_azimuth, double solar_zenith, double solar_azimuth, double dni, double dhi, double dni_extra, double airmass_absolute, out PerezParts result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_perez_components_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_perez_components_f32(float surface_tilt, float surface_azimuth, float solar_zenith, float solar_azimuth, float dni, float dhi, float dni_extra, float airmass_absolute, out PerezPartsF32 result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_klucher_sky_diffuse")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_klucher_sky_diffuse(double surface_tilt, double surface_azimuth, double solar_zenith, double solar_azimuth, double ghi, double dhi, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_klucher_sky_diffuse_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_klucher_sky_diffuse_f32(float surface_tilt, float surface_azimuth, float solar_zenith, float solar_azimuth, float ghi, float dhi, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_king_sky_diffuse")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_king_sky_diffuse(double surface_tilt, double solar_zenith, double ghi, double dhi, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_king_sky_diffuse_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_king_sky_diffuse_f32(float surface_tilt, float solar_zenith, float ghi, float dhi, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_sun_rise_transit_set")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_sun_rise_transit_set(double jd_0h_ut, double delta_t, in Site site, out SunTimes result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_analytic_sun_position")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_analytic_sun_position(double latitude, double declination, double hour_angle, out AnalyticPosition result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_sapm_iam")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_sapm_iam(double aoi, ReadOnlySpan<double> b, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_table_iam")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_table_iam(double aoi, ReadOnlySpan<double> angles, uint angles_len, ReadOnlySpan<double> values, uint values_len, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_analytic_sun_position_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_analytic_sun_position_f32(float latitude, float declination, float hour_angle, out AnalyticPositionF32 result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_sapm_iam_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_sapm_iam_f32(float aoi, ReadOnlySpan<float> b, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_table_iam_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_table_iam_f32(float aoi, ReadOnlySpan<float> angles, uint angles_len, ReadOnlySpan<float> values, uint values_len, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_error_kind")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_error_kind(int code);

    [LibraryImport(Library, EntryPoint = "rm_solar_error_kind_name")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial IntPtr rm_solar_error_kind_name(int code);

    [LibraryImport(Library, EntryPoint = "rm_solar_version")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial IntPtr rm_solar_version();

    [LibraryImport(Library, EntryPoint = "rm_solar_desoto_parameters")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_desoto_parameters(double s, double t_cell, double alpha_sc, double a_ref, double il_ref, double i0_ref, double rsh_ref, double rs, double eg_ref, double deg_dt, out DesotoParameters result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_desoto_parameters_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_desoto_parameters_f32(float s, float t_cell, float alpha_sc, float a_ref, float il_ref, float i0_ref, float rsh_ref, float rs, float eg_ref, float deg_dt, out DesotoParametersF32 result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_current_at_voltage")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_current_at_voltage(double v, double il, double i0, double a, double rs, double rsh, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_current_at_voltage_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_current_at_voltage_f32(float v, float il, float i0, float a, float rs, float rsh, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_voltage_at_current")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_voltage_at_current(double i, double il, double i0, double a, double rs, double rsh, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_voltage_at_current_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_voltage_at_current_f32(float i, float il, float i0, float a, float rs, float rsh, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_open_circuit_voltage")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_open_circuit_voltage(double il, double i0, double a, double rs, double rsh, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_open_circuit_voltage_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_open_circuit_voltage_f32(float il, float i0, float a, float rs, float rsh, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_short_circuit_current")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_short_circuit_current(double il, double i0, double a, double rs, double rsh, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_short_circuit_current_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_short_circuit_current_f32(float il, float i0, float a, float rs, float rsh, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_max_power_point")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_max_power_point(double il, double i0, double a, double rs, double rsh, out MaxPowerPoint result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_max_power_point_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_max_power_point_f32(float il, float i0, float a, float rs, float rsh, out MaxPowerPointF32 result, ref ErrorDetail detail);

}
