"""Gate check of spec/*.yaml (standard library only): python3 -I tools/check_specs.py.

Each spec names a function module declared in src/lib.rs, has the keys below, a `read:` value
for each citation, the routes O, X and P with a test file, and a fixture `<file> <key>` whose
key has rows in that file; each function of the spec has rows in that file. Each `pub fn` of a
function module is in the `functions` list of exactly one spec of that module, and each
function of the fixture files is in a spec. A spec has status `implemented` exactly when all
its functions exist (a part is an error), and then its test file exists.
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
MODULES = ["time", "geometry", "spa_geocentric", "spa_topocentric", "position", "clearsky",
           "decomposition", "delta_t", "transposition", "iam", "cell_temperature",
           "single_diode", "bulk", "whole_task"]
KEYS = ["name", "module", "status", "row", "functions", "signatures", "summary", "fixture",
        "formula", "range_note", "citations", "validation", "types"]
READ = {"direct", "via", "none"}
FIXTURES = ["values.tsv", "values_f32.tsv"]


def keys_of(fixture_file: str) -> set[str] | None:
    """Return the function names of a fixture file, or None when it is missing."""
    path = ROOT / "tests" / "fixtures" / fixture_file
    if not path.is_file():
        return None
    return {line.split("\t", 1)[0] for line in path.read_text(encoding="utf-8").splitlines()
            if not line.startswith("#")} - {"function"}


def public_functions(lib: str) -> tuple[dict[str, str], list[str]]:
    """Each pub fn of the function modules, by name, and the faults."""
    fns, errors = {}, []
    for mod in MODULES:
        path = ROOT / "src" / f"{mod}.rs"
        if not path.is_file() or f"pub mod {mod};" not in lib:
            errors.append(f"module {mod}: src/{mod}.rs missing or not declared in src/lib.rs")
            continue
        for name in re.findall(r"^pub fn (\w+)", path.read_text(encoding="utf-8"), re.MULTILINE):
            fns[name] = mod
    return fns, errors


def fixture_faults(where: str, fixture: str, listed: list[str]) -> list[str]:
    """Return the faults of the fixture key of a spec."""
    if fixture.strip() == "none":
        return []
    parts = fixture.split()
    if len(parts) != 2:
        return [f"{where}: fixture must be '<file> <key>'"]
    ks = keys_of(parts[0])
    if ks is None:
        return [f"{where}: fixture file {parts[0]} missing"]
    if parts[1] not in ks:
        return [f"{where}: fixture key {parts[1]} has no rows in {parts[0]}"]
    return [f"{where}: {f} has no rows in {parts[0]}" for f in listed if f not in ks]


def text_faults(where: str, text: str) -> list[str]:
    """Return the faults of the citations and the routes of a spec."""
    errors = []
    reads = re.findall(r"^\s+read:\s*(\S+)", text, re.MULTILINE)
    if not reads or any(r not in READ for r in reads):
        errors.append(f"{where}: each citation needs read: direct, via or none")
    vias = re.findall(r"^\s+via:", text, re.MULTILINE)
    if len(re.findall(r"^\s+read:\s*via\b", text, re.MULTILINE)) != len(vias):
        errors.append(f"{where}: each citation with read: via needs a via: line")
    routes = re.findall(r"^\s+- route:\s*(\S+)", text, re.MULTILINE)
    tests = re.findall(r"^\s+test:\s*(\S+)", text, re.MULTILINE)
    if sorted(routes) != ["O", "P", "X"] or len(tests) != 3:
        errors.append(f"{where}: needs the routes O, X and P, each with a test")
    return errors


def spec_faults(spec: pathlib.Path, fns: dict[str, str], owner: dict[str, str]) -> list[str]:
    """Return the faults of one spec; adds its functions to owner."""
    text = spec.read_text(encoding="utf-8")
    top = dict(re.findall(r"^(\w+):\s*(.*)$", text, re.MULTILINE))
    where = str(spec.relative_to(ROOT))
    missing = [k for k in KEYS if k not in top]
    if missing:
        return [f"{where}: missing keys {missing}"]
    name, mod, status = top["name"], top["module"], top["status"]
    errors = []
    if spec.stem != name:
        errors.append(f"{where}: file name differs from name {name}")
    if mod not in MODULES:
        errors.append(f"{where}: module {mod} is not a function module")
    listed = [f.strip() for f in top["functions"].strip("[]").split(",") if f.strip()]
    if not listed:
        errors.append(f"{where}: functions list is empty")
    for f in listed:
        if f in owner:
            errors.append(f"{where}: {f} is also in {owner[f]}")
        owner[f] = where
        if not re.search(rf"pub fn {f}[<(]", text):
            errors.append(f"{where}: signatures do not name pub fn {f}")
    errors += fixture_faults(where, top["fixture"], listed)
    errors += text_faults(where, text)
    exist = [fns.get(f) == mod for f in listed]
    return errors + status_faults(where, status, exist, text)


def status_faults(where: str, status: str, exist: list[bool], text: str) -> list[str]:
    """Return the faults of the status of a spec (exist: which listed functions exist)."""
    if status not in ("planned", "implemented"):
        return [f"{where}: status must be planned or implemented"]
    if any(exist) and not all(exist):
        return [f"{where}: only some of its functions exist"]
    if all(exist) != (status == "implemented"):
        return [f"{where}: status {status}, but the functions exist: {all(exist)}"]
    if status == "implemented":
        tests = set(re.findall(r"^\s+test:\s*(\S+)", text, re.MULTILINE))
        return [f"{where}: test file {t} missing" for t in tests if not (ROOT / t).is_file()]
    return []


def main() -> None:
    """Check every spec and print one line per fault."""
    lib = (ROOT / "src" / "lib.rs").read_text(encoding="utf-8")
    fns, errors = public_functions(lib)
    owner: dict[str, str] = {}
    specs = sorted((ROOT / "spec").glob("*.yaml"))
    for spec in specs:
        errors += spec_faults(spec, fns, owner)
    errors += [f"src/{mod}.rs: pub fn {n} is in no spec" for n, mod in fns.items()
               if n not in owner]
    in_fixtures = set().union(*(keys_of(f) or set() for f in FIXTURES))
    errors += [f"tests/fixtures: function {n} is in no spec" for n in sorted(in_fixtures)
               if n not in owner]
    for e in errors:
        print(f"check_specs: {e}", file=sys.stderr)
    if errors:
        sys.exit(1)
    print(f"check_specs: {len(specs)} specs, {len(owner)} functions, {len(fns)} implemented, "
          "all consistent")


if __name__ == "__main__":
    main()
