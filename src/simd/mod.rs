//! Optional processor kernels. Scalar functions define the results and errors.

use crate::{Float, batch::Thermal};

#[cfg(target_arch = "x86_64")]
mod x86_64;

#[cfg(feature = "std")]
std::thread_local! { static FORCE_SCALAR: core::cell::Cell<bool> = const { core::cell::Cell::new(false) }; }

/// Force scalar batch execution on this thread for testing. Pass false to restore dispatch.
#[cfg(feature = "std")]
#[doc(hidden)]
pub fn force_scalar_kernel(force: bool) {
    FORCE_SCALAR.set(force);
}

pub(crate) fn available() -> bool {
    #[cfg(all(feature = "std", target_arch = "x86_64"))]
    {
        return !FORCE_SCALAR.get() && std::is_x86_feature_detected!("avx2");
    }
    #[cfg(not(all(feature = "std", target_arch = "x86_64")))]
    false
}

pub(crate) fn evaluate<T: Float>(op: Thermal<T>, a: &[T], b: &[T], c: &[T]) -> [T; 8] {
    #[cfg(target_arch = "x86_64")]
    if available() {
        return x86_64::evaluate(op, a, b, c);
    }
    let _ = (op, a, b, c);
    [T::ZERO; 8]
}
