//! Replay and property tests for the photovoltaic temperature models.

mod common;

use ricemath_solar::cell_temperature::{
    faiman_temperature, pvsyst_temperature, sandia_cell_temperature, sandia_module_temperature,
};
use ricemath_solar::{Error, Float};

fn replay_all<T: Float>() {
    let (rows, errors, _) = common::replay::<T, _>("sandia_module_temperature", |_, a| {
        sandia_module_temperature(a[0], a[1], a[2], a[3], a[4])
    });
    assert_eq!((rows, errors), (142, 14));
    let (rows, errors, _) = common::replay::<T, _>("sandia_cell_temperature", |_, a| {
        sandia_cell_temperature(a[0], a[1], a[2], a[3], a[4], a[5])
    });
    assert_eq!((rows, errors), (80, 16));
    let (rows, errors, _) = common::replay::<T, _>("faiman_temperature", |_, a| {
        faiman_temperature(a[0], a[1], a[2], a[3], a[4])
    });
    assert_eq!((rows, errors), (82, 18));
    let (rows, errors, _) = common::replay::<T, _>("pvsyst_temperature", |_, a| {
        pvsyst_temperature(a[0], a[1], a[2], a[3], a[4], a[5], a[6])
    });
    assert_eq!((rows, errors), (154, 26));
}

#[test]
fn replay_f64() {
    replay_all::<f64>();
}

#[test]
fn replay_f32() {
    replay_all::<f32>();
}

fn temperatures(poa: f64, air: f64, wind: f64) -> [f64; 4] {
    [
        sandia_module_temperature(poa, air, wind, -3.56, -0.075).unwrap(),
        sandia_cell_temperature(poa, air, wind, -3.56, -0.075, 3.0).unwrap(),
        faiman_temperature(poa, air, wind, 25.0, 6.84).unwrap(),
        pvsyst_temperature(poa, air, wind, 29.0, 0.0, 0.1, 0.9).unwrap(),
    ]
}

/// Route P: zero irradiance returns air temperature exactly for every model.
#[test]
fn zero_irradiance() {
    for air in [-40.0, 0.0, 25.0, 65.0] {
        for wind in [0.0, 2.0, 5.0, 10.0] {
            assert_eq!(temperatures(0.0, air, wind), [air; 4]);
        }
    }
}

/// Route P: temperature rises with irradiance and does not rise with wind.
#[test]
fn monotonic_temperature() {
    for wind in [0.0, 2.0, 5.0, 10.0] {
        let mut previous = temperatures(0.0, 25.0, wind);
        for poa in [200.0, 600.0, 1000.0] {
            let current = temperatures(poa, 25.0, wind);
            for (old, new) in previous.into_iter().zip(current) {
                assert!(new > old);
            }
            previous = current;
        }
    }
    for poa in [0.0, 200.0, 600.0, 1000.0] {
        let mut previous = temperatures(poa, 25.0, 0.0);
        for wind in [2.0, 5.0, 10.0] {
            let current = temperatures(poa, 25.0, wind);
            for (old, new) in previous.into_iter().zip(current) {
                assert!(new <= old);
            }
            previous = current;
        }
    }
}

/// Route P: the Sandia cell correction is E / 1000 times `delta_t`.
#[test]
fn cell_module_difference() {
    for poa in [200.0, 600.0, 1000.0] {
        for delta_t in [-3.0, 0.0, 3.0] {
            let module = sandia_module_temperature(poa, 25.0, 2.0, -3.56, -0.075).unwrap();
            let cell = sandia_cell_temperature(poa, 25.0, 2.0, -3.56, -0.075, delta_t).unwrap();
            let expected = poa / 1000.0 * delta_t;
            assert!((cell - module - expected).abs() <= 1e-12 * expected.abs());
        }
    }
}

/// Invalid inputs retain their public argument names.
#[test]
fn error_names() {
    for result in [
        sandia_module_temperature(600.0, 25.0, -1.0, -3.56, -0.075),
        sandia_cell_temperature(600.0, 25.0, -1.0, -3.56, -0.075, 3.0),
        faiman_temperature(600.0, 25.0, -1.0, 25.0, 6.84),
        pvsyst_temperature(600.0, 25.0, -1.0, 29.0, 0.0, 0.1, 0.9),
    ] {
        assert!(matches!(
            result,
            Err(Error::InvalidInput {
                name: "wind_speed",
                ..
            })
        ));
    }
    assert!(matches!(
        pvsyst_temperature(600.0, 25.0, 2.0, 29.0, 0.0, 1.0, 0.9),
        Err(Error::InvalidInput {
            name: "module_efficiency",
            ..
        })
    ));
    assert!(matches!(
        faiman_temperature(600.0, 25.0, 2.0, 0.0, 6.84),
        Err(Error::InvalidInput { name: "u0", .. })
    ));
}

/// All inputs are validated before an overflowing calculation is attempted.
#[test]
fn validation_before_calculation() {
    assert!(matches!(
        sandia_cell_temperature(f64::MAX, 25.0, 0.0, 1000.0, 0.0, f64::NAN),
        Err(Error::InvalidInput {
            name: "delta_t",
            ..
        })
    ));
    assert!(matches!(
        pvsyst_temperature(-1.0, f64::NAN, -1.0, 0.0, -1.0, 1.0, 2.0),
        Err(Error::InvalidInput {
            name: "poa_global",
            ..
        })
    ));
    assert!(matches!(
        sandia_cell_temperature(600.0, 25.0, 2.0, f64::NAN, 0.0, f64::NAN),
        Err(Error::InvalidInput { name: "a", .. })
    ));
}

/// Valid inputs whose temperature overflows return no value.
#[test]
fn overflowing_results() {
    for result in [
        sandia_module_temperature(f64::MAX, 25.0, 0.0, 1.0, 0.0),
        sandia_cell_temperature(f64::MAX, 0.0, 0.0, 0.0, 0.0, 1000.0),
        faiman_temperature(f64::MAX, f64::MAX, 0.0, 1.0, 0.0),
        pvsyst_temperature(f64::MAX, f64::MAX, 0.0, 1.0, 0.0, 0.0, 1.0),
    ] {
        assert!(matches!(result, Err(Error::NoValue { .. })));
    }
}
