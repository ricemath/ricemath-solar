//! The C export `rm_solar_panel_energy_day`: worked examples, same bits as Rust, bad inputs, nulls.
use core::ptr;
use ricemath_solar::Site;
use ricemath_solar::whole_task::{ClearSky, Panel, panel_energy_day};
use ricemath_solar_capi::{
    RM_SOLAR_NULL_POINTER, RmSolarClearSky, RmSolarErrorDetail, RmSolarPanel,
    RmSolarPanelEnergyDayRecord, RmSolarSite, rm_solar_error_kind, rm_solar_panel_energy_day,
};

const SITE: Site = Site {
    latitude: 48.0,
    longitude: 11.0,
    elevation: 500.0,
    pressure: 954.6,
    temperature: 12.0,
    atmospheric_refraction: 0.5667,
};
const fn panel(tilt: f64) -> Panel {
    Panel {
        tilt,
        azimuth: 180.0,
        area_m2: 10.0,
        efficiency: 0.2,
    }
}
const fn sky(linke_turbidity: f64) -> ClearSky {
    ClearSky {
        linke_turbidity,
        albedo: 0.2,
        solar_constant: 1361.0,
        delta_t: 69.2,
    }
}
// The worked values have 3 to 4 decimals: half of the last digit is also allowed.
fn close(got: f64, want: f64, rel: f64) {
    assert!(
        (got - want).abs() <= rel * want.abs() || (got - want).abs() <= 6e-4,
        "{got} {want}"
    );
}
fn detail() -> RmSolarErrorDetail {
    RmSolarErrorDetail {
        code: 0,
        set: 0,
        expected: 0,
        found: 0,
        index: 0,
        expected_value: 0.0,
        found_value: 0.0,
        field: [0; 32],
        reason: [0; 128],
    }
}
fn field(d: &RmSolarErrorDetail) -> String {
    d.field
        .iter()
        .take_while(|&&c| c != 0)
        .map(|&c| char::from(c.to_ne_bytes()[0]))
        .collect()
}
type Ptrs = (
    *const RmSolarSite,
    *const RmSolarPanel,
    *const RmSolarClearSky,
);
fn raw(
    m: u32,
    d: u32,
    (s, p, k): Ptrs,
    out: *mut RmSolarPanelEnergyDayRecord,
    det: *mut RmSolarErrorDetail,
) -> i32 {
    // SAFETY: the callers give null or pointers of live, aligned locals.
    unsafe { rm_solar_panel_energy_day(2026, m, d, 1.0, s, p, k, 1440, out, det) }
}
fn c_call(
    (m, d): (u32, u32),
    p: Panel,
    k: ClearSky,
    steps: u32,
    out: &mut RmSolarPanelEnergyDayRecord,
    det: &mut RmSolarErrorDetail,
) -> i32 {
    let (s, p, k) = (
        RmSolarSite::from(SITE),
        RmSolarPanel::from(p),
        RmSolarClearSky::from(k),
    );
    // SAFETY: the pointers come from live locals and are aligned.
    unsafe {
        rm_solar_panel_energy_day(
            2026,
            m,
            d,
            1.0,
            &raw const s,
            &raw const p,
            &raw const k,
            steps,
            out,
            det,
        )
    }
}

#[test]
fn worked_examples_and_same_bits_as_rust() {
    for ((m, d), tilt, turb, steps) in [
        ((6, 21), 30.0, 3.0, 1440),
        ((12, 21), 60.0, 2.5, 1440),
        ((6, 21), 30.0, 3.0, 288),
    ] {
        let mut out = RmSolarPanelEnergyDayRecord::default();
        let mut det = detail();
        assert_eq!(
            c_call((m, d), panel(tilt), sky(turb), steps, &mut out, &mut det),
            0
        );
        let r = panel_energy_day(2026, m, d, 1.0, &SITE, &panel(tilt), &sky(turb), steps).unwrap();
        assert_eq!(out.beam.to_bits(), r.beam.to_bits());
        assert_eq!(out.plane_energy.to_bits(), r.plane_energy.to_bits());
        assert_eq!(out.peak_hour.to_bits(), r.peak_hour.unwrap().to_bits());
        assert_eq!(out.output_kwh.to_bits(), r.output_kwh.to_bits());
        assert_eq!(out.has_peak_hour, 1);
    }
    let mut out = RmSolarPanelEnergyDayRecord::default();
    let mut det = detail();
    c_call((6, 21), panel(30.0), sky(3.0), 1440, &mut out, &mut det);
    close(out.beam, 7_152.971, 1e-6);
    close(out.plane_energy, 8_262.164, 1e-6);
    close(out.horizontal_energy, 8_429.909, 1e-6);
    close(out.output_kwh, 16.524_33, 1e-6);
    c_call((12, 21), panel(60.0), sky(2.5), 1440, &mut out, &mut det);
    close(out.plane_energy, 4_691.478, 1e-6);
    close(out.peak_irradiance, 863.815_7, 1e-6);
}

#[test]
fn absent_peak_hour_is_nan_with_flag_0() {
    let mut out = RmSolarPanelEnergyDayRecord::default();
    let mut det = detail();
    let (s, p, k) = (
        RmSolarSite::from(Site {
            latitude: 85.0,
            ..SITE
        }),
        RmSolarPanel::from(panel(30.0)),
        RmSolarClearSky::from(sky(3.0)),
    );
    let code = raw(
        12,
        21,
        (&raw const s, &raw const p, &raw const k),
        &raw mut out,
        &raw mut det,
    );
    assert_eq!(code, 0);
    assert_eq!(out.has_peak_hour, 0);
    assert!(out.peak_hour.is_nan());
    assert!(out.plane_energy.abs() < f64::MIN_POSITIVE);
}

#[test]
fn bad_input_gives_the_argument_name_and_position() {
    let mut out = RmSolarPanelEnergyDayRecord::default();
    let mut det = detail();
    let code = c_call((6, 21), panel(30.0), sky(3.0), 10, &mut out, &mut det);
    assert_eq!(rm_solar_error_kind(code), 1);
    assert_eq!(code, 256 * 8 + 1);
    assert_eq!(field(&det), "steps");
    assert_eq!(det.code, code);
    let code = c_call(
        (6, 21),
        Panel {
            area_m2: f64::NAN,
            ..panel(30.0)
        },
        sky(3.0),
        1440,
        &mut out,
        &mut det,
    );
    assert_eq!(code, 256 * 6 + 1);
    assert_eq!(field(&det), "area_m2");
    let code = c_call(
        (6, 21),
        panel(30.0),
        sky(f64::INFINITY),
        1440,
        &mut out,
        &mut det,
    );
    assert_eq!(code, 256 * 7 + 1);
    let code = c_call((2, 30), panel(30.0), sky(3.0), 1440, &mut out, &mut det);
    assert_eq!(code, 256 * 3 + 1);
    assert_eq!(field(&det), "day");
}

#[test]
fn null_pointer_gives_kind_3() {
    let (s, p, k) = (
        RmSolarSite::from(SITE),
        RmSolarPanel::from(panel(30.0)),
        RmSolarClearSky::from(sky(3.0)),
    );
    let mut out = RmSolarPanelEnergyDayRecord::default();
    let mut det = detail();
    let (ps, pp, pk) = (&raw const s, &raw const p, &raw const k);
    let (po, pd) = (&raw mut out, &raw mut det);
    assert_eq!(
        raw(6, 21, (ptr::null(), pp, pk), po, pd),
        256 * 5 + RM_SOLAR_NULL_POINTER
    );
    assert_eq!(field(&det), "site");
    assert_eq!(
        raw(6, 21, (ps, ptr::null(), pk), po, ptr::null_mut()),
        256 * 6 + RM_SOLAR_NULL_POINTER
    );
    assert_eq!(
        raw(6, 21, (ps, pp, ptr::null()), po, pd),
        256 * 7 + RM_SOLAR_NULL_POINTER
    );
    assert_eq!(
        raw(6, 21, (ps, pp, pk), ptr::null_mut(), pd),
        256 * 9 + RM_SOLAR_NULL_POINTER
    );
    assert_eq!(field(&det), "out");
}
