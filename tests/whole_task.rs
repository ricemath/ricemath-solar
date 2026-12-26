//! Tests of `ricemath_solar::whole_task::panel_energy_day`.

use ricemath_solar::whole_task::{ClearSky, Panel, panel_energy_day};

const fn panel(tilt: f64, azimuth: f64, area_m2: f64, efficiency: f64) -> Panel {
    Panel {
        tilt,
        azimuth,
        area_m2,
        efficiency,
    }
}

const fn sky(linke_turbidity: f64, albedo: f64, solar_constant: f64, delta_t: f64) -> ClearSky {
    ClearSky {
        linke_turbidity,
        albedo,
        solar_constant,
        delta_t,
    }
}
use ricemath_solar::{Error, Site};

const SITE: Site = Site {
    latitude: 48.0,
    longitude: 11.0,
    elevation: 500.0,
    pressure: 954.6,
    temperature: 12.0,
    atmospheric_refraction: 0.5667,
};

/// The worked values are printed with a limited number of digits, so the half of the last
/// printed digit (6e-4 here, the printed values have 3 to 4 decimals) is also allowed.
fn close(got: f64, want: f64, rel: f64) {
    assert!(
        (got - want).abs() <= rel * want.abs() || (got - want).abs() <= 6e-4,
        "got {got}, want {want}"
    );
}

fn call(
    m: u32,
    d: u32,
    tilt: f64,
    turb: f64,
    steps: u32,
) -> Result<ricemath_solar::whole_task::PanelEnergyDay, Error> {
    panel_energy_day(
        2026,
        m,
        d,
        1.0,
        &SITE,
        &panel(tilt, 180.0, 10.0, 0.2),
        &sky(turb, 0.2, 1361.0, 69.2),
        steps,
    )
}

#[test]
fn summer_example() {
    let r = call(6, 21, 30.0, 3.0, 1440).unwrap();
    close(r.beam, 7_152.971, 1e-6);
    close(r.sky_diffuse, 996.253, 1e-6);
    close(r.ground_reflected, 112.939, 1e-6);
    close(r.plane_energy, 8_262.164, 1e-6);
    close(r.horizontal_energy, 8_429.909, 1e-6);
    close(r.peak_irradiance, 1_028.098_6, 1e-6);
    close(r.peak_hour.unwrap(), 12.291_7, 1e-4);
    close(r.output_kwh, 16.524_33, 1e-6);
    close(
        call(6, 21, 30.0, 3.0, 288).unwrap().plane_energy,
        8_262.233,
        1e-6,
    );
}

#[test]
fn winter_example() {
    let r = call(12, 21, 60.0, 2.5, 1440).unwrap();
    close(r.beam, 4_224.028, 1e-6);
    close(r.sky_diffuse, 398.818, 1e-6);
    close(r.ground_reflected, 68.632, 1e-6);
    close(r.plane_energy, 4_691.478, 1e-6);
    close(r.horizontal_energy, 1_372.640, 1e-6);
    close(r.peak_irradiance, 863.815_7, 1e-6);
    close(r.peak_hour.unwrap(), 12.241_7, 1e-4);
    close(r.output_kwh, 9.382_956, 1e-6);
}

#[test]
fn fields_equal_the_direct_calls() {
    use ricemath_solar::*;
    let steps = 288_u32;
    let r = call(6, 21, 30.0, 3.0, steps).unwrap();
    let start = julian_day(2026, 6, 21.0).unwrap() - 1.0 / 24.0;
    let doy = julian_day(2026, 6, 21.0).unwrap() - julian_day(2026, 1, 1.0).unwrap() + 1.0;
    let e0 = extraterrestrial_irradiance(doy, 1361.0).unwrap();
    let (mut b, mut d, mut g, mut h) = (0.0, 0.0, 0.0, 0.0);
    for k in 0..steps {
        let f = (f64::from(k) + 0.5) / f64::from(steps);
        let p = solar_position(start + f, 69.2, &SITE).unwrap();
        if p.zenith >= 90.0 {
            continue;
        }
        let am = absolute_air_mass(relative_air_mass(p.zenith).unwrap(), 95460.0).unwrap();
        let c = ineichen_perez(p.zenith, am, 3.0, 500.0, e0).unwrap();
        b += beam_component(30.0, 180.0, p.zenith, p.azimuth, c.dni).unwrap();
        d += hay_davies_sky_diffuse(30.0, 180.0, p.zenith, p.azimuth, c.dni, c.dhi, e0).unwrap();
        g += ground_diffuse(30.0, c.ghi, 0.2).unwrap();
        h += c.ghi;
    }
    let hours = 24.0 / f64::from(steps);
    assert_eq!(r.beam.to_bits(), (b * hours).to_bits());
    assert_eq!(r.sky_diffuse.to_bits(), (d * hours).to_bits());
    assert_eq!(r.ground_reflected.to_bits(), (g * hours).to_bits());
    assert_eq!(r.horizontal_energy.to_bits(), (h * hours).to_bits());
    assert_eq!(r.plane_energy.to_bits(), ((b + d + g) * hours).to_bits());
}

#[test]
fn polar_night_is_not_an_error() {
    let site = Site {
        latitude: 80.0,
        ..SITE
    };
    let r = panel_energy_day(
        2026,
        12,
        21,
        0.0,
        &site,
        &panel(30.0, 180.0, 10.0, 0.2),
        &sky(3.0, 0.2, 1361.0, 69.2),
        24,
    )
    .unwrap();
    assert_eq!(r.plane_energy, 0.0);
    assert_eq!(r.peak_hour, None);
    assert_eq!(r.sun_hours, 0.0);
}

type Case = (&'static str, fn(f64, &mut Panel, &mut ClearSky, &mut f64));

fn run(offset: f64, panel: &Panel, sky: &ClearSky, steps: u32) -> &'static str {
    match panel_energy_day(2026, 6, 21, offset, &SITE, panel, sky, steps) {
        Err(Error::InvalidInput { name, .. }) => name,
        _ => "none",
    }
}

fn date_name(y: i32, m: u32, d: u32) -> &'static str {
    let panel = panel(30.0, 180.0, 10.0, 0.2);
    let sky = sky(3.0, 0.2, 1361.0, 69.2);
    match panel_energy_day(y, m, d, 1.0, &SITE, &panel, &sky, 24) {
        Err(Error::InvalidInput { name, .. }) => name,
        _ => "none",
    }
}

#[test]
fn bad_steps_and_dates() {
    let panel = panel(30.0, 180.0, 10.0, 0.2);
    let sky = sky(3.0, 0.2, 1361.0, 69.2);
    assert_eq!(run(1.0, &panel, &sky, 23), "steps");
    assert_eq!(run(1.0, &panel, &sky, 86_401), "steps");
    assert_eq!(date_name(2026, 13, 21), "month");
    assert_eq!(date_name(2026, 2, 30), "day");
    assert_eq!(date_name(7000, 2, 3), "year");
}

#[test]
fn bad_values_name_the_argument() {
    let cases: [Case; 9] = [
        ("utc_offset_hours", |v, _, _, o| *o = v),
        ("tilt", |v, p, _, _| p.tilt = v),
        ("azimuth", |v, p, _, _| p.azimuth = v),
        ("area_m2", |v, p, _, _| p.area_m2 = v),
        ("efficiency", |v, p, _, _| p.efficiency = v),
        ("linke_turbidity", |v, _, s, _| s.linke_turbidity = v),
        ("albedo", |v, _, s, _| s.albedo = v),
        ("solar_constant", |v, _, s, _| s.solar_constant = v),
        ("delta_t", |v, _, s, _| s.delta_t = v),
    ];
    // One value outside the range of each argument, then NaN and the two infinities.
    let outside = [14.5, 181.0, 361.0, 0.0, 1.5, 0.5, 1.5, 0.0, f64::NAN];
    for (i, (name, set)) in cases.iter().enumerate() {
        for v in [outside[i], f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let mut panel = panel(30.0, 180.0, 10.0, 0.2);
            let mut sky = sky(3.0, 0.2, 1361.0, 69.2);
            let mut offset = 1.0;
            set(v, &mut panel, &mut sky, &mut offset);
            let got = run(offset, &panel, &sky, 24);
            if *name == "delta_t" {
                assert_ne!(got, "none", "{name} {v}");
            } else {
                assert_eq!(got, *name, "{name} {v}");
            }
        }
    }
}
