//! Compile a downstream crate against the public exact input types.

use std::fs;
use std::process::Command;

#[test]
fn exact_types_work_from_a_dependent_crate() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let scratch =
        std::env::temp_dir().join(format!("ricemath-number-types-{}", std::process::id()));
    fs::create_dir_all(scratch.join("src")).unwrap();
    let core = std::env::var_os("RICEMATH_CORE_DIR")
        .map(std::path::PathBuf::from)
        .or_else(|| {
            let bundled = root.join("vendor/generated/num-core");
            bundled.is_dir().then_some(bundled)
        });
    let mut manifest = format!(
        "[package]\nname = \\\"number-types-consumer\\\"\nversion = \\\"0.0.0\\\"\nedition = \\\"2024\\\"\n[dependencies]\nricemath-solar = {{ path = {:?} }}\n",
        root
    );
    if let Some(core) = core {
        manifest.push_str(&format!(
            "[patch.crates-io]\nricemath-core = {{ path = {:?} }}\n",
            core
        ));
    }
    fs::write(scratch.join("Cargo.toml"), manifest).unwrap();
    fs::write(
        scratch.join("src/main.rs"),
        r#"
use ricemath_solar::{ExactNumber, Fraction};
fn main() {
    assert_eq!(9_007_199_254_740_993_i64.to_f64(), None);
    assert_eq!((1_i64, 3_i64).to_fraction(), Fraction::new(1, 3));
}
"#,
    )
    .unwrap();
    let output = Command::new("cargo")
        .args(["run", "--offline", "--quiet", "--manifest-path"])
        .arg(scratch.join("Cargo.toml"))
        .env("CARGO_TARGET_DIR", scratch.join("target"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
