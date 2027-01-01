//! Invalid inputs, caller-owned details and null rules at every C export.
#[cfg(test)]
mod tests {
    use core::{fmt::Debug, ptr};
    use ricemath_solar::{self as solar, Error, Float};
    use ricemath_solar_capi::{self as c, RmSolarErrorDetail as Detail};

    const VALUES: &str = include_str!("../../tests/fixtures/values.tsv");
    fn rows(function: &str) -> Vec<Vec<&str>> {
        let lines = VALUES
            .lines()
            .filter(|l| l.split('\t').next() == Some(function));
        lines.map(|l| l.split('\t').collect()).collect()
    }
    fn valid(function: &str) -> Vec<f64> {
        let rows = rows(function);
        let r = rows.iter().find(|r| r[12] == "-").unwrap();
        r[2..12]
            .iter()
            .filter(|s| **s != "-")
            .map(|s| s.parse().unwrap())
            .collect()
    }
    #[rustfmt::skip]
    fn detail(fill: u8) -> Detail {
        Detail { code: i32::from(fill), set: u32::from(fill),
            expected: u64::from(fill), found: u64::from(fill), index: u64::from(fill),
            expected_value: f64::from(fill), found_value: f64::from(fill),
            field: [core::ffi::c_char::from_ne_bytes([fill]); 32],
            reason: [core::ffi::c_char::from_ne_bytes([fill]); 128] }
    }
    trait Marker: Copy + PartialEq + Debug {
        fn marker() -> Self;
    }
    macro_rules! marker {
        ($($t:ty),+) => { $(impl Marker for $t { fn marker() -> Self { -1234.5 } })+ };
        ($t:ty; $($f:ident),+) => {
            impl Marker for $t { fn marker() -> Self { Self { $($f: -1234.5),+ } } }
        };
    }
    marker!(f64, f32);
    marker!(c::RmSolarComponents<f64>; ghi, dni, dhi);
    marker!(c::RmSolarComponents<f32>; ghi, dni, dhi);
    marker!(c::RmSolarTopocentric; hour_angle, right_ascension, declination,
        elevation_uncorrected, elevation, zenith, azimuth);
    marker!(c::RmSolarGeocentric; heliocentric_longitude, heliocentric_latitude, radius_vector,
        nutation_longitude, nutation_obliquity, true_obliquity, apparent_longitude,
        apparent_sidereal_time, right_ascension, declination, equation_of_time);
    macro_rules! call {
        ($e:expr) => {{
            // SAFETY: pointers are null or reference initialized, disjoint live locals.
            unsafe { $e }
        }};
    }
    fn indexed(kind: i32, k: usize) -> i32 {
        kind + 256 * (i32::try_from(k).unwrap() + 1)
    }
    fn check<R: Into<O>, O: Marker>(
        result: Result<R, Error>,
        names: &[&str],
        target: (&str, usize, bool),
        mut run: impl FnMut(*mut O, *mut Detail) -> i32,
    ) {
        let (field, k, required) = target;
        let (code, expected, value) = match result {
            Ok(v) => {
                assert!(!required, "{field} must be rejected");
                (0, detail(0), v.into())
            }
            Err(e) => {
                if required {
                    assert!(
                        matches!(e, Error::InvalidInput { name, .. } if name == field),
                        "{e:?}"
                    );
                }
                if matches!(e, Error::InvalidInput { name, .. } if name == field) {
                    assert_eq!(c::error_code(&e, names), indexed(1, k), "{field}");
                }
                let d = c::fault_of(&e, names).detail();
                (c::error_code(&e, names), d, O::marker())
            }
        };
        let mut out = O::marker();
        let mut d = detail(73);
        assert_eq!(run(&raw mut out, &raw mut d), code);
        assert_eq!(out, value);
        assert_eq!(d, expected);
        let bits = |d: Detail| [d.expected_value.to_bits(), d.found_value.to_bits()];
        assert_eq!(bits(d), bits(expected));
        out = O::marker();
        assert_eq!(run(&raw mut out, ptr::null_mut()), code);
        assert_eq!(out, value);
    }
    fn null_check(names: &[&str], k: usize, mut run: impl FnMut(*mut Detail) -> i32) {
        let mut d = detail(73);
        assert_eq!(run(&raw mut d), indexed(3, k));
        let text = |s: &[core::ffi::c_char]| {
            s.iter()
                .take_while(|v| **v != 0)
                .map(|v| v.to_ne_bytes()[0])
                .collect::<Vec<_>>()
        };
        assert_eq!(d.code, indexed(3, k));
        assert_eq!(text(&d.field), names[k].as_bytes());
        assert_eq!(text(&d.reason), b"the pointer is null");
        let mut expected = detail(0);
        expected.code = d.code;
        expected.field = d.field;
        expected.reason = d.reason;
        assert_eq!(d, expected);
        assert_eq!(run(ptr::null_mut()), indexed(3, k));
    }
    macro_rules! exports {
        ($($module:ident::$core:ident, $f64:ident, $f32:ident; $($arg:ident),+;)*) => {
            fn generic_checks() -> (usize, Vec<(&'static str, Vec<&'static str>)>) {
                let mut calls = 0;
                let mut table = Vec::new();
                $(exports!(@one calls, table, $module::$core, $f64, f64; $($arg),+);
                  exports!(@one calls, table, $module::$core, $f32, f32; $($arg),+);)*
                (calls, table)
            }
        };
        (@one $calls:ident, $table:ident, $module:ident::$core:ident, $c:ident, $t:ty; $($arg:ident),+) => {{
            let names = &[$(stringify!($arg)),+];
            let base = valid(stringify!($core));
            assert_eq!(base.len(), names.len());
            for (k, name) in names.iter().enumerate() {
                for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
                    let mut a = base.clone(); a[k] = bad;
                    let mut values = a.into_iter().map(<$t as Float>::from_f64);
                    $(let $arg = values.next().unwrap();)+
                    let required = bad.is_nan() && rows(stringify!($core)).iter().any(|r|
                        r[2 + k].parse::<f64>().is_ok_and(f64::is_nan)
                        && r[12] == format!("InvalidInput:{name}"));
                    check(solar::$module::$core($($arg),+), names, (name, k, required),
                        |out, d| call!(c::$c($($arg,)+ out, d)));
                    $calls += 2;
                }
            }
            let mut values = base.into_iter().map(<$t as Float>::from_f64);
            $(let $arg = values.next().unwrap();)+
            check(solar::$module::$core($($arg),+), names, ("", 0, false),
                |out, d| call!(c::$c($($arg,)+ out, d))); $calls += 2;
            let all_names = vec![$(stringify!($arg),)+ "out"];
            null_check(&all_names, names.len(), |d| call!(c::$c($($arg,)+ ptr::null_mut(), d)));
            $calls += 2;
            $table.push((stringify!($c), all_names));
        }};
    }
    exports! {
        geometry::cos_angle_of_incidence, rm_solar_cos_angle_of_incidence, rm_solar_cos_angle_of_incidence_f32; surface_tilt, surface_azimuth, solar_zenith, solar_azimuth;
        geometry::relative_air_mass, rm_solar_relative_air_mass, rm_solar_relative_air_mass_f32; zenith;
        geometry::absolute_air_mass, rm_solar_absolute_air_mass, rm_solar_absolute_air_mass_f32; relative_air_mass, pressure;
        geometry::extraterrestrial_irradiance, rm_solar_extraterrestrial_irradiance, rm_solar_extraterrestrial_irradiance_f32; day_of_year, solar_constant;
        clearsky::haurwitz_ghi, rm_solar_haurwitz_ghi, rm_solar_haurwitz_ghi_f32; zenith;
        clearsky::ineichen_perez, rm_solar_ineichen_perez, rm_solar_ineichen_perez_f32; zenith, air_mass, linke_turbidity, altitude, dni_extra;
        decomposition::clearness_index, rm_solar_clearness_index, rm_solar_clearness_index_f32; ghi, zenith, dni_extra;
        decomposition::erbs_diffuse_fraction, rm_solar_erbs_diffuse_fraction, rm_solar_erbs_diffuse_fraction_f32; clearness_index;
        decomposition::erbs, rm_solar_erbs, rm_solar_erbs_f32; ghi, zenith, dni_extra;
        transposition::isotropic_sky_diffuse, rm_solar_isotropic_sky_diffuse, rm_solar_isotropic_sky_diffuse_f32; surface_tilt, dhi;
        transposition::ground_diffuse, rm_solar_ground_diffuse, rm_solar_ground_diffuse_f32; surface_tilt, ghi, albedo;
        transposition::beam_component, rm_solar_beam_component, rm_solar_beam_component_f32; surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni;
        transposition::hay_davies_sky_diffuse, rm_solar_hay_davies_sky_diffuse, rm_solar_hay_davies_sky_diffuse_f32; surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni, dhi, dni_extra;
        iam::ashrae_iam, rm_solar_ashrae_iam, rm_solar_ashrae_iam_f32; aoi, b0;
        iam::martin_ruiz_iam, rm_solar_martin_ruiz_iam, rm_solar_martin_ruiz_iam_f32; aoi, a_r;
        iam::physical_iam, rm_solar_physical_iam, rm_solar_physical_iam_f32; aoi, n, extinction, thickness;
        cell_temperature::sandia_module_temperature, rm_solar_sandia_module_temperature, rm_solar_sandia_module_temperature_f32; poa_global, temp_air, wind_speed, a, b;
        cell_temperature::sandia_cell_temperature, rm_solar_sandia_cell_temperature, rm_solar_sandia_cell_temperature_f32; poa_global, temp_air, wind_speed, a, b, delta_t;
        cell_temperature::faiman_temperature, rm_solar_faiman_temperature, rm_solar_faiman_temperature_f32; poa_global, temp_air, wind_speed, u0, u1;
        cell_temperature::pvsyst_temperature, rm_solar_pvsyst_temperature, rm_solar_pvsyst_temperature_f32; poa_global, temp_air, wind_speed, u_c, u_v, module_efficiency, alpha_absorption;
    }
    #[rustfmt::skip]
    fn site(a: &[f64]) -> solar::Site {
        solar::Site { latitude: a[0], longitude: a[1], elevation: a[2], pressure: a[3],
            temperature: a[4], atmospheric_refraction: a[5] }
    }
    #[rustfmt::skip]
    const SITE: &[&str] = &["latitude", "longitude", "elevation", "pressure", "temperature", "atmospheric_refraction"];
    #[rustfmt::skip]
    const GEO: &[&str] = &["right_ascension", "declination", "radius_vector", "apparent_sidereal_time"];
    // Each entry pairs the core and C calls, with one local setup and argument-name list.
    macro_rules! special_cases {
        ($($function:literal => |$a:ident| {$($setup:tt)*}
            $core:expr, [$($name:literal),+], $c:ident($($arg:expr),*);)*) => {
            fn special(function: &str, a: &[f64], target: (&str, usize, bool)) {
                match function {
                    $($function => {
                        let $a = a;
                        $($setup)*
                        check($core, &[$($name),+], target,
                            |out, d| call!(c::$c($($arg,)* out, d)));
                    },)*
                    _ => panic!("unknown fixture function"),
                }
            }
        };
    }
    special_cases! {
        "julian_day" => |a| {
            let r = rows("julian_day"); let r = r.iter().find(|r| r[12] == "-").unwrap();
            let (y, m) = r[1].split_once('/').unwrap();
            let (y, m) = (y.parse().unwrap(), m.parse().unwrap());
        } solar::julian_day(y, m, a[0]), ["year", "month", "day"], rm_solar_julian_day(y, m, a[0]);
        "unix_to_julian_day" => |a| {} solar::unix_to_julian_day(a[0]), ["seconds"], rm_solar_unix_to_julian_day(a[0]);
        "spa_geocentric" => |a| {} solar::spa_geocentric(a[0], a[1]), ["jd", "delta_t"], rm_solar_spa_geocentric(a[0], a[1]);
        "solar_position" => |a| { let s = site(&a[2..]); let cs = c::RmSolarSite::from(s); }
            solar::solar_position(a[0], a[1], &s), ["jd", "delta_t", "site"], rm_solar_solar_position(a[0], a[1], &raw const cs);
        "spa_topocentric" => |a| {
            let g = solar::Geocentric { right_ascension: a[0], declination: a[1],
                radius_vector: a[2], apparent_sidereal_time: a[3], ..solar::Geocentric::default() };
            let s = site(&a[4..]); let (cg, cs) = (c::RmSolarGeocentric::from(g), c::RmSolarSite::from(s));
        } solar::spa_topocentric(&g, &s), ["geocentric", "site"], rm_solar_spa_topocentric(&raw const cg, &raw const cs);
    }
    #[test]
    fn invalid_values_and_null_pointers() {
        let (mut calls, mut table) = generic_checks();
        #[rustfmt::skip]
        let cases = [
            ("julian_day", vec!["day"], vec![2]),
            ("unix_to_julian_day", vec!["seconds"], vec![0]),
            ("spa_geocentric", vec!["jd", "delta_t"], vec![0, 1]),
            ("solar_position", [vec!["jd", "delta_t"], SITE.to_vec()].concat(), vec![0, 1, 2, 2, 2, 2, 2, 2]),
            ("spa_topocentric", [GEO, SITE].concat(), vec![0, 0, 0, 0, 1, 1, 1, 1, 1, 1]),
        ];
        for (f, fields, positions) in cases {
            let base = valid(f);
            special(f, &base, ("", 0, false));
            calls += 2;
            for (i, field) in fields.iter().enumerate() {
                for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
                    let mut a = base.clone();
                    a[i] = bad;
                    special(f, &a, (field, positions[i], true));
                    calls += 2;
                }
            }
        }
        let s = c::RmSolarSite::from(site(&valid("solar_position")[2..]));
        let a = valid("spa_geocentric");
        let g = c::RmSolarGeocentric::from(solar::spa_geocentric(a[0], a[1]).unwrap());
        macro_rules! nulls {
            ($f:ident; $($name:literal),+; $($k:literal => $e:expr),+) => {{
                let names = vec![$($name),+];
                $(null_check(&names, $k, |d| $e(d)); calls += 2;)+
                table.push((stringify!($f), names));
            }};
        }
        nulls!(rm_solar_julian_day; "year", "month", "day", "out";
            3 => |d| call!(c::rm_solar_julian_day(2000, 1, 1.0, ptr::null_mut(), d)));
        nulls!(rm_solar_unix_to_julian_day; "seconds", "out";
            1 => |d| call!(c::rm_solar_unix_to_julian_day(0.0, ptr::null_mut(), d)));
        nulls!(rm_solar_spa_geocentric; "jd", "delta_t", "out";
            2 => |d| call!(c::rm_solar_spa_geocentric(a[0], a[1], ptr::null_mut(), d)));
        let mut out = c::RmSolarTopocentric::marker();
        nulls!(rm_solar_solar_position; "jd", "delta_t", "site", "out";
            2 => |d| call!(c::rm_solar_solar_position(a[0], a[1], ptr::null(), &raw mut out, d)),
            3 => |d| call!(c::rm_solar_solar_position(a[0], a[1], &raw const s, ptr::null_mut(), d)));
        nulls!(rm_solar_spa_topocentric; "geocentric", "site", "out";
            0 => |d| call!(c::rm_solar_spa_topocentric(ptr::null(), &raw const s, &raw mut out, d)),
            1 => |d| call!(c::rm_solar_spa_topocentric(&raw const g, ptr::null(), &raw mut out, d)),
            2 => |d| call!(c::rm_solar_spa_topocentric(&raw const g, &raw const s, ptr::null_mut(), d)));
        assert_eq!(out, c::RmSolarTopocentric::marker());
        let plain = include_str!("../include/ricemath_solar.h");
        let optional = include_str!("../include/ricemath_solar_uncertain.h");
        let is_declaration =
            |l: &&str| l.contains("rm_solar_") && l.contains('(') && l.ends_with(';');
        let declarations: Vec<_> = plain
            .lines()
            .chain(optional.lines())
            .filter(is_declaration)
            // Generated forms have their own per-index example and edge tests.
            .filter(|line| {
                let generated = include_str!("../src/number_forms.rs");
                let name = line
                    .split("rm_solar_")
                    .nth(1)
                    .unwrap_or_default()
                    .split('(')
                    .next()
                    .unwrap_or_default();
                !generated.contains(&format!("fn rm_solar_{name}("))
            })
            .collect();
        // The optional header adds one declaration: rm_solar_note_text. The 6 DISC exports have no rows in values.tsv; tests/replay.rs replays tests/data/disc*.tsv for them.
        // The propagate and measured declarations are checked by tests/propagate.rs and tests/measured.rs.
        let propagate = declarations
            .iter()
            .filter(|l| l.contains("_propagate(") || l.contains("_u("))
            .count();
        assert!(propagate > 0);
        // 1 whole-task declaration (rm_solar_panel_energy_day) is checked by tests/whole_task.rs.
        // 12 single-diode declarations (6 double, 6 float) are checked by tests/single_diode.rs.
        assert_eq!(table.len() + 70 + 12, declarations.len() - 4 - propagate);
        assert!(
            optional
                .lines()
                .filter(is_declaration)
                .any(|l| l.contains(" *rm_solar_note_text("))
        );
        for (name, _) in &table {
            let declaration = format!(" {name}(");
            assert!(declarations.iter().any(|l| l.contains(&declaration)));
        }
        println!("checks: {calls} C calls, {} exports", table.len());
    }
}
