//! The scalar lane kernel: the shared loop of the batch functions.
//!
//! The kernel works on chunks of at most `LANES` lanes. It uses no heap. Each lane runs the
//! scalar function, so each lane has the same bits as that function.

use super::Thermal;
use crate::{Float, error::Error};

/// The most lanes in one chunk.
pub(super) const LANES: usize = 64;

/// Reports which processor kernel will run the batch calculations. Use it to check whether a run
/// selects scalar or vector operations.
///
/// The active kernel: `"avx2"`, `"neon"`, or `"scalar"`.
///
/// # Usage
///
/// Use it to log or test which kernel runs the batch functions.
///
/// # Examples
///
/// ```
/// assert!(["scalar", "avx2", "neon"].contains(&ricemath_solar::batch::batch_kernel()));
/// ```
///
/// # References
///
/// Method: `docs/methods/batch.md#batch_kernel`.
///
/// # See also
///
/// [`crate::batch::faiman_temperature_batch`] runs this kernel.
///
/// [`crate::batch::faiman_temperature_batch`] uses the selected kernel for temperature records.
///
/// Optional reading: [vector
/// operations](https://en.wikipedia.org/wiki/Single_instruction,_multiple_data). These articles
/// explain the ideas; they are not scientific citations for this implementation.
#[must_use]
pub fn batch_kernel() -> &'static str {
    #[cfg(feature = "simd")]
    if crate::simd::available() {
        return if cfg!(target_arch = "aarch64") {
            "neon"
        } else {
            "avx2"
        };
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
    let lanes = match (batch_kernel(), T::MANTISSA_DIGITS) {
        ("avx2", 53) | ("neon", 24) => 4,
        ("avx2", _) => 8,
        ("neon", _) => 2,
        _ => LANES,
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
