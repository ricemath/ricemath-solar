//! Numbers with an uncertainty: the types and the propagation helpers of the `_u` functions.
//!
//! A caller who wants no uncertainty never uses this module. A `_u` function takes one
//! [`Measured`] for each real input of its plain function, in the same order, and gives an
//! [`Uncertain`] whose value has the same bits as the plain result. The variance of the result
//! is the sum over i and j of `g[i] g[j] u[i] u[j] r[i][j]` (`g` the partial derivatives, `u`
//! the standard deviations, `r` the correlation matrix, the identity when none is given).
//! Everything is calculated in `f64`; an `f32` result is rounded once at the end.
//!
//! The measured type is the shared type [`Measured`] of `ricemath-core`, which the ricemath libraries use in common, so a measured value of one library goes into another with no conversion. Read it with `value()` and `std_dev()`; `Measured::from_fraction` makes an input with no uncertainty.

use crate::{Error, Float};
use core::fmt;

pub use num_core::Fraction;
pub use num_core::measured::Measured;

impl From<num_core::measured::UncertainError> for UncertainError {
    fn from(e: num_core::measured::UncertainError) -> Self {
        use num_core::measured::UncertainError as Shared;
        match e {
            Shared::BadCorrelation { .. } => Self::InvalidCorrelation,
            Shared::Unavailable(u) => Self::Unavailable { reason: u.reason },
            _ => Self::InvalidStdDev,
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
    for (i, row) in r.iter().enumerate() {
        if (*row.get(i).ok_or(bad)? - 1.0).abs() > 0.0 {
            return Err(bad);
        }
        for (j, entry) in row.iter().enumerate().take(i) {
            let transpose = r.get(j).and_then(|row| row.get(i)).ok_or(bad)?;
            if (*entry - *transpose).abs() > TOL || !entry.is_finite() {
                return Err(bad);
            }
        }
    }
    let mut l = [[0.0_f64; N]; N];
    for (j, row) in r.iter().enumerate() {
        let (before, rest) = l.split_at_mut(j);
        let (pivot_row, after) = rest.split_first_mut().ok_or(bad)?;
        let mut d = *row.get(j).ok_or(bad)?;
        for x in pivot_row.iter().take(j) {
            d -= x * x;
        }
        if d < -TOL {
            return Err(bad);
        }
        let piv = if d > TOL { d.sqrt() } else { 0.0 };
        *pivot_row.get_mut(j).ok_or(bad)? = piv;
        for (other, source) in after.iter_mut().zip(r.iter().skip(before.len() + 1)) {
            let mut s = *source.get(j).ok_or(bad)?;
            for (a, b) in other.iter().zip(pivot_row.iter()).take(j) {
                s -= a * b;
            }
            if piv > 0.0 {
                *other.get_mut(j).ok_or(bad)? = s / piv;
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
            let c = m.map(|row| row.map(Float::to_f64));
            check_correlation(&c)?;
            Some(c)
        }
        None => None,
    };
    let value = plain?;
    let u: [f64; N] = std_devs.map(Float::to_f64);
    let mut g = gradient;
    for ((derivative, uncertainty), name) in g.iter_mut().zip(&u).zip(spec.names) {
        if !derivative.is_finite() {
            if strict || *uncertainty > 0.0 {
                return Err(UncertainError::Unavailable { reason: name });
            }
            *derivative = 0.0;
        }
    }
    let sd = std_dev_of(&g, &u, &r);
    if !sd.is_finite() {
        return Err(UncertainError::Unavailable { reason: "std_dev" });
    }
    let mut warning = None;
    for (((value, uncertainty), (lo, hi)), name) in
        values.iter().zip(&u).zip(spec.ranges).zip(spec.names)
    {
        let v = value.to_f64();
        let low = lo.is_some_and(|lo| v - 2.0 * uncertainty < lo);
        let high = hi.is_some_and(|hi| v + 2.0 * uncertainty > hi);
        if *uncertainty > 0.0 && (low || high) {
            warning = Some(Warning::NearLimit { input: name });
            break;
        }
    }
    Ok(Propagated {
        value,
        std_dev: T::from_f64(sd),
        gradient: g.map(T::from_f64),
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
        let g = core::array::from_fn(|index| if index == i { 1.0 } else { 0.0 });
        Self { v, g }
    }
    fn lift(self, v: f64, d: f64) -> Self {
        Self {
            v,
            g: self.g.map(|derivative| d * derivative),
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
            g: zip_gradients(self.g, x.g, |a, b| (x.v * a - self.v * b) / r2),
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

fn zip_gradients<const N: usize>(
    a: [f64; N],
    b: [f64; N],
    f: impl Fn(f64, f64) -> f64,
) -> [f64; N] {
    let mut out = [0.0; N];
    for ((entry, left), right) in out.iter_mut().zip(a).zip(b) {
        *entry = f(left, right);
    }
    out
}

impl<const N: usize> core::ops::Add for Dual<N> {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        Self {
            v: self.v + o.v,
            g: zip_gradients(self.g, o.g, |a, b| a + b),
        }
    }
}
impl<const N: usize> core::ops::Sub for Dual<N> {
    type Output = Self;
    fn sub(self, o: Self) -> Self {
        Self {
            v: self.v - o.v,
            g: zip_gradients(self.g, o.g, |a, b| a - b),
        }
    }
}
impl<const N: usize> Dual<N> {
    /// The product rule.
    fn product(self, o: Self) -> Self {
        Self {
            v: self.v * o.v,
            g: zip_gradients(self.g, o.g, |a, b| a * o.v + self.v * b),
        }
    }
    /// The quotient rule.
    fn quotient(self, o: Self) -> Self {
        let q = self.v / o.v;
        Self {
            v: q,
            g: zip_gradients(self.g, o.g, |a, b| (a - q * b) / o.v),
        }
    }
}
impl<const N: usize> core::ops::Mul for Dual<N> {
    type Output = Self;
    fn mul(self, o: Self) -> Self {
        self.product(o)
    }
}
impl<const N: usize> core::ops::Div for Dual<N> {
    type Output = Self;
    fn div(self, o: Self) -> Self {
        self.quotient(o)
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

/// The standard deviation of `sum g_i g_j u_i u_j r_ij`. A term with a zero deviation or a zero
/// correlation adds nothing and is skipped, so `inf * 0` never appears. When the plain sum is not
/// finite, the sum is redone with every term divided by `m`, the largest `|g_i u_i|`, and the
/// result is `m * sqrt(sum)`. Returns infinity when that is not finite either, so the caller
/// reports "not available" and a NaN never reaches `max`.
fn std_dev_of<const N: usize>(g: &[f64; N], u: &[f64; N], r: &CorrMatrix<N>) -> f64 {
    let mut var = 0.0_f64;
    let mut rows = r.iter().flatten();
    for (i, (gi, ui)) in g.iter().zip(u).enumerate() {
        let mut entries = rows.next().into_iter().flatten();
        for (j, (gj, uj)) in g.iter().zip(u).enumerate() {
            let c = entries
                .next()
                .copied()
                .unwrap_or(if i == j { 1.0 } else { 0.0 });
            if *ui == 0.0 || *uj == 0.0 || c == 0.0 {
                continue;
            }
            var += gi * gj * ui * uj * c;
        }
    }
    if var.is_finite() {
        return if var > 0.0 { var.sqrt() } else { 0.0 };
    }
    scaled_std_dev(g, u, r)
}

/// The variance sum with each term scaled by `1 / m`, where `m` is the largest `|g_i u_i|`
/// over the inputs with a nonzero deviation: `m * sqrt(max(0, sum))`. Infinity when `m` is
/// not finite or the sum is NaN.
fn scaled_std_dev<const N: usize>(g: &[f64; N], u: &[f64; N], r: &CorrMatrix<N>) -> f64 {
    let mut m = 0.0_f64;
    for (gi, ui) in g.iter().zip(u) {
        if *ui != 0.0 {
            m = m.max((gi * ui).abs());
        }
    }
    if !m.is_finite() {
        return f64::INFINITY;
    }
    if m == 0.0 {
        return 0.0;
    }
    let mut sum = 0.0_f64;
    let mut rows = r.iter().flatten();
    for (i, (gi, ui)) in g.iter().zip(u).enumerate() {
        let mut entries = rows.next().into_iter().flatten();
        for (j, (gj, uj)) in g.iter().zip(u).enumerate() {
            let c = entries
                .next()
                .copied()
                .unwrap_or(if i == j { 1.0 } else { 0.0 });
            if *ui == 0.0 || *uj == 0.0 || c == 0.0 {
                continue;
            }
            sum += (gi * ui / m) * (gj * uj / m) * c;
        }
    }
    if sum.is_nan() {
        return f64::INFINITY;
    }
    let result = m * sum.max(0.0).sqrt();
    if result.is_finite() {
        result
    } else {
        f64::INFINITY
    }
}

/// Checks the standard deviations and the matrix; gives the matrix in `f64`.
fn corr_matrix<T: Float, const N: usize>(
    std_devs: &[T; N],
    corr: Correlation<'_, T, N>,
) -> Result<CorrMatrix<N>, UncertainError> {
    check_std_dev(std_devs)?;
    match corr {
        Some(m) => {
            let c = m.map(|row| row.map(Float::to_f64));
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

/// Moves to a seam along its deciding gradient with eight Newton steps.
fn seam_point<const N: usize, const M: usize, const K: usize>(
    x: &[f64; N],
    k: usize,
    eval: &impl Fn(&[f64; N], u32) -> Model<N, M, K>,
) -> [f64; N] {
    let mut xs = *x;
    for _ in 0..8 {
        let Some(dk) = eval(&xs, 0).dec.get(k).copied() else {
            break;
        };
        let n2: f64 = dk.g.iter().map(|a| a * a).sum();
        if n2 <= 0.0 || dk.v == 0.0 {
            break;
        }
        for (value, derivative) in xs.iter_mut().zip(dk.g) {
            *value -= dk.v / n2 * derivative;
        }
    }
    xs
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
    for (k, (d, seam)) in base.dec.iter().zip(seams).enumerate() {
        let sd = std_dev_of(&d.g, u, r);
        if !(sd > 0.0 && d.v.abs() <= 2.0 * sd) {
            continue;
        }
        mask |= 1 << k;
        if warn.is_none() {
            warn = Some(seam.input);
        }
        let xs = seam_point(x, k, eval);
        let a = eval(&xs, 0).out;
        let b = eval(&xs, 1 << k).out;
        for ((steps, left), right) in step.iter_mut().zip(a).zip(b) {
            let s = (left.v - right.v).abs();
            if let Some(entry) = steps.get_mut(k) {
                *entry = if s.is_finite() { s } else { f64::INFINITY };
            }
        }
    }
    let mut best_sd = [0.0_f64; M];
    let mut best_g = [[0.0_f64; N]; M];
    let mut sub = mask;
    loop {
        let out = eval(x, sub).out;
        for ((output, sd_max), gradient) in out.iter().zip(&mut best_sd).zip(&mut best_g) {
            let sd = std_dev_of(&output.g, u, r);
            if sd >= *sd_max {
                *sd_max = sd;
                *gradient = output.g;
            }
        }
        if sub == 0 {
            break;
        }
        sub = (sub - 1) & mask;
    }
    let mut gradient = [None; M];
    let mut reason = [""; M];
    for (((((gradient, reason), steps), uu), best), output) in gradient
        .iter_mut()
        .zip(&mut reason)
        .zip(step)
        .zip(best_sd)
        .zip(best_g)
        .zip(base.out)
    {
        let s = steps.iter().fold(0.0_f64, |a, b| a.max(*b));
        if mask == 0 {
            *gradient = Some(output.g);
        } else if s <= 0.01 * uu {
            let scale = if uu > 0.0 { (uu + s) / uu } else { 1.0 };
            *gradient = Some(best.map(|derivative| derivative * scale));
        } else {
            let mut worst = steps.first().copied().unwrap_or(0.0);
            *reason = seams.first().map_or("", |seam| seam.reason);
            for (step, seam) in steps.iter().zip(seams) {
                if *step > worst {
                    worst = *step;
                    *reason = seam.reason;
                }
            }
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
    let x: [f64; N] = call.values.map(Float::to_f64);
    let u: [f64; N] = call.std_devs.map(Float::to_f64);
    let res = resolve(&x, &u, &r, seams, &eval);
    let mut first = None;
    let mut any = false;
    let mut out = [OutputP::Unavailable {
        reason: "no output",
    }; M];
    for (((output, gradient), reason), value) in
        out.iter_mut().zip(res.gradient).zip(res.reason).zip(vals)
    {
        *output = match gradient {
            None => {
                first.get_or_insert(reason);
                OutputP::Unavailable { reason }
            }
            Some(g) => match assemble(
                spec,
                Ok(value),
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
        };
    }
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

#[cfg(test)]
mod variance_overflow_tests {
    use super::std_dev_of;

    #[test]
    fn a_huge_slope_with_zero_deviation_gives_the_other_term() {
        // Given slopes [1e200, 1], deviations [0, 1] and no correlation, when the standard deviation is taken, then it is 1 (no inf * 0 term).
        let sd = std_dev_of(&[1e200, 1.0], &[0.0, 1.0], &None);
        assert_eq!(sd, 1.0);
    }

    #[test]
    fn two_huge_slopes_with_negative_correlation_give_the_true_value() {
        // Given slopes [1e200, 1e200], deviations [1, 1] and correlation -0.5, when the standard deviation is taken, then it is 1e200, never 0.
        let r = Some([[1.0, -0.5], [-0.5, 1.0]]);
        let sd = std_dev_of(&[1e200, 1e200], &[1.0, 1.0], &r);
        assert!((sd / 1e200 - 1.0).abs() < 1e-12, "sd = {sd}");
    }

    #[test]
    fn an_ordinary_case_is_unchanged() {
        // Given slopes [2, 3], deviations [0.5, 0.25] and no correlation, when the variance is taken, then its root is 1.5625 under the square root.
        assert_eq!(std_dev_of(&[2.0, 3.0], &[0.5, 0.25], &None), 1.5625_f64.sqrt());
    }
}
