//! Checks of the release workflows in `.github/workflows/`: a name that is used is defined, a program
//! that a job calls is installed in an earlier step, and the tag check of the CPAN publish job works.
//! The crate file has no `.github/`: then the tests print a message and pass.

use std::path::{Path, PathBuf};
use std::process::Command;

fn workflow_dir() -> Option<PathBuf> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    if dir.is_dir() {
        Some(dir)
    } else {
        eprintln!("no .github/workflows here (unpacked crate file): test skipped");
        None
    }
}

fn read(dir: &Path, name: &str) -> String {
    std::fs::read_to_string(dir.join(name)).unwrap_or_else(|e| panic!("{name}: {e}"))
}

/// One step: its text (all lines) and its job name.
struct Step {
    job: String,
    text: String,
}

fn steps(text: &str) -> Vec<Step> {
    let mut out: Vec<Step> = Vec::new();
    let mut job = String::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if !line.starts_with(' ') && !line.is_empty() && !line.starts_with('#') {
            in_jobs = line.starts_with("jobs:");
            continue;
        }
        if !in_jobs {
            continue;
        }
        if line.starts_with("  ") && !line.starts_with("   ") && line.trim_end().ends_with(':') {
            job = line.trim().trim_end_matches(':').to_string();
            out.push(Step {
                job: job.clone(),
                text: String::new(),
            });
        } else if line.starts_with("      - ") {
            out.push(Step {
                job: job.clone(),
                text: format!("{line}\n"),
            });
        } else if let Some(last) = out.last_mut() {
            last.text.push_str(line);
            last.text.push('\n');
        }
    }
    out
}

/// Code of a step: the lines without comments.
fn code(step: &Step) -> String {
    step.text
        .lines()
        .filter(|l| !l.trim_start().starts_with('#'))
        .collect::<Vec<_>>()
        .join("\n")
}

fn uses_word(text: &str, word: &str) -> bool {
    // A path such as `java/pom.xml` is one token and is not a call of `java`.
    text.split(|c: char| c.is_whitespace() || "\"'`$(){};|&".contains(c))
        .any(|w| w == word)
}

/// Each job that uses `word` in a step must have an earlier step for which `installs` is true.
fn check_installed(file: &str, text: &str, word: &str, installs: &dyn Fn(&str) -> bool) {
    let all = steps(text);
    for (i, step) in all.iter().enumerate() {
        if !uses_word(&code(step), word) || installs(&code(step)) {
            continue;
        }
        let ok = all[..i]
            .iter()
            .any(|s| s.job == step.job && installs(&code(s)));
        assert!(
            ok,
            "{file}: job `{}` calls `{word}` with no earlier install step",
            step.job
        );
    }
}

fn lib_names(text: &str) -> Vec<String> {
    let mut names = Vec::new();
    for w in text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')) {
        if w.starts_with("LIB_") && w.len() > 4 && !names.contains(&w.to_string()) {
            names.push(w.to_string());
        }
    }
    names
}

#[test]
fn every_lib_name_that_is_used_is_defined() {
    let Some(dir) = workflow_dir() else { return };
    for entry in std::fs::read_dir(&dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|e| e != "yml") {
            continue;
        }
        let name = path.file_name().unwrap().to_string_lossy().to_string();
        let text = read(&dir, &name);
        for lib in lib_names(&text) {
            let def = format!("  {lib}:");
            assert!(
                text.lines()
                    .any(|l| l.starts_with(&def) || l.trim_start().starts_with(&format!("{lib}:"))),
                "{name}: the name {lib} is used and not defined"
            );
        }
    }
}

#[test]
fn programs_are_installed_before_use() {
    let Some(dir) = workflow_dir() else { return };
    for entry in std::fs::read_dir(&dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|e| e != "yml") {
            continue;
        }
        let name = path.file_name().unwrap().to_string_lossy().to_string();
        let text = read(&dir, &name);
        let cpanm_install = |c: &str| {
            c.contains("install -y cpanminus")
                && c.contains("PERL5LIB=")
                && c.contains("GITHUB_ENV")
        };
        check_installed(&name, &text, "cpanm", &cpanm_install);
        check_installed(&name, &text, "pytest", &|c: &str| {
            c.contains("pip install") && c.contains("pytest")
        });
        let java = |c: &str| c.contains("actions/setup-java@");
        for word in ["javac", "java", "mvn"] {
            check_installed(&name, &text, word, &java);
        }
    }
}

#[test]
fn maven_uses_setup_java_only() {
    let Some(dir) = workflow_dir() else { return };
    let text = read(&dir, "maven.yml");
    assert!(
        !text.contains("JAVA_HOME_"),
        "maven.yml names a JAVA_HOME with an architecture"
    );
    assert!(
        !text.contains("JAVA_HOME*"),
        "maven.yml searches over JAVA_HOME*"
    );
    assert!(text.contains("distribution: temurin") && text.contains("java-version: '25'"));
}

fn tag_step_script(dir: &Path) -> String {
    let text = read(dir, "cpan.yml");
    let start = text
        .find("name: Verify the tag matches the tarball version")
        .expect("tag step");
    let rest = &text[start..];
    let run = rest.find("run: |\n").expect("run text") + "run: |\n".len();
    let mut script = String::new();
    for line in rest[run..].lines() {
        if !line.starts_with("          ") && !line.is_empty() {
            break;
        }
        script.push_str(line.get(10..).unwrap_or(""));
        script.push('\n');
    }
    script
}

fn run_tag_step(script: &str, tag: &str, tag_dir: &str) -> bool {
    let work = std::env::temp_dir().join(format!("cpan_tag_{}_{tag_dir}", std::process::id()));
    let _ = std::fs::remove_dir_all(&work);
    std::fs::create_dir_all(work.join("dist")).unwrap();
    std::fs::write(work.join("dist/Math-RiceMath-Solar-v0.2.0.tar.gz"), "").unwrap();
    let env_file = work.join("env");
    std::fs::write(&env_file, "").unwrap();
    let status = Command::new("bash")
        .arg("-c")
        .arg(script)
        .current_dir(&work)
        .env("GITHUB_REF_NAME", tag)
        .env("GITHUB_ENV", &env_file)
        .output()
        .expect("bash")
        .status
        .success();
    let _ = std::fs::remove_dir_all(&work);
    status
}

#[test]
fn cpan_tag_step_compares_the_version_with_v_on_both_sides() {
    let Some(dir) = workflow_dir() else { return };
    let script = tag_step_script(&dir);
    assert!(run_tag_step(&script, "v0.2.0", "a"), "tag v0.2.0 must pass");
    assert!(
        run_tag_step(&script, "perl-v0.2.0", "b"),
        "tag perl-v0.2.0 must pass"
    );
    assert!(
        !run_tag_step(&script, "v0.2.1", "c"),
        "tag v0.2.1 must fail"
    );
}

fn has_fetch_before_offline_cargo(text: &str) -> bool {
    let all = steps(text);
    all.iter().enumerate().all(|(i, step)| {
        let command = code(step);
        !command.contains("cargo ")
            || !command.contains("--offline")
            || all[..i].iter().any(|earlier| {
                earlier.job == step.job
                    && code(earlier).contains("cargo fetch")
                    && code(earlier).contains("--locked")
            })
    })
}

#[test]
fn offline_cargo_calls_have_an_earlier_locked_fetch_in_the_same_job() {
    let Some(dir) = workflow_dir() else { return };
    for entry in std::fs::read_dir(&dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|e| e != "yml") {
            continue;
        }
        let name = path.file_name().unwrap().to_string_lossy().to_string();
        assert!(
            has_fetch_before_offline_cargo(&read(&dir, &name)),
            "{name}: offline cargo call has no earlier locked fetch in its job"
        );
    }
}

#[test]
fn nuget_pack_job_fetches_dependencies_before_packing() {
    let Some(dir) = workflow_dir() else { return };
    let all = steps(&read(&dir, "nuget.yml"));
    let pack = all
        .iter()
        .position(|step| code(step).contains("csharp/pack.sh"))
        .expect("NuGet pack step");
    let step = &all[pack];
    let prior = &all[..pack];
    assert!(
        prior.iter().any(|earlier| {
            earlier.job == step.job
                && code(earlier).contains("dtolnay/rust-toolchain@")
                && code(earlier).contains("1.100.1")
        }),
        "NuGet pack job needs the pinned Rust toolchain"
    );
    assert!(
        prior.iter().any(|earlier| {
            earlier.job == step.job
                && code(earlier).contains("cargo fetch")
                && code(earlier).contains("--locked")
        }),
        "NuGet pack job needs an earlier locked dependency fetch"
    );
}

#[test]
fn offline_cargo_check_rejects_a_job_without_prior_fetch() {
    let workflow = "jobs:\n  package:\n    steps:\n      - run: cargo build --offline --locked\n";
    assert!(!has_fetch_before_offline_cargo(workflow));
}
