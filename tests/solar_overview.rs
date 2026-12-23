//! Regression checks for the approachable overview and its worked example.

const PAGE: &str = include_str!("../docs/pages/functions.md");

fn section(heading: &str) -> &str {
    PAGE.split_once(&format!("## {heading}\n"))
        .unwrap_or_else(|| panic!("missing section: {heading}"))
        .1
        .split("\n## ")
        .next()
        .unwrap()
}

#[test]
fn opening_and_tasks() {
    let opening = section("In plain words");
    assert!((1..=2).contains(&opening.matches('.').count()));
    let tasks = section("What you can do with it");
    assert!((3..=8).contains(&tasks.lines().filter(|line| line.starts_with("- ")).count()));
    for line in tasks.lines().filter(|line| line.starts_with("- ")) {
        let anchor = line.split_once("](#").unwrap().1.split(')').next().unwrap();
        assert!(PAGE.contains(&format!("### {anchor}\n")));
    }
}

#[test]
fn audience_and_topics() {
    let audience = section("Who uses it");
    assert!(
        (2..=5).contains(
            &audience
                .lines()
                .filter(|line| line.starts_with("- "))
                .count()
        )
    );
    let topics = section("Main topics");
    for line in topics.lines().filter(|line| line.starts_with("- ")) {
        assert!(line.contains("https://en.wikipedia.org/wiki/"));
    }
    assert!(topics.contains("Sun direction"));
    assert!(topics.contains("Temperature"));
}

#[test]
fn worked_example() {
    // Given a vertical plane and the documented inputs, when the two component
    // models run, then their sum agrees with the page's rounded result.
    let sky = ricemath_solar::isotropic_sky_diffuse(90.0_f64, 120.0).unwrap();
    let ground = ricemath_solar::ground_diffuse(90.0_f64, 800.0, 0.25).unwrap();
    assert!((sky - 60.0).abs() < 1e-12);
    assert!((ground - 100.0).abs() < 1e-12);
    assert!((sky + ground - 160.0).abs() < 1e-12);
    let example = section("A short worked example");
    assert!(example.contains("160 W/m²"));
    assert!(example.contains("direct beam"));
}

#[test]
fn explained_terms() {
    let words = section("Words to know");
    assert!(words.lines().filter(|line| line.starts_with("- ")).count() >= 55);
    for line in words.lines().filter(|line| line.starts_with("- ")) {
        assert!(line.contains("https://en.wikipedia.org/wiki/") || line.contains("<abbr title="));
    }
    let preceding = PAGE.split_once("## Words to know").unwrap().0;
    for term in ["irradiance", "tilt", "albedo", "model", "DHI", "GHI"] {
        assert!(preceding.contains(&format!(">{term}</abbr>")), "{term}");
    }
}

#[test]
fn call_map() {
    let words_end = PAGE.split_once("## Words to know\n").unwrap().1;
    assert_eq!(
        words_end.split("\n## ").nth(1).unwrap().lines().next(),
        Some("How the parts fit together")
    );
    let map = section("How the parts fit together");
    for name in [
        "julian_day",
        "solar_position",
        "spa_geocentric",
        "spa_topocentric",
        "haurwitz_ghi",
        "ineichen_perez",
        "erbs",
        "beam_component",
        "ground_diffuse",
        "sandia_cell_temperature",
        "faiman_temperature",
    ] {
        assert!(map.contains(name), "{name}");
    }
    assert!(map.lines().filter(|line| line.starts_with("- ")).count() >= 8);
}

#[test]
fn safe_accessible_drawings() {
    let drawings = [
        (
            "solar-call-map.svg",
            include_str!("../docs/images/solar-call-map.svg"),
        ),
        (
            "solar-light-paths.svg",
            include_str!("../docs/images/solar-light-paths.svg"),
        ),
    ];
    for (name, svg) in drawings {
        assert!(svg.len() <= 40 * 1024);
        assert!(svg.contains("<title id=\"title\">"));
        assert!(svg.contains("<desc id=\"desc\">"));
        assert!(svg.contains("aria-labelledby=\"title desc\""));
        assert!(svg.contains("fill=\"#fff\""));
        assert!(svg.contains("not to scale"));
        assert!(PAGE.contains(&format!("(../images/{name})")));
        for forbidden in [
            "<script",
            "href=",
            "<image",
            "<foreignObject",
            "<style",
            "<font",
            "onload=",
            "onclick=",
        ] {
            assert!(!svg.contains(forbidden), "{name}: {forbidden}");
        }
        for size in svg.split("font-size=\"").skip(1) {
            let size: u32 = size.split('"').next().unwrap().parse().unwrap();
            assert!(size >= 12);
        }
    }
}
