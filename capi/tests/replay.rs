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

    // Pair results (tracker surface, analytic position) and sun times.
    macro_rules! pair_snapshot {
        ($($t:ty),+) => {$(
            impl Snapshot for ($t, $t) {
                fn marker() -> Self { (-1234.5, -1234.5) }
                fn bits(self) -> Vec<u64> {
                    vec![u64::from(self.0.to_bits()), u64::from(self.1.to_bits())]
                }
            }
        )+};
    }
    pair_snapshot!(f64, f32);
    struct_snapshot!(c::RmSolarSurfaceOrientation; surface_tilt, surface_azimuth);
    struct_snapshot!(c::RmSolarSurfaceOrientationF32; surface_tilt, surface_azimuth);
    struct_snapshot!(c::RmSolarAnalyticPosition; zenith, azimuth);
    struct_snapshot!(c::RmSolarAnalyticPositionF32; zenith, azimuth);
    struct_snapshot!(solar::position::SunTimes; transit, sunrise, sunset);
    struct_snapshot!(c::RmSolarSunTimes; transit, sunrise, sunset);

    // Scalar and component exports replayed from the independent tests/data fixtures.
    macro_rules! more_generic {
        (@dispatch $row:ident, $t:ty, f64) => {
            more_generic!(@list $row, $t, f64)
        };
        (@dispatch $row:ident, $t:ty, f32) => {
            more_generic!(@list $row, $t, f32)
        };
        (@list $row:ident, $t:ty, $form:ident) => {
            more_generic!(@go $row, $t, $form;
                cell_temperature::ross_temperature, rm_solar_ross_temperature, rm_solar_ross_temperature_f32; poa_global, temp_air, noct;
                cell_temperature::noct_simple_temperature, rm_solar_noct_simple_temperature, rm_solar_noct_simple_temperature_f32; poa_global, temp_air, noct, module_efficiency, transmittance_absorptance;
                cell_temperature::generic_linear_temperature, rm_solar_generic_linear_temperature, rm_solar_generic_linear_temperature_f32; poa_global, temp_air, wind_speed, u_const, du_wind, module_efficiency, absorptance;
                decomposition::boland, rm_solar_boland, rm_solar_boland_f32; ghi, zenith, dni_extra, a, b;
                decomposition::boland_diffuse_fraction, rm_solar_boland_diffuse_fraction, rm_solar_boland_diffuse_fraction_f32; clearness_index, a, b;
                decomposition::orgill_hollands_diffuse_fraction, rm_solar_orgill_hollands_diffuse_fraction, rm_solar_orgill_hollands_diffuse_fraction_f32; clearness_index;
                decomposition::orgill_hollands, rm_solar_orgill_hollands, rm_solar_orgill_hollands_f32; ghi, zenith, dni_extra;
                decomposition::closure_dni, rm_solar_closure_dni, rm_solar_closure_dni_f32; ghi, dhi, zenith;
                decomposition::closure_ghi, rm_solar_closure_ghi, rm_solar_closure_ghi_f32; dni, dhi, zenith;
                decomposition::closure_dhi, rm_solar_closure_dhi, rm_solar_closure_dhi_f32; ghi, dni, zenith;
                decomposition::clearsky_index, rm_solar_clearsky_index, rm_solar_clearsky_index_f32; ghi, clearsky_ghi, max_index;
                geometry::tracker_ideal_rotation, rm_solar_tracker_ideal_rotation, rm_solar_tracker_ideal_rotation_f32; solar_zenith, solar_azimuth, axis_tilt, axis_azimuth;
                geometry::profile_angle, rm_solar_profile_angle, rm_solar_profile_angle_f32; solar_zenith, solar_azimuth, surface_azimuth;
                geometry::masking_angle, rm_solar_masking_angle, rm_solar_masking_angle_f32; surface_tilt, gcr, slant_height;
                geometry::row_shaded_fraction, rm_solar_row_shaded_fraction, rm_solar_row_shaded_fraction_f32; profile_angle, surface_tilt, gcr;
                geometry::masked_sky_view_factor, rm_solar_masked_sky_view_factor, rm_solar_masked_sky_view_factor_f32; surface_tilt, masking_angle;
                iam::schlick_iam, rm_solar_schlick_iam, rm_solar_schlick_iam_f32; aoi;
                position::hour_angle, rm_solar_hour_angle, rm_solar_hour_angle_f32; hours_ut, longitude, equation_of_time;
                position::sunset_hour_angle, rm_solar_sunset_hour_angle, rm_solar_sunset_hour_angle_f32; latitude, declination;
                position::daily_extraterrestrial_horizontal, rm_solar_daily_extraterrestrial_horizontal, rm_solar_daily_extraterrestrial_horizontal_f32; latitude, declination, dni_extra;
                transposition::reindl_sky_diffuse, rm_solar_reindl_sky_diffuse, rm_solar_reindl_sky_diffuse_f32; surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni, ghi, dhi, dni_extra;
                transposition::klucher_sky_diffuse, rm_solar_klucher_sky_diffuse, rm_solar_klucher_sky_diffuse_f32; surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, ghi, dhi;
                transposition::king_sky_diffuse, rm_solar_king_sky_diffuse, rm_solar_king_sky_diffuse_f32; surface_tilt, solar_zenith, ghi, dhi;
            )
        };
        (@go $row:ident, $t:ty, f64; $($module:ident::$core:ident, $f64:ident, $f32:ident; $($arg:ident),+;)*) => {
            more_generic!(@call $row, $t; $($module::$core, $f64; $($arg),+;)*)
        };
        (@go $row:ident, $t:ty, f32; $($module:ident::$core:ident, $f64:ident, $f32:ident; $($arg:ident),+;)*) => {
            more_generic!(@call $row, $t; $($module::$core, $f32; $($arg),+;)*)
        };
        // Fixed-width files pad a shorter argument list with 0.0 columns.
        (@call $row:ident, $t:ty; $($module:ident::$core:ident, $c:ident; $($arg:ident),+;)*) => {
            match $row.function {
                $(stringify!($core) => {
                    let names = &[$(stringify!($arg)),+];
                    let mut args = unpadded($row, names.len()).iter().copied().map(<$t as Float>::from_f64);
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
    // Drop the 0.0 columns that pad a row past the function arity.
    fn unpadded<'r>(row: &'r Row<'_>, arity: usize) -> &'r [f64] {
        assert!(row.args.len() >= arity, "{}", row.function);
        assert!(
            row.args[arity..].iter().all(|v| *v == 0.0),
            "{}",
            row.function
        );
        &row.args[..arity]
    }
    fn more_generic_f64(row: &Row<'_>) -> (bool, bool) {
        more_generic!(@dispatch row, f64, f64)
    }
    fn more_generic_f32(row: &Row<'_>) -> (bool, bool) {
        more_generic!(@dispatch row, f32, f32)
    }

    // Exports with pointer, integer or pair arguments and results, for one float form.
    macro_rules! special {
        ($name:ident, $iam:ident, $t:ty, $generic:ident, $rot:ident, $surf:ident, $analytic:ident,
         $sapm:ident, $table:ident) => {
            fn $name(row: &Row<'_>) -> (bool, bool) {
                let a: Vec<$t> = row
                    .args
                    .iter()
                    .map(|v| <$t as Float>::from_f64(*v))
                    .collect();
                match row.function {
                    "tracker_rotation" => {
                        let names = &[
                            "solar_zenith",
                            "solar_azimuth",
                            "axis_tilt",
                            "axis_azimuth",
                            "max_angle",
                            "gcr",
                            "backtrack",
                        ];
                        assert_eq!(a.len(), names.len());
                        let back = i32::from(row.args[6] != 0.0);
                        check(
                            solar::geometry::tracker_rotation(
                                a[0],
                                a[1],
                                a[2],
                                a[3],
                                a[4],
                                a[5],
                                back != 0,
                            ),
                            names,
                            row.error,
                            |out, detail| {
                                // SAFETY: outputs are live disjoint locals, or detail is null.
                                unsafe {
                                    c::$rot(a[0], a[1], a[2], a[3], a[4], a[5], back, out, detail)
                                }
                            },
                        )
                    }
                    "tracker_surface" | "tracker_surface_azimuth" => {
                        assert_eq!(a.len(), 3);
                        check(
                            solar::geometry::tracker_surface(a[0], a[1], a[2]),
                            &["rotation", "axis_tilt", "axis_azimuth"],
                            row.error,
                            |out, detail| {
                                // SAFETY: outputs are live disjoint locals, or detail is null.
                                unsafe { c::$surf(a[0], a[1], a[2], out, detail) }
                            },
                        )
                    }
                    "analytic_sun_position" | "azimuth" => {
                        assert_eq!(a.len(), 3);
                        check(
                            solar::position::analytic_sun_position(a[0], a[1], a[2]),
                            &["latitude", "declination", "hour_angle"],
                            row.error,
                            |out, detail| {
                                // SAFETY: outputs are live disjoint locals, or detail is null.
                                unsafe { c::$analytic(a[0], a[1], a[2], out, detail) }
                            },
                        )
                    }
                    _ => $iam(row),
                }
            }
            fn $iam(row: &Row<'_>) -> (bool, bool) {
                let a: Vec<$t> = row
                    .args
                    .iter()
                    .map(|v| <$t as Float>::from_f64(*v))
                    .collect();
                match row.function {
                    "sapm_iam" => {
                        assert_eq!(a.len(), 7);
                        let b: [$t; 6] = a[1..7].try_into().unwrap();
                        check(
                            solar::iam::sapm_iam(a[0], &b),
                            &["aoi", "b"],
                            row.error,
                            |out, detail| {
                                // SAFETY: b holds six readable values; outputs are live disjoint locals.
                                unsafe { c::$sapm(a[0], b.as_ptr(), out, detail) }
                            },
                        )
                    }
                    "table_iam" => {
                        let n = (a.len() - 1) / 2;
                        assert_eq!(a.len(), 1 + 2 * n);
                        let (angles, values) = (&a[1..=n], &a[n + 1..]);
                        let len = u32::try_from(n).unwrap();
                        check(
                            solar::iam::table_iam(a[0], angles, values),
                            &["aoi", "angles", "angles_len", "values", "values_len"],
                            row.error,
                            |out, detail| {
                                // SAFETY: both slices are readable for len values; outputs are disjoint.
                                unsafe {
                                    c::$table(
                                        a[0],
                                        angles.as_ptr(),
                                        len,
                                        values.as_ptr(),
                                        len,
                                        out,
                                        detail,
                                    )
                                }
                            },
                        )
                    }
                    _ => $generic(row),
                }
            }
        };
    }
    special!(
        special_f64,
        iam_f64,
        f64,
        more_generic_f64,
        rm_solar_tracker_rotation,
        rm_solar_tracker_surface,
        rm_solar_analytic_sun_position,
        rm_solar_sapm_iam,
        rm_solar_table_iam
    );
    special!(
        special_f32,
        iam_f32,
        f32,
        more_generic_f32,
        rm_solar_tracker_rotation_f32,
        rm_solar_tracker_surface_f32,
        rm_solar_analytic_sun_position_f32,
        rm_solar_sapm_iam_f32,
        rm_solar_table_iam_f32
    );

    fn sun_times(row: &Row<'_>) -> (bool, bool) {
        let a = &row.args;
        assert_eq!(a.len(), 8);
        let s = site(&a[2..]);
        let cs = c::RmSolarSite::from(s);
        check(
            solar::position::sun_rise_transit_set(a[0], a[1], &s),
            &["jd_0h_ut", "delta_t", "site"],
            row.error,
            |out, detail| {
                // SAFETY: inputs and outputs are live disjoint locals, or detail is null.
                unsafe { c::rm_solar_sun_rise_transit_set(a[0], a[1], &raw const cs, out, detail) }
            },
        )
    }

    // Replay one tests/data fixture. Files with a header name the a<i>, variant and error
    // columns; the closure files have none and hold function, a, b, c, error.
    fn replay_data(text: &str, file: &str, run: fn(&Row<'_>) -> (bool, bool)) -> Vec<String> {
        let start = Instant::now();
        let mut header: Option<Vec<&str>> = None;
        let mut functions = BTreeMap::new();
        let mut failures = Vec::new();
        let (mut rows, mut errors) = (0, 0);
        for line in text
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let fields: Vec<_> = line.split('\t').collect();
            if fields[0] == "function" {
                header = Some(fields);
                continue;
            }
            let (variant, error, raw): (&str, &str, Vec<&str>) = match &header {
                Some(h) => {
                    assert_eq!(fields.len(), h.len(), "{file}");
                    let col = |n: &str| h.iter().position(|c| *c == n);
                    let raw = h
                        .iter()
                        .zip(&fields)
                        .filter(|(c, _)| c.starts_with('a') && c[1..].parse::<u32>().is_ok())
                        .map(|(_, v)| *v)
                        .collect();
                    (
                        col("variant").map_or("-", |k| fields[k]),
                        fields[col("error").unwrap()],
                        raw,
                    )
                }
                None => ("-", fields[4], fields[1..4].to_vec()),
            };
            // row_shading and sun_geometry name the rejected input without the kind.
            let error = if error == "-" || error == "NoValue" || error.starts_with("InvalidInput:")
            {
                error.to_owned()
            } else {
                format!("InvalidInput:{error}")
            };
            let row = Row {
                function: fields[0],
                variant,
                error: &error,
                args: raw
                    .iter()
                    .filter(|v| **v != "-")
                    .map(|v| v.parse::<f64>().unwrap())
                    .collect(),
            };
            let (is_error, ok) = run(&row);
            rows += 1;
            errors += usize::from(is_error);
            *functions.entry(fields[0]).or_insert(0) += 1;
            if !ok {
                failures.push(format!(
                    "{file} {} {} {} {:?}: C/core/fixture mismatch",
                    row.function, row.variant, row.error, row.args
                ));
            }
        }
        println!(
            "{file}: {rows} rows, {errors} errors, {functions:?}, {:.3}s",
            start.elapsed().as_secs_f64()
        );
        assert!(rows > 0, "{file}");
        failures
    }

    macro_rules! data {
        ($($file:literal),+) => {
            [$((concat!($file, ".tsv"), include_str!(concat!("../../tests/data/", $file, ".tsv")),
                concat!($file, "_f32.tsv"), include_str!(concat!("../../tests/data/", $file, "_f32.tsv")))),+]
        };
    }

    #[test]
    fn replay_data_fixtures_both_forms() {
        let start = Instant::now();
        let mut failures = Vec::new();
        for (f64_name, f64_text, f32_name, f32_text) in data!(
            "cell_temperature_more",
            "closure",
            "decomposition_more",
            "iam_more",
            "row_shading",
            "sun_geometry",
            "tracker",
            "transposition_more"
        ) {
            failures.extend(replay_data(f64_text, f64_name, special_f64));
            failures.extend(replay_data(f32_text, f32_name, special_f32));
        }
        failures.extend(replay_data(
            include_str!("../../tests/data/sun_times.tsv"),
            "sun_times.tsv",
            sun_times,
        ));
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
        assert!(start.elapsed().as_secs() < 60);
    }

    // Every numeric C export is replayed in the float form it has. The three exports
    // without a fixture row (error_kind, error_kind_name, version) take no float input;
    // capi/tests/checks.rs covers them.
    #[test]
    fn every_numeric_export_has_a_replay_fixture() {
        let source = include_str!("../src/lib.rs");
        let mut f64_names = std::collections::BTreeSet::new();
        let mut f32_names = std::collections::BTreeSet::new();
        let data_f64 = [
            include_str!("../../tests/fixtures/values.tsv"),
            include_str!("../../tests/data/cell_temperature_more.tsv"),
            include_str!("../../tests/data/closure.tsv"),
            include_str!("../../tests/data/decomposition_more.tsv"),
            include_str!("../../tests/data/iam_more.tsv"),
            include_str!("../../tests/data/row_shading.tsv"),
            include_str!("../../tests/data/sun_geometry.tsv"),
            include_str!("../../tests/data/tracker.tsv"),
            include_str!("../../tests/data/transposition_more.tsv"),
            include_str!("../../tests/data/sun_times.tsv"),
        ];
        let data_f32 = [
            include_str!("../../tests/fixtures/values_f32.tsv"),
            include_str!("../../tests/data/cell_temperature_more_f32.tsv"),
            include_str!("../../tests/data/closure_f32.tsv"),
            include_str!("../../tests/data/decomposition_more_f32.tsv"),
            include_str!("../../tests/data/iam_more_f32.tsv"),
            include_str!("../../tests/data/row_shading_f32.tsv"),
            include_str!("../../tests/data/sun_geometry_f32.tsv"),
            include_str!("../../tests/data/tracker_f32.tsv"),
            include_str!("../../tests/data/transposition_more_f32.tsv"),
        ];
        let names = |texts: &[&'static str]| -> std::collections::BTreeSet<&'static str> {
            texts
                .iter()
                .flat_map(|t| t.lines())
                .filter(|l| !l.starts_with('#'))
                .filter_map(|l| l.split('\t').next())
                .collect()
        };
        let (have_f64, have_f32) = (names(&data_f64), names(&data_f32));
        for word in source.split(|ch: char| !(ch.is_ascii_alphanumeric() || ch == '_')) {
            if let Some(name) = word.strip_prefix("rm_solar_") {
                match name.strip_suffix("_f32") {
                    Some(core) => f32_names.insert(core),
                    None => f64_names.insert(name),
                };
            }
        }
        let exempt = ["error_kind", "error_kind_name", "version"];
        let missing_f64: Vec<_> = f64_names
            .iter()
            .filter(|n| !exempt.contains(n) && !have_f64.contains(*n))
            .collect();
        let missing_f32: Vec<_> = f32_names
            .iter()
            .filter(|n| !have_f32.contains(*n))
            .collect();
        assert!(
            missing_f64.is_empty(),
            "f64 exports with no replay: {missing_f64:?}"
        );
        assert!(
            missing_f32.is_empty(),
            "f32 exports with no replay: {missing_f32:?}"
        );
        // 54 numeric f64 exports plus the three exempt ones; 48 f32 exports.
        assert_eq!(
            (f64_names.len(), f32_names.len()),
            (57, 48),
            "{f64_names:?} {f32_names:?}"
        );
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
