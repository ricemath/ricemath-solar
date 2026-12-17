//! AVX2 arithmetic in scalar operation order, with no fused operations.

use crate::{Float, batch::Thermal};
use core::arch::x86_64::{
    _mm256_add_pd, _mm256_add_ps, _mm256_div_pd, _mm256_div_ps, _mm256_loadu_pd, _mm256_loadu_ps,
    _mm256_mul_pd, _mm256_mul_ps, _mm256_set1_pd, _mm256_set1_ps, _mm256_storeu_pd,
    _mm256_storeu_ps, _mm256_sub_pd, _mm256_sub_ps,
};

macro_rules! kernel {
    ($name:ident, $t:ty, $n:literal, $load:ident, $store:ident, $set:ident,
     $add:ident, $sub:ident, $mul:ident, $div:ident) => {
        #[target_feature(enable = "avx2")]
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
    4,
    _mm256_loadu_pd,
    _mm256_storeu_pd,
    _mm256_set1_pd,
    _mm256_add_pd,
    _mm256_sub_pd,
    _mm256_mul_pd,
    _mm256_div_pd
);
kernel!(
    f32_kernel,
    f32,
    8,
    _mm256_loadu_ps,
    _mm256_storeu_ps,
    _mm256_set1_ps,
    _mm256_add_ps,
    _mm256_sub_ps,
    _mm256_mul_ps,
    _mm256_div_ps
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
        // SAFETY: the caller checked AVX2 support; all arrays contain four lanes.
        let result = unsafe { f64_kernel(convert(op), a, b, c) };
        core::array::from_fn(|i| T::from_f64(result.get(i).copied().unwrap_or(0.0)))
    } else {
        let a = core::array::from_fn(|i| <f32 as Float>::from_f64(read(a, i)));
        let b = core::array::from_fn(|i| <f32 as Float>::from_f64(read(b, i)));
        let c = core::array::from_fn(|i| <f32 as Float>::from_f64(read(c, i)));
        // SAFETY: the caller checked AVX2 support; all arrays contain eight lanes.
        let result = unsafe { f32_kernel(convert(op), a, b, c) };
        result.map(|v| T::from_f64(f64::from(v)))
    }
}
