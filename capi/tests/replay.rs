//! Replay the original f64 and f32 fixtures through the C boundary and the Rust core.
#[cfg(test)]
mod tests {
    use core::ptr;
    use ricemath_solar::{self as solar, Error, Float};
    use ricemath_solar_capi::{self as c, RmSolarErrorDetail};
    use std::collections::BTreeMap;
    use std::time::Instant;

    trait Snapshot: Copy {
        fn marker() -> Self;
        fn bits(self) -> Vec<u64>;
    }
    macro_rules! scalar_snapshot {
        ($t:ty) => {
            impl Snapshot for $t {
                fn marker() -> Self {
                    -1234.5
                }
                fn bits(self) -> Vec<u64> {
                    vec![u64::from(self.to_bits())]
                }
            }
        };
    }
    scalar_snapshot!(f32);
    scalar_snapshot!(f64);
    macro_rules! struct_snapshot {
    ($t:ty; $($field:ident),+) => {
        impl Snapshot for $t {
            fn marker() -> Self { Self { $($field: -1234.5),+ } }
            fn bits(self) -> Vec<u64> { vec![$(u64::from(self.$field.to_bits())),+] }
        }
    };
}
    macro_rules! result_snapshots {
    ($g:ty, $t:ty, $c:ty) => {
        struct_snapshot!($g; heliocentric_longitude, heliocentric_latitude, radius_vector,
            nutation_longitude, nutation_obliquity, true_obliquity, apparent_longitude,
            apparent_sidereal_time, right_ascension, declination, equation_of_time);
        struct_snapshot!($t; hour_angle, right_ascension, declination,
            elevation_uncorrected, elevation, zenith, azimuth);
        struct_snapshot!($c; ghi, dni, dhi);
    };
}
    result_snapshots!(
        solar::Geocentric,
        solar::Topocentric,
        solar::Components<f64>
    );
    result_snapshots!(
        c::RmSolarGeocentric,
        c::RmSolarTopocentric,
        c::RmSolarComponents<f64>
    );
    struct_snapshot!(solar::Components<f32>; ghi, dni, dhi);
    struct_snapshot!(c::RmSolarComponents<f32>; ghi, dni, dhi);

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
    const SITE_FIELDS: &[&str] = &[
        "latitude",
        "longitude",
        "elevation",
        "pressure",
        "temperature",
        "atmospheric_refraction",
    ];
    const GEO_FIELDS: &[&str] = &[
        "heliocentric_longitude",
        "heliocentric_latitude",
        "radius_vector",
        "nutation_longitude",
        "nutation_obliquity",
        "true_obliquity",
        "apparent_longitude",
        "apparent_sidereal_time",
        "right_ascension",
        "declination",
        "equation_of_time",
    ];

    fn check<R: Snapshot, O: Snapshot>(
        result: Result<R, Error>,
        names: &[&str],
        expected_error: &str,
        mut call: impl FnMut(*mut O, *mut RmSolarErrorDetail) -> i32,
    ) -> (bool, bool) {
        let mut out = O::marker();
        let mut actual_detail = detail(73);
        let code = call(&raw mut out, &raw mut actual_detail);
        let (expected_code, expected_detail, output_bits, row_ok) = match &result {
            Ok(v) => (0, detail(0), v.bits(), expected_error == "-"),
            Err(e) => {
                let row_ok = match e {
                    Error::InvalidInput { name, .. } => {
                        expected_error.strip_prefix("InvalidInput:") == Some(*name)
                    }
                    Error::NoValue { .. } => expected_error == "NoValue",
                    _ => false,
                };
                (
                    c::error_code(e, names),
                    c::fault_of(e, names).detail(),
                    O::marker().bits(),
                    row_ok,
                )
            }
        };
        let mut ok = row_ok
            && code == expected_code
            && out.bits() == output_bits
            && actual_detail == expected_detail
            && actual_detail.expected_value.to_bits() == expected_detail.expected_value.to_bits()
            && actual_detail.found_value.to_bits() == expected_detail.found_value.to_bits();
        if let Some(name) = expected_error.strip_prefix("InvalidInput:") {
            let index = names.iter().position(|arg| {
                *arg == name
                    || (*arg == "site" && SITE_FIELDS.contains(&name))
                    || (*arg == "geocentric" && GEO_FIELDS.contains(&name))
            });
            ok &= index.is_some_and(|k| code == 1 + 256 * (i32::try_from(k).unwrap() + 1));
        }
        if result.is_err() {
            let mut fresh = O::marker();
            let null_code = call(&raw mut fresh, ptr::null_mut());
            ok &= null_code == expected_code && fresh.bits() == O::marker().bits();
        }
        (result.is_err(), ok)
    }

    struct Row<'a> {
        function: &'a str,
        variant: &'a str,
        error: &'a str,
        args: Vec<f64>,
    }
    // One argument list supplies both calls and the C names; its length is the arity.
    macro_rules! generic_replay {
    ($($module:ident::$core:ident, $f64:ident, $f32:ident; $($arg:ident),+;)*) => {
        fn generic_f64(row: &Row<'_>) -> (bool, bool) {
            generic_replay!(@dispatch row, f64; $($module::$core, $f64; $($arg),+;)*)
        }
        fn generic_f32(row: &Row<'_>) -> (bool, bool) {
            generic_replay!(@dispatch row, f32; $($module::$core, $f32; $($arg),+;)*)
        }
    };
    (@dispatch $row:ident, $t:ty; $($module:ident::$core:ident, $c:ident; $($arg:ident),+;)*) => {
        match $row.function {
            $(stringify!($core) => {
                let names = &[$(stringify!($arg)),+];
                assert_eq!($row.args.len(), names.len());
                let mut args = $row.args.iter().copied().map(<$t as Float>::from_f64);
                $(let $arg = args.next().unwrap();)+
                check(solar::$module::$core($($arg),+), names, $row.error, |out, detail| {
                    // SAFETY: the helper supplies disjoint writable locals or a null detail.
                    unsafe { c::$c($($arg,)+ out, detail) }
                })
            },)*
            _ => (false, false),
        }
    };
}
    generic_replay! {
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
    fn replay_f64(row: &Row<'_>) -> (bool, bool) {
        let a = &row.args;
        match row.function {
            "julian_day" => {
                let (y, m) = row.variant.split_once('/').unwrap();
                let (y, m) = (y.parse().unwrap(), m.parse().unwrap());
                check(
                    solar::time::julian_day(y, m, a[0]),
                    &["year", "month", "day"],
                    row.error,
                    |out, detail| {
                        // SAFETY: outputs are live disjoint locals, or detail is null.
                        unsafe { c::rm_solar_julian_day(y, m, a[0], out, detail) }
                    },
                )
            }
            "unix_to_julian_day" => check(
                solar::time::unix_to_julian_day(a[0]),
                &["seconds"],
                row.error,
                |out, detail| {
                    // SAFETY: outputs are live disjoint locals, or detail is null.
                    unsafe { c::rm_solar_unix_to_julian_day(a[0], out, detail) }
                },
            ),
            "spa_geocentric" => check(
                solar::spa_geocentric::spa_geocentric(a[0], a[1]),
                &["jd", "delta_t"],
                row.error,
                |out, detail| {
                    // SAFETY: outputs are live disjoint locals, or detail is null.
                    unsafe { c::rm_solar_spa_geocentric(a[0], a[1], out, detail) }
                },
            ),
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
                    solar::spa_topocentric::spa_topocentric(&g, &s),
                    &["geocentric", "site"],
                    row.error,
                    |out, detail| {
                        // SAFETY: inputs and outputs are live disjoint locals, or detail is null.
                        unsafe {
                            c::rm_solar_spa_topocentric(&raw const cg, &raw const cs, out, detail)
                        }
                    },
                )
            }
            "solar_position" => {
                let s = site(&a[2..]);
                let cs = c::RmSolarSite::from(s);
                check(
                    solar::position::solar_position(a[0], a[1], &s),
                    &["jd", "delta_t", "site"],
                    row.error,
                    |out, detail| {
                        // SAFETY: inputs and outputs are live disjoint locals, or detail is null.
                        unsafe {
                            c::rm_solar_solar_position(a[0], a[1], &raw const cs, out, detail)
                        }
                    },
                )
            }
            _ => generic_f64(row),
        }
    }

    fn replay(
        text: &str,
        file: &str,
        run: fn(&Row<'_>) -> (bool, bool),
        expected: (usize, usize),
        functions: usize,
    ) {
        let start = Instant::now();
        let mut lines = text.lines().filter(|line| !line.starts_with('#'));
        let columns: Vec<_> = lines.next().unwrap().split('\t').collect();
        let col = |name: &str| columns.iter().position(|c| *c == name).unwrap();
        let mut coverage = BTreeMap::new();
        let mut failures = Vec::new();
        let (mut rows, mut errors) = (0, 0);
        for line in lines {
            let fields: Vec<_> = line.split('\t').collect();
            assert_eq!(fields.len(), columns.len());
            let row = Row {
                function: fields[col("function")],
                variant: fields[col("variant")],
                error: fields[col("error")],
                args: (1..=10)
                    .filter_map(|i| {
                        let value = fields[col(&format!("a{i}"))];
                        (value != "-").then(|| value.parse::<f64>().unwrap())
                    })
                    .collect(),
            };
            let (error, ok) = run(&row);
            rows += 1;
            errors += usize::from(error);
            *coverage.entry(row.function).or_insert(0) += 1;
            if !ok {
                failures.push(format!(
                    "{file} {} {} {:?}: C/core mismatch",
                    row.function, row.variant, row.args
                ));
            }
        }
        println!(
            "{file}: {rows} rows, {errors} errors, {} functions, {:.3}s",
            coverage.len(),
            start.elapsed().as_secs_f64()
        );
        assert!(
            failures.is_empty(),
            "{} failed rows:\n{}",
            failures.len(),
            failures
                .iter()
                .take(20)
                .cloned()
                .collect::<Vec<_>>()
                .join("\n")
        );
        assert_eq!((rows, errors), expected, "{file}");
        assert_eq!(coverage.len(), functions, "{file}: {coverage:?}");
    }

    #[test]
    fn replay_values_f64() {
        replay(
            include_str!("../../tests/fixtures/values.tsv"),
            "values.tsv",
            replay_f64,
            (2941, 350),
            25,
        );
    }
    #[test]
    fn replay_values_f32() {
        replay(
            include_str!("../../tests/fixtures/values_f32.tsv"),
            "values_f32.tsv",
            generic_f32,
            (1994, 264),
            20,
        );
    }
}
