//! Numbers with an uncertainty: the types and the propagation helpers of the `_u` functions.
//!
//! A caller who wants no uncertainty never uses this module. A `_u` function takes one
//! [`Measured`] for each real input of its plain function, in the same order, and gives an
//! [`Uncertain`] whose value has the same bits as the plain result. The variance of the result
//! is the sum over i and j of `g[i] g[j] u[i] u[j] r[i][j]` (`g` the partial derivatives, `u`
//! the standard deviations, `r` the correlation matrix, the identity when none is given).
//! Everything is calculated in `f64`; an `f32` result is rounded once at the end.

#![expect(
    clippy::indexing_slicing,
    reason = "fixed-size arrays indexed by loops bounded by their const length"
)]

use crate::{Error, Float};
use core::fmt;

/// A measured number: a value and its standard deviation (same unit as the value).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Measured<T> {
    /// The nominal value.
    pub value: T,
    /// The standard deviation; 0 is an exact input.
    pub std_dev: T,
}

impl<T: Float> Measured<T> {
    /// Calculate a measured number from a value and a standard deviation. Use it for an
    /// input that has an uncertainty.
    ///
    /// # Errors
    ///
    /// Returns [`UncertainError::InvalidStdDev`] when `std_dev` is negative, infinite or NaN.
    pub fn new(value: T, std_dev: T) -> Result<Self, UncertainError> {
        if std_dev.is_finite() && std_dev >= T::ZERO {
            Ok(Self { value, std_dev })
        } else {
            Err(UncertainError::InvalidStdDev)
        }
    }

    /// Pass an exact input (standard deviation 0). Use it for an input with no uncertainty.
    #[must_use]
    pub fn exact(value: T) -> Self {
        Self {
            value,
            std_dev: T::ZERO,
        }
    }
}

/// A warning that comes with a full result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Warning {
    /// The nominal value plus or minus 2 standard deviations of the named input leaves its range.
    NearLimit {
        /// The name of the input.
        input: &'static str,
    },
}

impl fmt::Display for Warning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NearLimit { input } => write!(
                f,
                "near_limit: {input} plus or minus 2 standard deviations leaves its range"
            ),
        }
    }
}

/// A result with an uncertainty.
#[must_use]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Uncertain<T> {
    /// The value, with the same bits as the plain result.
    pub value: T,
    /// The standard deviation of the value.
    pub std_dev: T,
    /// A warning, when the result is near a limit.
    pub warning: Option<Warning>,
}

impl<T: fmt::Display> fmt::Display for Uncertain<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} +/- {}", self.value, self.std_dev)?;
        if let Some(w) = &self.warning {
            write!(f, " ({w})")?;
        }
        Ok(())
    }
}

/// A result of a function with more outputs: each field is available or has a reason.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Output<T> {
    /// The output is available.
    Available(Uncertain<T>),
    /// The output is unavailable, with the reason.
    Unavailable {
        /// Why.
        reason: &'static str,
    },
}

/// The error of an uncertain call.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UncertainError {
    /// The plain call gives this error.
    Plain(Error),
    /// A `std_dev` is negative, infinite or NaN.
    InvalidStdDev,
    /// The correlation matrix is not symmetric, has a diagonal other than 1, or is not
    /// positive semidefinite.
    InvalidCorrelation,
    /// The only output is unavailable (no single finite slope).
    Unavailable {
        /// The name of the input, or the reason.
        reason: &'static str,
    },
}

impl From<Error> for UncertainError {
    fn from(e: Error) -> Self {
        Self::Plain(e)
    }
}

impl fmt::Display for UncertainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Plain(e) => write!(f, "{e}"),
            Self::InvalidStdDev => write!(f, "invalid std_dev: must be finite and not negative"),
            Self::InvalidCorrelation => write!(
                f,
                "invalid correlation: must be symmetric, with diagonal 1, positive semidefinite"
            ),
            Self::Unavailable { reason } => write!(f, "unavailable: {reason}"),
        }
    }
}

/// The value, the standard deviation and the full gradient of a `_propagate` call.
#[must_use]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Propagated<T, const N: usize> {
    /// The value, with the same bits as the plain result.
    pub value: T,
    /// The standard deviation.
    pub std_dev: T,
    /// The partial derivative for each input, also for an exact input.
    pub gradient: [T; N],
    /// A warning, when the result is near a limit.
    pub warning: Option<Warning>,
}

/// An optional correlation matrix.
pub type Correlation<'a, T, const N: usize> = Option<&'a [[T; N]; N]>;

fn check_std_dev<T: Float>(std_devs: &[T]) -> Result<(), UncertainError> {
    for s in std_devs {
        if !(s.is_finite() && *s >= T::ZERO) {
            return Err(UncertainError::InvalidStdDev);
        }
    }
    Ok(())
}

/// Checks symmetry, unit diagonal and positive semidefiniteness (Cholesky with a tolerance).
fn check_correlation<const N: usize>(r: &[[f64; N]; N]) -> Result<(), UncertainError> {
    const TOL: f64 = 1e-12;
    let bad = UncertainError::InvalidCorrelation;
    for i in 0..N {
        if (r[i][i] - 1.0).abs() > 0.0 {
            return Err(bad);
        }
        for j in 0..i {
            if (r[i][j] - r[j][i]).abs() > TOL || !r[i][j].is_finite() {
                return Err(bad);
            }
        }
    }
    let mut l = [[0.0_f64; N]; N];
    for j in 0..N {
        let mut d = r[j][j];
        for x in l[j].iter().take(j) {
            d -= x * x;
        }
        if d < -TOL {
            return Err(bad);
        }
        let piv = if d > TOL { d.sqrt() } else { 0.0 };
        l[j][j] = piv;
        for i in (j + 1)..N {
            let mut s = r[i][j];
            for (a, b) in l[i].iter().zip(l[j].iter()).take(j) {
                s -= a * b;
            }
            if piv > 0.0 {
                l[i][j] = s / piv;
            } else if s.abs() > TOL {
                return Err(bad);
            }
        }
    }
    Ok(())
}

/// The range of an input for the near-limit rule: `None` for a limit that does not exist.
pub(crate) type Range = (Option<f64>, Option<f64>);

pub(crate) struct Spec<const N: usize> {
    pub names: [&'static str; N],
    pub ranges: [Range; N],
}

/// Shared work of every `_u` and `_propagate` function. `strict` is true for `_propagate`
/// (the full gradient is promised, so a non-finite derivative is an error also for an exact
/// input); false for `_u` (the derivative of an exact input is not used).
pub(crate) fn assemble<T: Float, const N: usize>(
    spec: &Spec<N>,
    plain: Result<T, Error>,
    values: &[T; N],
    std_devs: &[T; N],
    corr: Correlation<'_, T, N>,
    gradient: [f64; N],
    strict: bool,
) -> Result<Propagated<T, N>, UncertainError> {
    check_std_dev(std_devs)?;
    let r = match corr {
        Some(m) => {
            let mut c = [[0.0_f64; N]; N];
            for i in 0..N {
                for j in 0..N {
                    c[i][j] = m[i][j].to_f64();
                }
            }
            check_correlation(&c)?;
            Some(c)
        }
        None => None,
    };
    let value = plain?;
    let u: [f64; N] = core::array::from_fn(|i| std_devs[i].to_f64());
    let mut g = gradient;
    for i in 0..N {
        if !g[i].is_finite() {
            if strict || u[i] > 0.0 {
                return Err(UncertainError::Unavailable {
                    reason: spec.names[i],
                });
            }
            g[i] = 0.0;
        }
    }
    let mut var = 0.0_f64;
    for i in 0..N {
        for j in 0..N {
            let c = match &r {
                Some(m) => m[i][j],
                None if i == j => 1.0,
                None => 0.0,
            };
            var += g[i] * g[j] * u[i] * u[j] * c;
        }
    }
    let sd = if var > 0.0 { var.sqrt() } else { 0.0 };
    if !sd.is_finite() {
        return Err(UncertainError::Unavailable { reason: "std_dev" });
    }
    let mut warning = None;
    for i in 0..N {
        let v = values[i].to_f64();
        let (lo, hi) = spec.ranges[i];
        let low = lo.is_some_and(|lo| v - 2.0 * u[i] < lo);
        let high = hi.is_some_and(|hi| v + 2.0 * u[i] > hi);
        if u[i] > 0.0 && (low || high) {
            warning = Some(Warning::NearLimit {
                input: spec.names[i],
            });
            break;
        }
    }
    Ok(Propagated {
        value,
        std_dev: T::from_f64(sd),
        gradient: core::array::from_fn(|i| T::from_f64(g[i])),
        warning,
    })
}

impl<T, const N: usize> Propagated<T, N> {
    pub(crate) fn into_uncertain(self) -> Uncertain<T> {
        Uncertain {
            value: self.value,
            std_dev: self.std_dev,
            warning: self.warning,
        }
    }
}
