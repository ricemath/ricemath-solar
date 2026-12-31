//! Edge inputs: NaN, infinity, -0.0, the smallest and the largest numbers in each argument of each plain function,
//! and wrong lengths. The result is an error or a value without NaN, never a panic. The message names the function.

use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
use ricemath_solar::bulk::{FUNCTIONS, call_batch, function_by_id, function_by_name};
use ricemath_solar::cell_temperature::*;
use ricemath_solar::clearsky::*;
use ricemath_solar::decomposition::*;
use ricemath_solar::geometry::*;
use ricemath_solar::iam::*;
use ricemath_solar::position::*;
use ricemath_solar::single_diode::*;
use ricemath_solar::time::*;
use ricemath_solar::transposition::*;
use ricemath_solar::whole_task::{ClearSky, Panel, panel_energy_day};
use ricemath_solar::{Geocentric, Site, delta_t::delta_t, spa_geocentric, spa_topocentric};
use std::panic::catch_unwind;

const SPECIAL: [f64; 12] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    0.0,
    -0.0,
    5.0e-324,
    -5.0e-324,
    f64::MIN_POSITIVE,
    f64::MAX,
    f64::MIN,
    1.0,
    -1.0,
];

/// Runs the call; a panic gives the name of the function.
fn run<R: Debug, E: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> Result<R, E>) {
    let result = catch_unwind(AssertUnwindSafe(call));
    let result = result.unwrap_or_else(|_| panic!("panic in {name}{a:?}"));
    if let Ok(value) = result {
        assert!(
            !a.iter().any(|x| x.is_nan()),
            "{name}{a:?}: NaN was accepted"
        );
        let text = format!("{value:?}");
        assert!(!text.contains("NaN"), "{name}{a:?} gave {text}");
    }
}

/// Puts each special value in each argument, alone and in two arguments at the same time.
fn sweep<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    assert!(call(good).is_ok(), "{name}: the good input fails");
    for i in 0..N {
        for j in i..N {
            for x in SPECIAL {
                for y in SPECIAL {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    run(name, &a, || call(a));
                }
            }
        }
    }
}

macro_rules! sweeps {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep(stringify!($name), [$($good),+], |[$($a),+]| $call);)+
    };
}

fn site(
    [
        latitude,
        longitude,
        elevation,
        pressure,
        temperature,
        atmospheric_refraction,
    ]: [f64; 6],
) -> Site {
    Site {
        latitude,
        longitude,
        elevation,
        pressure,
        temperature,
        atmospheric_refraction,
    }
}

#[test]
fn cell_temperature_functions() {
    sweeps! {
        sandia_module_temperature(p = 800.0, t = 20.0, w = 2.0, a = -3.47, b = -0.0594) => sandia_module_temperature(p, t, w, a, b);
        sandia_cell_temperature(p = 800.0, t = 20.0, w = 2.0, a = -3.47, b = -0.0594, d = 3.0) => sandia_cell_temperature(p, t, w, a, b, d);
        faiman_temperature(p = 800.0, t = 20.0, w = 2.0, u0 = 25.0, u1 = 6.84) => faiman_temperature(p, t, w, u0, u1);
        pvsyst_temperature(p = 800.0, t = 20.0, w = 2.0, uc = 29.0, uv = 0.0, e = 0.15, al = 0.9) => pvsyst_temperature(p, t, w, uc, uv, e, al);
        ross_temperature(p = 800.0, t = 20.0, n = 45.0) => ross_temperature(p, t, n);
        noct_simple_temperature(p = 800.0, t = 20.0, n = 45.0, e = 0.15, ta = 0.9) => noct_simple_temperature(p, t, n, e, ta);
        generic_linear_temperature(p = 800.0, t = 20.0, w = 2.0, u = 25.0, d = 6.84, e = 0.15, al = 0.9) => generic_linear_temperature(p, t, w, u, d, e, al);
    }
}

#[test]
fn clearsky_and_decomposition_functions() {
    sweeps! {
        haurwitz_ghi(z = 40.0) => haurwitz_ghi(z);
        ineichen_perez(z = 40.0, m = 1.3, l = 3.0, h = 0.0, e = 1361.0) => ineichen_perez(z, m, l, h, e);
        clearness_index(g = 500.0, z = 40.0, e = 1361.0) => clearness_index(g, z, e);
        erbs_diffuse_fraction(k = 0.5) => erbs_diffuse_fraction(k);
        erbs(g = 500.0, z = 40.0, e = 1361.0) => erbs(g, z, e);
        boland_diffuse_fraction(k = 0.5, a = 7.997, b = -0.586) => boland_diffuse_fraction(k, a, b);
        boland(g = 500.0, z = 40.0, e = 1361.0, a = 7.997, b = -0.586) => boland(g, z, e, a, b);
        orgill_hollands_diffuse_fraction(k = 0.5) => orgill_hollands_diffuse_fraction(k);
        orgill_hollands(g = 500.0, z = 40.0, e = 1361.0) => orgill_hollands(g, z, e);
        closure_dni(g = 500.0, d = 100.0, z = 40.0) => closure_dni(g, d, z);
        closure_ghi(n = 600.0, d = 100.0, z = 40.0) => closure_ghi(n, d, z);
        closure_dhi(g = 500.0, n = 600.0, z = 40.0) => closure_dhi(g, n, z);
        clearsky_index(g = 500.0, c = 800.0, m = 2.0) => clearsky_index(g, c, m);
        airmass_kasten1966(z = 40.0) => airmass_kasten1966(z);
        disc_kn(k = 0.5, m = 1.2) => disc_kn(k, m);
        disc(g = 500.0, z = 40.0, i = 1361.0, m = 1.2) => disc(g, z, i, m);
        delta_t(y = 2020.0) => delta_t(y);
    }
}

#[test]
fn geometry_and_iam_functions() {
    sweeps! {
        cos_angle_of_incidence(a = 30.0, b = 180.0, c = 40.0, d = 170.0) => cos_angle_of_incidence(a, b, c, d);
        relative_air_mass(z = 40.0) => relative_air_mass(z);
        absolute_air_mass(m = 1.5, p = 101_325.0) => absolute_air_mass(m, p);
        extraterrestrial_irradiance(d = 100.0, s = 1361.0) => extraterrestrial_irradiance(d, s);
        tracker_ideal_rotation(z = 40.0, a = 170.0, t = 0.0, x = 180.0) => tracker_ideal_rotation(z, a, t, x);
        tracker_rotation(z = 40.0, a = 170.0, t = 0.0, x = 180.0, m = 60.0, g = 0.4) => tracker_rotation(z, a, t, x, m, g, true);
        tracker_surface(r = 10.0, t = 0.0, x = 180.0) => tracker_surface(r, t, x);
        profile_angle(z = 40.0, a = 170.0, s = 180.0) => profile_angle(z, a, s);
        masking_angle(t = 30.0, g = 0.4, h = 0.5) => masking_angle(t, g, h);
        row_shaded_fraction(p = 20.0, t = 30.0, g = 0.4) => row_shaded_fraction(p, t, g);
        masked_sky_view_factor(t = 30.0, m = 10.0) => masked_sky_view_factor(t, m);
        ashrae_iam(a = 30.0, b = 0.05) => ashrae_iam(a, b);
        martin_ruiz_iam(a = 30.0, r = 0.16) => martin_ruiz_iam(a, r);
        physical_iam(a = 30.0, n = 1.526, k = 4.0, l = 0.002) => physical_iam(a, n, k, l);
        schlick_iam(a = 30.0) => schlick_iam(a);
        sapm_iam(a = 30.0, b0 = 1.0, b1 = -0.002_438, b2 = 0.000_310_3, b3 = -1.246e-5, b4 = 2.11e-7, b5 = -1.36e-9)
            => sapm_iam(a, &[b0, b1, b2, b3, b4, b5]);
        table_iam(a = 30.0, x0 = 0.0, x1 = 45.0, x2 = 90.0, y0 = 1.0, y1 = 0.9, y2 = 0.5)
            => table_iam(a, &[x0, x1, x2], &[y0, y1, y2]);
    }
}

#[test]
fn transposition_functions() {
    sweeps! {
        beam_component(a = 30.0, b = 180.0, c = 40.0, d = 170.0, n = 800.0) => beam_component(a, b, c, d, n);
        ground_diffuse(t = 30.0, g = 500.0, l = 0.25) => ground_diffuse(t, g, l);
        isotropic_sky_diffuse(t = 30.0, d = 100.0) => isotropic_sky_diffuse(t, d);
        king_sky_diffuse(t = 30.0, z = 40.0, g = 500.0, d = 100.0) => king_sky_diffuse(t, z, g, d);
        klucher_sky_diffuse(t = 30.0, a = 180.0, z = 40.0, s = 170.0, g = 500.0, d = 100.0) => klucher_sky_diffuse(t, a, z, s, g, d);
        hay_davies_sky_diffuse(t = 30.0, a = 180.0, z = 40.0, s = 170.0, n = 600.0, d = 100.0, e = 1361.0)
            => hay_davies_sky_diffuse(t, a, z, s, n, d, e);
        reindl_sky_diffuse(t = 30.0, a = 180.0, z = 40.0, s = 170.0, n = 600.0, g = 500.0, d = 100.0, e = 1361.0)
            => reindl_sky_diffuse(t, a, z, s, n, g, d, e);
        perez_sky_diffuse(t = 30.0, a = 180.0, z = 40.0, s = 170.0, n = 600.0, d = 100.0, e = 1361.0, m = 1.2)
            => perez_sky_diffuse(t, a, z, s, n, d, e, m);
        perez_components(t = 30.0, a = 180.0, z = 40.0, s = 170.0, n = 600.0, d = 100.0, e = 1361.0, m = 1.2)
            => perez_components(t, a, z, s, n, d, e, m);
    }
}

#[test]
fn single_diode_functions() {
    sweeps! {
        current_at_voltage(v = 20.0, il = 5.0, i0 = 1.0e-9, a = 1.5, rs = 0.3, rsh = 500.0) => current_at_voltage(v, il, i0, a, rs, rsh);
        voltage_at_current(i = 3.0, il = 5.0, i0 = 1.0e-9, a = 1.5, rs = 0.3, rsh = 500.0) => voltage_at_current(i, il, i0, a, rs, rsh);
        open_circuit_voltage(il = 5.0, i0 = 1.0e-9, a = 1.5, rs = 0.3, rsh = 500.0) => open_circuit_voltage(il, i0, a, rs, rsh);
        short_circuit_current(il = 5.0, i0 = 1.0e-9, a = 1.5, rs = 0.3, rsh = 500.0) => short_circuit_current(il, i0, a, rs, rsh);
        max_power_point(il = 5.0, i0 = 1.0e-9, a = 1.5, rs = 0.3, rsh = 500.0) => max_power_point(il, i0, a, rs, rsh);
        desoto_parameters(s = 1000.0, t = 25.0, al = 0.005, a = 1.5, il = 5.0, i0 = 1.0e-9, rsh = 500.0, rs = 0.3, eg = 1.121, de = -0.000_267_7)
            => desoto_parameters(s, t, al, a, il, i0, rsh, rs, eg, de);
    }
}

#[test]
fn position_and_time_functions() {
    sweeps! {
        analytic_sun_position(l = 40.0, d = 10.0, h = 15.0) => analytic_sun_position(l, d, h);
        daily_extraterrestrial_horizontal(l = 40.0, d = 10.0, e = 1361.0) => daily_extraterrestrial_horizontal(l, d, e);
        hour_angle(u = 12.0, l = -105.0, e = 0.1) => hour_angle(u, l, e);
        sunset_hour_angle(l = 40.0, d = 10.0) => sunset_hour_angle(l, d);
        unix_to_julian_day(s = 1.7e9) => unix_to_julian_day(s);
        julian_day_fraction(d = 15.5) => julian_day(2020, 6, d);
        spa_geocentric(j = 2_451_545.0, d = 64.0) => spa_geocentric(j, d);
        solar_position(j = 2_451_545.0, d = 64.0, a = 40.0, b = -105.0, c = 1830.0, p = 840.0, t = 11.0, r = 0.5667)
            => solar_position(j, d, &site([a, b, c, p, t, r]));
        sun_rise_transit_set(j = 2_451_544.5, d = 64.0, a = 40.0, b = -105.0, c = 1830.0, p = 840.0, t = 11.0, r = 0.5667)
            => sun_rise_transit_set(j, d, &site([a, b, c, p, t, r]));
        spa_topocentric_site(a = 40.0, b = -105.0, c = 1830.0, p = 840.0, t = 11.0, r = 0.5667)
            => spa_topocentric(&spa_geocentric(2_451_545.0, 64.0).unwrap(), &site([a, b, c, p, t, r]));
    }
}

#[test]
fn spa_topocentric_geocentric_fields() {
    // The topocentric part reads only these four fields of the geocentric value; the others are not used.
    let g = spa_geocentric(2_451_545.0, 64.0).unwrap();
    let here = site([40.0, -105.0, 1830.0, 840.0, 11.0, 0.5667]);
    sweep(
        "spa_topocentric",
        [
            g.right_ascension,
            g.declination,
            g.radius_vector,
            g.apparent_sidereal_time,
        ],
        |f| {
            spa_topocentric(
                &Geocentric {
                    right_ascension: f[0],
                    declination: f[1],
                    radius_vector: f[2],
                    apparent_sidereal_time: f[3],
                    ..g
                },
                &here,
            )
        },
    );
}

#[test]
fn panel_energy_day_special_numbers() {
    sweeps! {
        panel_energy_day(u = -7.0, a = 40.0, b = -105.0, c = 1830.0, p = 840.0, t = 11.0, r = 0.5667,
            tilt = 30.0, az = 180.0, area = 1.6, eff = 0.2, lt = 3.0, al = 0.2, sc = 1361.0, dt = 69.0)
            => panel_energy_day(
                2020, 6, 15, u,
                &site([a, b, c, p, t, r]),
                &Panel { tilt, azimuth: az, area_m2: area, efficiency: eff },
                &ClearSky { linke_turbidity: lt, albedo: al, solar_constant: sc, delta_t: dt },
                24,
            );
    }
}

#[test]
fn whole_number_arguments() {
    let good = site([40.0, -105.0, 1830.0, 840.0, 11.0, 0.5667]);
    let panel = Panel {
        tilt: 30.0,
        azimuth: 180.0,
        area_m2: 1.6,
        efficiency: 0.2,
    };
    let sky = ClearSky {
        linke_turbidity: 3.0,
        albedo: 0.2,
        solar_constant: 1361.0,
        delta_t: 69.0,
    };
    assert!(panel_energy_day(2020, 6, 15, -7.0, &good, &panel, &sky, 24).is_ok());
    assert!(julian_day(2020, 6, 15.5).is_ok());
    let years = [0, -1, i32::MIN, i32::MAX, 2020];
    let small = [0_u32, 1, 6, 12, 13, 31, 32, u32::MAX];
    let days = [
        0.0,
        15.5,
        31.0,
        32.0,
        -1.0,
        f64::NAN,
        f64::INFINITY,
        f64::MAX,
    ];
    for y in years {
        for m in small {
            for d in days {
                run("julian_day", &[f64::from(y), f64::from(m), d], || {
                    julian_day(y, m, d)
                });
            }
            for d in small {
                for s in small {
                    run(
                        "panel_energy_day",
                        &[f64::from(y), f64::from(m), f64::from(d), f64::from(s)],
                        || panel_energy_day(y, m, d, -7.0, &good, &panel, &sky, s),
                    );
                }
                run(
                    "panel_energy_day",
                    &[f64::from(y), f64::from(m), f64::from(d)],
                    || panel_energy_day(y, m, d, -7.0, &good, &panel, &sky, 0),
                );
            }
        }
    }
    for steps in [0_u32, 1, 23, 24, 86_400, 86_401, u32::MAX] {
        run("panel_energy_day", &[f64::from(steps)], || {
            panel_energy_day(2020, 6, 15, -7.0, &good, &panel, &sky, steps)
        });
    }
}

#[test]
fn wrong_lengths_and_empty_lists() {
    run("table_iam", &[], || table_iam(30.0, &[], &[]));
    run("table_iam", &[], || table_iam(30.0, &[0.0, 90.0], &[1.0]));
    run("table_iam", &[], || {
        table_iam(30.0, &[0.0], &[1.0, 2.0, 3.0])
    });
    run("table_iam", &[], || {
        table_iam(30.0, &[90.0, 0.0], &[1.0, 0.5])
    });
    assert!(table_iam(30.0, &[], &[]).is_err());
    assert!(table_iam(30.0, &[0.0, 90.0], &[1.0]).is_err());
    let mut status = [0_i32; 0];
    assert!(call_batch(0, &[], &mut [], &mut status).is_err());
    assert!(function_by_id(0).is_none());
    assert!(function_by_id(u32::MAX).is_none());
    assert!(function_by_name("").is_none());
    assert!(function_by_name("no_such_function").is_none());
}

#[test]
fn bulk_calls_with_special_numbers() {
    for f in FUNCTIONS {
        let inputs = f.inputs.len();
        for shift in 0..SPECIAL.len() {
            let columns: Vec<Vec<f64>> = (0..inputs)
                .map(|k| {
                    (0..SPECIAL.len())
                        .map(|r| SPECIAL[(r + shift * (k % 2)) % SPECIAL.len()])
                        .collect()
                })
                .collect();
            let refs: Vec<&[f64]> = columns.iter().map(Vec::as_slice).collect();
            let mut out: Vec<Vec<f64>> = vec![vec![0.0; SPECIAL.len()]; f.outputs.len()];
            let mut mut_refs: Vec<&mut [f64]> = out.iter_mut().map(Vec::as_mut_slice).collect();
            let mut status = vec![0_i32; SPECIAL.len()];
            let name = f.name;
            let result = catch_unwind(AssertUnwindSafe(|| {
                call_batch(f.id, &refs, &mut mut_refs, &mut status)
            }));
            assert!(result.is_ok(), "panic in bulk {name}");
            drop(mut_refs);
            if result.unwrap().is_ok() {
                for (row, code) in status.iter().enumerate() {
                    if *code == 0 {
                        for column in &out {
                            assert!(
                                !column[row].is_nan(),
                                "bulk {name} row {row}: NaN with no error"
                            );
                        }
                    }
                }
            }
        }
        // Wrong numbers of columns and rows.
        let mut status = [0_i32; 2];
        let none: [&[f64]; 0] = [];
        assert!(
            call_batch(f.id, &none, &mut [], &mut status).is_err(),
            "bulk {}",
            f.name
        );
    }
}

// not here: batch_kernel: a text with no numbers (its text is pinned in tests/batch.rs)
// not here: force_scalar_kernel: switches the kernel; it has no numbers to test (tests/batch.rs)
// not here: exact: a method that builds a value with no errors (tests/uncertain.rs)
// not here: into_angles: a method of a value type with no numbers to test
// not here: into_components: a method of a value type with no numbers to test
// not here: into_output: a method of a value type with no numbers to test
// not here: error_kind: reads the kind of an error: no numbers to test
// not here: error_kind_name: gives a text
// not here: note_text: gives a text
// not here: version: gives a text
// not here: bulk_call: C name of call_batch (tested above, bulk_calls_with_special_numbers)
// not here: bulk_call_stats: C name of call_batch_stats (tests/bulk_statistics_rust.rs)
// not here: bulk_function_id: C name of function_by_id (tested above, wrong_lengths_and_empty_lists)
// not here: bulk_stats_merge: merges counters of statistics (tests/bulk_statistics_rust.rs)
// not here: call_batch_stats: statistics call, tested in tests/bulk_statistics_rust.rs
