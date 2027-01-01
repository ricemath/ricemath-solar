//! Independent check (finding F6, D2.28, D2.29): the `_propagate` form with no correlation gives
//! the value and the `std_dev` of the `_u` form, and the `std_dev` of the Ross form equals the
//! root sum of squares of the derivatives of its defining formula, written here from the formula
//! and not taken from the crate gradient.

use ricemath_solar::cell_temperature::{ross_temperature_propagate, ross_temperature_u};
use ricemath_solar::uncertain::Measured;

const CASES: [([f64; 3], [f64; 3]); 4] = [
    ([800.0, 25.0, 45.0], [0.5, 0.5, 0.0]),
    ([1000.0, 10.0, 47.0], [20.0, 1.5, 2.0]),
    ([150.0, -5.0, 41.5], [3.0, 0.2, 0.7]),
    ([0.0, 30.0, 44.0], [0.0, 1.0, 1.0]),
];

#[test]
fn ross_propagate_equals_u_form_without_correlation() {
    for (v, s) in CASES {
        let u = ross_temperature_u(
            Measured::new(v[0], s[0]).unwrap(),
            Measured::new(v[1], s[1]).unwrap(),
            Measured::new(v[2], s[2]).unwrap(),
        )
        .unwrap();
        let p = ross_temperature_propagate(&v, &s, None).unwrap();
        assert_eq!(u.value.to_bits(), p.value.to_bits());
        let rel = (u.std_dev - p.std_dev).abs() / u.std_dev.abs().max(1e-300);
        assert!(rel < 1e-12, "{u:?} {p:?}");
    }
}

#[test]
fn ross_std_dev_matches_derivative_of_formula() {
    for (v, s) in CASES {
        // T = temp_air + poa_global * (noct - 20) / 800
        let d_poa = (v[2] - 20.0) / 800.0;
        let d_air = 1.0;
        let d_noct = v[0] / 800.0;
        let want =
            ((d_poa * s[0]).powi(2) + (d_air * s[1]).powi(2) + (d_noct * s[2]).powi(2)).sqrt();
        let u = ross_temperature_u(
            Measured::new(v[0], s[0]).unwrap(),
            Measured::new(v[1], s[1]).unwrap(),
            Measured::new(v[2], s[2]).unwrap(),
        )
        .unwrap();
        assert!(
            (u.std_dev - want).abs() <= 1e-12 * want.max(1.0),
            "{} vs {want}",
            u.std_dev
        );
    }
}

/// D1.28: conversions preserve nominal values, spreads, warnings and unavailable reasons.
#[test]
fn uncertain_conversions_preserve_all_payload_fields() {
    use ricemath_solar::position::AnglesP;
    use ricemath_solar::uncertain::{ComponentsP, Output, OutputP, Propagated, Uncertain, Warning};
    let warning = Some(Warning::NearLimit { input: "zenith" });
    let available = |value: f64| {
        OutputP::Available(Propagated {
            value,
            std_dev: value / 10.0,
            gradient: [1.0, 2.0, 3.0],
            warning,
        })
    };
    let unavailable = OutputP::<f64, 3>::Unavailable { reason: "seam" };
    let expected = |value: f64| {
        Output::Available(Uncertain {
            value,
            std_dev: value / 10.0,
            warning,
        })
    };
    assert_eq!(available(1.0).into_output(), expected(1.0));
    assert_eq!(
        unavailable.into_output(),
        Output::Unavailable { reason: "seam" }
    );
    let a = AnglesP {
        zenith: available(1.0),
        azimuth: unavailable,
    }
    .into_angles();
    assert_eq!(
        (a.zenith, a.azimuth),
        (expected(1.0), unavailable.into_output())
    );
    let c = ComponentsP {
        ghi: available(2.0),
        dni: unavailable,
        dhi: available(3.0),
    }
    .into_components();
    assert_eq!(
        (c.ghi, c.dni, c.dhi),
        (expected(2.0), unavailable.into_output(), expected(3.0))
    );
}

#[test]
fn multi_output_conversions_preserve_fields() {
    use ricemath_solar::position::{SunTimesP, TopocentricP};
    use ricemath_solar::uncertain::{Output, OutputP, Propagated, Uncertain, Warning};
    let warning = Some(Warning::NearLimit { input: "zenith" });
    let available = |value: f64| {
        OutputP::Available(Propagated {
            value,
            std_dev: value / 10.0,
            gradient: [1.0, 2.0, 3.0],
            warning,
        })
    };
    let unavailable = OutputP::<f64, 3>::Unavailable { reason: "seam" };
    let expected = |value: f64| {
        Output::Available(Uncertain {
            value,
            std_dev: value / 10.0,
            warning,
        })
    };
    let t = TopocentricP {
        hour_angle: available(1.0),
        right_ascension: available(2.0),
        declination: available(3.0),
        elevation_uncorrected: available(4.0),
        elevation: available(5.0),
        zenith: available(6.0),
        azimuth: unavailable,
    }
    .into_outputs();
    assert_eq!(
        [
            t.hour_angle,
            t.right_ascension,
            t.declination,
            t.elevation_uncorrected,
            t.elevation,
            t.zenith,
            t.azimuth
        ],
        [
            expected(1.0),
            expected(2.0),
            expected(3.0),
            expected(4.0),
            expected(5.0),
            expected(6.0),
            unavailable.into_output()
        ]
    );
    let s = SunTimesP {
        transit: available(7.0),
        sunrise: unavailable,
        sunset: available(8.0),
    }
    .into_outputs();
    assert_eq!(
        [s.transit, s.sunrise, s.sunset],
        [expected(7.0), unavailable.into_output(), expected(8.0)]
    );
}

#[test]
fn exact_site_preserves_all_fields() {
    use ricemath_solar::position::SiteU;
    let site = ricemath_solar::Site {
        latitude: 47.0,
        longitude: -120.0,
        elevation: 423.0,
        pressure: 967.0,
        temperature: 13.0,
        atmospheric_refraction: 0.51,
    };
    let exact = SiteU::exact(&site);
    for (m, v) in [
        exact.latitude,
        exact.longitude,
        exact.elevation,
        exact.pressure,
        exact.temperature,
        exact.atmospheric_refraction,
    ]
    .into_iter()
    .zip([
        site.latitude,
        site.longitude,
        site.elevation,
        site.pressure,
        site.temperature,
        site.atmospheric_refraction,
    ]) {
        assert_eq!(m.value().to_bits(), v.to_bits());
        assert_eq!(m.std_dev(), 0.0);
    }
}
