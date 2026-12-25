//! Bulk calls of the C interface: one call runs a function of the Rust table on many rows.
//!
//! The function numbers and the row status codes are those of `ricemath_solar::bulk`; this file
//! holds no second table. Each row is the plain function of the same name, so the sources of the
//! method are those of that function.
use super::{Fault, RM_SOLAR_INVALID_INPUT, RM_SOLAR_NULL_POINTER};
use core::ffi::{CStr, c_char};
use ricemath_solar::bulk::{BulkError, function_by_id, function_by_name};

/// The most inputs of one function of the table.
const MAX_INPUTS: usize = 8;

/// The signature of `call_batch` and `call_batch_f32`.
pub(super) type Batch<T> = fn(u32, &[&[T]], &mut [&mut [T]], &mut [i32]) -> Result<(), BulkError>;

/// The raw arguments of one bulk call.
pub(super) struct Raw<T> {
    pub function: u32,
    pub rows: u64,
    pub inputs: *const *const T,
    pub lengths: *const u64,
    pub outputs: *const *mut T,
    pub status: *mut i32,
}

fn fault(code: i32, field: &'static str, reason: &'static str) -> Fault {
    Fault {
        code,
        field,
        reason,
    }
}

/// Find the number of a function from its name.
pub(super) fn id_of(name: *const c_char, out: *mut u32) -> Result<(), Fault> {
    if name.is_null() {
        return Err(fault(RM_SOLAR_NULL_POINTER, "name", "the pointer is null"));
    }
    if out.is_null() {
        return Err(fault(RM_SOLAR_NULL_POINTER, "out", "the pointer is null"));
    }
    // SAFETY: the caller gives a NUL-terminated string; null was checked.
    let text = unsafe { CStr::from_ptr(name) };
    let found = text.to_str().ok().and_then(function_by_name);
    match found {
        Some(f) => {
            // SAFETY: the caller gives writable aligned storage for one u32; null was checked.
            unsafe { out.write(f.id) };
            Ok(())
        }
        None => Err(fault(
            RM_SOLAR_INVALID_INPUT,
            "name",
            "no function of the table has this name",
        )),
    }
}

// SAFETY (all callers): `p` is non-null, aligned and valid for reads of `n` values.
unsafe fn view<'a, T>(p: *const T, n: usize) -> &'a [T] {
    // SAFETY: the caller guarantees the pointer and the length.
    unsafe { core::slice::from_raw_parts(p, n) }
}

// SAFETY (all callers): `p` is non-null, aligned and valid for writes of `n` values.
unsafe fn view_mut<'a, T>(p: *mut T, n: usize) -> &'a mut [T] {
    // SAFETY: the caller guarantees the pointer and the length.
    unsafe { core::slice::from_raw_parts_mut(p, n) }
}

/// Read the pointer and the length of input `k`, and make its slice.
fn input_slice<'a, T>(
    raw: &Raw<T>,
    k: usize,
    name: &'static str,
    rows: usize,
) -> Result<&'a [T], Fault> {
    // SAFETY: the caller gives one pointer for each input of the function.
    let p = unsafe { raw.inputs.wrapping_add(k).read() };
    if p.is_null() {
        return Err(fault(RM_SOLAR_NULL_POINTER, name, "the pointer is null"));
    }
    let len = if raw.lengths.is_null() {
        rows
    } else {
        // SAFETY: the caller gives one length for each input of the function.
        let l = unsafe { raw.lengths.wrapping_add(k).read() };
        usize::try_from(l).unwrap_or(usize::MAX)
    };
    if len != rows && len != 1 {
        return Err(fault(
            RM_SOLAR_INVALID_INPUT,
            name,
            "the length is not the number of rows or 1",
        ));
    }
    // SAFETY: `p` is non-null and the caller gives `len` readable values.
    Ok(unsafe { view(p, len) })
}

/// Make the slices of the result and of the codes.
fn result_slices<'a, T>(raw: &Raw<T>, rows: usize) -> Result<(&'a mut [T], &'a mut [i32]), Fault> {
    if raw.outputs.is_null() {
        return Err(fault(
            RM_SOLAR_NULL_POINTER,
            "outputs",
            "the pointer is null",
        ));
    }
    if raw.status.is_null() {
        return Err(fault(
            RM_SOLAR_NULL_POINTER,
            "row_status",
            "the pointer is null",
        ));
    }
    // SAFETY: the caller gives one pointer for the result.
    let o = unsafe { raw.outputs.read() };
    if o.is_null() {
        return Err(fault(
            RM_SOLAR_NULL_POINTER,
            "outputs",
            "the pointer is null",
        ));
    }
    // SAFETY: `o` is non-null and the caller gives `rows` writable values.
    let out = unsafe { view_mut(o, rows) };
    // SAFETY: the caller gives `rows` writable codes; null was checked.
    let status = unsafe { view_mut(raw.status, rows) };
    Ok((out, status))
}

/// Run one bulk call. Nothing is written when a fault is returned.
pub(super) fn call<T: Copy>(raw: &Raw<T>, run: Batch<T>) -> Result<(), Fault> {
    let unsupported = || {
        fault(
            RM_SOLAR_INVALID_INPUT,
            "function",
            "the function is not supported",
        )
    };
    let f = function_by_id(raw.function).ok_or(fault(
        RM_SOLAR_INVALID_INPUT,
        "function",
        "no function has this number",
    ))?;
    if f.inputs.len() > MAX_INPUTS || f.outputs.len() != 1 {
        return Err(unsupported());
    }
    let rows = usize::try_from(raw.rows)
        .map_err(|_| fault(RM_SOLAR_INVALID_INPUT, "rows", "too many rows"))?;
    let mut ins: [&[T]; MAX_INPUTS] = [&[]; MAX_INPUTS];
    let mut empty: [T; 0] = [];
    let mut none: [i32; 0] = [];
    let (out, status): (&mut [T], &mut [i32]) = if rows == 0 {
        (&mut empty, &mut none)
    } else {
        if raw.inputs.is_null() {
            return Err(fault(
                RM_SOLAR_NULL_POINTER,
                "inputs",
                "the pointer is null",
            ));
        }
        for (k, (slot, name)) in ins.iter_mut().zip(f.inputs).enumerate() {
            *slot = input_slice(raw, k, name, rows)?;
        }
        result_slices(raw, rows)?
    };
    let used = ins.get(..f.inputs.len()).ok_or_else(unsupported)?;
    run(raw.function, used, &mut [out], status).map_err(|_| {
        fault(
            RM_SOLAR_INVALID_INPUT,
            "function",
            "the arrays do not fit the function",
        )
    })
}
