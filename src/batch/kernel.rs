//! The scalar lane kernel: the shared loop of the batch functions.
//!
//! The kernel works on chunks of at most `LANES` lanes. It uses no heap. Each lane runs the
//! scalar function, so each lane has the same bits as that function.

use super::Thermal;
use crate::{Float, error::Error};

/// The most lanes in one chunk.
pub(super) const LANES: usize = 64;

/// The name of the kernel in use: `"avx2"` when enabled and available, otherwise `"scalar"`.
///
/// # Usage
///
/// Use it to log or test which kernel runs the batch functions.
///
/// # Examples
///
/// ```
/// assert!(["scalar", "avx2"].contains(&ricemath_solar::batch::batch_kernel()));
/// ```
///
/// # See also
///
/// [`crate::batch::faiman_temperature_batch`] runs this kernel.
#[must_use]
pub fn batch_kernel() -> &'static str {
    #[cfg(feature = "simd")]
    if crate::simd::available() {
        return "avx2";
    }
    "scalar"
}

/// Runs `f` on each lane of three equal-length input slices and writes the results to `out`.
/// The caller checked the lengths.
pub(super) fn map3<T: Float>(
    a: &[T],
    b: &[T],
    c: &[T],
    out: &mut [Result<T, Error>],
    operation: Thermal<T>,
    f: impl Fn(T, T, T) -> Result<T, Error>,
) {
    #[cfg(not(feature = "simd"))]
    let _ = operation;
    let lanes = if batch_kernel() == "avx2" {
        if T::MANTISSA_DIGITS == 53 { 4 } else { 8 }
    } else {
        LANES
    };
    let chunks = a
        .chunks(lanes)
        .zip(b.chunks(lanes))
        .zip(c.chunks(lanes))
        .zip(out.chunks_mut(lanes));
    for (((ca, cb), cc), co) in chunks {
        #[cfg(feature = "simd")]
        let vector = if ca.len() == lanes && crate::simd::available() {
            Some(crate::simd::evaluate(operation, ca, cb, cc))
        } else {
            None
        };
        for (index, (((x, y), z), slot)) in ca.iter().zip(cb).zip(cc).zip(co).enumerate() {
            *slot = f(*x, *y, *z);
            #[cfg(feature = "simd")]
            if slot.is_ok() {
                if let Some(values) = &vector {
                    *slot = Ok(values.get(index).copied().unwrap_or(T::ZERO));
                }
            }
            #[cfg(not(feature = "simd"))]
            let _ = index;
        }
    }
}
