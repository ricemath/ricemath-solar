//! Each public function of `src/` is in the table of docs/uncertainty-scope.md, with "in scope" or
//! "not in scope" and a reason.

#[test]
fn every_public_function_is_in_the_table() {
    let doc = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/docs/uncertainty-scope.md"
    ))
    .expect("doc");
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/src");
    let mut missing = Vec::new();
    let mut count = 0;
    for entry in std::fs::read_dir(dir).expect("src") {
        let path = entry.expect("entry").path();
        if path.extension().is_none_or(|x| x != "rs") {
            continue;
        }
        let module = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_string();
        let text = std::fs::read_to_string(&path).expect("read");
        for line in text.lines().filter(|l| l.starts_with("pub fn ")) {
            let name: String = line[7..]
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            count += 1;
            let key = format!("| `{module}::{name}` | ");
            let ok = doc.lines().filter(|l| l.starts_with(&key)).any(|l| {
                let cells: Vec<&str> = l.trim_matches('|').split('|').map(str::trim).collect();
                (cells[1] == "in scope" || cells[1] == "not in scope") && !cells[2].is_empty()
            });
            if !ok {
                missing.push(format!("{module}::{name}"));
            }
        }
    }
    assert!(count >= 55, "found only {count} functions");
    assert!(missing.is_empty(), "not in the table: {missing:?}");
}
