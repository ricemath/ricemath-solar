//! The `_propagate` exports of the optional uncertainty header.
//!
//! Real inputs go in three arrays in plain order: `value`, `std_dev` and an optional row-major
//! `corr` (null is the identity). Non-real parameters follow `corr`. Results go in `out_value`,
//! `out_std_dev`, `out_note` and an optional `out_grad` (row-major, output by input). Nothing is
//! written unless the whole call succeeds.
use super::{
    Fault, RM_SOLAR_INVALID_INPUT, RM_SOLAR_NO_VALUE, RM_SOLAR_NULL_POINTER, RmSolarErrorDetail,
    fault_of, finish, indexed_code,
};
use ricemath_solar::uncertain::{OutputP, UncertainError, Warning};

/// Note kind of a result near a limit or a seam.
const NEAR_LIMIT: i32 = 1;
/// Note kind of an unavailable output.
const UNAVAILABLE: i32 = 2;

/// Names of the arguments of one export.
pub(super) struct Layout {
    /// Names of the real inputs (the position of a note).
    pub flat: &'static [&'static str],
    /// Names of the plain C arguments (the position of a plain error).
    pub plain: &'static [&'static str],
    /// Count of non-real arguments between `corr` and `out_value`.
    pub extras: usize,
}

/// Raw pointers of one call.
pub(super) struct Args {
    pub value: *const f64,
    pub std_dev: *const f64,
    pub corr: *const f64,
    pub out_value: *mut f64,
    pub out_std_dev: *mut f64,
    pub out_note: *mut i32,
    pub out_grad: *mut f64,
}

fn null_fault(k: usize, field: &'static str) -> Fault {
    Fault {
        code: indexed_code(RM_SOLAR_NULL_POINTER, k),
        field,
        reason: "the pointer is null",
    }
}

pub(super) fn fault_of_uncertain(e: &UncertainError, layout: &Layout) -> Fault {
    match e {
        UncertainError::Plain(p) => fault_of(p, layout.plain),
        UncertainError::InvalidStdDev => Fault {
            code: indexed_code(RM_SOLAR_INVALID_INPUT, 1),
            field: "std_dev",
            reason: "std_dev must be finite and not negative",
        },
        UncertainError::InvalidCorrelation => Fault {
            code: indexed_code(RM_SOLAR_INVALID_INPUT, 2),
            field: "corr",
            reason: "corr must be symmetric, with diagonal 1, positive semidefinite",
        },
        UncertainError::Unavailable { reason } => Fault {
            code: RM_SOLAR_NO_VALUE,
            field: "",
            reason,
        },
    }
}

pub(super) fn note_of(w: Option<Warning>, flat: &[&str]) -> i32 {
    match w {
        None => 0,
        Some(Warning::NearLimit { input }) => flat
            .iter()
            .position(|n| *n == input)
            .map_or(NEAR_LIMIT, |k| indexed_code(NEAR_LIMIT, k)),
    }
}

/// Run one call. Every pointer is checked before any read; the outputs are written last.
///
/// # Safety
/// Nonnull pointers are valid for `N`, `N * N`, `M` or `M * N` items, as the header says.
pub(super) unsafe fn run<const N: usize, const M: usize, F>(
    layout: &Layout,
    a: &Args,
    call: F,
) -> Result<(), Fault>
where
    F: Fn(
        &[f64; N],
        &[f64; N],
        Option<&[[f64; N]; N]>,
    ) -> Result<[OutputP<f64, N>; M], UncertainError>,
{
    let e = layout.extras;
    for (k, null, name) in [
        (0, a.value.is_null(), "value"),
        (1, a.std_dev.is_null(), "std_dev"),
        (3 + e, a.out_value.is_null(), "out_value"),
        (4 + e, a.out_std_dev.is_null(), "out_std_dev"),
        (5 + e, a.out_note.is_null(), "out_note"),
    ] {
        if null {
            return Err(null_fault(k, name));
        }
    }
    // SAFETY: both pointers are nonnull and the caller provides N readable doubles each.
    let value_in = unsafe { core::slice::from_raw_parts(a.value, N) };
    // SAFETY: as above.
    let sd_in = unsafe { core::slice::from_raw_parts(a.std_dev, N) };
    let mut values = [0.0_f64; N];
    let mut std_devs = [0.0_f64; N];
    values.copy_from_slice(value_in);
    std_devs.copy_from_slice(sd_in);
    let matrix = if a.corr.is_null() {
        None
    } else {
        // SAFETY: a nonnull corr holds N * N readable doubles.
        let flat = unsafe { core::slice::from_raw_parts(a.corr, N * N) };
        let mut r = [[0.0_f64; N]; N];
        for (row, src) in r.iter_mut().zip(flat.chunks_exact(N)) {
            row.copy_from_slice(src);
        }
        Some(r)
    };
    #[cfg(feature = "std")]
    let result = std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| {
        call(&values, &std_devs, matrix.as_ref())
    }))
    .map_err(|_| Fault {
        code: super::RM_SOLAR_PANIC,
        field: "",
        reason: "the library had an internal error",
    })?;
    #[cfg(not(feature = "std"))]
    let result = call(&values, &std_devs, matrix.as_ref());
    let outs = result.map_err(|e| fault_of_uncertain(&e, layout))?;
    if let Some(OutputP::Unavailable { reason }) = outs.first() {
        if outs
            .iter()
            .all(|o| matches!(o, OutputP::Unavailable { .. }))
        {
            return Err(Fault {
                code: RM_SOLAR_NO_VALUE,
                field: "",
                reason,
            });
        }
    }
    // SAFETY: the caller of run provides the output buffers for M items and M * N gradients.
    unsafe { write_outs::<N, M>(layout, a, &outs) };
    Ok(())
}

/// Write the outputs; every required pointer is nonnull.
///
/// # Safety
/// The buffers hold M items each, and `out_grad` (if nonnull) holds M * N doubles.
unsafe fn write_outs<const N: usize, const M: usize>(
    layout: &Layout,
    a: &Args,
    outs: &[OutputP<f64, N>; M],
) {
    // SAFETY: the output pointers are nonnull and hold M items each.
    let ov = unsafe { core::slice::from_raw_parts_mut(a.out_value, M) };
    // SAFETY: as above.
    let os = unsafe { core::slice::from_raw_parts_mut(a.out_std_dev, M) };
    // SAFETY: as above.
    let on = unsafe { core::slice::from_raw_parts_mut(a.out_note, M) };
    let mut og = if a.out_grad.is_null() {
        None
    } else {
        // SAFETY: a nonnull out_grad holds M * N doubles.
        Some(unsafe { core::slice::from_raw_parts_mut(a.out_grad, M * N) })
    };
    for (i, o) in outs.iter().enumerate() {
        let (v, s, n, g) = match o {
            OutputP::Available(p) => (
                p.value,
                p.std_dev,
                note_of(p.warning, layout.flat),
                p.gradient,
            ),
            OutputP::Unavailable { .. } => (f64::NAN, f64::NAN, UNAVAILABLE, [f64::NAN; N]),
        };
        if let Some(x) = ov.get_mut(i) {
            *x = v;
        }
        if let Some(x) = os.get_mut(i) {
            *x = s;
        }
        if let Some(x) = on.get_mut(i) {
            *x = n;
        }
        if let Some(row) = og.as_mut().and_then(|w| w.chunks_exact_mut(N).nth(i)) {
            row.copy_from_slice(&g);
        }
    }
}

/// Finish with the detail struct.
pub(super) fn done(r: Result<(), Fault>, detail: *mut RmSolarErrorDetail) -> i32 {
    finish(r, detail)
}

// Export invocations stay on one line for the C declaration generator.
macro_rules! propagate {
    ($name:ident, $n:literal, $m:literal, ($($extra:ident: $ety:ty),*), $flat:expr, $plain:expr, $call:expr) => {
        /// Propagates standard deviations and an optional correlation matrix through the call.
        /// # Safety
        /// Nonnull `value` and `std_dev` hold N doubles; nonnull `corr` holds N * N doubles;
        /// `out_value`, `out_std_dev` and `out_note` hold one item per output; nonnull `out_grad`
        /// holds outputs * N doubles. Nonnull `detail` is aligned and writable for one struct.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            value: *const f64, std_dev: *const f64, corr: *const f64, $($extra: $ety,)*
            out_value: *mut f64, out_std_dev: *mut f64, out_note: *mut i32, out_grad: *mut f64,
            detail: *mut RmSolarErrorDetail,
        ) -> i32 {
            let layout = Layout { flat: &$flat, plain: &$plain, extras: <[&str]>::len(&[$(stringify!($extra)),*]) };
            let args = Args { value, std_dev, corr, out_value, out_std_dev, out_note, out_grad };
            // SAFETY: the export's caller keeps the buffers valid as documented above.
            let r = unsafe { run::<$n, $m, _>(&layout, &args, |v, s, c| ($call)(v, s, c $(, $extra)*)) };
            done(r, detail)
        }
    };
}

use ricemath_solar::uncertain::{ComponentsP, Propagated};

fn one<const N: usize>(
    r: Result<Propagated<f64, N>, UncertainError>,
) -> Result<[OutputP<f64, N>; 1], UncertainError> {
    r.map(|p| [OutputP::Available(p)])
}

fn comps<const N: usize>(
    r: Result<ComponentsP<f64, N>, UncertainError>,
) -> Result<[OutputP<f64, N>; 3], UncertainError> {
    r.map(|c| [c.ghi, c.dni, c.dhi])
}

pub mod exports;
