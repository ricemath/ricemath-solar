//! Property tests with a fixed seed: laws, symmetry and round trips. A failure gives the seed case.

use ricemath_solar::bulk::{call_batch, function_by_name};
use ricemath_solar::cell_temperature::{faiman_temperature, ross_temperature};
use ricemath_solar::clearsky::{haurwitz_ghi, haurwitz_ghi_u};
use ricemath_solar::decomposition::{closure_dhi, closure_dni, closure_ghi, erbs_diffuse_fraction};
use ricemath_solar::geometry::{absolute_air_mass, cos_angle_of_incidence, relative_air_mass};
use ricemath_solar::iam::martin_ruiz_iam;
use ricemath_solar::position::{hour_angle, solar_position, sunset_hour_angle};
use ricemath_solar::single_diode::{current_at_voltage, short_circuit_current, voltage_at_current};
use ricemath_solar::transposition::{ground_diffuse, isotropic_sky_diffuse};
use ricemath_solar::uncertain::Measured;
use ricemath_solar::whole_task::{ClearSky, Panel, panel_energy_day};
use ricemath_solar::{Site, spa_geocentric, spa_topocentric, unix_to_julian_day};

const CASES: u32 = 2000;

/// The xorshift64 generator. Each test has its own fixed seed.
struct Random(u64);

impl Random {
    /// A number in `low..high`.
    fn number(&mut self, low: f64, high: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let top = u32::try_from(self.0 >> 32).unwrap();
        low + (high - low) * f64::from(top) / 4_294_967_296.0
    }
}

/// Runs a law with `N` random numbers in the given limits.
fn law<const N: usize>(seed: u64, limits: [(f64, f64); N], check: impl Fn([f64; N])) {
    let mut random = Random(seed);
    for _ in 0..CASES {
        check(limits.map(|(low, high)| random.number(low, high)));
    }
}

fn close(what: &str, got: f64, want: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance * want.abs().max(1.0e-300),
        "{what}: {got:e}, not {want:e}"
    );
}

/// Same as `close`, with an absolute tolerance for values near 0.
fn near(what: &str, got: f64, want: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance,
        "{what}: {got:e}, not {want:e}"
    );
}

#[test]
fn time_is_linear_in_seconds() {
    law(1, [(-1.0e9, 4.0e9), (-1.0e6, 1.0e6)], |[s, d]| {
        let a = unix_to_julian_day(s).unwrap();
        let b = unix_to_julian_day(s + d).unwrap();
        near("julian day difference", b - a, d / 86_400.0, 1.0e-9);
    });
}

#[test]
fn closure_functions_are_inverse_functions() {
    law(
        2,
        [(0.0, 1000.0), (0.0, 300.0), (0.0, 80.0)],
        |[dni, dhi, z]| {
            let ghi = closure_ghi(dni, dhi, z).unwrap();
            near("dni", closure_dni(ghi, dhi, z).unwrap(), dni, 1.0e-9);
            near("dhi", closure_dhi(ghi, dni, z).unwrap(), dhi, 1.0e-9);
        },
    );
}

#[test]
fn diffuse_fraction_is_a_fraction() {
    law(3, [(0.0, 1.0)], |[k]| {
        let f = erbs_diffuse_fraction(k).unwrap();
        assert!((0.0..=1.0).contains(&f), "erbs fraction {f} for {k}");
    });
}

#[test]
fn air_mass_grows_with_zenith_and_pressure_scales_it() {
    law(
        4,
        [(0.0, 85.0), (0.0, 5.0), (80_000.0, 105_000.0)],
        |[z, dz, p]| {
            let low = relative_air_mass(z).unwrap();
            let high = relative_air_mass((z + dz).min(89.0).max(z)).unwrap();
            assert!(high >= low, "air mass falls from {z} to {}", z + dz);
            let one = absolute_air_mass(low, p).unwrap();
            let two = absolute_air_mass(low, 2.0 * p).unwrap();
            close("pressure scale", two, 2.0 * one, 1.0e-12);
        },
    );
}

#[test]
fn flat_surface_sees_the_zenith_angle() {
    law(
        5,
        [(0.0, 360.0), (0.0, 85.0), (0.0, 360.0)],
        |[surface_azimuth, z, a]| {
            let c = cos_angle_of_incidence(0.0, surface_azimuth, z, a).unwrap();
            near("cos aoi", c, z.to_radians().cos(), 1.0e-12);
        },
    );
}

#[test]
fn incidence_is_symmetric_in_the_azimuth_difference() {
    law(
        6,
        [(0.0, 90.0), (0.0, 85.0), (0.0, 180.0), (0.0, 90.0)],
        |[t, z, a, d]| {
            let left = cos_angle_of_incidence(t, a, z, a + d).unwrap();
            let right = cos_angle_of_incidence(t, a + d, z, a).unwrap();
            near("cos aoi", left, right, 1.0e-12);
        },
    );
}

#[test]
fn incidence_modifier_does_not_grow_with_the_angle() {
    law(7, [(0.0, 85.0), (0.0, 5.0), (0.05, 0.3)], |[a, d, r]| {
        let low = martin_ruiz_iam(a, r).unwrap();
        let high = martin_ruiz_iam(a + d, r).unwrap();
        assert!(high <= low + 1.0e-12, "iam grows from {a} to {}", a + d);
    });
}

#[test]
fn clear_sky_ghi_does_not_grow_with_the_zenith() {
    law(8, [(0.0, 88.0), (0.0, 1.0)], |[z, d]| {
        let low = haurwitz_ghi(z).unwrap();
        let high = haurwitz_ghi(z + d).unwrap();
        assert!(high <= low, "ghi grows from {z} to {}", z + d);
    });
}

#[test]
fn isotropic_diffuse_follows_the_sky_view() {
    law(
        9,
        [(0.0, 180.0), (0.0, 400.0), (0.0, 1.0)],
        |[t, dhi, albedo]| {
            let flat = isotropic_sky_diffuse(0.0, dhi).unwrap();
            close("flat surface", flat, dhi, 1.0e-12);
            let sky = isotropic_sky_diffuse(t, dhi).unwrap();
            assert!(
                (-1.0e-12..=dhi + 1.0e-12).contains(&sky),
                "sky diffuse {sky} for {t}"
            );
            let one = ground_diffuse(t, 500.0, albedo).unwrap();
            let two = ground_diffuse(t, 1000.0, albedo).unwrap();
            close("ground scale", two, 2.0 * one, 1.0e-12);
        },
    );
}

#[test]
fn cell_temperature_models_are_linear_in_the_irradiance() {
    law(
        10,
        [(0.0, 1000.0), (-20.0, 40.0), (0.0, 10.0), (40.0, 50.0)],
        |[p, t, w, n]| {
            let rise = ross_temperature(p, t, n).unwrap() - t;
            let double = ross_temperature(2.0 * p, t, n).unwrap() - t;
            near("ross", double, 2.0 * rise, 1.0e-9);
            let rise = faiman_temperature(p, t, w, 25.0, 6.84).unwrap() - t;
            let double = faiman_temperature(2.0 * p, t, w, 25.0, 6.84).unwrap() - t;
            near("faiman", double, 2.0 * rise, 1.0e-9);
        },
    );
}

#[test]
fn diode_voltage_and_current_are_inverse_functions() {
    law(
        11,
        [
            (0.0, 0.8),
            (3.0, 10.0),
            (1.0e-11, 1.0e-8),
            (1.0, 2.0),
            (0.1, 0.5),
            (100.0, 1000.0),
        ],
        |[x, il, i0, a, rs, rsh]| {
            let isc = short_circuit_current(il, i0, a, rs, rsh).unwrap();
            assert!(
                isc <= il * (1.0 + 1.0e-9),
                "short circuit current {isc} above {il}"
            );
            let i = x * isc;
            let v = voltage_at_current(i, il, i0, a, rs, rsh).unwrap();
            let back = current_at_voltage(v, il, i0, a, rs, rsh).unwrap();
            near("current", back, i, 1.0e-7 * il);
        },
    );
}

#[test]
fn sunset_hour_angle_is_symmetric_and_the_hour_angle_is_linear() {
    law(
        12,
        [(-60.0, 60.0), (-23.0, 23.0), (-180.0, 150.0), (0.0, 10.0)],
        |[l, d, lon, e]| {
            let a = sunset_hour_angle(l, d).unwrap();
            let b = sunset_hour_angle(-l, -d).unwrap();
            near("sunset hour angle", a, b, 1.0e-9);
            let h = hour_angle(12.0, lon, e).unwrap();
            let h2 = hour_angle(13.0, lon, e).unwrap();
            near("hour step", (h2 - h).rem_euclid(360.0), 15.0, 1.0e-9);
        },
    );
}

#[test]
fn solar_position_is_the_two_steps_together() {
    law(
        13,
        [(-60.0, 60.0), (-180.0, 180.0), (2_451_545.0, 2_460_000.0)],
        |[lat, lon, jd]| {
            let site = Site {
                latitude: lat,
                longitude: lon,
                elevation: 100.0,
                pressure: 1000.0,
                temperature: 15.0,
                atmospheric_refraction: 0.5667,
            };
            let whole = solar_position(jd, 69.0, &site).unwrap();
            let steps = spa_topocentric(&spa_geocentric(jd, 69.0).unwrap(), &site).unwrap();
            assert_eq!(whole, steps);
            assert!(
                (0.0..=360.0).contains(&whole.azimuth),
                "azimuth {}",
                whole.azimuth
            );
        },
    );
}

#[test]
fn panel_output_scales_with_the_area() {
    let site = Site {
        latitude: 48.0,
        longitude: 11.0,
        elevation: 500.0,
        pressure: 954.6,
        temperature: 12.0,
        atmospheric_refraction: 0.5667,
    };
    let sky = ClearSky {
        linke_turbidity: 3.0,
        albedo: 0.2,
        solar_constant: 1361.0,
        delta_t: 69.2,
    };
    law(
        14,
        [(0.0, 90.0), (1.0, 20.0), (0.1, 0.3), (1.0, 28.0)],
        |[tilt, area, eff, day]| {
            let panel = Panel {
                tilt,
                azimuth: 180.0,
                area_m2: area,
                efficiency: eff,
            };
            let big = Panel {
                area_m2: 2.0 * area,
                ..panel
            };
            let a = panel_energy_day(2026, 6, day as u32, 1.0, &site, &panel, &sky, 24).unwrap();
            let b = panel_energy_day(2026, 6, day as u32, 1.0, &site, &big, &sky, 24).unwrap();
            close("output", b.output_kwh, 2.0 * a.output_kwh, 1.0e-12);
            close("plane energy", b.plane_energy, a.plane_energy, 1.0e-12);
        },
    );
}

#[test]
fn uncertain_form_keeps_the_value_and_has_a_non_negative_spread() {
    law(15, [(0.0, 88.0), (0.0, 2.0)], |[z, s]| {
        let plain = haurwitz_ghi(z).unwrap();
        let u = haurwitz_ghi_u(Measured::new(z, s).unwrap()).unwrap();
        assert_eq!(u.value.to_bits(), plain.to_bits());
        assert!(u.std_dev >= 0.0, "negative spread {}", u.std_dev);
    });
}

#[test]
fn bulk_call_gives_the_bits_of_the_plain_function() {
    let id = function_by_name("erbs_diffuse_fraction").unwrap().id;
    law(16, [(0.0, 1.0)], |[k]| {
        let mut out = [0.0];
        let mut status = [1_i32];
        call_batch(id, &[&[k]], &mut [&mut out[..]], &mut status).unwrap();
        assert_eq!(status, [0]);
        assert_eq!(
            out[0].to_bits(),
            erbs_diffuse_fraction(k).unwrap().to_bits()
        );
    });
}
