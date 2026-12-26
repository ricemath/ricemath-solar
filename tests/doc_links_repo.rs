//! Link check of the README and the guide pages. It needs the whole repository (`docs/pages/`), so
//! this file is not in the crate package (Cargo.toml `include`).

#![cfg(test)]

/// Given README and all guide pages, when resolving their links, then every target exists locally.
#[test]
fn readme_and_guide_links_resolve() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut pages = vec![root.join("README.md")];
    for entry in std::fs::read_dir(root.join("docs/guide")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|extension| extension == "md") {
            pages.push(path);
        }
    }
    for page in pages {
        let text = std::fs::read_to_string(&page).unwrap();
        for link in text.split("](").skip(1) {
            let target = link.split(')').next().unwrap();
            let file = target.split('#').next().unwrap();
            let prefix = "https://github.com/ricemath/ricemath-solar/blob/main/";
            if file.is_empty() {
                continue;
            }
            let resolved = if let Some(local) = file.strip_prefix(prefix) {
                // The Languages line links to pages of other languages, which other rows own.
                if text.lines().any(|line| {
                    line.starts_with("**Languages:**") && line.contains(&format!("]({file})"))
                }) {
                    continue;
                }
                root.join(local)
            } else if file.starts_with("https://") {
                continue;
            } else {
                assert!(!file.contains("://"), "nonlocal link in {}", page.display());
                page.parent().unwrap().join(file)
            };
            assert!(resolved.exists(), "{} links to {target}", page.display());
            assert!(resolved.canonicalize().unwrap().starts_with(root));
        }
    }
}
