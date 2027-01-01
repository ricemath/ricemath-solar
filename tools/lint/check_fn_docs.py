"""Check that every public function has the rustdoc sections Usage, Examples and See also.

A function that returns Result also needs an Errors section. Standard library only.
Usage: python3 -I tools/lint/check_fn_docs.py [--self-test]
Prints file:line and the missing sections; exit 1 when any is missing.
"""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
PUB_FN = re.compile(r"^\s*pub\s+(?:const\s+)?(?:unsafe\s+)?fn\s+(\w+)")
HEADING = re.compile(r"^\s*///\s*#\s+(.+?)\s*$")


def check_text(text: str) -> list:
    """Return a list of (line number, name, missing sections) for one source text."""
    lines = text.splitlines()
    out = []
    for i, line in enumerate(lines):
        m = PUB_FN.match(line)
        if not m:
            continue
        j = i - 1
        doc = []
        while j >= 0 and lines[j].lstrip().startswith(("///", "#[")):
            if lines[j].lstrip().startswith("///"):
                doc.append(lines[j])
            j -= 1
        heads = {h.group(1) for h in map(HEADING.match, doc) if h}
        sig = []
        for k in range(i, min(i + 30, len(lines))):
            sig.append(lines[k])
            if "{" in lines[k] or lines[k].rstrip().endswith(";"):
                break
        sig_text = " ".join(sig).split("{")[0]
        need = ["Usage", "Examples", "See also"]
        if re.search(r"->\s*Result\b", sig_text):
            need.insert(1, "Errors")
        missing = [n for n in need if n not in heads]
        if missing:
            out.append((i + 1, m.group(1), missing))
    return out


def self_test() -> int:
    """Check the checker on one bad and one good text."""
    bad = "/// text\npub fn f() -> Result<(), E> {\n}\n"
    good = "".join(f"/// # {h}\n" for h in ("Usage", "Errors", "Examples", "See also"))
    good += "pub fn f() -> Result<(), E> {\n}\n"
    want = [(2, "f", ["Usage", "Errors", "Examples", "See also"])]
    ok = check_text(bad) == want and not check_text(good)
    print("self-test " + ("ok" if ok else "FAILED"))
    return 0 if ok else 1


def main() -> int:
    """Check every source file under src."""
    if "--self-test" in sys.argv:
        return self_test()
    failed = False
    for path in sorted((ROOT / "src").rglob("*.rs")):
        # Generated number forms inherit the documentation of the plain functions.
        if "generated" in path.relative_to(ROOT / "src").parts:
            continue
        for line, name, missing in check_text(path.read_text(encoding="utf-8")):
            print(f"{path.relative_to(ROOT)}:{line}: pub fn {name} lacks # " + ", # ".join(missing))
            failed = True
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
