//! The optional C uncertainty header: layouts, coexistence, note text and packaging.
#[cfg(all(unix, not(target_env = "musl")))]
mod tool_present;

#[cfg(test)]
mod tests {
    use core::ffi::CStr;
    #[cfg(all(unix, not(target_env = "musl")))]
    use std::{path::Path, process::Command};

    #[cfg(all(unix, not(target_env = "musl")))]
    use super::tool_present::tool_present;
    use ricemath_solar_capi::rm_solar_note_text;

    const PLAIN: &str = include_str!("../include/ricemath_solar.h");
    const OPTIONAL: &str = include_str!("../include/ricemath_solar_uncertain.h");

    fn text(note: i32) -> &'static str {
        // SAFETY: the export returns a static NUL-terminated string.
        unsafe { CStr::from_ptr(rm_solar_note_text(note)) }
            .to_str()
            .unwrap()
    }

    #[cfg(all(unix, not(target_env = "musl")))]
    fn compile(compiler: &str, std: &str, lang: &str, source: &str, run: bool) {
        if !tool_present(compiler, "--version") {
            return;
        }
        static COUNT: core::sync::atomic::AtomicUsize = core::sync::atomic::AtomicUsize::new(0);
        let n = COUNT.fetch_add(1, core::sync::atomic::Ordering::SeqCst);
        let dir = std::env::temp_dir().join(format!("rm_unc_{}_{n}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let src = dir.join(if lang == "c" { "t.c" } else { "t.cpp" });
        std::fs::write(&src, source).unwrap();
        let exe = dir.join("t");
        let inc = Path::new(env!("CARGO_MANIFEST_DIR")).join("include");
        let out = Command::new(compiler)
            .args([
                &format!("-std={std}"),
                "-Wall",
                "-Wextra",
                "-Werror",
                "-pedantic",
                "-I",
            ])
            .arg(&inc)
            .arg(&src)
            .arg("-o")
            .arg(&exe)
            .output();
        let out = out.unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        if run {
            assert!(Command::new(&exe).status().unwrap().success());
        }
    }

    const LAYOUT: &str = r#"
#include <stddef.h>
#include "ricemath_solar_uncertain.h"
#define Q(c) do { if (!(c)) return 1; } while (0)
int main(void) {
  Q(sizeof(rm_measured) == 16 && offsetof(rm_measured, std_dev) == 8);
  Q(sizeof(rm_measured_out) == 24 && offsetof(rm_measured_out, note) == 16);
  Q(sizeof(rm_measured_f32) == 8 && offsetof(rm_measured_f32, std_dev) == 4);
  Q(sizeof(rm_measured_out_f32) == 12 && offsetof(rm_measured_out_f32, note) == 8);
  Q(sizeof(rm_solar_components_measured) == 48);
  return 0;
}
"#;

    #[test]
    #[cfg(all(unix, not(target_env = "musl")))]
    fn sizes_and_offsets_in_c99_and_cpp() {
        compile("cc", "c99", "c", LAYOUT, true);
        compile("c++", "c++11", "cpp", LAYOUT, true);
    }

    #[test]
    #[cfg(all(unix, not(target_env = "musl")))]
    fn shared_types_coexist_in_both_orders() {
        // A second library header defines the same guarded types with the same guard names.
        let second = r"#ifndef RM_MEASURED_DEFINED
#define RM_MEASURED_DEFINED
typedef struct { double value, std_dev; } rm_measured;
#endif
#ifndef RM_MEASURED_OUT_DEFINED
#define RM_MEASURED_OUT_DEFINED
typedef struct { double value, std_dev; int32_t note; } rm_measured_out;
#endif
#ifndef RM_MEASURED_F32_DEFINED
#define RM_MEASURED_F32_DEFINED
typedef struct { float value, std_dev; } rm_measured_f32;
#endif
#ifndef RM_MEASURED_OUT_F32_DEFINED
#define RM_MEASURED_OUT_F32_DEFINED
typedef struct { float value, std_dev; int32_t note; } rm_measured_out_f32;
#endif
";
        let dir = std::env::temp_dir().join(format!("rm_unc_second_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("second.h"), second).unwrap();
        for order in [
            "#include <stdint.h>\n#include \"second.h\"\n#include \"ricemath_solar_uncertain.h\"\n",
            "#include \"ricemath_solar_uncertain.h\"\n#include <stdint.h>\n#include \"second.h\"\n",
        ] {
            let src = format!(
                "{order}int main(void) {{ static rm_measured_out m; return (int)m.note; }}\n"
            );
            let inc = format!("#include \"{}\"\n", dir.join("second.h").display());
            let src = src.replace("#include \"second.h\"\n", &inc);
            compile("cc", "c99", "c", &src, true);
            compile("c++", "c++11", "cpp", &src, true);
        }
    }

    #[test]
    fn uncertainty_names_are_optional() {
        assert!(!PLAIN.contains("rm_measured") && !PLAIN.contains("note_text"));
        assert!(OPTIONAL.contains("#include \"ricemath_solar.h\""));
        #[cfg(all(unix, not(target_env = "musl")))]
        if tool_present("cc", "--version") {
            let plain_only =
                "#include \"ricemath_solar.h\"\nrm_measured x;\nint main(void) { return 0; }\n";
            let dir = std::env::temp_dir().join(format!("rm_unc_plain_{}", std::process::id()));
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join("p.c"), plain_only).unwrap();
            let inc = Path::new(env!("CARGO_MANIFEST_DIR")).join("include");
            if let Ok(out) = Command::new("cc")
                .args(["-std=c99", "-fsyntax-only", "-I"])
                .arg(&inc)
                .arg(dir.join("p.c"))
                .output()
            {
                assert!(
                    !out.status.success(),
                    "plain header must not define rm_measured"
                );
            }
        }
        // Measured structures match the plain structures field by field.
        assert!(OPTIONAL.contains("typedef struct rm_solar_site_measured { rm_measured latitude;"));
        assert!(
            OPTIONAL.contains("rm_solar_components_measured_out_f32 { rm_measured_out_f32 ghi;")
        );
    }

    #[test]
    fn note_text_decodes_notes() {
        assert_eq!(text(0), "no warning");
        assert_eq!(text(1), "near_limit");
        assert_eq!(text(2), "unavailable");
        assert_eq!(text(1 + 256), "near_limit at input position 0");
        assert_eq!(text(2 + 256 * 4), "unavailable at input position 3");
        assert_eq!(text(1 + 256 * 16), "near_limit at input position 15");
        assert_eq!(text(1 + 256 * 40), "near_limit at a later input position");
        assert_eq!(text(3), "unknown note");
        assert_eq!(text(-1), "unknown note");
        assert_eq!(text(1 + 256).as_ptr(), text(1 + 256).as_ptr());
    }
}
