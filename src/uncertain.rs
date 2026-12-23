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
    /// # Usage
    ///
    /// Give the value and its standard deviation in the unit of the value.
    ///
    /// # Errors
    ///
    /// Returns [`UncertainError::InvalidStdDev`] when `std_dev` is negative, infinite or NaN.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_solar::uncertain::Measured;
    /// let m = Measured::new(25.0_f64, 0.5)?;
    /// assert_eq!(m.std_dev, 0.5);
    /// assert!(Measured::new(1.0_f64, -1.0).is_err());
    /// # Ok::<(), ricemath_solar::uncertain::UncertainError>(())
    /// ```
    ///
    /// # See also
    ///
    /// [`Measured::exact`] for an input with no uncertainty.
    pub fn new(value: T, std_dev: T) -> Result<Self, UncertainError> {
        if std_dev.is_finite() && std_dev >= T::ZERO {
            Ok(Self { value, std_dev })
        } else {
            Err(UncertainError::InvalidStdDev)
        }
    }

    /// Pass an exact input (standard deviation 0). Use it for an input with no uncertainty.
    ///
    /// # Usage
    ///
    /// Give the value only; the standard deviation is 0.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_solar::uncertain::Measured;
    /// assert_eq!(Measured::exact(3.0_f64).std_dev, 0.0);
    /// ```
    ///
    /// # See also
    ///
    /// [`Measured::new`] for an input with an uncertainty.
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

mod forms_macro;
pub(crate) use forms_macro::{output_structs, single_forms};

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

/// A value with its partial derivatives (forward mode). Private to the crate.
#[derive(Clone, Copy)]
pub(crate) struct Dual<const N: usize> {
    pub v: f64,
    pub g: [f64; N],
}

impl<const N: usize> Dual<N> {
    pub(crate) fn c(v: f64) -> Self {
        Self { v, g: [0.0; N] }
    }
    pub(crate) fn var(v: f64, i: usize) -> Self {
        let mut g = [0.0; N];
        g[i] = 1.0;
        Self { v, g }
    }
    fn lift(self, v: f64, d: f64) -> Self {
        Self {
            v,
            g: core::array::from_fn(|i| d * self.g[i]),
        }
    }
    pub(crate) fn exp(self) -> Self {
        let e = Float::exp(self.v);
        self.lift(e, e)
    }
    pub(crate) fn sin(self) -> Self {
        self.lift(Float::sin(self.v), Float::cos(self.v))
    }
    pub(crate) fn cos(self) -> Self {
        self.lift(Float::cos(self.v), -Float::sin(self.v))
    }
    pub(crate) fn tan(self) -> Self {
        let t = Float::tan(self.v);
        self.lift(t, 1.0 + t * t)
    }
    /// Arc sine; the argument is clamped to [-1, 1] for the value only.
    pub(crate) fn asin(self) -> Self {
        let x = self.v.clamp(-1.0, 1.0);
        self.lift(Float::asin(x), 1.0 / Float::sqrt(1.0 - x * x))
    }
    /// Arc cosine; the argument is clamped to [-1, 1] for the value only.
    pub(crate) fn acos(self) -> Self {
        let x = self.v.clamp(-1.0, 1.0);
        self.lift(Float::acos(x), -1.0 / Float::sqrt(1.0 - x * x))
    }
    /// Arc tangent.
    pub(crate) fn atan(self) -> Self {
        self.lift(Float::atan(self.v), 1.0 / (1.0 + self.v * self.v))
    }
    /// Square root; the slope at 0 is infinite (and not finite in the gradient).
    pub(crate) fn sqrt(self) -> Self {
        let s = Float::sqrt(self.v);
        self.lift(s, 0.5 / s)
    }
    /// A power with a constant exponent.
    pub(crate) fn powf_c(self, e: f64) -> Self {
        self.lift(Float::powf(self.v, e), e * Float::powf(self.v, e - 1.0))
    }
    /// Absolute value (the slope at 0 follows the sign of the value, which is +).
    pub(crate) fn abs(self) -> Self {
        if self.v < 0.0 { -self } else { self }
    }
    /// Degrees to radians.
    pub(crate) fn rad(self) -> Self {
        self.lift(
            self.v * (core::f64::consts::PI / 180.0),
            core::f64::consts::PI / 180.0,
        )
    }
    /// Radians to degrees.
    pub(crate) fn deg(self) -> Self {
        self.lift(
            self.v * (180.0 / core::f64::consts::PI),
            180.0 / core::f64::consts::PI,
        )
    }
    /// A constant factor.
    pub(crate) fn scale(self, k: f64) -> Self {
        self.lift(self.v * k, k)
    }
    /// `atan2(self, x)` in radians; the gradient is NaN at the point where both are 0.
    pub(crate) fn atan2(self, x: Self) -> Self {
        let r2 = x.v * x.v + self.v * self.v;
        Self {
            v: Float::atan2(self.v, x.v),
            g: core::array::from_fn(|i| (x.v * self.g[i] - self.v * x.g[i]) / r2),
        }
    }
    /// Cosine of an angle in degrees.
    pub(crate) fn cos_deg(self) -> Self {
        let r = Float::radians(self.v);
        self.lift(
            Float::cos(r),
            -Float::sin(r) * core::f64::consts::PI / 180.0,
        )
    }
}

impl<const N: usize> core::ops::Add for Dual<N> {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        Self {
            v: self.v + o.v,
            g: core::array::from_fn(|i| self.g[i] + o.g[i]),
        }
    }
}
impl<const N: usize> core::ops::Sub for Dual<N> {
    type Output = Self;
    fn sub(self, o: Self) -> Self {
        Self {
            v: self.v - o.v,
            g: core::array::from_fn(|i| self.g[i] - o.g[i]),
        }
    }
}
#[expect(clippy::suspicious_arithmetic_impl, reason = "the product rule")]
impl<const N: usize> core::ops::Mul for Dual<N> {
    type Output = Self;
    fn mul(self, o: Self) -> Self {
        Self {
            v: self.v * o.v,
            g: core::array::from_fn(|i| self.g[i] * o.v + self.v * o.g[i]),
        }
    }
}
#[expect(clippy::suspicious_arithmetic_impl, reason = "the quotient rule")]
impl<const N: usize> core::ops::Div for Dual<N> {
    type Output = Self;
    fn div(self, o: Self) -> Self {
        let q = self.v / o.v;
        Self {
            v: q,
            g: core::array::from_fn(|i| (self.g[i] - q * o.g[i]) / o.v),
        }
    }
}
impl<const N: usize> core::ops::Neg for Dual<N> {
    type Output = Self;
    fn neg(self) -> Self {
        self.lift(-self.v, -1.0)
    }
}

/// The branch taken at decision `k`: the natural one, or the other when bit `k` of `sel` is set.
pub(crate) fn pick(natural: bool, sel: u32, k: usize) -> bool {
    natural ^ ((sel >> k) & 1 == 1)
}

/// The outputs of a model, and the deciding quantity of each seam minus its threshold
/// (read at `sel` 0 only).
pub(crate) struct Model<const N: usize, const M: usize, const K: usize> {
    pub out: [Dual<N>; M],
    pub dec: [Dual<N>; K],
}

/// A seam: the input named in the warning, and the reason when the seam is a jump.
pub(crate) struct Seam {
    pub input: &'static str,
    pub reason: &'static str,
}

pub(crate) type CorrMatrix<const N: usize> = Option<[[f64; N]; N]>;

fn variance<const N: usize>(g: &[f64; N], u: &[f64; N], r: &CorrMatrix<N>) -> f64 {
    let mut var = 0.0_f64;
    for i in 0..N {
        for j in 0..N {
            let c = match r {
                Some(m) => m[i][j],
                None if i == j => 1.0,
                None => 0.0,
            };
            var += g[i] * g[j] * u[i] * u[j] * c;
        }
    }
    if var > 0.0 { var } else { 0.0 }
}

/// Checks the standard deviations and the matrix; gives the matrix in `f64`.
fn corr_matrix<T: Float, const N: usize>(
    std_devs: &[T; N],
    corr: Correlation<'_, T, N>,
) -> Result<CorrMatrix<N>, UncertainError> {
    check_std_dev(std_devs)?;
    match corr {
        Some(m) => {
            let mut c = [[0.0_f64; N]; N];
            for i in 0..N {
                for j in 0..N {
                    c[i][j] = m[i][j].to_f64();
                }
            }
            check_correlation(&c)?;
            Ok(Some(c))
        }
        None => Ok(None),
    }
}

/// What the seams do to each output: a gradient (the plain one, or the scaled corner one), or
/// `None` for a jump with the reason.
struct Resolved<const N: usize, const M: usize> {
    gradient: [Option<[f64; N]>; M],
    reason: [&'static str; M],
    warn: Option<&'static str>,
}

/// Finds the seams within 2 standard deviations of the deciding quantity, calculates the step
/// of each output across each seam at run time and the standard deviation of every combination
/// of sides, and decides corner (step at most 1 % of `u`) or jump for each output.
fn resolve<const N: usize, const M: usize, const K: usize, F>(
    x: &[f64; N],
    u: &[f64; N],
    r: &CorrMatrix<N>,
    seams: &[Seam; K],
    eval: &F,
) -> Resolved<N, M>
where
    F: Fn(&[f64; N], u32) -> Model<N, M, K>,
{
    let base = eval(x, 0);
    let mut mask = 0_u32;
    let mut step = [[0.0_f64; K]; M];
    let mut warn = None;
    for k in 0..K {
        let d = base.dec[k];
        let sd = variance(&d.g, u, r).sqrt();
        if !(sd > 0.0 && d.v.abs() <= 2.0 * sd) {
            continue;
        }
        mask |= 1 << k;
        if warn.is_none() {
            warn = Some(seams[k].input);
        }
        // Move to the seam along the gradient of the deciding quantity (Newton steps).
        let mut xs = *x;
        for _ in 0..8 {
            let dk = eval(&xs, 0).dec[k];
            let n2: f64 = dk.g.iter().map(|a| a * a).sum();
            if n2 <= 0.0 || dk.v == 0.0 {
                break;
            }
            for i in 0..N {
                xs[i] -= dk.v / n2 * dk.g[i];
            }
        }
        let a = eval(&xs, 0).out;
        let b = eval(&xs, 1 << k).out;
        for m in 0..M {
            let s = (a[m].v - b[m].v).abs();
            step[m][k] = if s.is_finite() { s } else { f64::INFINITY };
        }
    }
    let mut best_sd = [0.0_f64; M];
    let mut best_g = [[0.0_f64; N]; M];
    let mut sub = mask;
    loop {
        let out = eval(x, sub).out;
        for m in 0..M {
            let sd = variance(&out[m].g, u, r).sqrt();
            if sd >= best_sd[m] {
                best_sd[m] = sd;
                best_g[m] = out[m].g;
            }
        }
        if sub == 0 {
            break;
        }
        sub = (sub - 1) & mask;
    }
    let mut gradient = [None; M];
    let mut reason = [""; M];
    for m in 0..M {
        let s = step[m].iter().fold(0.0_f64, |a, b| a.max(*b));
        let uu = best_sd[m];
        if mask == 0 {
            gradient[m] = Some(base.out[m].g);
        } else if s <= 0.01 * uu {
            let scale = if uu > 0.0 { (uu + s) / uu } else { 1.0 };
            gradient[m] = Some(core::array::from_fn(|i| best_g[m][i] * scale));
        } else {
            let mut worst = 0;
            for k in 0..K {
                if step[m][k] > step[m][worst] {
                    worst = k;
                }
            }
            reason[m] = seams[worst].reason;
        }
    }
    Resolved {
        gradient,
        reason,
        warn,
    }
}

/// A gradient output that is available or unavailable with a reason (for `_propagate`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum OutputP<T, const N: usize> {
    /// The output is available, with its full gradient.
    Available(Propagated<T, N>),
    /// The output is unavailable, with the reason.
    Unavailable {
        /// Why.
        reason: &'static str,
    },
}

impl<T, const N: usize> OutputP<T, N> {
    /// Drops the gradient.
    ///
    /// # Usage
    ///
    /// Use it to get the plain uncertain form from the `_propagate` form.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_solar::uncertain::{OutputP, Output};
    /// let o: OutputP<f64, 1> = OutputP::Unavailable { reason: "r" };
    /// assert!(matches!(o.into_output(), Output::Unavailable { .. }));
    /// ```
    ///
    /// # See also
    ///
    /// [`OutputP`] and [`Output`].
    pub fn into_output(self) -> Output<T> {
        match self {
            Self::Available(p) => Output::Available(p.into_uncertain()),
            Self::Unavailable { reason } => Output::Unavailable { reason },
        }
    }
}

/// The inputs of one uncertain call.
pub(crate) struct Call<'a, T, const N: usize> {
    pub values: &'a [T; N],
    pub std_devs: &'a [T; N],
    pub corr: Correlation<'a, T, N>,
    pub strict: bool,
}

/// The shared work of a function with `M` outputs and `K` seams. `plain` holds the plain values.
pub(crate) fn multi<T: Float, const N: usize, const M: usize, const K: usize, F>(
    spec: &Spec<N>,
    plain: Result<[T; M], Error>,
    call: &Call<'_, T, N>,
    seams: &[Seam; K],
    eval: F,
) -> Result<[OutputP<T, N>; M], UncertainError>
where
    F: Fn(&[f64; N], u32) -> Model<N, M, K>,
{
    let r = corr_matrix(call.std_devs, call.corr)?;
    let vals = plain?;
    let x: [f64; N] = core::array::from_fn(|i| call.values[i].to_f64());
    let u: [f64; N] = core::array::from_fn(|i| call.std_devs[i].to_f64());
    let res = resolve(&x, &u, &r, seams, &eval);
    let mut first = None;
    let mut any = false;
    let out = core::array::from_fn(|m| match res.gradient[m] {
        None => {
            first.get_or_insert(res.reason[m]);
            OutputP::Unavailable {
                reason: res.reason[m],
            }
        }
        Some(g) => match assemble(
            spec,
            Ok(vals[m]),
            call.values,
            call.std_devs,
            call.corr,
            g,
            call.strict,
        ) {
            Ok(mut p) => {
                if p.warning.is_none() {
                    p.warning = res.warn.map(|input| Warning::NearLimit { input });
                }
                any = true;
                OutputP::Available(p)
            }
            Err(UncertainError::Unavailable { reason }) => {
                first.get_or_insert(reason);
                OutputP::Unavailable { reason }
            }
            Err(_) => OutputP::Unavailable { reason: "std_dev" },
        },
    });
    if any {
        Ok(out)
    } else {
        Err(UncertainError::Unavailable {
            reason: first.unwrap_or("no output"),
        })
    }
}

/// The shared work of a function with one output.
pub(crate) fn single<T: Float, const N: usize, const K: usize, F>(
    spec: &Spec<N>,
    plain: Result<T, Error>,
    call: &Call<'_, T, N>,
    seams: &[Seam; K],
    eval: F,
) -> Result<Propagated<T, N>, UncertainError>
where
    F: Fn(&[f64; N], u32) -> Model<N, 1, K>,
{
    let [o] = multi(spec, plain.map(|v| [v]), call, seams, eval)?;
    match o {
        OutputP::Available(p) => Ok(p),
        OutputP::Unavailable { reason } => Err(UncertainError::Unavailable { reason }),
    }
}

/// The result of a function with the outputs `ghi`, `dni` and `dhi`: each is available or has a
/// reason.
#[must_use]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ComponentsU<T> {
    /// Global horizontal irradiance.
    pub ghi: Output<T>,
    /// Direct normal irradiance.
    pub dni: Output<T>,
    /// Diffuse horizontal irradiance.
    pub dhi: Output<T>,
}

/// The `_propagate` result of a function with the outputs `ghi`, `dni` and `dhi`.
#[must_use]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ComponentsP<T, const N: usize> {
    /// Global horizontal irradiance.
    pub ghi: OutputP<T, N>,
    /// Direct normal irradiance.
    pub dni: OutputP<T, N>,
    /// Diffuse horizontal irradiance.
    pub dhi: OutputP<T, N>,
}

impl<T, const N: usize> ComponentsP<T, N> {
    pub(crate) fn from_array(a: [OutputP<T, N>; 3]) -> Self {
        let [ghi, dni, dhi] = a;
        Self { ghi, dni, dhi }
    }
    /// Drops the gradients.
    ///
    /// # Usage
    ///
    /// Use it to get the `_u` result struct from the `_propagate` result struct.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_solar::uncertain::{ComponentsP, OutputP};
    /// let u = || OutputP::<f64, 1>::Unavailable { reason: "r" };
    /// let c = ComponentsP { ghi: u(), dni: u(), dhi: u() };
    /// let _ = c.into_components();
    /// ```
    ///
    /// # See also
    ///
    /// [`ComponentsP`] and [`ComponentsU`].
    pub fn into_components(self) -> ComponentsU<T> {
        ComponentsU {
            ghi: self.ghi.into_output(),
            dni: self.dni.into_output(),
            dhi: self.dhi.into_output(),
        }
    }
}
