//! DISC model tests: route O and X replay of `tests/data/disc*.tsv`, and route P checks.
#[path = "common/data.rs"]
mod data;
use ricemath_solar::decomposition::{airmass_kasten1966, disc, disc_kn};
use ricemath_solar::{Error, Float};

fn eval<T: Float>(function: &str, _variant: &str, a: &[T]) -> Result<T, Error> {
    match function {
        "airmass_kasten1966" => airmass_kasten1966(a[0]),
        "disc_kn" => disc_kn(a[0], a[1]),
        "disc" => disc(a[0], a[1], a[2], a[3]),
        other => panic!("unknown function {other}"),
    }
}

fn routes<T: Float>(file: &str) {
    let seen = data::replay::<T, _>(file, eval);
    let want: [(&str, &[&str]); 3] = [
        ("airmass_kasten1966", &["zenith"]),
        ("disc", &["ghi", "i0_normal", "zenith", "airmass_absolute"]),
        ("disc_kn", &["airmass", "kt"]),
    ];
    for (f, args) in want {
        let s = &seen[f];
        assert!(s.value_rows > 8 && s.x_rows > 8, "{file}: {f}");
        for a in args {
            assert!(
                s.invalid.contains(*a),
                "{file}: {f}: no invalid row for {a}"
            );
        }
    }
}

#[test]
fn replay_f64() {
    routes::<f64>("disc.tsv");
}
#[test]
fn replay_f32() {
    routes::<f32>("disc_f32.tsv");
}

#[test]
fn branches_at_kt_060_and_step() {
    // Both branches agree to about 1e-2 at 0.60 (the step is documented); no NaN either side.
    for am in [1.0_f64, 2.0, 5.0, 12.0] {
        let lo = disc_kn(0.60_f64, am).unwrap();
        let hi = disc_kn(0.600_000_1_f64, am).unwrap();
        assert!((lo - hi).abs() < 0.02, "am {am}: {lo} {hi}");
    }
}

#[test]
fn limits() {
    // Air mass above 12 is set to 12; Kt above 1 is set to 1 in `disc`; zero GHI gives 0.
    assert_eq!(
        disc_kn(0.5_f64, 30.0).unwrap(),
        disc_kn(0.5_f64, 12.0).unwrap()
    );
    assert_eq!(
        disc(5000.0_f64, 20.0, 1361.0, 2.0).unwrap(),
        disc(1361.0_f64 * 20.0_f64.to_radians().cos(), 20.0, 1361.0, 2.0).unwrap()
    );
    assert_eq!(disc(0.0_f64, 20.0, 1361.0, 2.0).unwrap(), 0.0);
    for kt in [0.0, 0.3, 0.6, 0.9, 1.0] {
        for am in [1.0, 3.0, 12.0] {
            let kn = disc_kn(kt, am).unwrap();
            assert!((0.0..=1.0).contains(&kn));
        }
    }
}

#[test]
fn zenith_90_is_an_error() {
    assert!(matches!(
        disc(100.0_f64, 90.0, 1361.0, 5.0),
        Err(Error::InvalidInput { name: "zenith", .. })
    ));
    assert!(airmass_kasten1966(90.0_f32).is_err());
}
