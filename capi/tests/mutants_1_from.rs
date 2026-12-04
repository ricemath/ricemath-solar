//! Kill the `From<(T, T)>` mutants of the output structs: a C caller must see the core values.
#[cfg(test)]
mod tests {
    use ricemath_solar::{self as solar};
    use ricemath_solar_capi::{self as c, RmSolarErrorDetail as Detail};

    fn empty_detail() -> Detail {
        Detail {
            code: -1,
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

    #[test]
    fn tracker_surface_f64_returns_core_pair() {
        let (tilt, azimuth) = solar::geometry::tracker_surface(20.0_f64, 10.0, 170.0).unwrap();
        assert!(tilt != 0.0 && azimuth != 0.0);
        let mut out = c::RmSolarSurfaceOrientation::default();
        let mut d = empty_detail();
        // SAFETY: out and d are valid, aligned, writable and do not overlap.
        let code =
            unsafe { c::rm_solar_tracker_surface(20.0, 10.0, 170.0, &raw mut out, &raw mut d) };
        assert_eq!(code, 0);
        assert_eq!(out.surface_tilt, tilt);
        assert_eq!(out.surface_azimuth, azimuth);
    }

    #[test]
    fn tracker_surface_f32_returns_core_pair() {
        let (tilt, azimuth) = solar::geometry::tracker_surface(20.0_f32, 10.0, 170.0).unwrap();
        assert!(tilt != 0.0 && azimuth != 0.0);
        let mut out = c::RmSolarSurfaceOrientationF32::default();
        let mut d = empty_detail();
        // SAFETY: out and d are valid, aligned, writable and do not overlap.
        let code =
            unsafe { c::rm_solar_tracker_surface_f32(20.0, 10.0, 170.0, &raw mut out, &raw mut d) };
        assert_eq!(code, 0);
        assert_eq!(out.surface_tilt, tilt);
        assert_eq!(out.surface_azimuth, azimuth);
    }

    #[test]
    fn analytic_position_f64_returns_core_pair() {
        let (zenith, azimuth) =
            solar::position::analytic_sun_position(40.0_f64, 10.0, 30.0).unwrap();
        assert!(zenith != 0.0 && azimuth != 0.0);
        let mut out = c::RmSolarAnalyticPosition::default();
        let mut d = empty_detail();
        // SAFETY: out and d are valid, aligned, writable and do not overlap.
        let code = unsafe {
            c::rm_solar_analytic_sun_position(40.0, 10.0, 30.0, &raw mut out, &raw mut d)
        };
        assert_eq!(code, 0);
        assert_eq!(out.zenith, zenith);
        assert_eq!(out.azimuth, azimuth);
    }

    #[test]
    fn analytic_position_f32_returns_core_pair() {
        let (zenith, azimuth) =
            solar::position::analytic_sun_position(40.0_f32, 10.0, 30.0).unwrap();
        assert!(zenith != 0.0 && azimuth != 0.0);
        let mut out = c::RmSolarAnalyticPositionF32::default();
        let mut d = empty_detail();
        // SAFETY: out and d are valid, aligned, writable and do not overlap.
        let code = unsafe {
            c::rm_solar_analytic_sun_position_f32(40.0, 10.0, 30.0, &raw mut out, &raw mut d)
        };
        assert_eq!(code, 0);
        assert_eq!(out.zenith, zenith);
        assert_eq!(out.azimuth, azimuth);
    }
}
