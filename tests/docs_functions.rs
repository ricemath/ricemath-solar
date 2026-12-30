//! Acceptance checks for the public function reading guide.

mod tool_present;
use tool_present::tool_present;

/// Text of a joined file, made at run time by `tools/parts.py --show` (a fresh clone has no joined file).
fn joined(name: &str) -> String {
    let out = std::process::Command::new("python3")
        .args(["-I", "tools/parts.py", "--show", name])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("python3 runs tools/parts.py");
    assert!(out.status.success(), "parts.py --show {name} failed");
    String::from_utf8(out.stdout).unwrap()
}

const PAGE: &str = include_str!("../docs/pages/functions.md");

fn sections() -> Vec<(&'static str, &'static str)> {
    PAGE.split("\n### ")
        .skip(1)
        .map(|part| {
            let (name, body) = part.split_once('\n').unwrap();
            (name, body.split("\n## ").next().unwrap())
        })
        .collect()
}

fn field<'a>(body: &'a str, label: &str) -> &'a str {
    body.split_once(&format!("**{label}:** "))
        .unwrap_or_else(|| panic!("missing {label}"))
        .1
        .split("\n\n")
        .next()
        .unwrap()
}

#[test]
fn preserve_function_facts() {
    // Given the catalog, when each function is read, then its original fields remain.
    assert_eq!(sections().len(), 99);
    for (name, body) in sections() {
        for label in [
            "In plain words",
            "Inputs",
            "Result",
            "It fails when",
            "Method",
        ] {
            assert!(body.contains(&format!("**{label}:**")), "{name}: {label}");
        }
    }
}

#[test]
#[cfg(unix)]
fn synchronized_explanations() {
    if !tool_present("python3", "--version") {
        return;
    }
    // Given the language pages, when compared with the catalog, then explanations agree.
    let output = std::process::Command::new("python3")
        .args(["-I", "tools/check_pages.py"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn undergraduate_function_details() {
    // Given each function, when its detail is read, then it explains the calculation in 2–6 sentences.
    for (name, body) in sections() {
        let detail = field(body, "More detail");
        let sentences = detail.matches(". ").count() + usize::from(detail.ends_with('.'));
        assert!(
            (2..=6).contains(&sentences),
            "{name}: {sentences} sentences"
        );
        let opening = body.split_once("**In plain words:**").unwrap().1;
        assert_eq!(
            opening.split("\n\n").nth(1).unwrap(),
            format!("**More detail:** {detail}")
        );
        assert!(
            detail.contains("https://en.wikipedia.org/wiki/") || detail.contains("<abbr title=\""),
            "{name}: unexplained method"
        );
    }
}

#[test]
fn related_calls_and_alternatives() {
    // Given each function, when its relationships are read, then they link to a different valid function.
    let entries = sections();
    for (name, body) in &entries {
        let detail = field(body, "More detail");
        let fits = field(body, "How it fits");
        let sentences = fits.matches(". ").count() + usize::from(fits.ends_with('.'));
        assert!(
            (1..=3).contains(&sentences),
            "{name}: {sentences} sentences"
        );
        assert!(
            body.contains(&format!(
                "**More detail:** {detail}\n\n**How it fits:** {fits}\n\n**Inputs:**"
            )),
            "{name}: order"
        );
        let links: Vec<_> = fits
            .split("](#")
            .skip(1)
            .map(|part| part.split(')').next().unwrap())
            .collect();
        assert!(!links.is_empty(), "{name}: no relationship");
        for target in links {
            assert!(
                target != *name && entries.iter().any(|(other, _)| *other == target),
                "{name}: {target}"
            );
        }
    }
}

#[test]
fn complete_terminology_coverage() {
    // Given the added mathematical terms, when first introduced, then the glossary explains them with hover text.
    let glossary = PAGE
        .split_once("## Words to know\n")
        .unwrap()
        .1
        .split("\n## ")
        .next()
        .unwrap();
    for term in [
        "Interpolation",
        "Dot product",
        "Fresnel",
        "Beer",
        "Schlick",
        "Logistic",
        "Overflow",
        "Underflow",
    ] {
        let entry = glossary
            .lines()
            .find(|line| line.contains(term))
            .unwrap_or_else(|| panic!("missing {term}"));
        assert!(entry.contains("<abbr title=\""), "{entry}");
        assert!(entry.contains("wikipedia.org/wiki/"), "{entry}");
    }
    for (name, body) in sections() {
        for label in ["More detail", "How it fits"] {
            let paragraph = field(body, label);
            for title in paragraph.split("<abbr title=\"").skip(1) {
                assert!(
                    title.split('"').next().unwrap().ends_with('.'),
                    "{name}: incomplete definition"
                );
            }
        }
    }
}

#[test]
fn function_reading_links() {
    // Given added reading links, when parsed, then they target English articles and stay outside citation lists.
    for (_, body) in sections() {
        let detail = field(body, "More detail");
        for url in detail.split("https://").skip(1) {
            assert!(url.starts_with("en.wikipedia.org/wiki/"));
        }
    }
    assert!(!joined("PROVENANCE.md").contains("wikipedia.org"));
}

#[test]
#[ignore = "requires network; run explicitly to verify Wikipedia reading links"]
fn function_reading_links_http() {
    if !tool_present("python3", "--version") {
        return;
    }
    // Given the reading links, when fetched, then each reaches an English article with HTTP 200.
    let check = r"
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import re
from urllib.parse import urlsplit
from urllib.request import Request, urlopen
page = (Path.cwd() / 'docs/pages/functions.md').read_text()
page += '\n'.join(path.read_text() for path in (Path.cwd() / 'src').rglob('*.rs'))
urls = sorted(set(re.findall(r'\]\((https://en\.wikipedia\.org/wiki/(?:[^()\s]|\([^()]*\))+)\)', page)))
assert urls

def verify(url):
    try:
        request = Request(url, headers={'User-Agent': 'ricemath-solar-doc-link-check/1.0'}, method='HEAD')
        with urlopen(request, timeout=4) as response:
            final = urlsplit(response.url)
            assert response.status == 200, response.status
            assert final.hostname == 'en.wikipedia.org', response.url
            assert final.path.startswith('/wiki/'), response.url
            assert ':' not in final.path.removeprefix('/wiki/'), response.url
        return None
    except Exception as error:
        return f'{url}: {error}'
with ThreadPoolExecutor(max_workers=16) as pool:
    faults = [fault for fault in pool.map(verify, urls) if fault]
assert not faults, '\n'.join(faults)
print(f'HTTP 200 after redirects: {len(urls)} English Wikipedia articles')
";
    let output = std::process::Command::new("python3")
        .args(["-I", "-c", check])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    print!("{}", String::from_utf8_lossy(&output.stdout));
}

#[test]
fn documented_limits_and_relationships() {
    // Given documented edge cases, when the models run, then their limits and relationships match the explanations.
    use ricemath_solar::{Error, Float};

    let site = ricemath_solar::Site {
        latitude: 35.0,
        longitude: -105.0,
        elevation: 1600.0,
        pressure: 830.0,
        temperature: 15.0,
        atmospheric_refraction: 0.5667,
    };
    let solar = ricemath_solar::solar_position(2_451_545.0, 64.0, &site).unwrap();
    let geocentric = ricemath_solar::spa_geocentric(2_451_545.0, 64.0).unwrap();
    assert_eq!(
        solar,
        ricemath_solar::spa_topocentric(&geocentric, &site).unwrap()
    );

    let low_sun = ricemath_solar::erbs(100.0_f64, 87.0, 1361.0).unwrap();
    assert_eq!(low_sun.dni, 0.0);
    assert_eq!(low_sun.dhi, low_sun.ghi);
    assert!(matches!(
        ricemath_solar::decomposition::closure_dni(100.0_f64, 50.0, 90.0),
        Err(Error::NoValue { .. })
    ));

    let table = ricemath_solar::iam::table_iam(100.0_f64, &[0.0, 90.0], &[1.0, 0.2]).unwrap();
    assert_eq!(table, 0.2);
    assert_eq!(ricemath_solar::iam::schlick_iam(100.0_f64).unwrap(), 0.0);

    let air = 25.0;
    let temperature = ricemath_solar::cell_temperature::generic_linear_temperature(
        800.0_f64, air, 0.0, 25.0, 0.0, 0.9, 0.5,
    )
    .unwrap();
    assert!(temperature < air);
    let mut output = [Ok(123.0_f64)];
    assert!(
        ricemath_solar::batch::faiman_temperature_batch(
            &[800.0],
            &[],
            &[0.0],
            (25.0, 6.84),
            &mut output,
        )
        .is_err()
    );
    assert_eq!(output, [Ok(123.0)]);

    assert_eq!(Float::min(0.0_f64, -0.0).to_bits(), (-0.0_f64).to_bits());
    assert!(Float::max(1.0_f64, f64::NAN).is_nan());
}
