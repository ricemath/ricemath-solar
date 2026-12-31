//! Runs the Rust blocks of docs/pages/examples.md and compares each printed result with the text after it.

#[path = "manifest_path/mod.rs"]
mod manifest;

/// Splits the page into (Rust code, expected printed text) pairs.
fn examples(page: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    // One example is one "## " section: a Rust block, the Python block, then the printed result.
    for section in page.split("\n## ").skip(1) {
        let Some(block) = section.split("```rust\n").nth(1) else {
            continue;
        };
        let Some((body, rest)) = block.split_once("```") else {
            continue;
        };
        let Some((_, printed)) = rest.split_once("The program prints:\n\n```text\n") else {
            continue;
        };
        let expected = printed
            .split("```")
            .next()
            .unwrap_or("")
            .trim_end()
            .to_string();
        out.push((body.to_string(), expected));
    }
    out
}

/// Given the worked examples page, when each Rust block runs, then its printed result equals the text the page shows.
#[test]
fn worked_examples_rust_blocks_print_the_shown_result() {
    let root = env!("CARGO_MANIFEST_DIR");
    let folder = std::path::Path::new(root).join("docs/pages");
    if !folder.is_dir() {
        eprintln!("docs/pages is not in this package; the worked examples check is skipped");
        return;
    }
    let path = folder.join("examples.md");
    let page = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
    let list = examples(&page);
    assert!(list.len() >= 3, "too few worked examples: {}", list.len());

    let dir = std::path::Path::new(root).join("target/worked-examples");
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(dir.join("Cargo.toml"), manifest::solar_manifest(root)).unwrap();
    for (n, (body, _)) in list.iter().enumerate() {
        std::fs::create_dir_all(dir.join("src/bin")).unwrap();
        std::fs::write(dir.join(format!("src/bin/example_{n}.rs")), body).unwrap();
    }
    for (n, (_, expected)) in list.iter().enumerate() {
        let output = std::process::Command::new(env!("CARGO"))
            .args([
                "run",
                "--quiet",
                "--offline",
                "--bin",
                &format!("example_{n}"),
            ])
            .current_dir(&dir)
            .env("CARGO_TARGET_DIR", dir.join("out"))
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "example {n} failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let got = String::from_utf8(output.stdout).unwrap();
        assert_eq!(got.trim_end(), expected.as_str(), "example {n}");
    }
}
