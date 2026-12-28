//! The feature `simd` keeps this switch. No AVX2 or NEON kernel runs: none was faster than the
//! scalar kernel (docs/benchmarks.md). Scalar functions define the results and errors.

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

/// Name of the kernel that runs: always `"scalar"`. This is the one `unsafe` block of the module;
/// it keeps the lint exception of `src/lib.rs` in use while no vector kernel is faster.
#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
pub(crate) fn scalar_name() -> &'static str {
    // SAFETY: the bytes are the ASCII text "scalar", which is valid UTF-8.
    unsafe { core::str::from_utf8_unchecked(b"scalar") }
}
