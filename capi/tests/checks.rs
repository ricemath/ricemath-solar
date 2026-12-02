//! Invalid inputs, caller-owned details and null rules at every C export.
#[cfg(test)]
mod tests {
    use core::{fmt::Debug, ptr};
    use ricemath_solar::{self as solar, Error, Float};
    use ricemath_solar_capi::{self as c, RmSolarErrorDetail};

    const VALUES: &str = include_str!("../../tests/fixtures/values.tsv");
    fn rows(function: &str) -> Vec<Vec<&str>> {
        VALUES
            .lines()
            .filter(|l| l.split('\t').next() == Some(function))
            .map(|l| l.split('\t').collect())
            .collect()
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
    fn detail(fill: u8) -> RmSolarErrorDetail {
        RmSolarErrorDetail {
            code: i32::from(fill),
            set: u32::from(fill),
            expected: u64::from(fill),
            found: u64::from(fill),
            index: u64::from(fill),
            expected_value: f64::from(fill),
            found_value: f64::from(fill),
            field: [core::ffi::c_char::from_ne_bytes([fill]); 32],
            reason: [core::ffi::c_char::from_ne_bytes([fill]); 128],
        }
    }
    trait Marker: Copy + PartialEq + Debug {
        fn marker() -> Self;
    }
    macro_rules! marker {
        ($t:ty; $($f:ident),+) => {
            impl Marker for $t { fn marker() -> Self { Self { $($f: -1234.5),+ } } }
        };
    }
    impl Marker for f64 {
        fn marker() -> Self {
            -1234.5
        }
    }
    impl Marker for f32 {
        fn marker() -> Self {
            -1234.5
        }
    }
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
        mut run: impl FnMut(*mut O, *mut RmSolarErrorDetail) -> i32,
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
                (
                    c::error_code(&e, names),
                    c::fault_of(&e, names).detail(),
                    O::marker(),
                )
            }
        };
        for with_detail in [true, false] {
            let mut out = O::marker();
            let mut d = detail(73);
            assert_eq!(
                run(
                    &raw mut out,
                    if with_detail {
                        &raw mut d
                    } else {
                        ptr::null_mut()
                    }
                ),
                code
            );
            assert_eq!(out, value);
            if with_detail {
                assert_eq!(d, expected);
                assert_eq!(
                    d.expected_value.to_bits(),
                    expected.expected_value.to_bits()
                );
                assert_eq!(d.found_value.to_bits(), expected.found_value.to_bits());
            }
        }
    }
    fn null_check(names: &[&str], k: usize, mut run: impl FnMut(*mut RmSolarErrorDetail) -> i32) {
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
    fn site(a: &[f64]) -> solar::Site {
        solar::Site {
            latitude: a[0],
            longitude: a[1],
            elevation: a[2],
            pressure: a[3],
            temperature: a[4],
            atmospheric_refraction: a[5],
        }
    }
    const SITE: &[&str] = &[
        "latitude",
        "longitude",
        "elevation",
        "pressure",
        "temperature",
        "atmospheric_refraction",
    ];
    const GEO: &[&str] = &[
        "right_ascension",
        "declination",
        "radius_vector",
        "apparent_sidereal_time",
    ];
    fn special(function: &str, a: &[f64], target: (&str, usize, bool)) {
        match function {
            "julian_day" => {
                let r = rows(function);
                let r = r.iter().find(|r| r[12] == "-").unwrap();
                let (y, m) = r[1].split_once('/').unwrap();
                let (y, m) = (y.parse().unwrap(), m.parse().unwrap());
                check(
                    solar::julian_day(y, m, a[0]),
                    &["year", "month", "day"],
                    target,
                    |out, d| call!(c::rm_solar_julian_day(y, m, a[0], out, d)),
                );
            }
            "unix_to_julian_day" => check(
                solar::unix_to_julian_day(a[0]),
                &["seconds"],
                target,
                |out, d| call!(c::rm_solar_unix_to_julian_day(a[0], out, d)),
            ),
            "spa_geocentric" => check(
                solar::spa_geocentric(a[0], a[1]),
                &["jd", "delta_t"],
                target,
                |out, d| call!(c::rm_solar_spa_geocentric(a[0], a[1], out, d)),
            ),
            "solar_position" => {
                let s = site(&a[2..]);
                let cs = c::RmSolarSite::from(s);
                check(
                    solar::solar_position(a[0], a[1], &s),
                    &["jd", "delta_t", "site"],
                    target,
                    |out, d| {
                        call!(c::rm_solar_solar_position(
                            a[0],
                            a[1],
                            &raw const cs,
                            out,
                            d
                        ))
                    },
                );
            }
            "spa_topocentric" => {
                let g = solar::Geocentric {
                    right_ascension: a[0],
                    declination: a[1],
                    radius_vector: a[2],
                    apparent_sidereal_time: a[3],
                    ..solar::Geocentric::default()
                };
                let s = site(&a[4..]);
                let (cg, cs) = (c::RmSolarGeocentric::from(g), c::RmSolarSite::from(s));
                check(
                    solar::spa_topocentric(&g, &s),
                    &["geocentric", "site"],
                    target,
                    |out, d| {
                        call!(c::rm_solar_spa_topocentric(
                            &raw const cg,
                            &raw const cs,
                            out,
                            d
                        ))
                    },
                );
            }
            _ => unreachable!(),
        }
    }
    #[test]
    fn invalid_values_and_null_pointers() {
        let (mut calls, mut table) = generic_checks();
        for (f, fields, positions) in [
            ("julian_day", vec!["day"], vec![2]),
            ("unix_to_julian_day", vec!["seconds"], vec![0]),
            ("spa_geocentric", vec!["jd", "delta_t"], vec![0, 1]),
            (
                "solar_position",
                [vec!["jd", "delta_t"], SITE.to_vec()].concat(),
                vec![0, 1, 2, 2, 2, 2, 2, 2],
            ),
            (
                "spa_topocentric",
                [GEO, SITE].concat(),
                vec![0, 0, 0, 0, 1, 1, 1, 1, 1, 1],
            ),
        ] {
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
        let header = include_str!("../include/ricemath_solar.h");
        let declarations: Vec<_> = header
            .lines()
            .filter(|l| l.contains("rm_solar_") && l.contains('(') && l.ends_with(";"))
            .collect();
        assert_eq!(table.len(), declarations.len() - 3);
        for (name, args) in &table {
            let line = declarations
                .iter()
                .find(|l| l.contains(&format!(" {name}(")))
                .unwrap();
            let declared: Vec<_> = line
                .split_once('(')
                .unwrap()
                .1
                .trim_end_matches(");")
                .split(',')
                .map(|a| a.split_whitespace().last().unwrap().trim_start_matches('*'))
                .filter(|a| *a != "detail")
                .collect();
            assert_eq!(*args, declared, "{name}");
        }
        println!("checks: {calls} C calls, {} exports", table.len());
    }
}
