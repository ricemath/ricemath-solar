//! Tests of the bulk call with statistics (`call_batch_stats`): equal to a second pass over the
//! stored results, zero rows, all rows failed, limits and bin edges, chunks, groups, four
//! threads with merge, no stored column, and bits equal to the call with no statistics.

use ricemath_solar::Float;
use ricemath_solar::bulk::{
    BulkStatistics, Groups, Histogram, LimitCount, RunningSummary, StatsCallError, call_batch,
    call_batch_stats, call_batch_stats_f32, function_by_name,
};

const ROWS: usize = 200;

fn id() -> u32 {
    function_by_name("ross_temperature").unwrap().id
}

/// A small count as a float, exactly.
fn small(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap())
}

/// The first input of row `r`: a ramp with a bad row (negative) every 17th row.
fn ghi(r: usize) -> f64 {
    if r % 17 == 5 {
        -1.0
    } else {
        100.0 + 4.0 * small(r % 50) + small(r / 50)
    }
}

fn column(rows: usize) -> Vec<f64> {
    (0..rows).map(ghi).collect()
}

/// Stored results and codes of the plain bulk call.
fn stored(x: &[f64]) -> (Vec<f64>, Vec<i32>) {
    let mut out = vec![0.0; x.len()];
    let mut st = vec![0; x.len()];
    call_batch(id(), &[x, &[20.0], &[45.0]], &mut [&mut out], &mut st).unwrap();
    (out, st)
}

/// The second pass: (count, failed, mean, std, min row, min, max row, max).
fn second_pass(out: &[f64], st: &[i32]) -> (u64, u64, f64, f64, usize, f64, usize, f64) {
    let good: Vec<(usize, f64)> = out
        .iter()
        .enumerate()
        .filter(|(r, _)| st[*r] == 0)
        .map(|(r, v)| (r, *v))
        .collect();
    let n = small(good.len());
    let mean = good.iter().map(|g| g.1).sum::<f64>() / n;
    let var = good.iter().map(|g| (g.1 - mean).powi(2)).sum::<f64>() / (n - 1.0);
    let mut lo = good[0];
    let mut hi = good[0];
    for g in &good {
        if g.1 < lo.1 {
            lo = *g;
        }
        if g.1 > hi.1 {
            hi = *g;
        }
    }
    (
        good.len() as u64,
        (out.len() - good.len()) as u64,
        mean,
        var.sqrt(),
        lo.0,
        lo.1,
        hi.0,
        hi.1,
    )
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-9 * b.abs().max(1.0)
}

#[test]
fn summary_equals_a_second_pass() {
    let x = column(ROWS);
    let (out, st) = stored(&x);
    let (n, failed, mean, sd, lr, lv, hr, hv) = second_pass(&out, &st);
    let mut s = RunningSummary::new();
    let mut stats = BulkStatistics {
        summary: Some(&mut s),
        ..Default::default()
    };
    let mut st2 = vec![0; ROWS];
    call_batch_stats(id(), &[&x, &[20.0], &[45.0]], None, &mut st2, 0, &mut stats).unwrap();
    assert_eq!(st2, st);
    assert_eq!((s.count(), s.failed()), (n, failed));
    assert!(failed > 0);
    assert!(close(s.mean().unwrap(), mean));
    assert!(close(s.std_dev().unwrap(), sd));
    assert_eq!(s.min(), Some((lr as u64, lv)));
    assert_eq!(s.max(), Some((hr as u64, hv)));
}

#[test]
fn zero_rows_and_all_rows_failed() {
    let mut s = RunningSummary::new();
    let mut stats = BulkStatistics {
        summary: Some(&mut s),
        ..Default::default()
    };
    call_batch_stats(id(), &[&[], &[20.0], &[45.0]], None, &mut [], 0, &mut stats).unwrap();
    assert_eq!(
        (s.count(), s.failed(), s.min(), s.max()),
        (0, 0, None, None)
    );

    let bad = [-1.0; 7];
    let mut s = RunningSummary::new();
    let mut stats = BulkStatistics {
        summary: Some(&mut s),
        ..Default::default()
    };
    let mut st = [0; 7];
    call_batch_stats(
        id(),
        &[&bad, &[20.0], &[45.0]],
        None,
        &mut st,
        0,
        &mut stats,
    )
    .unwrap();
    assert_eq!(
        (s.count(), s.failed(), s.min(), s.max()),
        (0, 7, None, None)
    );
    assert_eq!(s.mean(), None);
}

#[test]
fn limits_and_histogram_equal_a_second_pass() {
    let x = column(ROWS);
    let (out, st) = stored(&x);
    let good: Vec<f64> = out
        .iter()
        .zip(&st)
        .filter(|p| *p.1 == 0)
        .map(|p| *p.0)
        .collect();
    // The bins are [low, high): a value on high is above. A limit and the first and last bin edge are values that the column holds.
    let limit = good[3];
    let (low, high) = (
        good[0].min(good[1]),
        good.iter().copied().fold(f64::MIN, f64::max),
    );
    let mut lim = [LimitCount::new(limit)];
    let mut counts = [0_u64; 8];
    let mut h = Histogram::new(low, high, &mut counts).unwrap();
    let mut stats = BulkStatistics {
        limits: &mut lim,
        histogram: Some(&mut h),
        ..Default::default()
    };
    let mut st2 = vec![0; ROWS];
    call_batch_stats(id(), &[&x, &[20.0], &[45.0]], None, &mut st2, 0, &mut stats).unwrap();
    let below = good.iter().filter(|v| **v < limit).count() as u64;
    assert_eq!(lim[0].below, below);
    assert_eq!(lim[0].at_or_above, good.len() as u64 - below);
    assert_eq!(
        h.below() + h.above() + h.counts().iter().sum::<u64>(),
        good.len() as u64
    );
    let width = (high - low) / 8.0;
    let mut expect = [0_u64; 8];
    let (mut b, mut a) = (0, 0);
    for v in &good {
        if *v < low {
            b += 1;
        } else if *v >= high {
            a += 1;
        } else {
            let bin = (0..8_u32)
                .rev()
                .find(|k| *v >= low + width * f64::from(*k))
                .unwrap();
            expect[usize::try_from(bin).unwrap()] += 1;
        }
    }
    assert_eq!((h.below(), h.above()), (b, a));
    assert_eq!(h.counts(), expect);
}

#[test]
fn chunks_keep_whole_file_row_numbers() {
    let x = column(ROWS);
    let mut whole = RunningSummary::new();
    let mut st = vec![0; ROWS];
    let mut stats = BulkStatistics {
        summary: Some(&mut whole),
        ..Default::default()
    };
    call_batch_stats(id(), &[&x, &[20.0], &[45.0]], None, &mut st, 0, &mut stats).unwrap();
    let mut parts = RunningSummary::new();
    for (i, chunk) in x.chunks(33).enumerate() {
        let mut stc = vec![0; chunk.len()];
        let mut stats = BulkStatistics {
            summary: Some(&mut parts),
            ..Default::default()
        };
        call_batch_stats(
            id(),
            &[chunk, &[20.0], &[45.0]],
            None,
            &mut stc,
            (i * 33) as u64,
            &mut stats,
        )
        .unwrap();
    }
    // Rows pushed in order give equal bits whatever the chunk size.
    assert_eq!(parts, whole);
    assert_eq!(parts.max(), whole.max());
    assert!(parts.max().unwrap().0 > 33);
}

#[test]
fn each_group_has_its_summary() {
    let x = column(ROWS);
    let (out, st) = stored(&x);
    let ids: Vec<u32> = (0..ROWS).map(|r| u32::try_from(r % 3).unwrap()).collect();
    let mut sums = [RunningSummary::new(); 3];
    let mut stats = BulkStatistics {
        groups: Some(Groups {
            ids: &ids,
            summaries: &mut sums,
        }),
        ..Default::default()
    };
    let mut st2 = vec![0; ROWS];
    call_batch_stats(id(), &[&x, &[20.0], &[45.0]], None, &mut st2, 0, &mut stats).unwrap();
    for (g, sum) in sums.iter().enumerate() {
        let o: Vec<f64> = (0..ROWS).filter(|r| r % 3 == g).map(|r| out[r]).collect();
        let s: Vec<i32> = (0..ROWS).filter(|r| r % 3 == g).map(|r| st[r]).collect();
        let (n, failed, mean, _, _, _, _, hv) = second_pass(&o, &s);
        assert_eq!((sum.count(), sum.failed()), (n, failed));
        assert!(close(sum.mean().unwrap(), mean));
        assert_eq!(sum.max().unwrap().1, hv);
    }
}

#[test]
fn group_errors_write_nothing() {
    let x = [1.0, 2.0];
    let mut sums = [RunningSummary::new(); 2];
    let mut stats = BulkStatistics {
        groups: Some(Groups {
            ids: &[0, 5],
            summaries: &mut sums,
        }),
        ..Default::default()
    };
    let mut st = [9; 2];
    let e = call_batch_stats(id(), &[&x, &[20.0], &[45.0]], None, &mut st, 0, &mut stats);
    assert!(matches!(e, Err(StatsCallError::Statistics(_))));
    assert_eq!(st, [9, 9]);
    let mut sums = [RunningSummary::new(); 2];
    let mut stats = BulkStatistics {
        groups: Some(Groups {
            ids: &[0],
            summaries: &mut sums,
        }),
        ..Default::default()
    };
    assert!(call_batch_stats(id(), &[&x, &[20.0], &[45.0]], None, &mut st, 0, &mut stats).is_err());
    assert!(matches!(
        call_batch_stats(999, &[&x], None, &mut st, 0, &mut BulkStatistics::default()),
        Err(StatsCallError::Call(_))
    ));
}

#[test]
fn four_threads_with_merge() {
    let x = column(ROWS);
    let mut whole = RunningSummary::new();
    let mut st = vec![0; ROWS];
    let mut stats = BulkStatistics {
        summary: Some(&mut whole),
        ..Default::default()
    };
    call_batch_stats(id(), &[&x, &[20.0], &[45.0]], None, &mut st, 0, &mut stats).unwrap();
    let mut merged = RunningSummary::new();
    let parts: Vec<RunningSummary> = std::thread::scope(|sc| {
        let hs: Vec<_> = x
            .chunks(ROWS / 4)
            .enumerate()
            .map(|(i, c)| {
                sc.spawn(move || {
                    let mut s = RunningSummary::new();
                    let mut stc = vec![0; c.len()];
                    let mut stats = BulkStatistics {
                        summary: Some(&mut s),
                        ..Default::default()
                    };
                    let first = (i * (ROWS / 4)) as u64;
                    call_batch_stats(
                        id(),
                        &[c, &[20.0], &[45.0]],
                        None,
                        &mut stc,
                        first,
                        &mut stats,
                    )
                    .unwrap();
                    s
                })
            })
            .collect();
        hs.into_iter().map(|h| h.join().unwrap()).collect()
    });
    for p in &parts {
        merged.merge(p);
    }
    assert_eq!(
        (merged.count(), merged.failed()),
        (whole.count(), whole.failed())
    );
    assert_eq!((merged.min(), merged.max()), (whole.min(), whole.max()));
    // Tolerance: the merge differs from one pass in the last bits only.
    assert!(close(merged.mean().unwrap(), whole.mean().unwrap()));
    assert!((merged.std_dev().unwrap() - whole.std_dev().unwrap()).abs() < 1e-9);
}

#[test]
fn statistics_without_a_stored_column() {
    let x = column(ROWS);
    let mut a = RunningSummary::new();
    let mut b = RunningSummary::new();
    let mut out = vec![0.0; ROWS];
    let (mut s1, mut s2) = (vec![0; ROWS], vec![0; ROWS]);
    let mut stats = BulkStatistics {
        summary: Some(&mut a),
        ..Default::default()
    };
    call_batch_stats(
        id(),
        &[&x, &[20.0], &[45.0]],
        Some(&mut out),
        &mut s1,
        0,
        &mut stats,
    )
    .unwrap();
    let mut stats = BulkStatistics {
        summary: Some(&mut b),
        ..Default::default()
    };
    call_batch_stats(id(), &[&x, &[20.0], &[45.0]], None, &mut s2, 0, &mut stats).unwrap();
    assert_eq!(a, b);
    assert_eq!(s1, s2);
    let (plain, _) = stored(&x);
    for (p, q) in plain.iter().zip(&out) {
        assert_eq!(p.to_bits(), q.to_bits());
    }
    // The f32 form gives statistics too.
    let x32: Vec<f32> = x.iter().map(|v| <f32 as Float>::from_f64(*v)).collect();
    let mut c = RunningSummary::new();
    let mut stats = BulkStatistics {
        summary: Some(&mut c),
        ..Default::default()
    };
    let mut s3 = vec![0; ROWS];
    call_batch_stats_f32(
        id(),
        &[&x32, &[20.0], &[45.0]],
        None,
        &mut s3,
        0,
        &mut stats,
    )
    .unwrap();
    assert_eq!(c.count(), a.count());
}

#[test]
fn call_without_statistics_is_unchanged() {
    let x = column(ROWS);
    let (plain, st) = stored(&x);
    let mut out = vec![0.0; ROWS];
    let mut st2 = vec![0; ROWS];
    call_batch_stats(
        id(),
        &[&x, &[20.0], &[45.0]],
        Some(&mut out),
        &mut st2,
        0,
        &mut BulkStatistics::default(),
    )
    .unwrap();
    assert_eq!(st, st2);
    for (p, q) in plain.iter().zip(&out) {
        assert_eq!(p.to_bits(), q.to_bits());
    }
}
