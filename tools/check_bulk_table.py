"""Gate check of the bulk table (standard library only): python3 -I tools/check_bulk_table.py.

1. Each public function that fits the table (all inputs are `T`, the result is `Result<T, Error>`)
   is in the table of src/bulk.rs; the check names each one that is not.
2. Each function of the table has a citation with a locator in its spec, or a line in
   docs/missing-citations.txt; the check names each one that has neither.
Option --self-test runs both checks on small texts. Option --list-gaps prints the present gaps.
"""

import asyncio
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
FIT = re.compile(
    r"^pub fn (\w+)<T: Float>\(([^)]*)\)\s*->\s*Result<T, Error>", re.MULTILINE | re.DOTALL
)
ROW = re.compile(r"^\s*row!\(\s*\d+,\s*\w+,\s*(\w+),", re.MULTILINE)


def fitting(sources: dict[str, str]) -> set[str]:
    """Names of the public functions that fit the table, from {file name: text}."""
    found = set()
    for name, text in sources.items():
        if name.endswith(("batch.rs", "lib.rs", "bulk.rs")):
            continue
        for m in FIT.finditer(text):
            args = [a.strip() for a in m.group(2).split(",") if a.strip()]
            if all(re.fullmatch(r"\w+: T", a) for a in args):
                found.add(m.group(1))
    return found


def table_names(bulk: str) -> set[str]:
    """Names of the functions in the table of src/bulk.rs."""
    return set(ROW.findall(bulk))


def not_in_table(sources: dict[str, str], bulk: str) -> list[str]:
    """Names of the fitting functions that are not in the table."""
    return sorted(fitting(sources) - table_names(bulk))


def cited(specs: dict[str, str]) -> set[str]:
    """Names of the functions of the specs that have a citation with a locator."""
    names = set()
    for text in specs.values():
        locs = re.findall(r"^\s+locator:\s*\"?([^\"\n]*)\"?", text, re.MULTILINE)
        if not any(loc.strip() and loc.strip() != "missing" for loc in locs):
            continue
        m = re.search(r"^functions:\s*\[(.*)\]", text, re.MULTILINE)
        if m:
            names |= {f.strip() for f in m.group(1).split(",") if f.strip()}
    return names


def registered(text: str) -> set[str]:
    """Names with an entry in docs/bibliography/functions.toml (the text of the file)."""
    return set(re.findall(r'^\["([^"]+)"\]', text, re.MULTILINE))


def no_citation(
    specs: dict[str, str], bulk: str, listed: str, listed_register: str = ""
) -> list[str]:
    """Names of the table functions with no citation and no line in the missing list."""
    allowed = {ln.split("#")[0].split("\t")[0].strip() for ln in listed.splitlines()}
    allowed |= registered(listed_register)
    return sorted(table_names(bulk) - cited(specs) - allowed)


def joined(name: str) -> str:
    """Text of a joined file: the file, or the text that tools/parts.py makes (a fresh clone)."""
    path = ROOT / name
    if path.is_file():
        return path.read_text(encoding="utf-8")
    code, out = asyncio.run(show(name))
    return out if code == 0 else ""


async def show(name: str) -> tuple[int, str]:
    """Run tools/parts.py --show NAME; return its exit code and its text."""
    task = await asyncio.create_subprocess_exec(
        sys.executable, "-I", "tools/parts.py", "--show", name,
        cwd=ROOT, stdout=asyncio.subprocess.PIPE, stderr=asyncio.subprocess.PIPE,
    )  # fmt: skip
    out, _ = await task.communicate()
    return task.returncode or 0, out.decode()


def load() -> tuple[dict[str, str], str, dict[str, str], str]:
    """Read the files of the repository."""
    srcs = {str(p): p.read_text(encoding="utf-8") for p in (ROOT / "src").glob("*.rs")}
    bulk = (ROOT / "src" / "bulk.rs").read_text(encoding="utf-8")
    specs = {str(p): p.read_text(encoding="utf-8") for p in (ROOT / "spec").glob("*.yaml")}
    return srcs, bulk, specs, joined("docs/missing-citations.txt")


def register_text() -> str:
    """Text of docs/bibliography/functions.toml, or an empty text."""
    return joined("docs/bibliography/functions.toml")


def self_test() -> None:
    """Run both checks on small texts."""
    plain = "pub fn alpha<T: Float>(a: T, b: T) -> Result<T, Error> {\n"
    other = "pub fn beta<T: Float>(a: T, n: usize) -> Result<T, Error> {\n"
    bulk = '    row!(\n 1,\n m,\n alpha, ["a", "b"], [0, 1]),\n'
    assert not_in_table({"src/m.rs": plain + other}, "") == ["alpha"]
    assert not not_in_table({"src/m.rs": plain + other}, bulk)
    spec = 'functions: [alpha]\ncitations:\n  - source: s\n    locator: "eq. 1"\n    read: direct\n'
    gap = spec.replace("eq. 1", "missing")
    assert not no_citation({"s": spec}, bulk, "")
    assert no_citation({"s": gap}, bulk, "") == ["alpha"]
    assert not no_citation({"s": gap}, bulk, "alpha  # no source read\n")
    print("check_bulk_table: self-test ok")


def main() -> None:
    """Run the checks on the repository."""
    if "--self-test" in sys.argv:
        self_test()
        return
    srcs, bulk, specs, listed = load()
    if "--list-gaps" in sys.argv:
        print("\n".join(no_citation(specs, bulk, "")))
        return
    errors = [
        f"function {n} fits the bulk table and is not in src/bulk.rs"
        for n in not_in_table(srcs, bulk)
    ]
    errors += [
        f"function {n} has no citation in its spec and is not in docs/missing-citations.txt"
        for n in no_citation(specs, bulk, listed, register_text())
    ]
    for e in errors:
        print(f"check_bulk_table: {e}", file=sys.stderr)
    if errors:
        sys.exit(1)
    print(f"check_bulk_table: {len(table_names(bulk))} table functions, all checked")


if __name__ == "__main__":
    main()
