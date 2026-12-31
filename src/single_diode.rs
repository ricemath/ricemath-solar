//! Current and voltage of a solar module with the single-diode model and the De Soto
//! parameters.
//!
//! Tests: `tests/single_diode.rs`; specification: `spec/single_diode.yaml`.
//!
//! Public signatures:
//!
//! ```text
//! pub fn desoto_parameters<T: Float>(s: T, t_cell: T, alpha_sc: T, a_ref: T, il_ref: T, i0_ref: T, rsh_ref: T, rs: T, eg_ref: T, deg_dt: T) -> Result<DesotoParameters<T>, Error>
//! pub fn current_at_voltage<T: Float>(v: T, il: T, i0: T, a: T, rs: T, rsh: T) -> Result<T, Error>
//! pub fn voltage_at_current<T: Float>(i: T, il: T, i0: T, a: T, rs: T, rsh: T) -> Result<T, Error>
//! pub fn open_circuit_voltage<T: Float>(il: T, i0: T, a: T, rs: T, rsh: T) -> Result<T, Error>
//! pub fn short_circuit_current<T: Float>(il: T, i0: T, a: T, rs: T, rsh: T) -> Result<T, Error>
//! pub fn max_power_point<T: Float>(il: T, i0: T, a: T, rs: T, rsh: T) -> Result<MaxPowerPoint<T>, Error>
//! ```
//!
//! Units: currents in A, voltages in V, resistances in ohm, irradiance in W/m^2, temperatures
//! in degrees C. `a` is the modified ideality factor `n Ns k T / q` in V.
//!
//! Circuit equation: `I = IL - I0 (exp((V + I Rs) / a) - 1) - (V + I Rs) / Rsh`. With the
//! diode voltage `w = V + I Rs` the two explicit forms `I(w) = IL - I0 expm1(w / a) - w / Rsh`
//! and `V(w) = w - I(w) Rs` give a curve in which `I` falls and `V` rises with `w`. Each
//! solver finds `w` in a bracket with a Newton step that falls back to bisection, so it always
//! ends (at most 500 steps).
//!
//! Source: Sandia PV Performance Modeling Collaborative, "De Soto Five-Parameter Module
//! Model" (`read: via` the text that asked for this function).

use crate::error::{check_finite, check_positive, check_range, value};
use crate::{Error, Float};

/// Reference irradiance of the De Soto model, W/m^2.
const S_REF: f64 = 1000.0;
/// Reference cell temperature of the De Soto model, degrees C.
const T_REF: f64 = 25.0;
/// Zero degrees C in K.
const KELVIN: f64 = 273.15;
/// Boltzmann constant over the elementary charge (exact SI values), eV/K.
const K_EV: f64 = 1.380_649e-23 / 1.602_176_634e-19;
/// The most steps of a solver.
const MAX_STEPS: usize = 500;

/// The five parameters of the single-diode model at one irradiance and cell temperature.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DesotoParameters<T> {
    /// Photocurrent `IL`, A.
    pub il: T,
    /// Diode saturation current `I0`, A.
    pub i0: T,
    /// Modified ideality factor `a`, V.
    pub a: T,
    /// Series resistance `Rs`, ohm.
    pub rs: T,
    /// Shunt resistance `Rsh`, ohm (infinite at zero irradiance).
    pub rsh: T,
}

/// The maximum power point and the end points of a curve.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MaxPowerPoint<T> {
    /// Voltage at maximum power, V.
    pub v_mp: T,
    /// Current at maximum power, A.
    pub i_mp: T,
    /// Maximum power, W.
    pub p_mp: T,
    /// Short-circuit current, A.
    pub i_sc: T,
    /// Open-circuit voltage, V.
    pub v_oc: T,
    /// Fill factor `p_mp / (i_sc v_oc)`; 0 when `i_sc v_oc` is 0.
    pub fill_factor: T,
}

fn check_shunt<T: Float>(name: &'static str, rsh: T) -> Result<(), Error> {
    // `Rsh` may be infinite but not NaN and not 0 or negative.
    if rsh > T::ZERO {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            name,
            reason: "must be greater than 0 (infinite is allowed)",
        })
    }
}

fn check_circuit<T: Float>(il: T, i0: T, a: T, rs: T, rsh: T) -> Result<(), Error> {
    check_range("il", il, T::ZERO, T::MAX)?;
    check_positive("i0", i0)?;
    check_positive("a", a)?;
    check_range("rs", rs, T::ZERO, T::MAX)?;
    check_shunt("rsh", rsh)
}

/// Circuit with the derived values that every evaluation needs.
#[derive(Clone, Copy)]
struct Circuit<T> {
    il: T,
    i0: T,
    a: T,
    rs: T,
    inv_rsh: T,
}

impl<T: Float> Circuit<T> {
    fn new(il: T, i0: T, a: T, rs: T, rsh: T) -> Self {
        Self {
            il,
            i0,
            a,
            rs,
            inv_rsh: T::ONE / rsh,
        }
    }

    /// `I(w)`.
    fn i(&self, w: T) -> T {
        self.il - self.i0 * (w / self.a).exp_m1() - w * self.inv_rsh
    }

    /// `I'(w)`.
    fn di(&self, w: T) -> T {
        -(self.i0 / self.a) * (w / self.a).exp() - self.inv_rsh
    }

    /// `V(w)`.
    fn v(&self, w: T) -> T {
        w - self.i(w) * self.rs
    }

    /// `V'(w)`.
    fn dv(&self, w: T) -> T {
        T::ONE - self.di(w) * self.rs
    }

    /// `I''(w)`.
    fn d2i(&self, w: T) -> T {
        -(self.i0 / (self.a * self.a)) * (w / self.a).exp()
    }

    /// The diode voltage at open circuit.
    fn w_oc(&self) -> T {
        let hi = self.a * (self.il / self.i0).ln_1p();
        solve(T::ZERO, hi, |w| (-self.i(w), -self.di(w)))
    }

    /// The diode voltage at short circuit.
    fn w_sc(&self) -> T {
        solve(T::ZERO, self.il * self.rs, |w| (self.v(w), self.dv(w)))
    }
}

/// Solves `f(w) = 0` for an increasing `f` with `f(lo) <= 0 <= f(hi)`. `f` gives the value
/// and the slope. Newton step inside the bracket; bisection when the step leaves the bracket
/// or the bracket does not halve in two steps. Always ends within `MAX_STEPS` steps.
fn solve<T: Float>(lo: T, hi: T, f: impl Fn(T) -> (T, T)) -> T {
    let (mut lo, mut hi) = (lo, hi);
    if hi.is_nan() || hi <= lo {
        return lo;
    }
    let mut w = hi;
    let mut width_before = hi - lo;
    for step in 0..MAX_STEPS {
        let (fw, dfw) = f(w);
        if fw == T::ZERO {
            return w;
        }
        if fw > T::ZERO || fw.is_nan() {
            hi = w;
        } else {
            lo = w;
        }
        let width = hi - lo;
        let mid = lo + width * T::HALF;
        if mid <= lo || mid >= hi {
            return mid;
        }
        let newton = w - fw / dfw;
        let stalled = step % 2 == 1 && width > width_before * T::HALF;
        if step % 2 == 1 {
            width_before = width;
        }
        let ok = newton.is_finite() && newton > lo && newton < hi && !stalled;
        let next = if ok { newton } else { mid };
        if ok && (next - w).abs() <= T::EPSILON * T::TWO * next.abs() {
            return next;
        }
        w = next;
    }
    w
}

#[expect(
    clippy::too_many_arguments,
    reason = "the public De Soto signature has ten inputs; grouping them would change the public API"
)]
/// Calculate the five single-diode circuit values of a module at one irradiance and cell
/// temperature from its reference values (De Soto model). Use it before the circuit functions.
///
/// `IL = (S / 1000)(il_ref + alpha_sc (T - 25))`, `Eg = eg_ref (1 + deg_dt (T - 25))`,
/// `I0 = i0_ref (T / T_ref)^3 exp((eg_ref / T_ref - Eg / T) / k)`, `a = a_ref T / T_ref`,
/// `Rsh = rsh_ref 1000 / S`, `Rs = rs`; `T` and `T_ref` in K inside, `k` in eV/K.
///
/// # Usage
///
/// `s` is the effective irradiance in W/m^2 (the air mass modifier is part of it); `t_cell` in
/// degrees C; `alpha_sc` in A/K; `a_ref` in V at 25 C; `il_ref` in A and `i0_ref` in A at
/// 1000 W/m^2 and 25 C; `rsh_ref` in ohm (may be infinite); `rs` in ohm; `eg_ref` in eV (1.121
/// for silicon); `deg_dt` in 1/K (-0.0002677 for silicon). The caller gives both values.
///
/// # Errors
///
/// [`Error::InvalidInput`] for the first argument that breaks its rule: `s` in `[0, MAX]`;
/// `t_cell` finite and above -273.15; `alpha_sc` and `deg_dt` finite; `a_ref`, `i0_ref`,
/// `eg_ref` finite and above 0; `il_ref` and `rs` in `[0, MAX]`; `rsh_ref` above 0 (infinite
/// allowed). [`Error::NoValue`] when a result is not finite or `IL` is below 0.
///
/// # f32 rule
///
/// General algorithm (owner decision D45): computes in the caller's type.
///
/// # Examples
///
/// ```
/// use ricemath_solar::single_diode::desoto_parameters;
/// let p = desoto_parameters(1000.0_f64, 25.0, 0.003, 1.8, 6.0, 1e-10, 300.0, 0.3, 1.121, -0.0002677)?;
/// assert!((p.il - 6.0).abs() < 1e-12 && (p.rsh - 300.0).abs() < 1e-9);
/// # Ok::<(), ricemath_solar::Error>(())
/// ```
///
/// # See also
///
/// [`max_power_point`] takes the five parameters; [`crate::faiman_temperature`] gives `t_cell`.
///
/// Optional reading: [single-diode model](https://en.wikipedia.org/wiki/Solar_cell#Equivalent_circuit_of_a_solar_cell). These
/// articles explain the ideas; they are not scientific citations for this implementation.
pub fn desoto_parameters<T: Float>(
    s: T,
    t_cell: T,
    alpha_sc: T,
    a_ref: T,
    il_ref: T,
    saturation_ref: T,
    rsh_ref: T,
    rs: T,
    eg_ref: T,
    deg_dt: T,
) -> Result<DesotoParameters<T>, Error> {
    check_range("s", s, T::ZERO, T::MAX)?;
    check_range("t_cell", t_cell, T::from_f64(-KELVIN + 1e-6), T::MAX)?;
    check_finite("alpha_sc", alpha_sc)?;
    check_positive("a_ref", a_ref)?;
    check_range("il_ref", il_ref, T::ZERO, T::MAX)?;
    check_positive("i0_ref", saturation_ref)?;
    check_shunt("rsh_ref", rsh_ref)?;
    check_range("rs", rs, T::ZERO, T::MAX)?;
    check_positive("eg_ref", eg_ref)?;
    check_finite("deg_dt", deg_dt)?;
    let dt = t_cell - T::from_f64(T_REF);
    let t_k = t_cell + T::from_f64(KELVIN);
    let t_ref_k = T::from_f64(T_REF + KELVIN);
    let il = s / T::from_f64(S_REF) * (il_ref + alpha_sc * dt);
    if il < T::ZERO {
        return Err(Error::NoValue {
            reason: "the photocurrent is below 0",
        });
    }
    let eg = eg_ref * (T::ONE + deg_dt * dt);
    let ratio = t_k / t_ref_k;
    let expo = (eg_ref / t_ref_k - eg / t_k) / T::from_f64(K_EV);
    let i0 = saturation_ref * ratio * ratio * ratio * expo.exp();
    let rsh = if s == T::ZERO {
        T::MAX + T::MAX
    } else {
        rsh_ref * T::from_f64(S_REF) / s
    };
    Ok(DesotoParameters {
        il: value(il)?,
        i0: value(i0)?,
        a: value(a_ref * ratio)?,
        rs,
        rsh,
    })
}

/// Calculate the current of a solar module at a terminal voltage. Use it to draw the current
/// voltage curve point by point.
///
/// # Usage
///
/// `v` in V, at least 0; `il`, `i0`, `a`, `rs`, `rsh` as in [`DesotoParameters`]. Above the
/// open-circuit voltage the current is negative.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `v` outside `[0, MAX]`, `il` outside `[0, MAX]`, `i0` or `a` not
/// above 0, `rs` outside `[0, MAX]`, `rsh` not above 0 (infinite allowed), in argument order.
/// [`Error::NoValue`] when the result is not finite.
///
/// # f32 rule
///
/// General algorithm (owner decision D45): computes in the caller's type.
///
/// # Examples
///
/// ```
/// use ricemath_solar::single_diode::current_at_voltage;
/// let i = current_at_voltage(0.0_f64, 6.0, 1e-10, 1.8, 0.0, f64::INFINITY)?;
/// assert!((i - 6.0).abs() < 1e-12);
/// # Ok::<(), ricemath_solar::Error>(())
/// ```
///
/// # See also
///
/// [`voltage_at_current`] is the inverse; [`short_circuit_current`] is the value at 0 V.
///
/// Optional reading: [single-diode model](https://en.wikipedia.org/wiki/Solar_cell#Equivalent_circuit_of_a_solar_cell). These
/// articles explain the ideas; they are not scientific citations for this implementation.
pub fn current_at_voltage<T: Float>(v: T, il: T, i0: T, a: T, rs: T, rsh: T) -> Result<T, Error> {
    check_range("v", v, T::ZERO, T::MAX)?;
    check_circuit(il, i0, a, rs, rsh)?;
    let c = Circuit::new(il, i0, a, rs, rsh);
    let w = solve(T::ZERO, v + il * rs, |w| (c.v(w) - v, c.dv(w)));
    value(c.i(w))
}

/// Calculate the voltage of a solar module at a given current. Use it to find a point of the
/// curve when the current is known.
///
/// # Usage
///
/// `i` in A, in `[0, il]`; the other arguments as in [`current_at_voltage`].
///
/// # Errors
///
/// [`Error::InvalidInput`] for `i` outside `[0, il]` (or not finite) and for the other
/// arguments as in [`current_at_voltage`], in argument order (`il` is checked first).
/// [`Error::NoValue`] when the result is not finite.
///
/// # f32 rule
///
/// General algorithm (owner decision D45): computes in the caller's type.
///
/// # Examples
///
/// ```
/// use ricemath_solar::single_diode::voltage_at_current;
/// let v = voltage_at_current(0.0_f64, 6.0, 1e-10, 1.8, 0.0, f64::INFINITY)?;
/// assert!((v - 1.8 * (1.0 + 6.0 / 1e-10_f64).ln()).abs() < 1e-9);
/// # Ok::<(), ricemath_solar::Error>(())
/// ```
///
/// # See also
///
/// [`current_at_voltage`] is the inverse; [`open_circuit_voltage`] is the value at 0 A.
///
/// Optional reading: [single-diode model](https://en.wikipedia.org/wiki/Solar_cell#Equivalent_circuit_of_a_solar_cell). These
/// articles explain the ideas; they are not scientific citations for this implementation.
pub fn voltage_at_current<T: Float>(i: T, il: T, i0: T, a: T, rs: T, rsh: T) -> Result<T, Error> {
    check_circuit(il, i0, a, rs, rsh)?;
    check_range("i", i, T::ZERO, il)?;
    let c = Circuit::new(il, i0, a, rs, rsh);
    let hi = c.w_oc();
    // `I(w) = i` as `i0 expm1(w / a) + w / rsh = il - i`: no cancellation at `i = il`.
    let gap = il - i;
    let w = solve(T::ZERO, hi, |w| {
        ((c.i0 * (w / c.a).exp_m1() + w * c.inv_rsh) - gap, -c.di(w))
    });
    value(w - i * rs)
}

/// Calculate the open-circuit voltage of a solar module, the voltage at 0 A. Use it to find the
/// right end of the current voltage curve.
///
/// # Usage
///
/// Arguments as in [`desoto_parameters`] results. With `rs = 0` and infinite `rsh` it is
/// `a ln(1 + il / i0)`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `il` outside `[0, MAX]`, `i0` or `a` not above 0, `rs` outside
/// `[0, MAX]`, `rsh` not above 0, in argument order. [`Error::NoValue`] when not finite.
///
/// # f32 rule
///
/// General algorithm (owner decision D45): computes in the caller's type.
///
/// # Examples
///
/// ```
/// use ricemath_solar::single_diode::open_circuit_voltage;
/// let v = open_circuit_voltage(6.0_f64, 1e-10, 1.8, 0.3, f64::INFINITY)?;
/// assert!((v - 1.8 * (1.0 + 6.0 / 1e-10_f64).ln()).abs() < 1e-9);
/// # Ok::<(), ricemath_solar::Error>(())
/// ```
///
/// # See also
///
/// [`short_circuit_current`] is the other end point; [`max_power_point`] gives both.
///
/// Optional reading: [single-diode model](https://en.wikipedia.org/wiki/Solar_cell#Equivalent_circuit_of_a_solar_cell). These
/// articles explain the ideas; they are not scientific citations for this implementation.
pub fn open_circuit_voltage<T: Float>(il: T, i0: T, a: T, rs: T, rsh: T) -> Result<T, Error> {
    check_circuit(il, i0, a, rs, rsh)?;
    value(Circuit::new(il, i0, a, rs, rsh).w_oc())
}

/// Calculate the short-circuit current of a solar module, the current at 0 V. Use it to find the
/// left end of the current voltage curve.
///
/// # Usage
///
/// Arguments as in [`open_circuit_voltage`]. With `rs = 0` it is `il`.
///
/// # Errors
///
/// As [`open_circuit_voltage`].
///
/// # f32 rule
///
/// General algorithm (owner decision D45): computes in the caller's type.
///
/// # Examples
///
/// ```
/// use ricemath_solar::single_diode::short_circuit_current;
/// let i = short_circuit_current(6.0_f64, 1e-10, 1.8, 0.0, 300.0)?;
/// assert!((i - 6.0).abs() < 1e-12);
/// # Ok::<(), ricemath_solar::Error>(())
/// ```
///
/// # See also
///
/// [`open_circuit_voltage`] is the other end point; [`current_at_voltage`] takes any voltage.
///
/// Optional reading: [single-diode model](https://en.wikipedia.org/wiki/Solar_cell#Equivalent_circuit_of_a_solar_cell). These
/// articles explain the ideas; they are not scientific citations for this implementation.
pub fn short_circuit_current<T: Float>(il: T, i0: T, a: T, rs: T, rsh: T) -> Result<T, Error> {
    check_circuit(il, i0, a, rs, rsh)?;
    let c = Circuit::new(il, i0, a, rs, rsh);
    value(c.i(c.w_sc()))
}

/// Calculate the maximum power point of a solar module and the two end points of its curve. Use
/// it to find the electric power a module gives.
///
/// Maximizes `P(w) = I(w) V(w)` between the diode voltage at 0 V and at 0 A, by the root of
/// `dP/dw = I' V + I V'` with `I' = -(I0 / a) exp(w / a) - 1 / Rsh` and `V' = 1 - I' Rs`.
///
/// # Usage
///
/// Arguments as in [`open_circuit_voltage`]. With `il = 0` all results are 0.
///
/// # Errors
///
/// As [`open_circuit_voltage`].
///
/// # f32 rule
///
/// General algorithm (owner decision D45): computes in the caller's type.
///
/// # Examples
///
/// ```
/// use ricemath_solar::single_diode::max_power_point;
/// let m = max_power_point(6.0_f64, 1e-10, 1.8, 0.3, 300.0)?;
/// assert!(m.p_mp > 0.0 && m.fill_factor > 0.5 && m.fill_factor < 1.0);
/// # Ok::<(), ricemath_solar::Error>(())
/// ```
///
/// # See also
///
/// [`desoto_parameters`] gives the arguments; [`open_circuit_voltage`] and
/// [`short_circuit_current`] give single end points.
///
/// Optional reading: [single-diode model](https://en.wikipedia.org/wiki/Solar_cell#Equivalent_circuit_of_a_solar_cell). These
/// articles explain the ideas; they are not scientific citations for this implementation.
pub fn max_power_point<T: Float>(
    il: T,
    i0: T,
    a: T,
    rs: T,
    rsh: T,
) -> Result<MaxPowerPoint<T>, Error> {
    check_circuit(il, i0, a, rs, rsh)?;
    let c = Circuit::new(il, i0, a, rs, rsh);
    let w_short = c.w_sc();
    let w_open = c.w_oc();
    let w_mp = solve(w_short, w_open, |w| {
        let (i, di, v, dv) = (c.i(w), c.di(w), c.v(w), c.dv(w));
        let d2i = c.d2i(w);
        // Increasing form of -dP/dw and its slope.
        let f = -(di * v + i * dv);
        let df = -(d2i * v + T::TWO * di * dv - i * d2i * c.rs);
        (f, df)
    });
    let i_mp = c.i(w_mp);
    let v_mp = c.v(w_mp);
    let i_sc = c.i(w_short);
    let v_oc = c.v(w_open);
    let p_mp = i_mp * v_mp;
    let denom = i_sc * v_oc;
    let fill_factor = if denom > T::ZERO {
        p_mp / denom
    } else {
        T::ZERO
    };
    Ok(MaxPowerPoint {
        v_mp: value(v_mp)?,
        i_mp: value(i_mp)?,
        p_mp: value(p_mp)?,
        i_sc: value(i_sc)?,
        v_oc: value(v_oc)?,
        fill_factor: value(fill_factor)?,
    })
}

#[rustfmt::skip]
#[path = "generated/single_diode.rs"]
mod forms;
pub use forms::*;
