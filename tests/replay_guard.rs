//! The replay helper accepts the oracle and rejects wrong results, and the fixture files hold
//! the plan. Each `should_panic` test gives the helper a broken result and expects the panic
//! with the list of failed rows. The accept tests feed the helper the fixture values themselves
//! (no function of the crate), so they prove that the bounds and the properties of the fixtures
//! hold for exact data, for every function of the plan.

mod common;

use std::collections::HashMap;

use common::{Table, num, opt};
use ricemath_solar::geometry::{cos_angle_of_incidence, relative_air_mass};
use ricemath_solar::{Error, Float};

/// The public functions of release 0.1 (f64 file); the f32 file holds all but the first five.
const PLAN: [&str; 25] = [
    "julian_day",
    "unix_to_julian_day",
    "spa_geocentric",
    "spa_topocentric",
    "solar_position",
    "absolute_air_mass",
    "ashrae_iam",
    "beam_component",
    "clearness_index",
    "cos_angle_of_incidence",
    "erbs",
    "erbs_diffuse_fraction",
    "extraterrestrial_irradiance",
    "faiman_temperature",
    "ground_diffuse",
    "haurwitz_ghi",
    "hay_davies_sky_diffuse",
    "ineichen_perez",
    "isotropic_sky_diffuse",
    "martin_ruiz_iam",
    "physical_iam",
    "pvsyst_temperature",
    "relative_air_mass",
    "sandia_cell_temperature",
    "sandia_module_temperature",
];

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_value_off_by_a_small_factor() {
    common::replay::<f64, _>("relative_air_mass", |_, a| {
        relative_air_mass(a[0]).map(|v| v * (1.0 + 1e-12))
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_an_f32_value_off_by_a_small_factor() {
    common::replay::<f32, _>("cos_angle_of_incidence", |_, a| {
        cos_angle_of_incidence(a[0], a[1], a[2], a[3]).map(|v| v * (1.0 + 1e-5))
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_missing_input_check() {
    common::replay::<f64, _>("relative_air_mass", |_, a| relative_air_mass(a[0].abs()));
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_wrong_error_name() {
    common::replay::<f64, _>("relative_air_mass", |_, a| {
        relative_air_mass(a[0]).map_err(|_| Error::InvalidInput {
            name: "x",
            reason: "test",
        })
    });
}

/// The fixture result of each row, by (function, variant, bits of the arguments).
struct Oracle {
    map: HashMap<(String, String, Vec<u64>), Result<f64, String>>,
}

impl Oracle {
    fn new<T: Float>() -> Self {
        let t = Table::read::<T>();
        let (f, v, e, o) = (
            t.col("function"),
            t.col("variant"),
            t.col("error"),
            t.col("o"),
        );
        let mut map = HashMap::new();
        for r in &t.rows {
            let key: Vec<u64> = common::args::<T>(&t, r)
                .iter()
                .map(|x| x.to_f64().to_bits())
                .collect();
            let want = opt(&r[o]).ok_or_else(|| r[e].clone());
            map.insert((r[f].clone(), r[v].clone(), key), want);
        }
        Self { map }
    }

    fn get<T: Float>(&self, function: &str, variant: &str, args: &[T]) -> Result<T, Error> {
        let key = (
            function.to_string(),
            variant.to_string(),
            args.iter().map(|x| x.to_f64().to_bits()).collect(),
        );
        match self.map.get(&key) {
            Some(Ok(x)) => Ok(T::from_f64(*x)),
            Some(Err(e)) => match e.strip_prefix("InvalidInput:") {
                Some(name) => Err(Error::InvalidInput {
                    name: Box::leak(name.to_string().into_boxed_str()),
                    reason: "fixture",
                }),
                None => Err(Error::NoValue { reason: "fixture" }),
            },
            None => panic!("no fixture row {key:?}"),
        }
    }
}

/// The textbook ground-reflected form `ghi albedo (1 - cos b) / 2` cancels at a small tilt:
/// the fixture rows reject it (the error rows take the fixture result).
#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_the_textbook_ground_diffuse_form() {
    let oracle = Oracle::new::<f64>();
    common::replay::<f64, _>("ground_diffuse", |v, a| {
        oracle.get("ground_diffuse", v, a)?;
        Ok(a[1] * a[2] * (1.0 - a[0].to_radians().cos()) / 2.0)
    });
}

/// A value that falls inside a rising group (here: a step down of the ASHRAE modifier that is
/// replaced by a rise) is rejected by route P.
#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_wrong_direction() {
    let oracle = Oracle::new::<f64>();
    common::replay::<f64, _>("ashrae_iam", |v, a| {
        let y = oracle.get::<f64>("ashrae_iam", v, a)?;
        Ok(if (60.0..90.0).contains(&a[0]) {
            1.0 - y
        } else {
            y
        })
    });
}

fn names<T: Float>() -> Vec<String> {
    let t = Table::read::<T>();
    let c = t.col("function");
    let mut v: Vec<String> = t.rows.iter().map(|r| r[c].clone()).collect();
    v.sort();
    v.dedup();
    v
}

fn helpers_accept_the_oracle<T: Float>() -> (usize, usize) {
    let oracle = Oracle::new::<T>();
    let mut rows = 0;
    let list = names::<T>();
    for function in &list {
        let (n, _, worst) = common::replay::<T, _>(function, |v, a| oracle.get(function, v, a));
        rows += n;
        // The f64 file holds the oracle as f64 values; the rounding to f32 is half a unit.
        assert!(worst <= 0.5, "{function}: {worst}");
    }
    (list.len(), rows)
}

#[test]
fn helpers_accept_the_f64_oracle() {
    assert_eq!(
        helpers_accept_the_oracle::<f64>(),
        (25, Table::read::<f64>().rows.len())
    );
}

#[test]
fn helpers_accept_the_f32_oracle() {
    assert_eq!(
        helpers_accept_the_oracle::<f32>(),
        (20, Table::read::<f32>().rows.len())
    );
}

#[test]
fn both_files_hold_the_plan() {
    let mut f64_plan: Vec<String> = PLAN.iter().map(ToString::to_string).collect();
    f64_plan.sort();
    assert_eq!(names::<f64>(), f64_plan);
    let mut f32_plan: Vec<String> = PLAN[5..].iter().map(ToString::to_string).collect();
    f32_plan.sort();
    assert_eq!(names::<f32>(), f32_plan);
}

#[test]
fn value_rows_have_a_bound_and_error_rows_have_none() {
    for t in [Table::read::<f64>(), Table::read::<f32>()] {
        let (e, o, s, k) = (t.col("error"), t.col("o"), t.col("scale"), t.col("k"));
        for r in &t.rows {
            if r[e] == "-" {
                assert!(num(&r[k]) >= 16.0, "{}: {r:?}", t.name);
                assert!(num(&r[s]) >= num(&r[o]).abs(), "{}: {r:?}", t.name);
            } else {
                assert!(r[o] == "-" && r[k] == "-", "{}: {r:?}", t.name);
                assert!(
                    r[e] == "NoValue" || r[e].starts_with("InvalidInput:"),
                    "{}: {r:?}",
                    t.name
                );
            }
        }
    }
}

/// The hard cases of `PLAN.md` have value rows: a tilt of 1e-6 degrees (ground diffuse), a
/// tilt of 179.9999 degrees (isotropic diffuse), an angle of incidence of 1e-6 degrees (ASHRAE),
/// the dates around the calendar reform, and the ends of the time range of the SPA.
#[test]
fn the_hard_cases_have_rows() {
    let t = Table::read::<f64>();
    let (f, v, a1, o) = (t.col("function"), t.col("variant"), t.col("a1"), t.col("o"));
    let has = |function: &str, x1: f64| {
        t.rows.iter().any(|r| {
            r[f] == function
                && r[o] != "-"
                && opt(&r[a1]).is_some_and(|z| (z - x1).abs() <= 1e-9 * x1.abs())
        })
    };
    assert!(has("ground_diffuse", 1e-6));
    assert!(has("isotropic_sky_diffuse", 179.9999));
    assert!(has("ashrae_iam", 1e-6));
    assert!(has("physical_iam", 89.9999));
    assert!(has("spa_geocentric", 990_557.5));
    assert!(has("solar_position", 990_557.5));
    let reform = t
        .rows
        .iter()
        .filter(|r| r[f] == "julian_day" && r[v] == "1582/10" && r[o] != "-");
    assert_eq!(reform.count(), 3);
}
