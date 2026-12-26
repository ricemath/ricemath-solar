//! Bulk calls of the C interface: one call runs a function of the Rust table on many rows.
//!
//! The function numbers and the row status codes are those of `ricemath_solar::bulk`; this file
//! holds no second table. Each row is the plain function of the same name, so the sources of the
//! method are those of that function.
use super::{Fault, RM_SOLAR_INVALID_INPUT, RM_SOLAR_NULL_POINTER};
use core::ffi::{CStr, c_char};
use core::mem::MaybeUninit;
use ricemath_solar::bulk::{
    BulkError, BulkStatistics, RunningSummary, StatsCallError, function_by_id, function_by_name,
};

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

/// The signature of `call_batch_stats` and `call_batch_stats_f32`.
pub(super) type StatsBatch<T> = fn(
    u32,
    &[&[T]],
    Option<&mut [T]>,
    &mut [i32],
    u64,
    &mut BulkStatistics<'_, '_>,
) -> Result<(), StatsCallError>;

/// The state of a summary: the Rust value, copied in bytes. It holds no pointer.
const STATE_WORDS: usize = 12;
const _: () =
    assert!(size_of::<RunningSummary>() <= STATE_WORDS * 8 && align_of::<RunningSummary>() <= 8);

/// A summary in C: plain numbers to read, and the state of the Rust value for later calls.
/// A zero-filled value is an empty summary. Do not edit `state`.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RmSolarSummary {
    /// Rows with a value.
    pub count: u64,
    /// Failed rows (counted, left out).
    pub failed: u64,
    /// Mean (NaN if no row).
    pub mean: f64,
    /// Sample standard deviation (NaN if fewer than 2 rows).
    pub std_dev: f64,
    /// 1 if `min` is set.
    pub has_min: u32,
    /// 1 if `max` is set.
    pub has_max: u32,
    /// Row of the smallest value.
    pub min_row: u64,
    /// Smallest value.
    pub min: f64,
    /// Row of the largest value.
    pub max_row: u64,
    /// Largest value.
    pub max: f64,
    /// 0 for an empty summary; 1 when `state` holds the state.
    pub state_valid: u64,
    /// State of the Rust value; do not edit.
    pub state: [MaybeUninit<u64>; STATE_WORDS],
}

/// The counts on each side of one limit.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RmSolarLimit {
    /// The limit.
    pub limit: f64,
    /// Rows below.
    pub below: u64,
    /// Rows at or above.
    pub at_or_above: u64,
}

/// A histogram in C: `bins` counts at `counts` (written by the call, added to what is there).
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RmSolarHistogram {
    /// Lower edge.
    pub low: f64,
    /// Upper edge.
    pub high: f64,
    /// Number of bins.
    pub bins: u64,
    /// The bin counts.
    pub counts: *mut u64,
    /// Rows below.
    pub below: u64,
    /// Rows at or above `high`.
    pub above: u64,
}

/// The statistics of one bulk call. `size` is the first field: the size of this structure.
#[repr(C)]
#[derive(Debug)]
pub struct RmSolarBulkStats {
    /// Size of this structure in bytes; must be the size that the library knows.
    pub size: u64,
    /// Number of the first row of this call in the whole table.
    pub first_row: u64,
    /// Bits: 1 summary, 2 limits, 4 histogram, 8 groups.
    pub parts: u32,
    /// Must be 0.
    pub reserved: u32,
    /// The summary of all rows.
    pub summary: RmSolarSummary,
    /// Number of limits.
    pub limit_count: u64,
    /// The limits.
    pub limits: *mut RmSolarLimit,
    /// The histogram.
    pub histogram: RmSolarHistogram,
    /// Number of groups.
    pub group_count: u64,
    /// The summary of each group.
    pub groups: *mut RmSolarSummary,
    /// Number of group numbers.
    pub id_count: u64,
    /// The group number of each row of the whole table.
    pub group_ids: *const u32,
}

const PART_SUMMARY: u32 = 1;
const PART_LIMITS: u32 = 2;
const PART_HISTOGRAM: u32 = 4;
const PART_GROUPS: u32 = 8;
const PARTS: u32 = 15;

fn load(s: &RmSolarSummary) -> RunningSummary {
    if s.state_valid == 0 {
        return RunningSummary::new();
    }
    // SAFETY: `state_valid` is set only by `store`, which wrote a `RunningSummary` there; the
    // array is 8-aligned and large enough (const assert above).
    unsafe { s.state.as_ptr().cast::<RunningSummary>().read() }
}

fn store(s: &mut RmSolarSummary, v: &RunningSummary) {
    let nan = f64::NAN;
    s.count = v.count();
    s.failed = v.failed();
    s.mean = v.mean().unwrap_or(nan);
    s.std_dev = v.std_dev().unwrap_or(nan);
    let (lo, hi) = (v.min(), v.max());
    s.has_min = u32::from(lo.is_some());
    s.has_max = u32::from(hi.is_some());
    (s.min_row, s.min) = lo.unwrap_or((0, nan));
    (s.max_row, s.max) = hi.unwrap_or((0, nan));
    // SAFETY: the array is 8-aligned and large enough (const assert above).
    unsafe { s.state.as_mut_ptr().cast::<RunningSummary>().write(*v) };
    s.state_valid = 1;
}

/// Check the size and the parts of a statistics structure, and its pointers.
fn check_stats(st: *const RmSolarBulkStats) -> Result<&'static RmSolarBulkStats, Fault> {
    if st.is_null() {
        return Err(fault(RM_SOLAR_NULL_POINTER, "stats", "the pointer is null"));
    }
    // SAFETY: the caller gives storage for at least the size field; null was checked.
    let size = unsafe { st.cast::<u64>().read() };
    if size != size_of::<RmSolarBulkStats>() as u64 {
        return Err(fault(
            RM_SOLAR_INVALID_INPUT,
            "stats",
            "the size of the structure is not known",
        ));
    }
    // SAFETY: the size field is the size of this structure, so the caller gives that storage.
    let s = unsafe { &*st };
    let null = |ok: bool, name| {
        if ok {
            Ok(())
        } else {
            Err(fault(RM_SOLAR_NULL_POINTER, name, "the pointer is null"))
        }
    };
    if s.parts & !PARTS != 0 || s.reserved != 0 {
        return Err(fault(RM_SOLAR_INVALID_INPUT, "parts", "an unknown part"));
    }
    if s.parts & PART_LIMITS != 0 {
        null(s.limit_count == 0 || !s.limits.is_null(), "limits")?;
    }
    if s.parts & PART_HISTOGRAM != 0 {
        null(!s.histogram.counts.is_null(), "histogram")?;
    }
    if s.parts & PART_GROUPS != 0 {
        null(s.group_count == 0 || !s.groups.is_null(), "groups")?;
        null(s.id_count == 0 || !s.group_ids.is_null(), "group_ids")?;
    }
    Ok(s)
}

fn lengths(s: &RmSolarBulkStats) -> Result<(usize, usize, usize, usize), Fault> {
    let n = |v: u64| {
        usize::try_from(v).map_err(|_| fault(RM_SOLAR_INVALID_INPUT, "stats", "too many items"))
    };
    Ok((
        n(s.limit_count)?,
        n(s.histogram.bins)?,
        n(s.group_count)?,
        n(s.id_count)?,
    ))
}

#[cfg(feature = "std")]
struct Done {
    summary: RunningSummary,
    limits: Vec<ricemath_solar::bulk::LimitCount>,
    counts: Vec<u64>,
    below: u64,
    above: u64,
    groups: Vec<RunningSummary>,
}

/// Add the results of one call to the structure.
#[cfg(feature = "std")]
fn write_back(st: *mut RmSolarBulkStats, done: &Done) {
    let Done {
        summary,
        limits,
        counts,
        below,
        above,
        groups,
    } = done;
    let (below, above) = (*below, *above);
    // SAFETY: the structure was checked by the caller of this function.
    let s = unsafe { &mut *st };
    let parts = s.parts;
    let (nl, nb, ng) = (limits.len(), counts.len(), groups.len());
    if parts & PART_SUMMARY != 0 {
        store(&mut s.summary, summary);
    }
    if !limits.is_empty() {
        // SAFETY: as above for `limit_count` limits.
        for (d, l) in unsafe { view_mut(s.limits, nl) }.iter_mut().zip(limits) {
            (d.below, d.at_or_above) = (l.below, l.at_or_above);
        }
    }
    if parts & PART_HISTOGRAM != 0 {
        // SAFETY: the caller gives `bins` writable counts; null was checked.
        for (d, c) in unsafe { view_mut(s.histogram.counts, nb) }
            .iter_mut()
            .zip(counts)
        {
            *d = d.saturating_add(*c);
        }
        s.histogram.below = s.histogram.below.saturating_add(below);
        s.histogram.above = s.histogram.above.saturating_add(above);
    }
    if !groups.is_empty() {
        // SAFETY: as above for `group_count` summaries.
        for (d, g) in unsafe { view_mut(s.groups, ng) }.iter_mut().zip(groups) {
            store(d, g);
        }
    }
}

/// Run the statistics of one call, then add them to the structure. Nothing is written on error.
fn with_stats(
    st: *mut RmSolarBulkStats,
    run: impl FnOnce(u64, &mut BulkStatistics<'_, '_>) -> Result<(), Fault>,
) -> Result<(), Fault> {
    if st.is_null() {
        return run(0, &mut BulkStatistics::default());
    }
    #[cfg(not(feature = "std"))]
    {
        let _ = run;
        Err(fault(
            RM_SOLAR_INVALID_INPUT,
            "stats",
            "statistics need the std feature",
        ))
    }
    #[cfg(feature = "std")]
    {
        use ricemath_solar::bulk::LimitCount;
        let s = check_stats(st)?;
        let (nl, nb, ng, ni) = lengths(s)?;
        let parts = s.parts;
        let mut summary = load(&s.summary);
        let mut limits: Vec<LimitCount> = Vec::new();
        if parts & PART_LIMITS != 0 && nl > 0 {
            // SAFETY: the caller gives `limit_count` limits; null was checked.
            let src = unsafe { view(s.limits, nl) };
            limits.extend(src.iter().map(|l| LimitCount {
                limit: l.limit,
                below: l.below,
                at_or_above: l.at_or_above,
            }));
        }
        let mut counts = vec![0_u64; if parts & PART_HISTOGRAM != 0 { nb } else { 0 }];
        let mut hist = None;
        if parts & PART_HISTOGRAM != 0 {
            let h = &s.histogram;
            hist = Some(
                ricemath_solar::bulk::Histogram::new(h.low, h.high, &mut counts)
                    .map_err(|_| fault(RM_SOLAR_INVALID_INPUT, "histogram", "bad bins or edges"))?,
            );
        }
        let mut groups: Vec<RunningSummary> = Vec::new();
        let mut ids: &[u32] = &[];
        if parts & PART_GROUPS != 0 {
            if ng > 0 {
                // SAFETY: the caller gives `group_count` summaries; null was checked.
                groups.extend(unsafe { view(s.groups, ng) }.iter().map(load));
            }
            if ni > 0 {
                // SAFETY: the caller gives `id_count` numbers; null was checked.
                ids = unsafe { view(s.group_ids, ni) };
            }
        }
        {
            let mut stats = BulkStatistics {
                summary: (parts & PART_SUMMARY != 0).then_some(&mut summary),
                limits: &mut limits,
                histogram: hist.as_mut(),
                groups: (parts & PART_GROUPS != 0).then(|| ricemath_solar::bulk::Groups {
                    ids,
                    summaries: &mut groups,
                }),
            };
            run(s.first_row, &mut stats)?;
        }
        let (below, above) = hist.as_ref().map_or((0, 0), |h| (h.below(), h.above()));
        let done = Done {
            summary,
            limits,
            counts,
            below,
            above,
            groups,
        };
        write_back(st, &done);
        Ok(())
    }
}

/// Run one bulk call with statistics (`stats` null: none). The result column may be absent.
pub(super) fn call_stats<T: Copy>(
    raw: &Raw<T>,
    stats: *mut RmSolarBulkStats,
    run: StatsBatch<T>,
) -> Result<(), Fault> {
    let f = function_by_id(raw.function).ok_or(fault(
        RM_SOLAR_INVALID_INPUT,
        "function",
        "no function has this number",
    ))?;
    if f.inputs.len() > MAX_INPUTS || f.outputs.len() != 1 {
        return Err(fault(
            RM_SOLAR_INVALID_INPUT,
            "function",
            "the function is not supported",
        ));
    }
    let rows = usize::try_from(raw.rows)
        .map_err(|_| fault(RM_SOLAR_INVALID_INPUT, "rows", "too many rows"))?;
    let mut ins: [&[T]; MAX_INPUTS] = [&[]; MAX_INPUTS];
    let mut none: [i32; 0] = [];
    let mut codes: &mut [i32] = &mut none;
    let mut out: Option<&mut [T]> = None;
    if rows > 0 {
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
        if raw.status.is_null() {
            return Err(fault(
                RM_SOLAR_NULL_POINTER,
                "row_status",
                "the pointer is null",
            ));
        }
        // SAFETY: the caller gives `rows` writable codes; null was checked.
        codes = unsafe { view_mut(raw.status, rows) };
        if !raw.outputs.is_null() {
            // SAFETY: the caller gives one pointer for the result.
            let o = unsafe { raw.outputs.read() };
            if !o.is_null() {
                // SAFETY: `o` is non-null and the caller gives `rows` writable values.
                out = Some(unsafe { view_mut(o, rows) });
            }
        }
    }
    let used = ins.get(..f.inputs.len()).ok_or(fault(
        RM_SOLAR_INVALID_INPUT,
        "function",
        "the function is not supported",
    ))?;
    with_stats(stats, |first_row, s| {
        run(raw.function, used, out, codes, first_row, s).map_err(|_| {
            fault(
                RM_SOLAR_INVALID_INPUT,
                "function",
                "the arrays or the group numbers do not fit",
            )
        })
    })
}

/// Merge `src` into `dst`. The two must have the same parts, limits, bins and edges; if not,
/// `dst` is not changed.
pub(super) fn merge(dst: *mut RmSolarBulkStats, src: *const RmSolarBulkStats) -> Result<(), Fault> {
    let (d, s) = (check_stats(dst)?, check_stats(src)?);
    let (nl, nb, ng, _) = lengths(d)?;
    let (ml, mb, mg, _) = lengths(s)?;
    let bad = |what| Err(fault(RM_SOLAR_INVALID_INPUT, "stats", what));
    if d.parts != s.parts {
        return bad("the parts differ");
    }
    if d.parts & PART_LIMITS != 0 {
        if nl != ml {
            return bad("the number of limits differs");
        }
        // SAFETY: both give `limit_count` limits (null with a count of 0 is not read).
        let (da, sa) = if nl == 0 {
            (&[][..], &[][..])
        } else {
            // SAFETY: as above.
            (unsafe { view(d.limits, nl) }, unsafe { view(s.limits, nl) })
        };
        if !da
            .iter()
            .zip(sa)
            .all(|(a, b)| a.limit.to_bits() == b.limit.to_bits())
        {
            return bad("the limits differ");
        }
    }
    let (hd, hs) = (&d.histogram, &s.histogram);
    if d.parts & PART_HISTOGRAM != 0
        && (nb != mb
            || hd.low.to_bits() != hs.low.to_bits()
            || hd.high.to_bits() != hs.high.to_bits())
    {
        return bad("the histograms differ");
    }
    if d.parts & PART_GROUPS != 0 && ng != mg {
        return bad("the number of groups differs");
    }
    if core::ptr::eq(d, s) {
        return bad("the two structures are the same");
    }
    // SAFETY: both structures are valid (checked); dst is writable and does not overlap src.
    let d = unsafe { &mut *dst };
    if d.parts & PART_SUMMARY != 0 {
        let mut a = load(&d.summary);
        a.merge(&load(&s.summary));
        store(&mut d.summary, &a);
    }
    if d.parts & PART_LIMITS != 0 && nl > 0 {
        // SAFETY: as checked above for `limit_count` limits.
        let (da, sa) = (unsafe { view_mut(d.limits, nl) }, unsafe {
            view(s.limits, nl)
        });
        for (a, b) in da.iter_mut().zip(sa) {
            a.below = a.below.saturating_add(b.below);
            a.at_or_above = a.at_or_above.saturating_add(b.at_or_above);
        }
    }
    if d.parts & PART_HISTOGRAM != 0 {
        // SAFETY: both give `bins` counts (checked non-null and equal).
        let (da, sa) = (unsafe { view_mut(d.histogram.counts, nb) }, unsafe {
            view(hs.counts, nb)
        });
        for (a, b) in da.iter_mut().zip(sa) {
            *a = a.saturating_add(*b);
        }
        d.histogram.below = d.histogram.below.saturating_add(hs.below);
        d.histogram.above = d.histogram.above.saturating_add(hs.above);
    }
    if d.parts & PART_GROUPS != 0 && ng > 0 {
        // SAFETY: as checked above for `group_count` summaries.
        let (da, sa) = (unsafe { view_mut(d.groups, ng) }, unsafe {
            view(s.groups, ng)
        });
        for (a, b) in da.iter_mut().zip(sa) {
            let mut m = load(a);
            m.merge(&load(b));
            store(a, &m);
        }
    }
    Ok(())
}
