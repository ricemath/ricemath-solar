#[cfg(test)]
mod tests {
    use super::*;
    use core::{ffi::CStr, mem::{offset_of, size_of}, ptr};

    fn site() -> RmSolarSite {
        RmSolarSite { latitude: 39.742_476, longitude: -105.1786, elevation: 1830.14,
            pressure: 820.0, temperature: 11.0, atmospheric_refraction: 0.5667 }
    }

    #[test]
    fn time_and_spa_match_core_bits() {
        let mut jd = 0.0;
        let day = 17.0 + 70_230.0 / 86_400.0;
        // SAFETY: every pointer below refers to a live, aligned local of the required type.
        unsafe {
            assert_eq!(rm_solar_julian_day(2000, 1, 1.5, &raw mut jd), 0);
            assert_eq!(jd.to_bits(), 2_451_545.0_f64.to_bits());
            assert_eq!(rm_solar_unix_to_julian_day(0.0, &raw mut jd), 0);
            assert_eq!(jd.to_bits(), 2_440_587.5_f64.to_bits());
            assert_eq!(rm_solar_julian_day(2003, 10, day, &raw mut jd), 0);
        }
        assert_eq!(jd.to_bits(), ricemath_solar::julian_day(2003, 10, day).unwrap().to_bits());
        let s = site();
        let mut g = RmSolarGeocentric::default();
        let mut t = RmSolarTopocentric::default();
        let mut p = t;
        // SAFETY: all arguments point to initialized locals, with distinct writable outputs.
        unsafe {
            assert_eq!(rm_solar_spa_geocentric(jd, 67.0, &raw mut g), 0);
            assert_eq!(rm_solar_spa_topocentric(&raw const g, &raw const s, &raw mut t), 0);
            assert_eq!(rm_solar_solar_position(jd, 67.0, &raw const s, &raw mut p), 0);
        }
        let core_g = ricemath_solar::spa_geocentric(jd, 67.0).unwrap();
        assert_eq!(g.bits(), RmSolarGeocentric::from(core_g).bits());
        assert_eq!(t.bits(), RmSolarTopocentric::from(ricemath_solar::spa_topocentric(&core_g, &s.into()).unwrap()).bits());
        assert_eq!(p.bits(), RmSolarTopocentric::from(ricemath_solar::solar_position(jd, 67.0, &s.into()).unwrap()).bits());
        assert_eq!(RmSolarSite::from(Site::from(s)), s);
        let c = RmSolarComponents { ghi: 1.0, dni: 2.0, dhi: 3.0 };
        assert_eq!(RmSolarComponents::from(Components::from(c)), c);
    }

    #[test]
    fn errors_preserve_outputs_and_identify_arguments() {
        let mut jd = 42.0;
        for (y, m, d, code) in [(-2001, 1, 1.0, 257), (2000, 0, 1.0, 513), (2000, 1, f64::NAN, 769)] {
            // SAFETY: output is a live writable f64.
            assert_eq!(unsafe { rm_solar_julian_day(y, m, d, &raw mut jd) }, code);
            assert_eq!(jd.to_bits(), 42.0_f64.to_bits());
        }
        let mut s = site();
        let marker = RmSolarTopocentric { zenith: 42.0, ..RmSolarTopocentric::default() };
        let mut out = marker;
        for (jd, latitude, refraction, code) in [(f64::NAN, s.latitude, s.atmospheric_refraction, 257), (2_451_545.0, f64::NAN, s.atmospheric_refraction, 769), (2_451_545.0, s.latitude, f64::NAN, 769)] {
            s.latitude = latitude;
            s.atmospheric_refraction = refraction;
            // SAFETY: input and output are live locals of the correct types.
            assert_eq!(unsafe { rm_solar_solar_position(jd, 67.0, &raw const s, &raw mut out) }, code);
            assert_eq!(out, marker);
        }
        let mut g = RmSolarGeocentric::from(ricemath_solar::spa_geocentric(2_451_545.0, 67.0).unwrap());
        s = site();
        for code in [257, 513] {
            g.right_ascension = if code == 257 { f64::NAN } else { 0.0 };
            s.pressure = if code == 513 { f64::NAN } else { 820.0 };
            // SAFETY: input and output are live locals of the correct types.
            assert_eq!(unsafe { rm_solar_spa_topocentric(&raw const g, &raw const s, &raw mut out) }, code);
            assert_eq!(out, marker);
        }
        // SAFETY: null pointers are explicitly supported and other pointers refer to live locals.
        unsafe {
            assert_eq!(rm_solar_solar_position(0.0, 0.0, ptr::null(), &raw mut out), 771);
            assert_eq!(rm_solar_solar_position(0.0, 0.0, &raw const s, ptr::null_mut()), 1027);
            assert_eq!(rm_solar_spa_topocentric(ptr::null(), &raw const s, &raw mut out), 259);
            assert_eq!(rm_solar_spa_topocentric(ptr::null(), ptr::null(), ptr::null_mut()), 259);
        }
        assert_eq!(out, marker);
        assert_eq!(error_code(&Error::NoValue { reason: "test" }, &[]), 2);
        assert_eq!(error_code(&Error::InvalidInput { name: "other", reason: "test" }, &["jd"]), 1);
    }

    #[test]
    fn status_names_version_and_layouts() {
        assert_eq!(rm_solar_error_kind(1027), 3);
        for (code, text) in [(0, "ok"), (1, "invalid_input"), (2, "no_value"), (3, "null_pointer"), (4, "panic"), (5, "unknown_error"), (99, "unknown")] {
            // SAFETY: each returned name is a static NUL-terminated string.
            assert_eq!(unsafe { CStr::from_ptr(rm_solar_error_kind_name(code)) }.to_str().unwrap(), text);
        }
        // SAFETY: the version is a static NUL-terminated string.
        assert_eq!(unsafe { CStr::from_ptr(rm_solar_version()) }.to_str().unwrap(), ricemath_solar::VERSION);
        assert_eq!((size_of::<RmSolarSite>(), offset_of!(RmSolarSite, atmospheric_refraction)), (48, 40));
        assert_eq!((size_of::<RmSolarGeocentric>(), offset_of!(RmSolarGeocentric, right_ascension), offset_of!(RmSolarGeocentric, declination), offset_of!(RmSolarGeocentric, equation_of_time)), (88, 64, 72, 80));
        assert_eq!((size_of::<RmSolarTopocentric>(), offset_of!(RmSolarTopocentric, zenith), offset_of!(RmSolarTopocentric, azimuth)), (56, 40, 48));
        assert_eq!((size_of::<RmSolarComponents<f64>>(), offset_of!(RmSolarComponents<f64>, dhi)), (24, 16));
        assert_eq!((size_of::<RmSolarComponents<f32>>(), offset_of!(RmSolarComponents<f32>, dhi)), (12, 8));
    }
}
