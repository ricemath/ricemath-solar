//! Writes `tests/data/plain_api.txt`. The pinned data is made only by this command:
//!
//! `cargo test --test plain_api_write -- --ignored`
//!
//! `plain_api_unchanged.rs` reads the data and never writes it.
#[path = "plain_api/mod.rs"]
mod plain_api;

#[test]
#[ignore = "writes tests/data/plain_api.txt; run it by hand"]
fn write_plain_api_data() {
    let mut text = String::from(
        "# generator: tools/oracle/gen_plain_api.py (pinned plain API of ricemath-solar: signatures, C declarations and result bits).\n\
         # Made by: python3 -I tools/oracle/gen_plain_api.py (runs cargo test --test plain_api_write -- --ignored)\n",
    );
    for l in plain_api::current_lines() {
        text.push_str(&l);
        text.push('\n');
    }
    std::fs::write(plain_api::data_path(), text).expect("write");
}
