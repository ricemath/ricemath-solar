//! Tests of `ricemath_solar::whole_task::panel_energy_day`.

use ricemath_solar::whole_task::{ClearSky, Panel, panel_energy_day};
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
        &Panel::new(tilt, 180.0, 10.0, 0.2),
        &ClearSky::new(turb, 0.2, 1361.0, 69.2),
        steps,
    )
}

#[test]
fn summer_example() {
    let r = call(6, 21, 30.0, 3.0, 1440).unwrap();
    close(r.beam, 7152.971, 1e-6);
    close(r.sky_diffuse, 996.253, 1e-6);
    close(r.ground_reflected, 112.939, 1e-6);
    close(r.plane_energy, 8262.164, 1e-6);
    close(r.horizontal_energy, 8429.909, 1e-6);
    close(r.peak_irradiance, 1028.0986, 1e-6);
    close(r.peak_hour.unwrap(), 12.2917, 1e-4);
    close(r.output_kwh, 16.52433, 1e-6);
    close(
        call(6, 21, 30.0, 3.0, 288).unwrap().plane_energy,
        8262.233,
        1e-6,
    );
}

#[test]
fn winter_example() {
    let r = call(12, 21, 60.0, 2.5, 1440).unwrap();
    close(r.beam, 4224.028, 1e-6);
    close(r.sky_diffuse, 398.818, 1e-6);
    close(r.ground_reflected, 68.632, 1e-6);
    close(r.plane_energy, 4691.478, 1e-6);
    close(r.horizontal_energy, 1372.640, 1e-6);
    close(r.peak_irradiance, 863.8157, 1e-6);
    close(r.peak_hour.unwrap(), 12.2417, 1e-4);
    close(r.output_kwh, 9.382956, 1e-6);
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
        &Panel::new(30.0, 180.0, 10.0, 0.2),
        &ClearSky::new(3.0, 0.2, 1361.0, 69.2),
        24,
    )
    .unwrap();
    assert_eq!(r.plane_energy, 0.0);
    assert_eq!(r.peak_hour, None);
    assert_eq!(r.sun_hours, 0.0);
}

#[test]
fn bad_inputs_name_the_argument() {
    let bad = [f64::NAN, f64::INFINITY, f64::NEG_INFINITY];
    let panel = Panel::new(30.0, 180.0, 10.0, 0.2);
    let sky = ClearSky::new(3.0, 0.2, 1361.0, 69.2);
    let run = |y, m, d, o, p: Panel, s: ClearSky, n| panel_energy_day(y, m, d, o, &SITE, &p, &s, n);
    let name = |r: Result<_, Error>| match r {
        Err(Error::InvalidInput { name, .. }) => name,
        _ => "none",
    };
    assert_eq!(name(run(2026, 6, 21, 1.0, panel, sky, 23)), "steps");
    assert_eq!(name(run(2026, 6, 21, 1.0, panel, sky, 86_401)), "steps");
    assert_eq!(name(run(2026, 13, 21, 1.0, panel, sky, 24)), "month");
    assert_eq!(name(run(2026, 2, 30, 1.0, panel, sky, 24)), "day");
    assert_eq!(name(run(7000, 2, 3, 1.0, panel, sky, 24)), "year");
    assert_eq!(
        name(run(2026, 6, 21, 14.5, panel, sky, 24)),
        "utc_offset_hours"
    );
    assert_eq!(
        name(run(
            2026,
            6,
            21,
            1.0,
            Panel {
                tilt: 181.0,
                ..panel
            },
            sky,
            24
        )),
        "tilt"
    );
    assert_eq!(
        name(run(
            2026,
            6,
            21,
            1.0,
            Panel {
                azimuth: 361.0,
                ..panel
            },
            sky,
            24
        )),
        "azimuth"
    );
    assert_eq!(
        name(run(
            2026,
            6,
            21,
            1.0,
            Panel {
                area_m2: 0.0,
                ..panel
            },
            sky,
            24
        )),
        "area_m2"
    );
    assert_eq!(
        name(run(
            2026,
            6,
            21,
            1.0,
            Panel {
                efficiency: 1.5,
                ..panel
            },
            sky,
            24
        )),
        "efficiency"
    );
    assert_eq!(
        name(run(
            2026,
            6,
            21,
            1.0,
            panel,
            ClearSky {
                linke_turbidity: 0.5,
                ..sky
            },
            24
        )),
        "linke_turbidity"
    );
    assert_eq!(
        name(run(
            2026,
            6,
            21,
            1.0,
            panel,
            ClearSky { albedo: 1.5, ..sky },
            24
        )),
        "albedo"
    );
    assert_eq!(
        name(run(
            2026,
            6,
            21,
            1.0,
            panel,
            ClearSky {
                solar_constant: 0.0,
                ..sky
            },
            24
        )),
        "solar_constant"
    );
    for v in bad {
        assert_eq!(
            name(run(2026, 6, 21, v, panel, sky, 24)),
            "utc_offset_hours"
        );
        assert_eq!(
            name(run(2026, 6, 21, 1.0, Panel { tilt: v, ..panel }, sky, 24)),
            "tilt"
        );
        assert_eq!(
            name(run(
                2026,
                6,
                21,
                1.0,
                Panel {
                    azimuth: v,
                    ..panel
                },
                sky,
                24
            )),
            "azimuth"
        );
        assert_eq!(
            name(run(
                2026,
                6,
                21,
                1.0,
                Panel {
                    area_m2: v,
                    ..panel
                },
                sky,
                24
            )),
            "area_m2"
        );
        assert_eq!(
            name(run(
                2026,
                6,
                21,
                1.0,
                Panel {
                    efficiency: v,
                    ..panel
                },
                sky,
                24
            )),
            "efficiency"
        );
        assert_eq!(
            name(run(
                2026,
                6,
                21,
                1.0,
                panel,
                ClearSky {
                    linke_turbidity: v,
                    ..sky
                },
                24
            )),
            "linke_turbidity"
        );
        assert_eq!(
            name(run(
                2026,
                6,
                21,
                1.0,
                panel,
                ClearSky { albedo: v, ..sky },
                24
            )),
            "albedo"
        );
        assert_eq!(
            name(run(
                2026,
                6,
                21,
                1.0,
                panel,
                ClearSky {
                    solar_constant: v,
                    ..sky
                },
                24
            )),
            "solar_constant"
        );
        assert_ne!(
            name(run(
                2026,
                6,
                21,
                1.0,
                panel,
                ClearSky { delta_t: v, ..sky },
                24
            )),
            "none"
        );
    }
}
