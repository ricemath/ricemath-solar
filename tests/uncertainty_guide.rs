//! The examples on docs/guide/numbers-with-an-uncertainty.md give the output printed on the page.

use ricemath_solar::cell_temperature::{faiman_temperature, faiman_temperature_u};
use ricemath_solar::uncertain::Measured;

fn guide() -> String {
    let path = format!(
        "{}/docs/guide/numbers-with-an-uncertainty.md",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read_to_string(path).unwrap()
}

fn m(v: f64, s: f64) -> Measured<f64> {
    Measured::new(v, s).unwrap()
}

/// Given the plain and the uncertain Rust example, when run, then the page shows their output.
#[test]
fn rust_example_output_is_on_the_page() {
    let plain = faiman_temperature(800.0, 25.0, 2.0, 25.0, 6.0_f64).unwrap();
    let r = faiman_temperature_u(
        m(800.0, 5.0),
        Measured::exact(25.0),
        Measured::exact(2.0),
        Measured::exact(25.0),
        Measured::exact(6.0),
    )
    .unwrap();
    assert_eq!(r.value.to_bits(), plain.to_bits());
    let text = guide();
    assert!(text.contains(&format!("plain:     {plain:.4}")));
    assert!(text.contains(&format!("uncertain: {:.4} +/- {:.4}", r.value, r.std_dev)));
}

/// Given the Python example, when compared with the Python README, then the numbers are equal.
#[test]
fn python_output_is_on_the_page() {
    let text = guide();
    assert!(text.contains("plain:     46.6216"));
    assert!(text.contains("uncertain: 46.6216 +/- 0.1351"));
}

/// Given a result near an input limit, when run, then the page shows the warning text.
#[test]
fn warning_text_is_on_the_page() {
    let r = faiman_temperature_u(
        m(3.0, 2.0),
        Measured::exact(25.0),
        Measured::exact(2.0),
        Measured::exact(25.0),
        Measured::exact(6.0),
    )
    .unwrap();
    let warning = r.warning.expect("near the limit 0");
    assert!(guide().contains(&warning.to_string()));
}

/// Given the page, when read, then the plain call comes first and the second section says nothing changes.
#[test]
fn page_order_and_second_section() {
    let text = guide();
    let headings: Vec<&str> = text.lines().filter(|l| l.starts_with("## ")).collect();
    assert_eq!(headings[1], "## Without uncertainty nothing changes");
    let plain = text.find("plain:     ").unwrap();
    let uncertain = text.find("uncertain: ").unwrap();
    assert!(plain < uncertain);
}
