//! Concurrent C calls must reproduce single-thread status, result bits and details.
#[cfg(test)]
mod tests {
    use ricemath_solar::Float;
    use ricemath_solar_capi::{self as c, RmSolarErrorDetail};

    struct Row<'a> {
        function: &'a str,
        error: &'a str,
        args: Vec<f64>,
        narrow: bool,
    }
    fn rows(text: &str, narrow: bool) -> Vec<Row<'_>> {
        let mut lines = text.lines().filter(|l| !l.starts_with('#'));
        let columns: Vec<_> = lines.next().unwrap().split('\t').collect();
        let col = |name: &str| columns.iter().position(|c| *c == name).unwrap();
        lines
            .filter_map(|l| {
                let f: Vec<_> = l.split('\t').collect();
                let function = f[col("function")];
                let selected = if narrow {
                    &["ineichen_perez", "pvsyst_temperature"][..]
                } else {
                    &[
                        "solar_position",
                        "ineichen_perez",
                        "hay_davies_sky_diffuse",
                        "relative_air_mass",
                    ][..]
                };
                selected.contains(&function).then(|| Row {
                    function,
                    narrow,
                    error: f[col("error")],
                    args: (1..=10)
                        .filter_map(|i| {
                            let v = f[col(&format!("a{i}"))];
                            (v != "-").then(|| v.parse().unwrap())
                        })
                        .collect(),
                })
            })
            .collect()
    }
    fn run(row: &Row<'_>) -> (i32, Vec<u64>, RmSolarErrorDetail) {
        let a = &row.args;
        macro_rules! capture {
            ($initial:expr, $out:ident, $d:ident, $call:expr; $($field:ident),*) => {{
                let mut $out = $initial;
                let mut $d = RmSolarErrorDetail { code: 73, set: 73, expected: 73, found: 73,
                    index: 73, expected_value: 73.0, found_value: 73.0, field: [73; 32], reason: [73; 128] };
                // SAFETY: each call receives its own aligned, initialized, disjoint locals.
                let code = unsafe { $call };
                let mut bits = capture!(@bits $out; $($field),*);
                bits.extend([$d.expected_value.to_bits(), $d.found_value.to_bits()]);
                (code, bits, $d)
            }};
            (@bits $out:ident;) => { vec![u64::from($out.to_bits())] };
            (@bits $out:ident; $($field:ident),+) => { vec![$(u64::from($out.$field.to_bits())),+] };
        }
        match (row.function, row.narrow) {
            ("solar_position", false) => {
                let site = c::RmSolarSite {
                    latitude: a[2],
                    longitude: a[3],
                    elevation: a[4],
                    pressure: a[5],
                    temperature: a[6],
                    atmospheric_refraction: a[7],
                };
                capture!(c::RmSolarTopocentric::default(), out, d,
                    c::rm_solar_solar_position(a[0], a[1], &raw const site, &raw mut out, &raw mut d);
                    hour_angle, right_ascension, declination, elevation_uncorrected, elevation, zenith, azimuth)
            }
            ("ineichen_perez", false) => capture!(c::RmSolarComponents::<f64>::default(), out, d,
                c::rm_solar_ineichen_perez(a[0], a[1], a[2], a[3], a[4], &raw mut out, &raw mut d); ghi, dni, dhi),
            ("hay_davies_sky_diffuse", false) => capture!(0.0_f64, out, d,
                c::rm_solar_hay_davies_sky_diffuse(a[0], a[1], a[2], a[3], a[4], a[5], a[6], &raw mut out, &raw mut d);),
            ("relative_air_mass", false) => capture!(0.0_f64, out, d,
                c::rm_solar_relative_air_mass(a[0], &raw mut out, &raw mut d);),
            ("ineichen_perez", true) => {
                let a: Vec<_> = a.iter().copied().map(f32::from_f64).collect();
                capture!(c::RmSolarComponents::<f32>::default(), out, d,
                    c::rm_solar_ineichen_perez_f32(a[0], a[1], a[2], a[3], a[4], &raw mut out, &raw mut d); ghi, dni, dhi)
            }
            ("pvsyst_temperature", true) => {
                let a: Vec<_> = a.iter().copied().map(f32::from_f64).collect();
                capture!(0.0_f32, out, d,
                    c::rm_solar_pvsyst_temperature_f32(a[0], a[1], a[2], a[3], a[4], a[5], a[6], &raw mut out, &raw mut d);)
            }
            _ => panic!("unknown fixture function"),
        }
    }
    #[test]
    fn four_threads_match_single_thread() {
        let mut rows = rows(include_str!("../../tests/fixtures/values.tsv"), false);
        rows.extend(self::rows(
            include_str!("../../tests/fixtures/values_f32.tsv"),
            true,
        ));
        assert!(
            rows.iter()
                .any(|r| r.function == "relative_air_mass" && r.error == "NoValue")
        );
        assert!(
            rows.iter()
                .any(|r| r.function == "solar_position" && r.error.starts_with("InvalidInput:"))
        );
        let baseline: Vec<_> = rows.iter().map(run).collect();
        for (row, (code, _, _)) in rows.iter().zip(&baseline) {
            assert_eq!(*code == 0, row.error == "-");
        }
        std::thread::scope(|scope| {
            for thread in 0..4 {
                let (rows, baseline) = (&rows, &baseline);
                scope.spawn(move || {
                    for round in 0..3 {
                        for offset in 0..rows.len() {
                            let i = (thread * rows.len() / 4 + offset) % rows.len();
                            assert_eq!(
                                run(&rows[i]),
                                baseline[i],
                                "thread {thread}, round {round}, row {i}"
                            );
                        }
                    }
                });
            }
        });
        println!(
            "threads: {} rows, {} C calls (baseline plus four threads, three rounds)",
            rows.len(),
            rows.len() * 13
        );
    }
}
