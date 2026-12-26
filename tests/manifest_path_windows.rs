//! Checks that a path with backslashes is written into the Cargo.toml text and read back without change.
#![cfg(test)]

#[path = "manifest_path/mod.rs"]
mod manifest_path;

/// Given a Windows path with backslashes, when the manifest is written, then the path is read back unchanged.
#[test]
fn windows_path_with_backslashes_reads_back_unchanged() {
    let root = r"C:\Users\new\ricemath-solar";
    let text = manifest_path::solar_manifest(root);
    let line = text
        .lines()
        .find(|l| l.starts_with("ricemath-solar = "))
        .expect("dependency line");
    let start = line.find('\'').expect("open quote") + 1;
    let end = start + line[start..].find('\'').expect("close quote");
    assert_eq!(&line[start..end], root);
    let patch = text
        .lines()
        .find(|l| l.starts_with("ricemath-core = "))
        .expect("patch line");
    assert!(patch.contains(&format!("'{root}/vendor/generated/num-core'")));
}
