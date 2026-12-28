//! The scalar lane kernel: the shared loop of the batch functions.
//!
//! The kernel works on chunks of at most `LANES` lanes. It uses no heap. Each lane runs the
//! scalar function, so each lane has the same bits as that function.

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
    // No AVX2 or NEON kernel is faster than the scalar kernel (docs/benchmarks.md), so the
    // batch functions always run the scalar kernel.
    #[cfg(all(feature = "simd", any(target_arch = "x86_64", target_arch = "aarch64")))]
    {
        crate::simd::scalar_name()
    }
    #[cfg(not(all(feature = "simd", any(target_arch = "x86_64", target_arch = "aarch64"))))]
    {
        "scalar"
    }
}

/// Runs `f` on each lane of three equal-length input slices and writes the results to `out`.
/// The caller checked the lengths. Each lane runs the scalar function, so each lane has its bits.
pub(super) fn map3<T: Float>(
    a: &[T],
    b: &[T],
    c: &[T],
    out: &mut [Result<T, Error>],
    f: impl Fn(T, T, T) -> Result<T, Error>,
) {
    let chunks = a
        .chunks(LANES)
        .zip(b.chunks(LANES))
        .zip(c.chunks(LANES))
        .zip(out.chunks_mut(LANES));
    for (((ca, cb), cc), co) in chunks {
        for (((x, y), z), slot) in ca.iter().zip(cb).zip(cc).zip(co) {
            *slot = f(*x, *y, *z);
        }
    }
}
