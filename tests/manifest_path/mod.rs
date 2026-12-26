//! Builds the Cargo.toml text for the README example crate.
//! Paths are TOML literal strings (single quotes), so a backslash in a Windows path is not an escape.

/// Returns the manifest text for a crate that depends on the package at `root`.
pub(crate) fn solar_manifest(root: &str) -> String {
    format!(
        "[package]\nname = \"readme-examples\"\nversion = \"0.0.0\"\nedition = \"2024\"\npublish = false\n\n[dependencies]\nricemath-solar = {{ path = '{root}' }}\n\n[patch.crates-io]\nricemath-core = {{ path = '{root}/vendor/generated/num-core' }}\n\n[workspace]\n"
    )
}
