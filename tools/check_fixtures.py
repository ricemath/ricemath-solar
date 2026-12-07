"""Gate check of the fixtures (standard library only): python3 -I tools/check_fixtures.py.

tests/fixtures/MANIFEST lists the sha256 of each fixture file, of the generator sources
(tools/oracle/formulas.py, tools/oracle/spa_terms.py, tools/oracle/gen_fixtures.py) and of the
generated Rust file src/generated/spa_terms.rs, and the number of data rows of each fixture
file. A hand edit of a fixture or of the generated file, or a change of a generator source
without a new run of the generator, changes a sha256 and fails this check. Every file in
tests/fixtures/ must be listed, and each fixture file must start with the generator header line.

The generated families in tests/data/ are checked too:
- each file names on its first line a generator tools/oracle/gen_<name>.py that exists;
- the f64 and f32 files of a family come from the same generator and have the same rows;
- every data row has the column count of the first data row, no blank line, no space at an end
  of a field, and no empty field;
- when a generator writes tests/data/MANIFEST (same format as tests/fixtures/MANIFEST), each
  sha256 and row count is checked and every tests/data file must be listed. Until a generator
  writes it, a value edit that keeps the table shape is not found here (docs/sverif/report.md, F2).

python3 -I tools/check_fixtures.py --self-test copies the checked files to a temporary
directory, makes hand edits there, and fails unless each edit is found.
"""

import hashlib
import pathlib
import re
import shutil
import sys
import tempfile

NEEDED = ["tools/oracle/formulas.py", "tools/oracle/spa_terms.py", "tools/oracle/gen_fixtures.py",
          "src/generated/spa_terms.rs"]
HEADER = "# generator: tools/oracle/gen_fixtures.py "
GEN = re.compile(r"\b(gen_[a-z0-9_]+\.py)\b")


def check_file(root: pathlib.Path, entry: tuple[str, str, str],
               table: tuple[pathlib.Path, str | None]) -> list[str]:
    """Return the faults of one file listed in a MANIFEST: entry is (digest, rows, rel)."""
    digest, rows, rel = entry
    table_dir, header = table
    path = root / rel
    if not path.is_file():
        return [f"{rel}: listed in MANIFEST but missing"]
    errors = []
    data = path.read_bytes()
    if hashlib.sha256(data).hexdigest() != digest:
        errors.append(f"{rel}: sha256 differs from MANIFEST (hand edit, or generator not run)")
    if path.parent == table_dir:
        text = data.decode("utf-8").splitlines()
        if header is not None and (not text or not text[0].startswith(header)):
            errors.append(f"{rel}: first line is not the generator header")
        body = [t for t in text if not t.startswith("#")]
        if len(body) - 1 != int(rows):
            errors.append(f"{rel}: {len(body) - 1} data rows, MANIFEST says {rows}")
    return errors


def read_manifest(root: pathlib.Path, table_dir: pathlib.Path, header: str | None,
                  listed: set[pathlib.Path]) -> list[str]:
    """Check every line of one MANIFEST and add its files to listed."""
    errors = []
    for line in (table_dir / "MANIFEST").read_text(encoding="utf-8").splitlines():
        if line.startswith("#") or not line.strip():
            continue
        parts = line.split(None, 2)
        if len(parts) != 3 or not parts[1].isdigit():
            errors.append(f"{table_dir.relative_to(root)}/MANIFEST: bad line {line!r}")
            continue
        listed.add(root / parts[2])
        errors += check_file(root, (parts[0], parts[1], parts[2]), (table_dir, header))
    return errors


def family(name: str) -> str:
    """Return the family name of a tests/data file (without the .tsv and _f32 suffixes)."""
    stem = name.removesuffix(".tsv")
    return stem.removesuffix("_f32")


def check_rows(rel: pathlib.Path, lines: list[str]) -> tuple[list[str], list[str]]:
    """Return the faults and the key column of the data rows of one tests/data file."""
    errors: list[str] = []
    width = None
    keys = []
    for number, line in enumerate(lines, 1):
        if line.startswith("#"):
            continue
        if not line.strip():
            errors.append(f"{rel}:{number}: blank line")
            continue
        fields = line.split("\t")
        if width is None:
            width = len(fields)
        elif len(fields) != width:
            errors.append(f"{rel}:{number}: {len(fields)} columns, first data row has {width}")
        if any(f == "" or f != f.strip() for f in fields):
            errors.append(f"{rel}:{number}: empty field or space at a field end")
        keys.append(fields[0])
    if width is None:
        errors.append(f"{rel}: no data rows")
    return errors, keys


def check_data_shape(root: pathlib.Path, path: pathlib.Path) -> tuple[list[str], str, list[str]]:
    """Return the faults, the generator name and the key column of one tests/data file."""
    rel = path.relative_to(root)
    try:
        text = path.read_text(encoding="utf-8")
    except UnicodeDecodeError:
        return [f"{rel}: not UTF-8"], "", []
    lines = text.splitlines()
    errors: list[str] = []
    match = GEN.search(lines[0]) if lines and lines[0].startswith("#") else None
    gen = match.group(1) if match else ""
    if not gen:
        errors.append(f"{rel}: first line does not name a generator gen_<name>.py")
    elif not (root / "tools" / "oracle" / gen).is_file():
        errors.append(f"{rel}: generator tools/oracle/{gen} does not exist")
    if not text.endswith("\n"):
        errors.append(f"{rel}: last line has no newline")
    row_errors, keys = check_rows(rel, lines)
    return errors + row_errors, gen, keys


def check_data(root: pathlib.Path) -> tuple[list[str], int, bool]:
    """Check tests/data; return the faults, the number of files and whether a MANIFEST exists."""
    data_dir = root / "tests" / "data"
    if not data_dir.is_dir():
        return [], 0, False
    errors: list[str] = []
    files = sorted(p for p in data_dir.iterdir() if p.is_file() and p.name != "MANIFEST")
    seen: dict[str, tuple[str, list[str], str]] = {}
    for path in files:
        faults, gen, keys = check_data_shape(root, path)
        errors += faults
        fam = family(path.name)
        if fam in seen:
            other_gen, other_keys, other = seen[fam]
            if gen != other_gen:
                errors.append(f"tests/data/{path.name}: generator {gen} differs from "
                              f"{other} ({other_gen})")
            if keys != other_keys:
                errors.append(f"tests/data/{path.name}: data rows differ in number or "
                              f"function from {other}")
        else:
            seen[fam] = (gen, keys, path.name)
    has_manifest = (data_dir / "MANIFEST").is_file()
    if has_manifest:
        listed: set[pathlib.Path] = set()
        errors += read_manifest(root, data_dir, None, listed)
        errors += [f"tests/data/{p.name}: not listed in tests/data/MANIFEST" for p in files
                   if p not in listed]
    return errors, len(files), has_manifest


def check(root: pathlib.Path) -> tuple[list[str], str]:
    """Run every check under root; return the faults and the summary line."""
    fix = root / "tests" / "fixtures"
    listed: set[pathlib.Path] = set()
    errors = read_manifest(root, fix, HEADER, listed)
    errors += [f"{p.relative_to(root)}: not listed in tests/fixtures/MANIFEST"
               for p in sorted(fix.iterdir()) if p.name != "MANIFEST" and p not in listed]
    errors += [f"{rel}: must be listed in tests/fixtures/MANIFEST" for rel in NEEDED
               if root / rel not in listed]
    data_errors, count, has_manifest = check_data(root)
    errors += data_errors
    mode = "sha256 MANIFEST and shape" if has_manifest else "shape only, no generator MANIFEST yet"
    summary = (f"check_fixtures: {len(listed)} files match tests/fixtures/MANIFEST; "
               f"{count} tests/data files pass ({mode})")
    return errors, summary


def edit_first_value(text: str) -> str:
    """Put a digit in front of the second field of the first data row."""
    lines = text.splitlines(keepends=True)
    body = [i for i, t in enumerate(lines) if not t.startswith("#")]
    index = body[1] if len(body) > 1 else body[0]
    lines[index] = lines[index].replace("\t", "\t9", 1)
    return "".join(lines)


def edit_columns(text: str) -> str:
    """Add a column to the last data row."""
    lines = text.splitlines(keepends=True)
    index = [i for i, t in enumerate(lines) if not t.startswith("#")][-1]
    lines[index] = lines[index].rstrip("\n") + "\t1\n"
    return "".join(lines)


def edit_header(text: str) -> str:
    """Replace the generator header line."""
    return "# hand written\n" + text.split("\n", 1)[1]


def drop_last_row(text: str) -> str:
    """Remove the last line."""
    return "".join(text.splitlines(keepends=True)[:-1])


def add_blank_lines(text: str) -> str:
    """Add blank lines after the first three lines."""
    return text.replace("\n", "\n\n", 3)


def add_comment(text: str) -> str:
    """Add a comment line at the end."""
    return text + "#\n"


def edit_cases(root: pathlib.Path) -> list[tuple[str, object]]:
    """Return the (file, edit) pairs of the self-test."""
    cases: list[tuple[str, object]] = [
        ("tests/fixtures/values.tsv", edit_first_value),
        ("tests/fixtures/values_f32.tsv", drop_last_row),
        ("src/generated/spa_terms.rs", add_comment),
        ("tools/oracle/formulas.py", add_comment)]
    data_files = sorted((root / "tests" / "data").glob("*.tsv"))
    if data_files:
        first = data_files[0].relative_to(root).as_posix()
        last = data_files[-1].relative_to(root).as_posix()
        cases += [(first, edit_columns), (first, edit_header), (last, drop_last_row),
                  (first, add_blank_lines)]
    return cases


def run_cases(base: pathlib.Path, cases: list[tuple[str, object]]) -> list[str]:
    """Apply each edit in the copy under base, run the check, undo the edit; return misses."""
    failed = []
    errors, _ = check(base)
    if errors:
        failed.append(f"clean copy reports faults: {errors[:3]}")
    for rel, edit in cases:
        path = base / rel
        original = path.read_bytes()
        path.write_text(edit(original.decode("utf-8")), encoding="utf-8")
        if not check(base)[0]:
            failed.append(f"edit of {rel} by {edit.__name__} not found")
        path.write_bytes(original)
    stray = base / "tests" / "fixtures" / "extra.tsv"
    stray.write_text(HEADER + "\n", encoding="utf-8")
    if not check(base)[0]:
        failed.append("unlisted file in tests/fixtures not found")
    stray.unlink()
    return failed


def self_test(root: pathlib.Path) -> None:
    """Copy the checked files to a temporary directory and require that each hand edit is found."""
    cases = edit_cases(root)
    with tempfile.TemporaryDirectory() as tmp:
        base = pathlib.Path(tmp)
        for sub in ["tests/fixtures", "tests/data", "tools/oracle", "src/generated"]:
            if (root / sub).is_dir():
                shutil.copytree(root / sub, base / sub)
        failed = run_cases(base, cases)
    for f in failed:
        print(f"check_fixtures --self-test: {f}", file=sys.stderr)
    if failed:
        sys.exit(1)
    print(f"check_fixtures --self-test: {len(cases) + 1} edits found, clean copy passes")


def main() -> None:
    """Check the MANIFEST files and print one line per fault."""
    root = pathlib.Path(__file__).resolve().parent.parent
    if sys.argv[1:] == ["--self-test"]:
        self_test(root)
        return
    errors, summary = check(root)
    for e in errors:
        print(f"check_fixtures: {e}", file=sys.stderr)
    if errors:
        sys.exit(1)
    print(summary)


if __name__ == "__main__":
    main()
