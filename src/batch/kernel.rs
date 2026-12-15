//! The scalar lane kernel: the shared loop of the batch functions.
//!
//! The kernel works on chunks of at most `LANES` lanes. It uses no heap. Each lane runs the
//! scalar function, so each lane has the same bits as that function.

use crate::error::Error;

/// The most lanes in one chunk.
pub(super) const LANES: usize = 64;

/// The name of the kernel in use: always `"scalar"` in this version.
///
/// # Usage
///
/// Use it to log or test which kernel runs the batch functions.
///
/// # Examples
///
/// ```
/// assert_eq!(ricemath_solar::batch::batch_kernel(), "scalar");
/// ```
///
/// # See also
///
/// [`crate::batch::faiman_temperature_batch`] runs this kernel.
#[must_use]
pub const fn batch_kernel() -> &'static str {
    "scalar"
}

/// Runs `f` on each lane of three equal-length input slices and writes the results to `out`.
/// The caller checked the lengths.
pub(super) fn map3<T: Copy>(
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
