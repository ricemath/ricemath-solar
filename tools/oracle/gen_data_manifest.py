"""Write tests/data/MANIFEST (standard library only): python3 -I tools/oracle/gen_data_manifest.py.

Run it after a run of any tools/oracle/gen_<name>.py generator that writes a tests/data file.
The MANIFEST has the format of tests/fixtures/MANIFEST: one line per file with the sha256, the
number of data rows (lines that do not start with '#'; 0 for a generator source) and the path.
It lists every file in tests/data/ and the source of each generator that a tests/data file names
on its first line. tools/check_fixtures.py requires this MANIFEST, so a hand edit of a tests/data
file (one digit is enough) or a generator change without a new run is found.

python3 -I tools/oracle/gen_data_manifest.py --check writes nothing and exits 1 when the
MANIFEST on disk differs from the one this script would write.
"""

import hashlib
import pathlib
import re
import sys

GEN = re.compile(r"\b(gen_[a-z0-9_]+\.py)\b")
TOP = ("# sha256 of each tests/data file and of the generator source that each file names; "
       "rows = data rows (0 for a source file). Written by tools/oracle/gen_data_manifest.py; "
       "checked by tools/check_fixtures.py.")


def entry(root: pathlib.Path, path: pathlib.Path, rows: int) -> str:
    """Return the MANIFEST line of one file."""
    digest = hashlib.sha256(path.read_bytes()).hexdigest()
    return f"{digest}  {rows}  {path.relative_to(root).as_posix()}"


def manifest(root: pathlib.Path) -> str:
    """Return the text of tests/data/MANIFEST for the files under root."""
    data_dir = root / "tests" / "data"
    files = sorted(p for p in data_dir.iterdir() if p.is_file() and p.name != "MANIFEST")
    lines = [TOP]
    sources: set[str] = set()
    for path in files:
        text = path.read_text(encoding="utf-8").splitlines()
        rows = sum(1 for t in text if not t.startswith("#"))
        lines.append(entry(root, path, rows))
        match = GEN.search(text[0]) if text and text[0].startswith("#") else None
        if match:
            sources.add(match.group(1))
    for name in sorted(sources):
        source = root / "tools" / "oracle" / name
        if source.is_file():
            lines.append(entry(root, source, 0))
    return "\n".join(lines) + "\n"


def main() -> None:
    """Write tests/data/MANIFEST, or with --check compare it with the file on disk."""
    root = pathlib.Path(__file__).resolve().parent.parent.parent
    target = root / "tests" / "data" / "MANIFEST"
    text = manifest(root)
    if sys.argv[1:] == ["--check"]:
        if not target.is_file() or target.read_text(encoding="utf-8") != text:
            print("gen_data_manifest: tests/data/MANIFEST is not current", file=sys.stderr)
            sys.exit(1)
        print("gen_data_manifest: tests/data/MANIFEST is current")
        return
    target.write_text(text, encoding="utf-8")
    print(f"gen_data_manifest: wrote {target.relative_to(root).as_posix()}, "
          f"{len(text.splitlines()) - 1} entries")


if __name__ == "__main__":
    main()
