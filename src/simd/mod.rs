//! Optional processor kernels. Scalar functions define the results and errors.

use crate::{Float, batch::Thermal};

#[cfg(target_arch = "aarch64")]
mod aarch64;
#[cfg(target_arch = "x86_64")]
mod x86_64;

#[cfg(feature = "std")]
std::thread_local! { static FORCE_SCALAR: core::cell::Cell<bool> = const { core::cell::Cell::new(false) }; }

/// Selects scalar batch calculations on the current thread. Use it to compare batch results with
/// the scalar reference, then restore normal dispatch.
///
/// Force scalar batch execution on this thread for testing. Pass false to restore dispatch.
///
/// # Usage
/// Set true before a scalar reference check, then restore false on the same thread.
///
/// # Examples
/// ```
/// # #[cfg(all(feature = "simd", feature = "std"))] {
/// ricemath_solar::batch::force_scalar_kernel(true);
/// assert_eq!(ricemath_solar::batch::batch_kernel(), "scalar");
/// ricemath_solar::batch::force_scalar_kernel(false);
/// # }
/// ```
///
/// # References
///
/// Method: `docs/methods/bulk.md#force_scalar_kernel`.
///
/// # See also
/// [`crate::batch::batch_kernel`] reports the selected kernel.
///
/// [`crate::batch::batch_kernel`] reports the kernel selected for the batch temperature calls.
///
/// Optional reading: [vector
/// operations](https://en.wikipedia.org/wiki/Single_instruction,_multiple_data). These articles
/// explain the ideas; they are not scientific citations for this implementation.
#[cfg(feature = "std")]
#[doc(hidden)]
pub fn force_scalar_kernel(force: bool) {
    FORCE_SCALAR.set(force);
}

pub(crate) fn available() -> bool {
    #[cfg(all(feature = "std", target_arch = "x86_64"))]
    {
        !FORCE_SCALAR.get() && std::is_x86_feature_detected!("avx2")
    }
    #[cfg(all(feature = "std", target_arch = "aarch64"))]
    {
        !FORCE_SCALAR.get()
    }
    #[cfg(all(not(feature = "std"), target_arch = "aarch64"))]
    {
        true
    }
    #[cfg(not(any(target_arch = "aarch64", all(feature = "std", target_arch = "x86_64"))))]
    false
}

pub(crate) fn evaluate<T: Float>(op: Thermal<T>, a: &[T], b: &[T], c: &[T]) -> [T; 8] {
    #[cfg(target_arch = "x86_64")]
    if available() {
        return x86_64::evaluate(op, a, b, c);
    }
    #[cfg(target_arch = "aarch64")]
    if available() {
        return aarch64::evaluate(op, a, b, c);
    }
    let _ = (op, a, b, c);
    [T::ZERO; 8]
}
