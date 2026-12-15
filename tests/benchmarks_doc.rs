//! The table of docs/benchmarks.md keeps its format: three sizes for each batch function.

const DOC: &str = include_str!("../docs/benchmarks.md");

#[test]
fn table_has_three_sizes_for_each_function() {
    let header =
        "| function | elements | scalar loop (ns) | scalar kernel (ns) | simd kernel (ns) |";
    assert!(DOC.contains(header));
    for name in [
        "faiman_temperature",
        "pvsyst_temperature",
        "ross_temperature",
    ] {
        for size in ["64", "1000", "100000"] {
            let prefix = format!("| {name} | {size} | ");
            let row = DOC
                .lines()
                .find(|l| l.starts_with(&prefix))
                .unwrap_or_else(|| panic!("missing row {name} {size}"));
            let cells: Vec<&str> = row.trim_matches('|').split('|').map(str::trim).collect();
            assert_eq!(cells.len(), 5);
            for cell in &cells[2..] {
                assert!(
                    cell.parse::<f64>().is_ok_and(|v| v > 0.0),
                    "bad cell {cell}"
                );
            }
        }
    }
}

#[test]
fn document_has_the_command() {
    assert!(DOC.contains("cargo bench --features simd --bench batch"));
}
