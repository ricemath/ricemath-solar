//! The `_u` and `_f32_u` exports of the optional C header: reference replay, notes, atomic errors,
//! header coverage and four threads. Each test states its Given, When and Then.
#[cfg(test)]
mod tests {
    use core::ptr;
    use ricemath_solar_capi::measured::{AnglesOut, CompOut, MOut, Meas, SurfOut};
    use ricemath_solar_capi::{self as c, RmSolarErrorDetail as Detail};

    const DATA: &str = include_str!("../../tests/data/uncertain_reference.tsv");
    const HEADER: &str = include_str!("../include/ricemath_solar_uncertain.h");

    type Row = (i32, Vec<(f64, f64, i32)>);
    type RefRow<'a> = (&'a Entry, usize, Vec<f64>, Vec<f64>, f64, String);

    /// Flat view of a measured output structure: (`value`, `std_dev`, `note`) per field.
    trait Flat {
        fn flat(&self) -> Vec<(f64, f64, i32)>;
    }
    /// Flat view of a plain result.
    trait PlainFlat {
        fn flat(&self) -> Vec<f64>;
    }
    fn mo<T: Into<f64> + Copy>(o: &MOut<T>) -> (f64, f64, i32) {
        (o.value.into(), o.std_dev.into(), o.note)
    }
    impl<T: Into<f64> + Copy> Flat for MOut<T> {
        fn flat(&self) -> Vec<(f64, f64, i32)> {
            vec![mo(self)]
        }
    }
    impl<T: Into<f64> + Copy> Flat for CompOut<T> {
        fn flat(&self) -> Vec<(f64, f64, i32)> {
            vec![mo(&self.ghi), mo(&self.dni), mo(&self.dhi)]
        }
    }
    impl<T: Into<f64> + Copy> Flat for AnglesOut<T> {
        fn flat(&self) -> Vec<(f64, f64, i32)> {
            vec![mo(&self.zenith), mo(&self.azimuth)]
        }
    }
    impl<T: Into<f64> + Copy> Flat for SurfOut<T> {
        fn flat(&self) -> Vec<(f64, f64, i32)> {
            vec![mo(&self.surface_tilt), mo(&self.surface_azimuth)]
        }
    }
    impl PlainFlat for f64 {
        fn flat(&self) -> Vec<f64> {
            vec![*self]
        }
    }
    impl PlainFlat for f32 {
        fn flat(&self) -> Vec<f64> {
            vec![f64::from(*self)]
        }
    }
    impl<T: Into<f64> + Copy> PlainFlat for c::RmSolarComponents<T> {
        fn flat(&self) -> Vec<f64> {
            vec![self.ghi.into(), self.dni.into(), self.dhi.into()]
        }
    }
    impl PlainFlat for c::RmSolarAnalyticPosition {
        fn flat(&self) -> Vec<f64> {
            vec![self.zenith, self.azimuth]
        }
    }
    impl PlainFlat for c::RmSolarAnalyticPositionF32 {
        fn flat(&self) -> Vec<f64> {
            vec![f64::from(self.zenith), f64::from(self.azimuth)]
        }
    }
    impl PlainFlat for c::RmSolarSurfaceOrientation {
        fn flat(&self) -> Vec<f64> {
            vec![self.surface_tilt, self.surface_azimuth]
        }
    }
    impl PlainFlat for c::RmSolarSurfaceOrientationF32 {
        fn flat(&self) -> Vec<f64> {
            vec![
                f64::from(self.surface_tilt),
                f64::from(self.surface_azimuth),
            ]
        }
    }

    /// Output kinds with their plain result types.
    trait Kind {
        type P64: PlainFlat;
        type P32: PlainFlat;
    }
    mod kinds {
        pub(super) struct MOut;
        pub(super) struct CompOut;
        pub(super) struct AnglesOut;
        pub(super) struct SurfOut;
    }
    impl Kind for kinds::MOut {
        type P64 = f64;
        type P32 = f32;
    }
    impl Kind for kinds::CompOut {
        type P64 = c::RmSolarComponents<f64>;
        type P32 = c::RmSolarComponents<f32>;
    }
    impl Kind for kinds::AnglesOut {
        type P64 = c::RmSolarAnalyticPosition;
        type P32 = c::RmSolarAnalyticPositionF32;
    }
    impl Kind for kinds::SurfOut {
        type P64 = c::RmSolarSurfaceOrientation;
        type P32 = c::RmSolarSurfaceOrientationF32;
    }

    struct Entry {
        name: &'static str,
        arity: usize,
        u64: fn(&[f64], &[f64], &mut Vec<u8>) -> Row,
        u32: fn(&[f64], &[f64], &mut Vec<u8>) -> Row,
        plain64: fn(&[f64]) -> (i32, Vec<f64>),
        plain32: fn(&[f64]) -> (i32, Vec<f64>),
        symbols: [&'static str; 2],
    }

    fn m64(v: &[f64], s: &[f64], i: usize) -> Meas<f64> {
        Meas {
            value: v[i],
            std_dev: s[i],
        }
    }
    #[expect(
        clippy::cast_possible_truncation,
        reason = "the f32 export takes f32 inputs"
    )]
    fn m32(v: &[f64], s: &[f64], i: usize) -> Meas<f32> {
        Meas {
            value: v[i] as f32,
            std_dev: s[i] as f32,
        }
    }

    /// Runs one measured export on an output buffer filled with 0xAB; reports the buffer as bytes.
    macro_rules! entry {
        ($name:literal, $kind:ident, $p:ident, $p32:ident, $u:ident, $f:ident, $($i:literal)+ $(; $x:literal)?) => {
            Entry {
                name: $name,
                arity: [$($i),+].len(),
                u64: |v, s, bytes| {
                    let mut out: MeasuredOf<f64, kinds::$kind> = fill();
                    let mut d = detail();
                    // SAFETY: `out` and `d` are writable; the inputs are passed by value.
                    let code = unsafe { c::$u($(m64(v, s, $i),)+ $($x,)? &raw mut out, &raw mut d) };
                    *bytes = as_bytes(&out);
                    (code, out.flat())
                },
                u32: |v, s, bytes| {
                    let mut out: MeasuredOf<f32, kinds::$kind> = fill();
                    let mut d = detail();
                    // SAFETY: as above.
                    let code = unsafe { c::$f($(m32(v, s, $i),)+ $($x,)? &raw mut out, &raw mut d) };
                    *bytes = as_bytes(&out);
                    (code, out.flat())
                },
                plain64: |v| {
                    // SAFETY: plain numbers have a valid all-zero pattern.
                    let mut o: <kinds::$kind as Kind>::P64 = unsafe { core::mem::zeroed() };
                    // SAFETY: `o` is writable; a null detail is allowed.
                    let code = unsafe { c::$p($(v[$i],)+ $($x,)? &raw mut o, ptr::null_mut()) };
                    (code, o.flat())
                },
                plain32: |v| {
                    // SAFETY: as above.
                    let mut o: <kinds::$kind as Kind>::P32 = unsafe { core::mem::zeroed() };
                    // SAFETY: as above.
                    #[expect(clippy::cast_possible_truncation, reason = "the f32 export takes f32")]
                    let code = unsafe { c::$p32($(v[$i] as f32,)+ $($x,)? &raw mut o, ptr::null_mut()) };
                    (code, o.flat())
                },
                symbols: [stringify!($u), stringify!($f)],
            }
        };
    }

    /// The measured output type of a kind and precision.
    type MeasuredOf<T, K> = <K as Measured<T>>::Out;
    trait Measured<T> {
        type Out: Flat;
    }
    macro_rules! measured_of {
        ($k:ident, $o:ident) => {
            impl Measured<f64> for kinds::$k {
                type Out = $o<f64>;
            }
            impl Measured<f32> for kinds::$k {
                type Out = $o<f32>;
            }
        };
    }
    measured_of!(MOut, MOut);
    measured_of!(CompOut, CompOut);
    measured_of!(AnglesOut, AnglesOut);
    measured_of!(SurfOut, SurfOut);

    fn fill<O>() -> O {
        // SAFETY: the output structures are plain numbers; every bit pattern is a valid value.
        let mut o: core::mem::MaybeUninit<O> = core::mem::MaybeUninit::uninit();
        // SAFETY: the pointer is valid for one `O`.
        unsafe { ptr::write_bytes(o.as_mut_ptr(), 0xAB, 1) };
        // SAFETY: every byte was written above and any bit pattern is a valid value.
        unsafe { o.assume_init() }
    }
    fn as_bytes<O>(o: &O) -> Vec<u8> {
        // SAFETY: `o` is a valid reference to a plain-number structure of this size.
        unsafe { core::slice::from_raw_parts(ptr::from_ref(o).cast::<u8>(), size_of::<O>()) }
            .to_vec()
    }

    fn detail() -> Detail {
        Detail {
            code: 73,
            set: 73,
            expected: 73,
            found: 73,
            index: 73,
            expected_value: 73.0,
            found_value: 73.0,
            field: [73; 32],
            reason: [73; 128],
        }
    }

    include!("measured/table.rs");

    fn entries() -> Vec<Entry> {
        let mut v = Vec::new();
        macro_rules! push {
            ($($a:tt)*) => { v.push(entry!($($a)*)); };
        }
        table!(push);
        v
    }

    fn cells(line: &str, from: usize) -> Vec<f64> {
        line.split('\t')
            .skip(from)
            .take(7)
            .filter(|c| *c != "-")
            .map(|c| c.parse().unwrap())
            .collect()
    }

    fn close(a: f64, b: f64, tol: f64) -> bool {
        (a - b).abs() <= tol * b.abs().max(1e-300) || a.to_bits() == b.to_bits()
    }

    /// The row (entry, output index) of a reference row name.
    fn target<'a>(es: &'a [Entry], row: &str) -> Option<(&'a Entry, usize)> {
        let (base, out) = row.split_once('.').unwrap_or((row, ""));
        let index = match (base, out) {
            ("tracker_surface" | "analytic_sun_position", "azimuth") | (_, "dni") => 1,
            ("tracker_surface" | "analytic_sun_position", "tilt" | "zenith") | (_, "" | "ghi") => 0,
            (_, "dhi") => 2,
            _ => return None,
        };
        es.iter().find(|e| e.name == base).map(|e| (e, index))
    }

    fn rows(es: &[Entry]) -> Vec<RefRow<'_>> {
        DATA.lines()
            .skip(1)
            .filter_map(|line| {
                let row = line.split('\t').next().unwrap();
                let (e, out) = target(es, row)?;
                let sd: f64 = line.rsplit('\t').next().unwrap().parse().unwrap();
                Some((e, out, cells(line, 2), cells(line, 9), sd, row.to_owned()))
            })
            .collect()
    }

    #[test]
    fn replay_measured_reference_rows_in_both_precisions() {
        // Given the reference rows, when each runs through _u and _f32_u, then the nominal bits
        // equal the plain result of the precision and the standard deviation agrees.
        let es = entries();
        let mut count = 0;
        for (e, out, v, u, sd, row) in rows(&es) {
            assert_eq!(v.len(), e.arity, "{row}");
            let (code, r) = (e.u64)(&v, &u, &mut Vec::new());
            assert_eq!(code, 0, "{row}");
            let (pc, plain) = (e.plain64)(&v);
            assert_eq!(pc, 0, "{row}");
            assert_eq!(r[out].0.to_bits(), plain[out].to_bits(), "{row} value bits");
            assert!(
                close(r[out].1, sd, 1e-9),
                "{row} std_dev {} vs {sd}",
                r[out].1
            );
            let (code32, r32) = (e.u32)(&v, &u, &mut Vec::new());
            assert_eq!(code32, 0, "{row} f32");
            let (_, plain32) = (e.plain32)(&v);
            assert_eq!(
                r32[out].0.to_bits(),
                plain32[out].to_bits(),
                "{row} f32 value bits"
            );
            let tol = 5e-3 * sd.abs() + 1e-4 * r[out].0.abs().max(1.0);
            assert!(
                (r32[out].1 - sd).abs() <= tol,
                "{row} f32 std_dev {} vs {sd}",
                r32[out].1
            );
            count += 1;
        }
        assert!(count > 80, "{count}");
    }

    #[test]
    fn exact_inputs_have_zero_standard_deviation() {
        // Given exact inputs, when the measured call runs, then every available std_dev is 0.
        let es = entries();
        for (e, _, v, _, _, row) in rows(&es) {
            let zero = vec![0.0; v.len()];
            let (code, r) = (e.u64)(&v, &zero, &mut Vec::new());
            assert_eq!(code, 0, "{row}");
            for (val, sd, note) in r {
                assert!(note == 2 || (sd == 0.0 && val.is_finite()), "{row}");
            }
        }
    }

    #[test]
    fn near_limit_note_names_the_affected_input() {
        // Given an input within 2 standard deviations of its limit, when the call runs, then the
        // status is 0 and note is near_limit with that input's position.
        let es = entries();
        let e = es
            .iter()
            .find(|e| e.name == "sandia_module_temperature")
            .unwrap();
        let (code, r) = (e.u64)(
            &[1.0, 25.0, 2.0, -3.56, -0.075],
            &[10.0, 0.0, 0.0, 0.0, 0.0],
            &mut Vec::new(),
        );
        assert_eq!(code, 0);
        assert_eq!(r[0].2, 1 + 256, "poa_global is input 0");
        let (code, r) = (e.u32)(
            &[1.0, 25.0, 2.0, -3.56, -0.075],
            &[10.0, 0.0, 0.0, 0.0, 0.0],
            &mut Vec::new(),
        );
        assert_eq!(code, 0);
        assert_eq!(r[0].2, 1 + 256);
    }

    #[test]
    fn errors_leave_the_output_unchanged() {
        // Given a bad std_dev, an out-of-range input and a null out, when the call runs against a
        // sentinel-filled output, then the status names the reason and the memory is unchanged.
        let es = entries();
        let sentinel = [0xAB_u8; 1];
        for (e, _, v, u, _, row) in rows(&es) {
            let mut bad = u.clone();
            bad[0] = -1.0;
            for run in [e.u64, e.u32] {
                let mut bytes = Vec::new();
                let (code, _) = run(&v, &bad, &mut bytes);
                assert_eq!(code & 255, 1, "{row} invalid input");
                assert!(bytes.iter().all(|b| *b == sentinel[0]), "{row} changed");
            }
            let mut nan = u.clone();
            nan[0] = f64::NAN;
            let (code, _) = (e.u64)(&v, &nan, &mut Vec::new());
            assert_eq!(code & 255, 1, "{row} NaN std_dev");
        }
        // The reason of a bad std_dev names std_dev.
        let mut d = detail();
        let mut out: MOut<f64> = fill();
        let m = |value, std_dev| Meas { value, std_dev };
        // SAFETY: pointers are valid for one item each.
        let code = unsafe { c::rm_solar_haurwitz_ghi_u(m(40.0, -1.0), &raw mut out, &raw mut d) };
        assert_eq!(code & 255, 1);
        assert!(
            d.field
                .iter()
                .take(7)
                .map(|x| x.to_ne_bytes()[0])
                .eq(*b"std_dev")
        );
        // SAFETY: a null out is allowed and gives a null-pointer status.
        let code =
            unsafe { c::rm_solar_haurwitz_ghi_u(m(40.0, 1.0), ptr::null_mut(), ptr::null_mut()) };
        assert_eq!(code & 255, 3);
        // An out-of-range nominal input names the input and leaves the output unchanged.
        let before = as_bytes(&out);
        // SAFETY: as above.
        let code =
            unsafe { c::rm_solar_haurwitz_ghi_u(m(f64::NAN, 1.0), &raw mut out, ptr::null_mut()) };
        assert_eq!(code & 255, 1);
        assert_eq!(before, as_bytes(&out));
    }

    #[test]
    fn site_pointer_null_is_reported() {
        // Given a null site, when solar_position_u runs, then status is null_pointer for site.
        let m = Meas {
            value: 2_451_545.0,
            std_dev: 0.0,
        };
        let mut d = detail();
        // SAFETY: a null site is checked by the export; `d` is writable.
        let code =
            unsafe { c::rm_solar_solar_position_u(m, m, ptr::null(), ptr::null_mut(), &raw mut d) };
        assert_eq!(code, 3 + 256 * 3);
    }

    #[test]
    fn spa_topocentric_u_agrees_with_the_plain_result_and_reports_null_pointers() {
        // Given exact inputs, when spa_topocentric_u runs, then the zenith equals the plain zenith and
        // has std_dev 0; given a null geocentric or site pointer, then the status names that pointer.
        use ricemath_solar_capi::measured::spa::{GeocentricMeas, SiteMeas, TopocentricOut};
        let m = |v: f64| Meas {
            value: v,
            std_dev: 0.0,
        };
        let g = GeocentricMeas {
            heliocentric_longitude: m(0.0),
            heliocentric_latitude: m(0.0),
            radius_vector: m(0.996),
            nutation_longitude: m(0.0),
            nutation_obliquity: m(0.0),
            true_obliquity: m(0.0),
            apparent_longitude: m(0.0),
            apparent_sidereal_time: m(318.0),
            right_ascension: m(202.0),
            declination: m(-9.3),
            equation_of_time: m(0.0),
        };
        let site = SiteMeas {
            latitude: m(39.74),
            longitude: m(-105.18),
            elevation: m(1830.0),
            pressure: m(820.0),
            temperature: m(11.0),
            atmospheric_refraction: m(0.5667),
        };
        let plain = ricemath_solar::spa_topocentric(
            &ricemath_solar::Geocentric {
                radius_vector: 0.996,
                apparent_sidereal_time: 318.0,
                right_ascension: 202.0,
                declination: -9.3,
                ..ricemath_solar::Geocentric::default()
            },
            &ricemath_solar::Site {
                latitude: 39.74,
                longitude: -105.18,
                elevation: 1830.0,
                pressure: 820.0,
                temperature: 11.0,
                atmospheric_refraction: 0.5667,
            },
        )
        .unwrap();
        let mut out = core::mem::MaybeUninit::<TopocentricOut>::zeroed();
        let mut d = detail();
        // SAFETY: all pointers are valid for the call.
        let code = unsafe {
            c::measured::spa::rm_solar_spa_topocentric_u(
                &raw const g,
                &raw const site,
                out.as_mut_ptr(),
                &raw mut d,
            )
        };
        assert_eq!(code, 0);
        // SAFETY: the call succeeded and wrote `out`.
        let out = unsafe { out.assume_init() };
        assert_eq!(out.zenith.value.to_bits(), plain.zenith.to_bits());
        assert_eq!(out.zenith.std_dev, 0.0);
        // SAFETY: null pointers are checked by the export; `d` is writable.
        let code = unsafe {
            c::measured::spa::rm_solar_spa_topocentric_u(
                ptr::null(),
                &raw const site,
                ptr::null_mut(),
                &raw mut d,
            )
        };
        assert_eq!(code, 3 + 256 * 1);
        // SAFETY: as above.
        let code = unsafe {
            c::measured::spa::rm_solar_spa_topocentric_u(
                &raw const g,
                ptr::null(),
                ptr::null_mut(),
                &raw mut d,
            )
        };
        assert_eq!(code, 3 + 256 * 2);
    }

    #[test]
    fn header_declares_every_export_in_both_precisions() {
        // Given the optional header, when every export of the table is looked up, then both the
        // _u and the _f32_u declaration exist, and the three solar-position exports too.
        for e in entries() {
            for s in e.symbols {
                assert!(HEADER.contains(&format!("int32_t {s}(")), "{s}");
            }
        }
        for s in [
            "rm_solar_spa_topocentric_u",
            "rm_solar_spa_geocentric_u",
            "rm_solar_solar_position_u",
            "rm_solar_sun_rise_transit_set_u",
        ] {
            assert!(HEADER.contains(&format!("int32_t {s}(")), "{s}");
        }
    }

    #[test]
    fn measured_calls_agree_on_four_threads() {
        // Given four threads, when each replays every row, then every result equals the serial one.
        let es = std::sync::Arc::new(entries_static());
        let serial: Vec<Row> = es
            .iter()
            .map(|(e, v, u)| (e.u64)(v, u, &mut Vec::new()))
            .collect();
        let serial = std::sync::Arc::new(serial);
        let handles: Vec<_> = (0..4)
            .map(|_| {
                let (es, serial) = (es.clone(), serial.clone());
                std::thread::spawn(move || {
                    for _ in 0..20 {
                        for (i, (e, v, u)) in es.iter().enumerate() {
                            let (code, r) = (e.u64)(v, u, &mut Vec::new());
                            assert_eq!(code, serial[i].0);
                            for (a, b) in r.iter().zip(&serial[i].1) {
                                assert_eq!(a.0.to_bits(), b.0.to_bits());
                                assert_eq!(a.1.to_bits(), b.1.to_bits());
                                assert_eq!(a.2, b.2);
                            }
                        }
                    }
                })
            })
            .collect();
        for h in handles {
            h.join().unwrap();
        }
    }

    type Inputs = Vec<(Entry, Vec<f64>, Vec<f64>)>;
    fn entries_static() -> Inputs {
        let es = entries();
        let picks: Vec<(String, Vec<f64>, Vec<f64>)> = rows(&es)
            .into_iter()
            .map(|(e, _, v, u, _, _)| (e.name.to_owned(), v, u))
            .collect();
        picks
            .into_iter()
            .filter_map(|(name, v, u)| {
                entries()
                    .into_iter()
                    .find(|e| e.name == name)
                    .map(|e| (e, v, u))
            })
            .collect()
    }
}
