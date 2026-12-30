//! Checks for reading links, hover definitions and safe overview illustrations.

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

/// Given the reading links, when checked offline against the supplied title
/// verification, then unavailable titles and intermediate redirects are absent.
#[test]
fn overview_reading_links() {
    for obsolete in [
        "/wiki/Insolation)",
        "/wiki/Atmospheric_turbidity)",
        "/wiki/Nominal_operating_cell_temperature)",
        "/wiki/Delta_T_(timekeeping))",
        "/wiki/Celestial_coordinate_system)",
    ] {
        assert!(
            !PAGE.contains(obsolete),
            "unresolved reading link: {obsolete}"
        );
    }
    for final_title in [
        "Solar_irradiance",
        "%CE%94T_(timekeeping)",
        "Astronomical_coordinate_systems",
    ] {
        assert!(PAGE.contains(&format!("https://en.wikipedia.org/wiki/{final_title}")));
    }
    assert!(PAGE.contains("optional reading aids, not scientific citations"));
    let citations = joined("PROVENANCE.md");
    assert!(!citations.contains("wikipedia.org"));
}

/// Given glossary entries, when their first labels are inspected, then each
/// supplies a plain hover definition, including entries without an article.
#[test]
fn glossary_hover_definitions() {
    let words = PAGE.split_once("## Words to know\n").unwrap().1;
    let words = words.split("\n## ").next().unwrap();
    for entry in words.lines().filter(|line| line.starts_with("- ")) {
        assert!(
            entry.contains("<abbr title=\""),
            "missing definition: {entry}"
        );
        let title = entry.split_once("<abbr title=\"").unwrap().1;
        let title = title.split_once('"').unwrap().0;
        assert!(title.ends_with('.'), "definition needs a sentence: {entry}");
    }
    for term in [
        "Linke turbidity",
        "Nominal operating cell temperature (NOCT)",
    ] {
        let entry = words.lines().find(|line| line.contains(term)).unwrap();
        assert!(!entry.contains("wikipedia.org"));
    }
}

/// Given drawings, when parsed as XML, then their markup is self-contained and
/// accessible and all text has an explicit inherited size of at least 12 px.
#[test]
fn drawings_are_safe_xml() {
    if !tool_present("python3", "--version") {
        return;
    }
    let check = r"
from pathlib import Path
import re
import xml.etree.ElementTree as ET
root = Path.cwd()
page = (root / 'docs/pages/functions.md').read_text()
refs = re.findall(r'!\[([^\]]+)\]\(\.\./images/([^\)]+\.svg)\)', page)
assert 1 <= len(refs) <= 4
allowed = {'svg', 'title', 'desc', 'rect', 'g', 'path', 'text', 'tspan', 'line', 'circle', 'polygon', 'polyline', 'ellipse'}
for alt, name in refs:
    assert len(alt.split()) >= 8
    path = root / 'docs/images' / name
    raw = path.read_bytes()
    assert len(raw) <= 40 * 1024
    assert b'<!DOCTYPE' not in raw and b'<!ENTITY' not in raw
    svg = ET.fromstring(raw)
    assert svg.tag == '{http://www.w3.org/2000/svg}svg'
    ids = {node.get('id'): node for node in svg.iter() if node.get('id')}
    for label in svg.attrib['aria-labelledby'].split():
        assert ids[label].text.strip()
    assert any(node.tag.endswith('title') for node in svg)
    assert any(node.tag.endswith('desc') for node in svg)
    assert 'illustration, not to scale' in ''.join(svg.itertext()).lower()
    assert any(node.tag.endswith('rect') and node.get('fill') == '#fff'
               and node.get('width') == svg.get('width')
               and node.get('height') == svg.get('height') for node in svg)
    def luminance(color):
        color = color.lstrip('#')
        if len(color) == 3:
            color = ''.join(channel * 2 for channel in color)
        rgb = [int(color[i:i+2], 16) / 255 for i in (0, 2, 4)]
        rgb = [c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4 for c in rgb]
        return sum(c * weight for c, weight in zip(rgb, (0.2126, 0.7152, 0.0722)))
    backgrounds = [luminance(node.get('fill')) for node in svg.iter()
                   if node.get('fill', '').startswith('#')
                   and luminance(node.get('fill')) > 0.5]
    def inspect(node, size=0, fill='#000'):
        assert node.tag.rsplit('}', 1)[-1] in allowed
        for key, value in node.attrib.items():
            key = key.rsplit('}', 1)[-1].lower()
            assert not key.startswith('on') and key not in {'href', 'style'}
            assert 'url(' not in value.lower() and '@font' not in value.lower()
        size = float(node.get('font-size', size))
        fill = node.get('fill', fill)
        if node.tag.rsplit('}', 1)[-1] in {'text', 'tspan'}:
            assert size >= 12
            foreground = luminance(fill)
            assert all((bg + 0.05) / (foreground + 0.05) >= 4.5 for bg in backgrounds)
        for child in node:
            inspect(child, size, fill)
    inspect(svg)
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
}
