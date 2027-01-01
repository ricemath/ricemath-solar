//! The examples of `docs/c-api.md`: each C block is built, run and compared with the output block after it.
#[cfg(all(unix, not(target_env = "musl")))]
mod tool_present;

#[cfg(test)]
mod tests {
    #[cfg(all(unix, not(target_env = "musl")))]
    use std::path::{Path, PathBuf};
    #[cfg(all(unix, not(target_env = "musl")))]
    use std::process::Command;

    #[cfg(all(unix, not(target_env = "musl")))]
    use super::tool_present::tool_present;

    const PAGE: &str = include_str!("../../docs/c-api.md");
    const HEADER: &str = include_str!("../include/ricemath_solar.h");

    #[cfg(all(unix, not(target_env = "musl")))]
    /// Fenced blocks that start at column 0, as (language, text) in page order.
    fn blocks() -> Vec<(String, String)> {
        let mut out = Vec::new();
        let mut open: Option<(String, String)> = None;
        for line in PAGE.lines() {
            match (&mut open, line.strip_prefix("```")) {
                (None, Some(lang)) => open = Some((lang.trim().to_string(), String::new())),
                (Some(_), Some("")) => out.extend(open.take()),
                (Some((_, text)), _) => {
                    text.push_str(line);
                    text.push('\n');
                }
                (None, None) => {}
            }
        }
        out
    }

    #[cfg(all(unix, not(target_env = "musl")))]
    /// Pairs of (C block, text block) where the text block is the next block of the page.
    fn pairs() -> Vec<(String, String)> {
        let all = blocks();
        let mut out = Vec::new();
        for (i, (lang, code)) in all.iter().enumerate() {
            if lang == "c" && all.get(i + 1).is_some_and(|b| b.0 == "text") {
                out.push((code.clone(), all[i + 1].1.clone()));
            }
        }
        out
    }

    #[cfg(all(unix, not(target_env = "musl")))]
    fn library() -> PathBuf {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
        let status = Command::new(cargo)
            .args([
                "build",
                "--offline",
                "--locked",
                "-p",
                "ricemath-solar-capi",
            ])
            .current_dir(&root)
            .status()
            .expect("cargo runs");
        assert!(status.success(), "the library builds");
        let target =
            std::env::var_os("CARGO_TARGET_DIR").map_or_else(|| root.join("target"), PathBuf::from);
        let lib = target.join("debug/libricemath_solar_capi.a");
        assert!(lib.is_file(), "no static library at {}", lib.display());
        lib
    }

    /// Given each C block of the page that has a text block after it, when it is built and run,
    /// then its output is the text block.
    #[test]
    #[cfg(all(unix, not(target_env = "musl")))]
    fn each_example_prints_the_text_after_it() {
        if !tool_present("cc", "--version") {
            return;
        }
        let lib = library();
        let dir = std::env::temp_dir().join(format!("rm_solar_page_{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("temp dir");
        let include = Path::new(env!("CARGO_MANIFEST_DIR")).join("include");
        let pairs = pairs();
        assert!(pairs.len() >= 57, "only {} examples found", pairs.len());
        for (i, (code, expected)) in pairs.iter().enumerate() {
            let source = if code.contains("int main") {
                code.clone()
            } else {
                format!(
                    "#include <stdio.h>\n#include \"ricemath_solar.h\"\nint main(void) {{\n{code}return 0;\n}}\n"
                )
            };
            let file = dir.join(format!("example_{i}.c"));
            let exe = dir.join(format!("example_{i}"));
            std::fs::write(&file, source).expect("write source");
            let build = Command::new("cc")
                .args(["-std=c99", "-I"])
                .arg(&include)
                .arg(&file)
                .arg(&lib)
                .args(["-ldl", "-lpthread", "-lm", "-o"])
                .arg(&exe)
                .output()
                .expect("cc runs");
            assert!(
                build.status.success(),
                "example {i} does not build:\n{code}\n{}",
                String::from_utf8_lossy(&build.stderr)
            );
            let run = Command::new(&exe).output().expect("example runs");
            let got = String::from_utf8_lossy(&run.stdout);
            assert_eq!(got.trim_end(), expected.trim_end(), "example {i}:\n{code}");
        }
        std::fs::remove_dir_all(&dir).ok();
    }

    /// Given the header, when its functions are listed, then the page has a section for each
    /// function that has no `_f32` suffix, and the page names the `_f32` twin.
    #[test]
    fn each_header_function_has_a_section() {
        let mut count = 0;
        for line in HEADER
            .lines()
            .filter(|l| l.starts_with("int32_t rm_solar_"))
        {
            let name = line["int32_t rm_solar_".len()..]
                .split('(')
                .next()
                .unwrap_or_default();
            // Generated forms share the Number types section and per-index tests.
            if include_str!("../src/number_forms.rs").contains(&format!("fn rm_solar_{name}(")) {
                continue;
            }
            if name == "error_kind" {
                continue;
            }
            if let Some(base) = name.strip_suffix("_f32") {
                assert!(
                    PAGE.contains(&format!("`rm_solar_{base}_f32`")),
                    "no twin text for {name}"
                );
                continue;
            }
            count += 1;
            assert!(
                PAGE.contains(&format!("### `{name}`\n")),
                "no section for {name}"
            );
        }
        assert!(count >= 54, "only {count} functions");
    }
}
