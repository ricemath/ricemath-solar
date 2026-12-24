//! Says whether this processor has an x86-64 level. Built with plain `rustc` by the C release workflow.
//! Exit code 0: the processor has the level. 3: it does not. 2: unknown level or not x86-64.

#[cfg(target_arch = "x86_64")]
fn has(level: &str) -> Option<bool> {
    let v3 = std::arch::is_x86_feature_detected!("avx")
        && std::arch::is_x86_feature_detected!("avx2")
        && std::arch::is_x86_feature_detected!("bmi1")
        && std::arch::is_x86_feature_detected!("bmi2")
        && std::arch::is_x86_feature_detected!("f16c")
        && std::arch::is_x86_feature_detected!("fma")
        && std::arch::is_x86_feature_detected!("lzcnt")
        && std::arch::is_x86_feature_detected!("movbe");
    match level {
        "x86-64-v3" => Some(v3),
        "x86-64-v4" => Some(
            v3 && std::arch::is_x86_feature_detected!("avx512f")
                && std::arch::is_x86_feature_detected!("avx512bw")
                && std::arch::is_x86_feature_detected!("avx512cd")
                && std::arch::is_x86_feature_detected!("avx512dq")
                && std::arch::is_x86_feature_detected!("avx512vl"),
        ),
        _ => None,
    }
}

#[cfg(not(target_arch = "x86_64"))]
fn has(_level: &str) -> Option<bool> {
    None
}

fn main() {
    let level = std::env::args().nth(1).unwrap_or_default();
    match has(&level) {
        Some(true) => println!("{level}: yes"),
        Some(false) => {
            println!("{level}: no");
            std::process::exit(3);
        }
        None => {
            println!("{level}: unknown");
            std::process::exit(2);
        }
    }
}
