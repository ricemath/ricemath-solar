//! The uncertain forms (`_u` and `_propagate`) of `unix_to_julian_day`. `julian_day` takes an
//! integer year and month: it is an exact calendar function and is not in scope.

use super::unix_to_julian_day;
use crate::Float;
use crate::uncertain::{
    Call, Correlation, Dual, Measured, Model, Propagated, Spec, Uncertain, UncertainError, single,
    single_forms,
};

const SPEC: Spec<1> = Spec {
    names: ["seconds"],
    ranges: [(None, None)],
};

/// The plain function takes `f64`; the value of the generic form is the plain value rounded once.
fn plain<T: Float>(seconds: T) -> Result<T, crate::Error> {
    unix_to_julian_day(seconds.to_f64()).map(T::from_f64)
}

fn unix_with<T: Float>(
    values: &[T; 1],
    std_devs: &[T; 1],
    corr: Correlation<'_, T, 1>,
    strict: bool,
) -> Result<Propagated<T, 1>, UncertainError> {
    let call = Call {
        values,
        std_devs,
        corr,
        strict,
    };
    single(
        &SPEC,
        plain(values[0]),
        &call,
        &[],
        |x: &[f64; 1], _sel| Model {
            out: [Dual::var(x[0], 0).scale(1.0 / 86400.0) + Dual::c(2_440_587.5)],
            dec: [],
        },
    )
}

single_forms!(
    time,
    unix_to_julian_day,
    unix_to_julian_day_u,
    unix_to_julian_day_propagate,
    unix_with,
    1,
    [(seconds, 1_700_000_000.0, 1.0)],
    "One closed form on the whole domain: no seam and no limit. The value is a day count: a std_dev of 1 second gives about 1.16e-5 days."
);
