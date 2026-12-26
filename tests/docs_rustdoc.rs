//! Acceptance checks for the public Rust documentation and its reading links.

mod tool_present;
use tool_present::tool_present;

fn check_python(check: &str) {
    if !tool_present("python3", "--version") {
        return;
    }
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

const PUBLIC_DOCS: &str = r"
from pathlib import Path
import re
root = Path.cwd()
lib = (root / 'src/lib.rs').read_text()
modules = re.findall(r'^pub mod (\w+);', lib, re.M)
paths = [root / f'src/{name}.rs' for name in modules]
paths += [root / 'src/batch/kernel.rs', root / 'src/simd/mod.rs', root / 'src/float.rs']
docs = {}
for path in paths:
    text = path.read_text()
    if path.name == 'float.rs':
        text = text.split('\n/// `f64` to `f32`')[0]
        declarations = r'^    fn (\w+)\('
    else:
        declarations = r'^pub fn (\w+)'
    for match in re.finditer(declarations, text, re.M):
        lines = text[:match.start()].splitlines()
        block = []
        for line in reversed(lines):
            if line.lstrip().startswith('#['):
                continue
            if not line.lstrip().startswith('///'):
                break
            block.append(line.lstrip()[3:].lstrip())
        docs[match[1]] = '\n'.join(reversed(block))
assert len(docs) == 100, f'public API coverage changed: {len(docs)}'
";

#[test]
fn public_function_introductions() {
    // Given every public callable, when its opening is read, then it explains a calculation and a use.
    check_python(&format!(
        "{PUBLIC_DOCS}\n{}",
        r"
for name, doc in docs.items():
    opening = doc.split('\n\n')[0]
    assert len(opening.split()) >= 12, f'{name}: unexplained opening'
    assert re.search(r'\b(Use|Pass|Add|Calculate|You can)\b', opening), f'{name}: no use case'
    assert not opening.startswith('#'), f'{name}: missing introduction'
"
    ));
}

#[test]
fn rustdoc_relationships_and_reading_links() {
    // Given every public callable, when its related reading is inspected, then links explain its place in the library.
    check_python(&format!(
        "{PUBLIC_DOCS}\n{}",
        r"
for name, doc in docs.items():
    section = re.search(r'^# (?:How it fits|See also)\n(.*?)(?=^# |\Z)', doc, re.M | re.S)
    assert section, f'{name}: missing relationships'
    assert re.search(r'\[`[^`]+`\]', section[1]), f'{name}: no related Rust item'
    assert 'https://en.wikipedia.org/wiki/' in section[1], f'{name}: no method reading link'
    assert 'optional reading' in section[1].lower(), f'{name}: reading purpose unclear'
    citations = re.search(r'^# (?:Citations|References)\n(.*?)(?=^# |\Z)', doc, re.M | re.S)
    assert not citations or 'wikipedia.org' not in citations[1], f'{name}: reading in citations'
"
    ));
}
