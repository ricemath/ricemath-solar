//! Additional SVERIF property checks; independent numerical oracles remain separate.
mod common;

use ricemath_solar::{
    Error, Site, relative_air_mass, solar_position, spa_geocentric, spa_topocentric,
};

/// D2.5: twenty fresh instants must give exactly the same composed SPA result.
#[test]
fn position_equals_parts_at_twenty_fresh_instants() {
    let fixture = common::Table::read::<f64>();
    let function = fixture.col("function");
    let site = Site {
        pressure: 1013.25,
        ..Site::default()
    };
    for index in 0..20 {
        let jd = 2_451_777.125 + f64::from(index) * 19.03125;
        let delta_t = 62.75_f64;
        for row in fixture
            .rows
            .iter()
            .filter(|r| r[function] == "solar_position")
        {
            let args = common::args::<f64>(&fixture, row);
            assert!(
                args[0].to_bits() != jd.to_bits() || args[1].to_bits() != delta_t.to_bits(),
                "point already in fixtures"
            );
        }
        let geocentric = spa_geocentric(jd, delta_t).unwrap();
        let expected = spa_topocentric(&geocentric, &site).unwrap();
        assert_eq!(solar_position(jd, delta_t, &site).unwrap(), expected);
    }
}

/// D3.10 and D1.9: both public errors are reachable and have useful display text.
#[test]
fn both_error_variants_are_reachable() {
    let invalid = relative_air_mass(f64::NAN).unwrap_err();
    assert!(
        matches!(invalid, Error::InvalidInput { name: "zenith", reason } if !reason.is_empty())
    );
    assert!(invalid.to_string().starts_with("invalid"));
    let absent = relative_air_mass(95.0_f64).unwrap_err();
    assert!(matches!(absent, Error::NoValue { reason } if !reason.is_empty()));
    assert_ne!(absent.to_string(), "");
}

/// D4.19: independent calls in two threads retain every topocentric result field.
#[test]
fn position_is_repeatable_across_threads() {
    let run = || {
        solar_position(
            2_451_777.125,
            62.75,
            &Site {
                pressure: 1013.25,
                ..Site::default()
            },
        )
        .unwrap()
    };
    let first = run();
    assert_eq!(first, run());
    assert_eq!(first, std::thread::spawn(run).join().unwrap());
    assert_eq!(first, std::thread::spawn(run).join().unwrap());
}

/// Keep the shared O/X/P replay contract exercised for both caller types.
#[test]
fn air_mass_replays_both_types() {
    assert!(common::replay::<f64, _>("relative_air_mass", |_, a| relative_air_mass(a[0])).0 > 0);
    assert!(common::replay::<f32, _>("relative_air_mass", |_, a| relative_air_mass(a[0])).0 > 0);
}

/// D3.12: the zero-filled default site identifies its first invalid field.
#[test]
fn default_site_names_pressure() {
    assert!(matches!(
        solar_position(2_451_777.125, 62.75, &Site::default()),
        Err(Error::InvalidInput {
            name: "pressure",
            ..
        })
    ));
}

/// D4.17: every tracker orientation must use a half-open azimuth range.
#[test]
fn tracker_surface_azimuth_is_below_360() {
    let (_, azimuth) = ricemath_solar::geometry::tracker_surface(0.0_f64, 30.0, 180.0).unwrap();
    assert!((0.0..360.0).contains(&azimuth), "azimuth={azimuth}");
}
