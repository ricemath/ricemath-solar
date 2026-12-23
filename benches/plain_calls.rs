//! Time per call of three much used scalar functions, with plain (no uncertainty) arguments.
//! Run: `cargo test --release --bench plain_calls -- --ignored --nocapture`. It prints a Markdown table: nanoseconds for each call,
//! best of seven runs.

use core::hint::black_box;
use std::io::Write;
use std::time::Instant;

use ricemath_solar::geometry::{cos_angle_of_incidence, relative_air_mass};
use ricemath_solar::{Site, solar_position};

const CALLS: u32 = 200_000;

/// Best time in nanoseconds for each call over seven runs.
fn best(run: &mut dyn FnMut(u32)) -> f64 {
    let mut least = f64::MAX;
    for _ in 0..7 {
        let start = Instant::now();
        for i in 0..CALLS {
            run(i);
        }
        least = least.min(start.elapsed().as_secs_f64() * 1e9 / f64::from(CALLS));
    }
    least
}

fn say(line: &str) {
    writeln!(std::io::stdout(), "{line}").ok();
}

#[test]
#[ignore = "manual timing benchmark"]
fn plain_calls() {
    let site = Site {
        latitude: 39.742,
        longitude: -105.18,
        elevation: 1830.14,
        pressure: 820.0,
        temperature: 11.0,
        atmospheric_refraction: 0.5667,
    };
    say("| function | f64 (ns per call) | f32 (ns per call) |");
    say("|---|---|---|");
    let sp = best(&mut |i| {
        let jd = 2_460_000.5 + f64::from(i % 1000) * 0.01;
        black_box(solar_position(black_box(jd), 69.2, &site).ok());
    });
    say(&format!("| solar_position | {sp:.2} | not available |"));
    let c64 = best(&mut |i| {
        let z = 20.0 + f64::from(i % 60);
        black_box(cos_angle_of_incidence(black_box(30.0_f64), 180.0, z, 150.0).ok());
    });
    let c32 = best(&mut |i| {
        let z = 20.0 + f32::from(u8::try_from(i % 60).unwrap_or(0));
        black_box(cos_angle_of_incidence(black_box(30.0_f32), 180.0, z, 150.0).ok());
    });
    say(&format!("| cos_angle_of_incidence | {c64:.2} | {c32:.2} |"));
    let r64 = best(&mut |i| {
        let z = 10.0 + f64::from(i % 75);
        black_box(relative_air_mass(black_box(z)).ok());
    });
    let r32 = best(&mut |i| {
        let z = 10.0 + f32::from(u8::try_from(i % 75).unwrap_or(0));
        black_box(relative_air_mass(black_box(z)).ok());
    });
    say(&format!("| relative_air_mass | {r64:.2} | {r32:.2} |"));
}
