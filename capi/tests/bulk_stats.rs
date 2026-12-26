//! The C bulk call with statistics: summary, limits, histogram, groups, NULL, unknown size,
//! chunks with merge, mismatched merge, and a call with no stored column. Each scenario of
//! the task (C summary equals a second pass; NULL means no statistics; unknown size is refused;
//! merge of two structures; structures that do not match; limits, histogram and groups; no stored
//! column) has one test. The expected values come from the plain bulk call and a second pass.
#![cfg(feature = "std")]
#[cfg(test)]
mod tests {
    use ricemath_solar::bulk::{call_batch, function_by_name};
    use ricemath_solar_capi as c;

    const ROWS: usize = 120;
    const BINS: usize = 8;

    fn id() -> u32 {
        function_by_name("ross_temperature").unwrap().id
    }

    /// The first input of row `r`: a ramp with a bad (negative) row every 13th row.
    fn ghi(r: usize) -> f64 {
        if r % 13 == 4 {
            -1.0
        } else {
            100.0 + 5.0 * f64::from(u32::try_from(r % 40).unwrap())
        }
    }

    /// The plain bulk call: stored results and codes.
    fn stored(x: &[f64]) -> (Vec<f64>, Vec<i32>) {
        let mut out = vec![0.0; x.len()];
        let mut st = vec![0; x.len()];
        call_batch(id(), &[x, &[20.0], &[45.0]], &mut [&mut out], &mut st).unwrap();
        (out, st)
    }

    fn zero_stats(parts: u32) -> c::RmSolarBulkStats {
        // SAFETY: all fields are integers, floats, raw pointers or MaybeUninit: zero is valid.
        let mut s: c::RmSolarBulkStats = unsafe { core::mem::zeroed() };
        s.size = size_of::<c::RmSolarBulkStats>() as u64;
        s.parts = parts;
        s
    }

    /// Run the C call on rows `x`; `want` is whether the result column is stored.
    fn run(x: &[f64], want: bool, stats: *mut c::RmSolarBulkStats) -> (i32, Vec<f64>, Vec<i32>) {
        let (mut out, mut st) = (vec![0.0; x.len()], vec![-1; x.len()]);
        let ptrs = [x.as_ptr(), [20.0_f64].as_ptr(), [45.0_f64].as_ptr()];
        let lens = [x.len() as u64, 1, 1];
        let outs = [out.as_mut_ptr()];
        let result = if want {
            outs.as_ptr()
        } else {
            core::ptr::null()
        };
        // SAFETY: each pointer is valid for the lengths given; `stats` is null or valid.
        let code = unsafe {
            c::rm_solar_bulk_call_stats(
                id(),
                x.len() as u64,
                ptrs.as_ptr(),
                lens.as_ptr(),
                result,
                st.as_mut_ptr(),
                stats,
                core::ptr::null_mut(),
            )
        };
        (code, out, st)
    }

    fn merge(d: &mut c::RmSolarBulkStats, s: &c::RmSolarBulkStats) -> i32 {
        // SAFETY: both structures are valid and distinct; the detail pointer is null.
        unsafe { c::rm_solar_bulk_stats_merge(d, s, core::ptr::null_mut()) }
    }

    /// Given a column with failed rows, the C summary equals a second pass over the results.
    #[test]
    fn c_summary_equals_a_second_pass() {
        let x: Vec<f64> = (0..ROWS).map(ghi).collect();
        let (out, st) = stored(&x);
        let mut s = zero_stats(1);
        let (code, got, _) = run(&x, true, &raw mut s);
        assert_eq!(code, 0);
        assert!(
            got.iter()
                .zip(&out)
                .all(|(a, b)| a.to_bits() == b.to_bits())
        );
        let good: Vec<(usize, f64)> = (0..ROWS)
            .filter(|r| st[*r] == 0)
            .map(|r| (r, out[r]))
            .collect();
        let sm = &s.summary;
        assert_eq!(
            (sm.count, sm.failed),
            (good.len() as u64, (ROWS - good.len()) as u64)
        );
        let mean =
            good.iter().map(|g| g.1).sum::<f64>() / f64::from(u32::try_from(good.len()).unwrap());
        assert!((sm.mean - mean).abs() < 1e-9);
        let lo = good
            .iter()
            .fold(good[0], |a, g| if g.1 < a.1 { *g } else { a });
        let hi = good
            .iter()
            .fold(good[0], |a, g| if g.1 > a.1 { *g } else { a });
        assert_eq!((sm.min_row, sm.min), (lo.0 as u64, lo.1));
        assert_eq!((sm.max_row, sm.max), (hi.0 as u64, hi.1));
    }

    /// Given a NULL pointer, the status and the result bits are those of the plain call.
    #[test]
    fn null_means_no_statistics() {
        let x: Vec<f64> = (0..ROWS).map(ghi).collect();
        let (out, st) = stored(&x);
        let (code, got, gst) = run(&x, true, core::ptr::null_mut());
        assert_eq!((code, gst), (0, st));
        assert!(
            got.iter()
                .zip(&out)
                .all(|(a, b)| a.to_bits() == b.to_bits())
        );
    }

    /// Given a size that is not known, the call is refused and the bytes after the size stay.
    #[test]
    fn unknown_size_is_refused() {
        let x: Vec<f64> = (0..ROWS).map(ghi).collect();
        let mut s = zero_stats(1);
        s.size -= 8;
        s.summary.count = 77;
        s.first_row = 3;
        let (code, _, _) = run(&x, true, &raw mut s);
        assert_eq!(code, 1);
        assert_eq!(
            (s.summary.count, s.summary.failed, s.summary.state_valid),
            (77, 0, 0)
        );
        let mut big = zero_stats(1);
        big.size += 8;
        assert_eq!(run(&x, true, &raw mut big).0, 1);
        assert_eq!(big.summary.count, 0);
    }

    /// Given two chunks with their first row, the merge equals one call.
    #[test]
    fn merge_of_two_structures() {
        let x: Vec<f64> = (0..ROWS).map(ghi).collect();
        let mut whole = zero_stats(1);
        assert_eq!(run(&x, true, &raw mut whole).0, 0);
        let (mut a, mut b) = (zero_stats(1), zero_stats(1));
        b.first_row = 50;
        assert_eq!(run(&x[..50], true, &raw mut a).0, 0);
        assert_eq!(run(&x[50..], true, &raw mut b).0, 0);
        assert_eq!(merge(&mut a, &b), 0);
        let (m, w) = (&a.summary, &whole.summary);
        assert_eq!((m.count, m.failed), (w.count, w.failed));
        assert_eq!((m.min_row, m.min.to_bits()), (w.min_row, w.min.to_bits()));
        assert_eq!((m.max_row, m.max.to_bits()), (w.max_row, w.max.to_bits()));
        assert!((m.mean - w.mean).abs() < 1e-9 && (m.std_dev - w.std_dev).abs() < 1e-9);
    }

    /// Given two histograms with different bins, the merge is refused and `dst` is unchanged.
    #[test]
    fn structures_that_do_not_match_are_not_merged() {
        let x: Vec<f64> = (0..ROWS).map(ghi).collect();
        let (mut ca, mut cb) = ([0_u64; 4], [0_u64; 5]);
        let mut a = zero_stats(5);
        a.histogram = c::RmSolarHistogram {
            low: 0.0,
            high: 100.0,
            bins: 4,
            counts: ca.as_mut_ptr(),
            below: 0,
            above: 0,
        };
        let mut b = zero_stats(5);
        b.histogram = c::RmSolarHistogram {
            low: 0.0,
            high: 100.0,
            bins: 5,
            counts: cb.as_mut_ptr(),
            below: 0,
            above: 0,
        };
        assert_eq!(run(&x, false, &raw mut a).0, 0);
        assert_eq!(run(&x, false, &raw mut b).0, 0);
        let (before, count) = (ca, a.summary.count);
        assert_eq!(merge(&mut a, &b), 1);
        assert_eq!((ca, a.summary.count), (before, count));
    }

    /// Given limits, a histogram and groups, the C call equals a second pass over the results.
    #[test]
    fn limits_histogram_and_groups_in_c() {
        let x: Vec<f64> = (0..ROWS).map(ghi).collect();
        let (out, st) = stored(&x);
        let (lo, hi) = (
            out.iter().copied().fold(f64::MAX, f64::min),
            out.iter().copied().fold(f64::MIN, f64::max),
        );
        let mut limits = [c::RmSolarLimit {
            limit: f64::midpoint(lo, hi),
            below: 0,
            at_or_above: 0,
        }];
        let mut counts = [0_u64; BINS];
        let ids: Vec<u32> = (0..ROWS).map(|r| u32::try_from(r % 3).unwrap()).collect();
        // SAFETY: all-zero summaries are empty summaries.
        let mut groups: [c::RmSolarSummary; 3] = unsafe { core::mem::zeroed() };
        let mut s = zero_stats(15);
        s.limit_count = 1;
        s.limits = limits.as_mut_ptr();
        s.histogram = c::RmSolarHistogram {
            low: lo,
            high: hi,
            bins: BINS as u64,
            counts: counts.as_mut_ptr(),
            below: 0,
            above: 0,
        };
        s.group_count = 3;
        s.groups = groups.as_mut_ptr();
        s.id_count = ROWS as u64;
        s.group_ids = ids.as_ptr();
        assert_eq!(run(&x, true, &raw mut s).0, 0);
        let ok = |r: usize| st[r] == 0;
        let mid = limits[0].limit;
        let below = (0..ROWS).filter(|r| ok(*r) && out[*r] < mid).count() as u64;
        let above = (0..ROWS).filter(|r| ok(*r) && out[*r] >= mid).count() as u64;
        assert_eq!((limits[0].below, limits[0].at_or_above), (below, above));
        let inside = counts.iter().sum::<u64>() + s.histogram.below + s.histogram.above;
        assert_eq!(inside, (0..ROWS).filter(|r| ok(*r)).count() as u64);
        assert_eq!(s.histogram.below, 0);
        for (g, gs) in groups.iter().enumerate() {
            let n = (0..ROWS).filter(|r| ok(*r) && r % 3 == g).count() as u64;
            assert_eq!(gs.count, n);
        }
    }

    /// Given an absent result column, the statistics equal those of the call that stores it.
    #[test]
    fn c_statistics_without_a_stored_column() {
        let x: Vec<f64> = (0..ROWS).map(ghi).collect();
        let (mut a, mut b) = (zero_stats(1), zero_stats(1));
        assert_eq!(run(&x, true, &raw mut a).0, 0);
        let (code, out, _) = run(&x, false, &raw mut b);
        assert_eq!(code, 0);
        assert!(out.iter().all(|v| *v == 0.0), "nothing is stored");
        let (p, q) = (&a.summary, &b.summary);
        assert_eq!(
            (p.count, p.failed, p.min_row, p.max_row),
            (q.count, q.failed, q.min_row, q.max_row)
        );
        assert_eq!(
            (p.mean.to_bits(), p.std_dev.to_bits()),
            (q.mean.to_bits(), q.std_dev.to_bits())
        );
    }
}
