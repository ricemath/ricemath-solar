//! Measured calls: the `_propagate` exports of the C layer behind one numbered export.
//!
//! The argument list holds the real inputs, then their standard deviations, then (when bit 0 of
//! the flags is set) the row-major correlation matrix, then the non-real arguments. The result
//! list holds, for each output, the value, the standard deviation, the note and one gradient
//! value per input. See `docs/wasm.md`.
use super::{FUNCTION_NAMES, RM_SOLAR_WASM_BAD_CALL, ZERO_DETAIL, with_state};
use ricemath_solar_capi::RmSolarErrorDetail;

/// One function with a measured form.
struct Entry {
    name: &'static str,
    inputs: usize,
    outputs: usize,
    run: fn(&[f64], bool, &mut Buffers, &mut RmSolarErrorDetail) -> i32,
}

/// The output buffers of one call.
struct Buffers {
    value: Vec<f64>,
    std_dev: Vec<f64>,
    note: Vec<i32>,
    gradient: Vec<f64>,
}

macro_rules! entry {
    ($name:literal, $n:literal, $m:literal, $f:ident $(, $extra:ident)?) => {
        Entry {
            name: $name,
            inputs: $n,
            outputs: $m,
            run: |a, corr, b, detail| {
                let (v, rest) = a.split_at($n);
                let (s, rest) = rest.split_at($n);
                let (c, rest) = rest.split_at(if corr { $n * $n } else { 0 });
                let c = if corr { c.as_ptr() } else { core::ptr::null() };
                $(let $extra = i32::from(rest.first().copied().unwrap_or(0.0) != 0.0);)?
                let _ = rest;
                // SAFETY: the lengths were checked by the caller; every pointer is valid for the
                // item counts that the export documents, and `detail` is a valid reference.
                unsafe {
                    ricemath_solar_capi::$f(
                        v.as_ptr(), s.as_ptr(), c, $($extra,)?
                        b.value.as_mut_ptr(), b.std_dev.as_mut_ptr(), b.note.as_mut_ptr(),
                        b.gradient.as_mut_ptr(), detail,
                    )
                }
            },
        }
    };
}

static TABLE: &[Entry] = &[
    entry!(
        "cos_angle_of_incidence",
        4,
        1,
        rm_solar_cos_angle_of_incidence_propagate
    ),
    entry!(
        "relative_air_mass",
        1,
        1,
        rm_solar_relative_air_mass_propagate
    ),
    entry!(
        "absolute_air_mass",
        2,
        1,
        rm_solar_absolute_air_mass_propagate
    ),
    entry!(
        "extraterrestrial_irradiance",
        2,
        1,
        rm_solar_extraterrestrial_irradiance_propagate
    ),
    entry!("haurwitz_ghi", 1, 1, rm_solar_haurwitz_ghi_propagate),
    entry!("ineichen_perez", 5, 3, rm_solar_ineichen_perez_propagate),
    entry!("clearness_index", 3, 1, rm_solar_clearness_index_propagate),
    entry!(
        "erbs_diffuse_fraction",
        1,
        1,
        rm_solar_erbs_diffuse_fraction_propagate
    ),
    entry!("erbs", 3, 3, rm_solar_erbs_propagate),
    entry!(
        "isotropic_sky_diffuse",
        2,
        1,
        rm_solar_isotropic_sky_diffuse_propagate
    ),
    entry!("ground_diffuse", 3, 1, rm_solar_ground_diffuse_propagate),
    entry!("beam_component", 5, 1, rm_solar_beam_component_propagate),
    entry!(
        "hay_davies_sky_diffuse",
        7,
        1,
        rm_solar_hay_davies_sky_diffuse_propagate
    ),
    entry!("ashrae_iam", 2, 1, rm_solar_ashrae_iam_propagate),
    entry!("martin_ruiz_iam", 2, 1, rm_solar_martin_ruiz_iam_propagate),
    entry!("physical_iam", 4, 1, rm_solar_physical_iam_propagate),
    entry!(
        "sandia_module_temperature",
        5,
        1,
        rm_solar_sandia_module_temperature_propagate
    ),
    entry!(
        "sandia_cell_temperature",
        6,
        1,
        rm_solar_sandia_cell_temperature_propagate
    ),
    entry!(
        "faiman_temperature",
        5,
        1,
        rm_solar_faiman_temperature_propagate
    ),
    entry!(
        "pvsyst_temperature",
        7,
        1,
        rm_solar_pvsyst_temperature_propagate
    ),
    entry!("delta_t", 1, 1, rm_solar_delta_t_propagate),
    entry!(
        "ross_temperature",
        3,
        1,
        rm_solar_ross_temperature_propagate
    ),
    entry!(
        "noct_simple_temperature",
        5,
        1,
        rm_solar_noct_simple_temperature_propagate
    ),
    entry!(
        "generic_linear_temperature",
        7,
        1,
        rm_solar_generic_linear_temperature_propagate
    ),
    entry!(
        "boland_diffuse_fraction",
        3,
        1,
        rm_solar_boland_diffuse_fraction_propagate
    ),
    entry!("boland", 5, 3, rm_solar_boland_propagate),
    entry!(
        "orgill_hollands_diffuse_fraction",
        1,
        1,
        rm_solar_orgill_hollands_diffuse_fraction_propagate
    ),
    entry!("orgill_hollands", 3, 3, rm_solar_orgill_hollands_propagate),
    entry!("closure_dni", 3, 1, rm_solar_closure_dni_propagate),
    entry!("closure_ghi", 3, 1, rm_solar_closure_ghi_propagate),
    entry!("closure_dhi", 3, 1, rm_solar_closure_dhi_propagate),
    entry!("clearsky_index", 3, 1, rm_solar_clearsky_index_propagate),
    entry!(
        "tracker_ideal_rotation",
        4,
        1,
        rm_solar_tracker_ideal_rotation_propagate
    ),
    entry!("profile_angle", 3, 1, rm_solar_profile_angle_propagate),
    entry!("masking_angle", 3, 1, rm_solar_masking_angle_propagate),
    entry!(
        "row_shaded_fraction",
        3,
        1,
        rm_solar_row_shaded_fraction_propagate
    ),
    entry!(
        "masked_sky_view_factor",
        2,
        1,
        rm_solar_masked_sky_view_factor_propagate
    ),
    entry!("schlick_iam", 1, 1, rm_solar_schlick_iam_propagate),
    entry!("hour_angle", 3, 1, rm_solar_hour_angle_propagate),
    entry!(
        "sunset_hour_angle",
        2,
        1,
        rm_solar_sunset_hour_angle_propagate
    ),
    entry!(
        "daily_extraterrestrial_horizontal",
        3,
        1,
        rm_solar_daily_extraterrestrial_horizontal_propagate
    ),
    entry!(
        "reindl_sky_diffuse",
        8,
        1,
        rm_solar_reindl_sky_diffuse_propagate
    ),
    entry!(
        "klucher_sky_diffuse",
        6,
        1,
        rm_solar_klucher_sky_diffuse_propagate
    ),
    entry!(
        "king_sky_diffuse",
        4,
        1,
        rm_solar_king_sky_diffuse_propagate
    ),
    entry!(
        "unix_to_julian_day",
        1,
        1,
        rm_solar_unix_to_julian_day_propagate
    ),
    entry!("spa_geocentric", 2, 11, rm_solar_spa_geocentric_propagate),
    entry!("solar_position", 8, 7, rm_solar_solar_position_propagate),
    entry!(
        "sun_rise_transit_set",
        8,
        3,
        rm_solar_sun_rise_transit_set_propagate
    ),
    entry!(
        "analytic_sun_position",
        3,
        2,
        rm_solar_analytic_sun_position_propagate
    ),
    entry!(
        "tracker_rotation",
        6,
        1,
        rm_solar_tracker_rotation_propagate,
        extra
    ),
    entry!("tracker_surface", 3, 2, rm_solar_tracker_surface_propagate),
];

fn find(function: u32) -> Option<&'static Entry> {
    let name = FUNCTION_NAMES
        .get(usize::try_from(function).ok()?)?
        .to_bytes();
    TABLE.iter().find(|e| e.name.as_bytes() == name)
}

fn measured(function: u32, flags: u32) -> i32 {
    with_state(|st| {
        let Some(e) = find(function) else {
            st.detail = ZERO_DETAIL;
            st.detail.code = RM_SOLAR_WASM_BAD_CALL;
            return RM_SOLAR_WASM_BAD_CALL;
        };
        let corr = flags & 1 != 0;
        let extras = usize::from(e.name == "tracker_rotation");
        let want = 2 * e.inputs + if corr { e.inputs * e.inputs } else { 0 } + extras;
        if st.args.len() != want {
            st.detail = ZERO_DETAIL;
            st.detail.code = RM_SOLAR_WASM_BAD_CALL;
            return RM_SOLAR_WASM_BAD_CALL;
        }
        let mut b = Buffers {
            value: vec![0.0; e.outputs],
            std_dev: vec![0.0; e.outputs],
            note: vec![0; e.outputs],
            gradient: vec![0.0; e.outputs * e.inputs],
        };
        let mut detail = ZERO_DETAIL;
        let code = (e.run)(&st.args, corr, &mut b, &mut detail);
        st.detail = detail;
        st.result.clear();
        if code == 0 {
            let rows = b
                .value
                .iter()
                .zip(&b.std_dev)
                .zip(&b.note)
                .zip(b.gradient.chunks(e.inputs));
            for (((value, std_dev), note), gradient) in rows {
                st.result.extend([*value, *std_dev, f64::from(*note)]);
                st.result.extend_from_slice(gradient);
            }
        }
        code
    })
    .unwrap_or(RM_SOLAR_WASM_BAD_CALL)
}

/// Call the measured form of the function `function` (flags: bit 0 is a correlation matrix in
/// the argument list). Gives the status. The core gives the result as `f64` only.
#[unsafe(no_mangle)]
pub extern "C" fn rm_solar_wasm_call_p(function: u32, flags: u32) -> i32 {
    measured(function, flags)
}
