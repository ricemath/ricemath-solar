//! NEON arithmetic in scalar operation order, with no fused operations.

use crate::{Float, batch::Thermal};
use core::arch::aarch64::{
    vaddq_f32, vaddq_f64, vdivq_f32, vdivq_f64, vdupq_n_f32, vdupq_n_f64, vld1q_f32, vld1q_f64,
    vmulq_f32, vmulq_f64, vst1q_f32, vst1q_f64, vsubq_f32, vsubq_f64,
};

macro_rules! kernel {
    ($name:ident, $t:ty, $n:literal, $load:ident, $store:ident, $set:ident,
     $add:ident, $sub:ident, $mul:ident, $div:ident) => {
        #[target_feature(enable = "neon")]
        unsafe fn $name(op: Thermal<$t>, a: [$t; $n], b: [$t; $n], c: [$t; $n]) -> [$t; $n] {
            // SAFETY: the array has one full vector of readable elements.
            let p = unsafe { $load(a.as_ptr()) };
            // SAFETY: the array has one full vector of readable elements.
            let t = unsafe { $load(b.as_ptr()) };
            // SAFETY: the array has one full vector of readable elements.
            let w = unsafe { $load(c.as_ptr()) };
            let y = match op {
                Thermal::Faiman(u0, u1) => {
                    let wind = $mul($set(u1), w);
                    let denominator = $add($set(u0), wind);
                    $add(t, $div(p, denominator))
                }
                Thermal::Pvsyst([uc, uv, efficiency, alpha]) => {
                    let absorbed = $mul(p, $set(alpha));
                    let heat = $mul(absorbed, $sub($set(1.0), $set(efficiency)));
                    let denominator = $add($set(uc), $mul($set(uv), w));
                    $add(t, $div(heat, denominator))
                }
                Thermal::Ross(noct) => {
                    let factor = $div($sub($set(noct), $set(20.0)), $set(800.0));
                    $add(t, $mul(factor, p))
                }
            };
            let mut out = [0.0; $n];
            // SAFETY: the array has one full vector of writable elements.
            unsafe { $store(out.as_mut_ptr(), y) };
            out
        }
    };
}

kernel!(
    f64_kernel,
    f64,
    2,
    vld1q_f64,
    vst1q_f64,
    vdupq_n_f64,
    vaddq_f64,
    vsubq_f64,
    vmulq_f64,
    vdivq_f64
);
kernel!(
    f32_kernel,
    f32,
    4,
    vld1q_f32,
    vst1q_f32,
    vdupq_n_f32,
    vaddq_f32,
    vsubq_f32,
    vmulq_f32,
    vdivq_f32
);

fn convert<T: Float, U: Float>(op: Thermal<T>) -> Thermal<U> {
    let cv = |v: T| U::from_f64(v.to_f64());
    match op {
        Thermal::Faiman(a, b) => Thermal::Faiman(cv(a), cv(b)),
        Thermal::Pvsyst(p) => Thermal::Pvsyst(p.map(cv)),
        Thermal::Ross(n) => Thermal::Ross(cv(n)),
    }
}

pub(super) fn evaluate<T: Float>(op: Thermal<T>, a: &[T], b: &[T], c: &[T]) -> [T; 8] {
    let read = |s: &[T], i| s.get(i).copied().unwrap_or(T::ZERO).to_f64();
    if T::MANTISSA_DIGITS == 53 {
        let a = core::array::from_fn(|i| read(a, i));
        let b = core::array::from_fn(|i| read(b, i));
        let c = core::array::from_fn(|i| read(c, i));
        // SAFETY: ARM64 has NEON; all arrays contain two lanes.
        let result = unsafe { f64_kernel(convert(op), a, b, c) };
        core::array::from_fn(|i| T::from_f64(result.get(i).copied().unwrap_or(0.0)))
    } else {
        let a = core::array::from_fn(|i| <f32 as Float>::from_f64(read(a, i)));
        let b = core::array::from_fn(|i| <f32 as Float>::from_f64(read(b, i)));
        let c = core::array::from_fn(|i| <f32 as Float>::from_f64(read(c, i)));
        // SAFETY: ARM64 has NEON; all arrays contain four lanes.
        let result = unsafe { f32_kernel(convert(op), a, b, c) };
        core::array::from_fn(|i| T::from_f64(f64::from(result.get(i).copied().unwrap_or(0.0))))
    }
}
