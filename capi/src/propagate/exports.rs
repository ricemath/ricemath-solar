//! The exports of the `_propagate` functions. Each line is read by `tools/gen_capi.py`.
use super::{Args, Layout, RmSolarErrorDetail, comps, done, one, run};
use ricemath_solar as solar;
use ricemath_solar::uncertain::{OutputP, UncertainError};
#[rustfmt::skip]
propagate!(rm_solar_cos_angle_of_incidence_propagate, 4, 1, (), ["surface_tilt", "surface_azimuth", "solar_zenith", "solar_azimuth"], ["surface_tilt", "surface_azimuth", "solar_zenith", "solar_azimuth"], |v, s, c| one(solar::geometry::cos_angle_of_incidence_propagate(v, s, c)));
#[rustfmt::skip]
propagate!(rm_solar_relative_air_mass_propagate, 1, 1, (), ["zenith"], ["zenith"], |v, s, c| one(solar::geometry::relative_air_mass_propagate(v, s, c)));
#[rustfmt::skip]
propagate!(rm_solar_absolute_air_mass_propagate, 2, 1, (), ["relative_air_mass", "pressure"], ["relative_air_mass", "pressure"], |v, s, c| one(solar::geometry::absolute_air_mass_propagate(v, s, c)));
#[rustfmt::skip]
propagate!(rm_solar_extraterrestrial_irradiance_propagate, 2, 1, (), ["day_of_year", "solar_constant"], ["day_of_year", "solar_constant"], |v, s, c| one(solar::geometry::extraterrestrial_irradiance_propagate(v, s, c)));
#[rustfmt::skip]
propagate!(rm_solar_haurwitz_ghi_propagate, 1, 1, (), ["zenith"], ["zenith"], |v, s, c| one(solar::clearsky::haurwitz_ghi_propagate(v, s, c)));
#[rustfmt::skip]
propagate!(rm_solar_ineichen_perez_propagate, 5, 3, (), ["zenith", "air_mass", "linke_turbidity", "altitude", "dni_extra"], ["zenith", "air_mass", "linke_turbidity", "altitude", "dni_extra"], |v, s, c| comps(solar::clearsky::ineichen_perez_propagate(v, s, c)));
#[rustfmt::skip]
propagate!(rm_solar_clearness_index_propagate, 3, 1, (), ["ghi", "zenith", "dni_extra"], ["ghi", "zenith", "dni_extra"], |v, s, c| one(solar::decomposition::clearness_index_propagate(v, s, c)));
#[rustfmt::skip]
propagate!(rm_solar_erbs_diffuse_fraction_propagate, 1, 1, (), ["clearness_index"], ["clearness_index"], |v, s, c| one(solar::decomposition::erbs_diffuse_fraction_propagate(v, s, c)));
#[rustfmt::skip]
propagate!(rm_solar_erbs_propagate, 3, 3, (), ["ghi", "zenith", "dni_extra"], ["ghi", "zenith", "dni_extra"], |v, s, c| comps(solar::decomposition::erbs_propagate(v, s, c)));
#[rustfmt::skip]
propagate!(rm_solar_isotropic_sky_diffuse_propagate, 2, 1, (), ["surface_tilt", "dhi"], ["surface_tilt", "dhi"], |v, s, c| one(solar::transposition::isotropic_sky_diffuse_propagate(v, s, c)));
#[rustfmt::skip]
propagate!(rm_solar_ground_diffuse_propagate, 3, 1, (), ["surface_tilt", "ghi", "albedo"], ["surface_tilt", "ghi", "albedo"], |v, s, c| one(solar::transposition::ground_diffuse_propagate(v, s, c)));
#[rustfmt::skip]
propagate!(rm_solar_beam_component_propagate, 5, 1, (), ["surface_tilt", "surface_azimuth", "solar_zenith", "solar_azimuth", "dni"], ["surface_tilt", "surface_azimuth", "solar_zenith", "solar_azimuth", "dni"], |v, s, c| one(solar::transposition::beam_component_propagate(v, s, c)));
#[rustfmt::skip]
propagate!(rm_solar_hay_davies_sky_diffuse_propagate, 7, 1, (), ["surface_tilt", "surface_azimuth", "solar_zenith", "solar_azimuth", "dni", "dhi", "dni_extra"], ["surface_tilt", "surface_azimuth", "solar_zenith", "solar_azimuth", "dni", "dhi", "dni_extra"], |v, s, c| one(solar::transposition::hay_davies_sky_diffuse_propagate(v, s, c)));
#[rustfmt::skip]
propagate!(rm_solar_ashrae_iam_propagate, 2, 1, (), ["aoi", "b0"], ["aoi", "b0"], |v, s, c| one(solar::iam::ashrae_iam_propagate(v, s, c)));
#[rustfmt::skip]
propagate!(rm_solar_martin_ruiz_iam_propagate, 2, 1, (), ["aoi", "a_r"], ["aoi", "a_r"], |v, s, c| one(solar::iam::martin_ruiz_iam_propagate(v, s, c)));
#[rustfmt::skip]
propagate!(rm_solar_physical_iam_propagate, 4, 1, (), ["aoi", "n", "extinction", "thickness"], ["aoi", "n", "extinction", "thickness"], |v, s, c| one(solar::iam::physical_iam_propagate(v, s, c)));
#[rustfmt::skip]
propagate!(rm_solar_sandia_module_temperature_propagate, 5, 1, (), ["poa_global", "temp_air", "wind_speed", "a", "b"], ["poa_global", "temp_air", "wind_speed", "a", "b"], |v, s, c| one(solar::cell_temperature::sandia_module_temperature_propagate(v, s, c)));
#[rustfmt::skip]
propagate!(rm_solar_sandia_cell_temperature_propagate, 6, 1, (), ["poa_global", "temp_air", "wind_speed", "a", "b", "delta_t"], ["poa_global", "temp_air", "wind_speed", "a", "b", "delta_t"], |v, s, c| one(solar::cell_temperature::sandia_cell_temperature_propagate(v, s, c)));
#[rustfmt::skip]
propagate!(rm_solar_faiman_temperature_propagate, 5, 1, (), ["poa_global", "temp_air", "wind_speed", "u0", "u1"], ["poa_global", "temp_air", "wind_speed", "u0", "u1"], |v, s, c| one(solar::cell_temperature::faiman_temperature_propagate(v, s, c)));
#[rustfmt::skip]
propagate!(rm_solar_pvsyst_temperature_propagate, 7, 1, (), ["poa_global", "temp_air", "wind_speed", "u_c", "u_v", "module_efficiency", "alpha_absorption"], ["poa_global", "temp_air", "wind_speed", "u_c", "u_v", "module_efficiency", "alpha_absorption"], |v, s, c| one(solar::cell_temperature::pvsyst_temperature_propagate(v, s, c)));
#[rustfmt::skip]
propagate!(rm_solar_delta_t_propagate, 1, 1, (), ["year"], ["year"], |v, s, c| one(solar::delta_t::delta_t_propagate(v, s, c)));
#[rustfmt::skip]
propagate!(rm_solar_ross_temperature_propagate, 3, 1, (), ["poa_global", "temp_air", "noct"], ["poa_global", "temp_air", "noct"], |v, s, c| one(solar::cell_temperature::ross_temperature_propagate(v, s, c)));
#[rustfmt::skip]
propagate!(rm_solar_noct_simple_temperature_propagate, 5, 1, (), ["poa_global", "temp_air", "noct", "module_efficiency", "transmittance_absorptance"], ["poa_global", "temp_air", "noct", "module_efficiency", "transmittance_absorptance"], |v, s, c| one(solar::cell_temperature::noct_simple_temperature_propagate(v, s, c)));
#[rustfmt::skip]
propagate!(rm_solar_generic_linear_temperature_propagate, 7, 1, (), ["poa_global", "temp_air", "wind_speed", "u_const", "du_wind", "module_efficiency", "absorptance"], ["poa_global", "temp_air", "wind_speed", "u_const", "du_wind", "module_efficiency", "absorptance"], |v, s, c| one(solar::cell_temperature::generic_linear_temperature_propagate(v, s, c)));
#[rustfmt::skip]
propagate!(rm_solar_boland_diffuse_fraction_propagate, 3, 1, (), ["clearness_index", "a", "b"], ["clearness_index", "a", "b"], |v, s, c| one(solar::decomposition::boland_diffuse_fraction_propagate(v, s, c)));
#[rustfmt::skip]
propagate!(rm_solar_boland_propagate, 5, 3, (), ["ghi", "zenith", "dni_extra", "a", "b"], ["ghi", "zenith", "dni_extra", "a", "b"], |v, s, c| comps(solar::decomposition::boland_propagate(v, s, c)));
#[rustfmt::skip]
propagate!(rm_solar_orgill_hollands_diffuse_fraction_propagate, 1, 1, (), ["clearness_index"], ["clearness_index"], |v, s, c| one(solar::decomposition::orgill_hollands_diffuse_fraction_propagate(v, s, c)));
#[rustfmt::skip]
propagate!(rm_solar_orgill_hollands_propagate, 3, 3, (), ["ghi", "zenith", "dni_extra"], ["ghi", "zenith", "dni_extra"], |v, s, c| comps(solar::decomposition::orgill_hollands_propagate(v, s, c)));
#[rustfmt::skip]
propagate!(rm_solar_closure_dni_propagate, 3, 1, (), ["ghi", "dhi", "zenith"], ["ghi", "dhi", "zenith"], |v, s, c| one(solar::decomposition::closure_dni_propagate(v, s, c)));
#[rustfmt::skip]
propagate!(rm_solar_closure_ghi_propagate, 3, 1, (), ["dni", "dhi", "zenith"], ["dni", "dhi", "zenith"], |v, s, c| one(solar::decomposition::closure_ghi_propagate(v, s, c)));
#[rustfmt::skip]
propagate!(rm_solar_closure_dhi_propagate, 3, 1, (), ["ghi", "dni", "zenith"], ["ghi", "dni", "zenith"], |v, s, c| one(solar::decomposition::closure_dhi_propagate(v, s, c)));
#[rustfmt::skip]
propagate!(rm_solar_clearsky_index_propagate, 3, 1, (), ["ghi", "clearsky_ghi", "max_index"], ["ghi", "clearsky_ghi", "max_index"], |v, s, c| one(solar::decomposition::clearsky_index_propagate(v, s, c)));
#[rustfmt::skip]
propagate!(rm_solar_tracker_ideal_rotation_propagate, 4, 1, (), ["solar_zenith", "solar_azimuth", "axis_tilt", "axis_azimuth"], ["solar_zenith", "solar_azimuth", "axis_tilt", "axis_azimuth"], |v, s, c| one(solar::geometry::tracker_ideal_rotation_propagate(v, s, c)));
#[rustfmt::skip]
propagate!(rm_solar_profile_angle_propagate, 3, 1, (), ["solar_zenith", "solar_azimuth", "surface_azimuth"], ["solar_zenith", "solar_azimuth", "surface_azimuth"], |v, s, c| one(solar::geometry::profile_angle_propagate(v, s, c)));
#[rustfmt::skip]
propagate!(rm_solar_masking_angle_propagate, 3, 1, (), ["surface_tilt", "gcr", "slant_height"], ["surface_tilt", "gcr", "slant_height"], |v, s, c| one(solar::geometry::masking_angle_propagate(v, s, c)));
#[rustfmt::skip]
propagate!(rm_solar_row_shaded_fraction_propagate, 3, 1, (), ["profile_angle", "surface_tilt", "gcr"], ["profile_angle", "surface_tilt", "gcr"], |v, s, c| one(solar::geometry::row_shaded_fraction_propagate(v, s, c)));
#[rustfmt::skip]
propagate!(rm_solar_masked_sky_view_factor_propagate, 2, 1, (), ["surface_tilt", "masking_angle"], ["surface_tilt", "masking_angle"], |v, s, c| one(solar::geometry::masked_sky_view_factor_propagate(v, s, c)));
#[rustfmt::skip]
propagate!(rm_solar_schlick_iam_propagate, 1, 1, (), ["aoi"], ["aoi"], |v, s, c| one(solar::iam::schlick_iam_propagate(v, s, c)));
#[rustfmt::skip]
propagate!(rm_solar_hour_angle_propagate, 3, 1, (), ["hours_ut", "longitude", "equation_of_time"], ["hours_ut", "longitude", "equation_of_time"], |v, s, c| one(solar::position::hour_angle_propagate(v, s, c)));
#[rustfmt::skip]
propagate!(rm_solar_sunset_hour_angle_propagate, 2, 1, (), ["latitude", "declination"], ["latitude", "declination"], |v, s, c| one(solar::position::sunset_hour_angle_propagate(v, s, c)));
#[rustfmt::skip]
propagate!(rm_solar_daily_extraterrestrial_horizontal_propagate, 3, 1, (), ["latitude", "declination", "dni_extra"], ["latitude", "declination", "dni_extra"], |v, s, c| one(solar::position::daily_extraterrestrial_horizontal_propagate(v, s, c)));
#[rustfmt::skip]
propagate!(rm_solar_reindl_sky_diffuse_propagate, 8, 1, (), ["surface_tilt", "surface_azimuth", "solar_zenith", "solar_azimuth", "dni", "ghi", "dhi", "dni_extra"], ["surface_tilt", "surface_azimuth", "solar_zenith", "solar_azimuth", "dni", "ghi", "dhi", "dni_extra"], |v, s, c| one(solar::transposition::reindl_sky_diffuse_propagate(v, s, c)));
#[rustfmt::skip]
propagate!(rm_solar_perez_sky_diffuse_propagate, 8, 1, (), ["surface_tilt", "surface_azimuth", "solar_zenith", "solar_azimuth", "dni", "dhi", "dni_extra", "airmass_absolute"], ["surface_tilt", "surface_azimuth", "solar_zenith", "solar_azimuth", "dni", "dhi", "dni_extra", "airmass_absolute"], |v, s, c| one(solar::transposition::perez_sky_diffuse_propagate(v, s, c)));
#[rustfmt::skip]
propagate!(rm_solar_klucher_sky_diffuse_propagate, 6, 1, (), ["surface_tilt", "surface_azimuth", "solar_zenith", "solar_azimuth", "ghi", "dhi"], ["surface_tilt", "surface_azimuth", "solar_zenith", "solar_azimuth", "ghi", "dhi"], |v, s, c| one(solar::transposition::klucher_sky_diffuse_propagate(v, s, c)));
#[rustfmt::skip]
propagate!(rm_solar_king_sky_diffuse_propagate, 4, 1, (), ["surface_tilt", "solar_zenith", "ghi", "dhi"], ["surface_tilt", "solar_zenith", "ghi", "dhi"], |v, s, c| one(solar::transposition::king_sky_diffuse_propagate(v, s, c)));
#[rustfmt::skip]
propagate!(rm_solar_unix_to_julian_day_propagate, 1, 1, (), ["seconds"], ["seconds"], |v, s, c| one(solar::time::unix_to_julian_day_propagate(v, s, c)));
#[rustfmt::skip]
propagate!(rm_solar_spa_geocentric_propagate, 2, 11, (), ["jd", "delta_t"], ["jd", "delta_t"], |v, s, c| solar::spa_geocentric::spa_geocentric_propagate(v, s, c).map(|r| [r.heliocentric_longitude, r.heliocentric_latitude, r.radius_vector, r.nutation_longitude, r.nutation_obliquity, r.true_obliquity, r.apparent_longitude, r.apparent_sidereal_time, r.right_ascension, r.declination, r.equation_of_time]));
#[rustfmt::skip]
propagate!(rm_solar_solar_position_propagate, 8, 7, (), ["jd", "delta_t", "latitude", "longitude", "elevation", "pressure", "temperature", "atmospheric_refraction"], ["jd", "delta_t", "site"], |v, s, c| solar::position::solar_position_propagate(v, s, c).map(|r| [r.hour_angle, r.right_ascension, r.declination, r.elevation_uncorrected, r.elevation, r.zenith, r.azimuth]));
#[rustfmt::skip]
propagate!(rm_solar_spa_topocentric_propagate, 17, 7, (), ["heliocentric_longitude", "heliocentric_latitude", "radius_vector", "nutation_longitude", "nutation_obliquity", "true_obliquity", "apparent_longitude", "apparent_sidereal_time", "right_ascension", "declination", "equation_of_time", "latitude", "longitude", "elevation", "pressure", "temperature", "atmospheric_refraction"], ["geocentric", "site"], |v, s, c| topocentric17(v, s, c));
#[rustfmt::skip]
propagate!(rm_solar_sun_rise_transit_set_propagate, 8, 3, (), ["jd_0h_ut", "delta_t", "latitude", "longitude", "elevation", "pressure", "temperature", "atmospheric_refraction"], ["jd_0h_ut", "delta_t", "site"], |v, s, c| solar::position::sun_rise_transit_set_propagate(v, s, c).map(|r| [r.transit, r.sunrise, r.sunset]));
#[rustfmt::skip]
propagate!(rm_solar_analytic_sun_position_propagate, 3, 2, (), ["latitude", "declination", "hour_angle"], ["latitude", "declination", "hour_angle"], |v, s, c| solar::position::analytic_sun_position_propagate(v, s, c).map(|r| [r.zenith, r.azimuth]));
#[rustfmt::skip]
propagate!(rm_solar_tracker_rotation_propagate, 6, 1, (backtrack: i32), ["solar_zenith", "solar_azimuth", "axis_tilt", "axis_azimuth", "max_angle", "gcr"], ["solar_zenith", "solar_azimuth", "axis_tilt", "axis_azimuth", "max_angle", "gcr", "backtrack"], |v, s, c, b| one(solar::geometry::tracker_rotation_propagate(v, s, c, b != 0)));
#[rustfmt::skip]
propagate!(rm_solar_tracker_surface_propagate, 3, 2, (), ["rotation", "axis_tilt", "axis_azimuth"], ["rotation", "axis_tilt", "axis_azimuth"], |v, s, c| solar::geometry::tracker_surface_propagate(v, s, c).map(|r| [r.surface_tilt, r.surface_azimuth]));

/// Positions, in the 17 plain inputs, of the 10 inputs of `spa_topocentric_propagate`: right
/// ascension, declination, radius vector, apparent sidereal time and the six site fields.
const TOPO_AT: [usize; 10] = [8, 9, 2, 7, 11, 12, 13, 14, 15, 16];

/// `spa_topocentric` on the 17 plain inputs (the geocentric structure, then the site). The
/// other geocentric fields have gradient 0.
fn topocentric17(
    v: &[f64; 17],
    s: &[f64; 17],
    c: Option<&[[f64; 17]; 17]>,
) -> Result<[OutputP<f64, 17>; 7], UncertainError> {
    let pick = |a: &[f64; 17]| TOPO_AT.map(|i| a.get(i).copied().unwrap_or(0.0));
    let corr = c.map(|m| {
        TOPO_AT
            .map(|i| TOPO_AT.map(|j| m.get(i).and_then(|row| row.get(j)).copied().unwrap_or(0.0)))
    });
    let r = solar::spa_topocentric::spa_topocentric_propagate(&pick(v), &pick(s), corr.as_ref())?;
    let wide = |o: OutputP<f64, 10>| match o {
        OutputP::Available(p) => {
            let mut gradient = [0.0; 17];
            for (k, g) in p.gradient.iter().enumerate() {
                if let Some(slot) = TOPO_AT.get(k).and_then(|at| gradient.get_mut(*at)) {
                    *slot = *g;
                }
            }
            OutputP::Available(solar::uncertain::Propagated {
                value: p.value,
                std_dev: p.std_dev,
                gradient,
                warning: p.warning,
            })
        }
        OutputP::Unavailable { reason } => OutputP::Unavailable { reason },
    };
    Ok([
        wide(r.hour_angle),
        wide(r.right_ascension),
        wide(r.declination),
        wide(r.elevation_uncorrected),
        wide(r.elevation),
        wide(r.zenith),
        wide(r.azimuth),
    ])
}
#[rustfmt::skip]
propagate!(rm_solar_airmass_kasten1966_propagate, 1, 1, (), ["zenith"], ["zenith"], |v, s, c| one(solar::decomposition::airmass_kasten1966_propagate(v, s, c)));
#[rustfmt::skip]
propagate!(rm_solar_perez_components_propagate, 8, 3, (), ["surface_tilt", "surface_azimuth", "solar_zenith", "solar_azimuth", "dni", "dhi", "dni_extra", "airmass_absolute"], ["surface_tilt", "surface_azimuth", "solar_zenith", "solar_azimuth", "dni", "dhi", "dni_extra", "airmass_absolute"], |v, s, c| solar::transposition::perez_components_propagate(v, s, c).map(|r| [r.isotropic, r.circumsolar, r.horizon]));
