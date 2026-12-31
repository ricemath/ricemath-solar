"""Check shared user-page text and public API coverage without dependencies."""
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
BASE = "https://github.com/ricemath/ricemath-solar/blob/main/"
LANGUAGES = "**Languages:** " + " | ".join(
    f"[{name}]({BASE}{target})" for name, target in (
        ("Rust", "README.md"), ("Go", "go/README.md"), ("Python", "python/README.md"),
        ("JavaScript and TypeScript", "wasm/js/README.md"), ("C", "docs/c-api.md"),
        ("R", "r/README.md"),
        ("Perl", "docs/perl.md"),
        ("Java", "java/README.md"),
        ("Ada", "docs/ada.md"),
        ("Kotlin", "kotlin/README.md"),
        ("Fortran", "fortran/README.md"),
        ("COBOL", "cobol/README.md"),
        ("MATLAB and Octave", "docs/matlab.md"),
        ("C# and .NET", "csharp/README.md"),
        ("Excel", "docs/excel.md"),
        ("PHP", "php/README.md"),
        ("Swift", "swift/README.md"),
        ("Visual Basic", "vb/README.md"),
    )
)
FOOTER = (
    "---\n"
    "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, "
    "who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence]("
    + BASE + "LICENSE-MIT) or the [Apache Licence 2.0](" + BASE
    + "LICENSE-APACHE), at your option.\n\n<!-- user-page -->"
)
BANNED = ("factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture",
          "route O", "route X", "not yet published", "names no overlap")
REGISTRY_ABSENCE = re.compile(
    r"\b(?:not\s+(?:yet\s+)?(?:on|in)|no\s+(?:package\s+)?registry\s+has|"
    r"has\s+no\s+(?:package[- ]registry\s+)?release|no\s+release\s+in\s+"
    r"(?:a\s+)?package[- ]registry)\b.{0,100}\b"
    r"(?:NuGet|Maven\s+Central|npm|CPAN|PyPI|crates\.io)\b|"
    r"\b(?:NuGet|Maven\s+Central|npm|CPAN|PyPI|crates\.io)\b.{0,100}\b"
    r"(?:not\s+(?:yet\s+)?(?:on|in)|has\s+no\s+release)\b",
    re.IGNORECASE,
)
# The Go function Position is the port of solar_position.
GO_NAMES = {"position": "solarposition"}
# Functions that only the Rust crate has so far; other language pages list them when ported.
RUST_ONLY = {
    "deltat", "disc", "disckn", "airmasskasten1966", "perezcomponents", "perezskydiffuse",
    "callbatch", "callbatchf32", "callbatchstats", "callbatchstatsf32", "functionbyid",
    "functionbyname", "panelenergyday",
}
# The Go page has no sections for the single-diode functions yet; every other page has them.
GO_PENDING = {
    "desotoparameters", "currentatvoltage", "voltageatcurrent", "opencircuitvoltage",
    "shortcircuitcurrent", "maxpowerpoint",
}
PLACEHOLDERS = ("under-construction.md", "numbers-with-an-uncertainty.md")
IN_PREPARATION = "<!-- package: in preparation -->"
FIELDS = ("In plain words", "Inputs", "Result", "It fails when", "Method")


def normal(name: str) -> str:
    """Compare exported spellings, including Go constructors."""
    return name.replace("_", "").casefold()


def public_names(root: pathlib.Path) -> set[str]:
    """Read public modules and the root-exported Float trait, without private helpers."""
    lib = (root / "src/lib.rs").read_text(encoding="utf-8")
    modules = re.findall(r"^pub mod (\w+);", lib, re.MULTILINE)
    names = set(re.findall(r"^pub fn (\w+)", lib, re.MULTILINE))
    for module in modules:
        text = (root / f"src/{module}.rs").read_text(encoding="utf-8")
        names.update(re.findall(r"^pub fn (\w+)", text, re.MULTILINE))
    trait = (root / "src/float.rs").read_text(encoding="utf-8").split("pub trait Float:", 1)[1]
    names.update(re.findall(r"^    fn (\w+)\([^;]+;", trait.split("\n}", 1)[0], re.MULTILINE))
    # The uncertain forms (`_u`, `_propagate`) are in a separate section of the Rust page; the
    # other languages get them in their own rows.
    return {n for n in names if not n.endswith(("_u", "_propagate"))}


def sections(text: str) -> list[tuple[str, str]]:
    """Read function headings outside fenced examples."""
    text = re.sub(r"^(`{3,}|~{3,}).*?^\1\s*$", "", text, flags=re.MULTILINE | re.DOTALL)
    return [(m[1].strip("` "), m[2]) for m in re.finditer(
        r"^### ([^\n]+)\n(.*?)(?=^#{1,3} |\Z)", text, re.MULTILINE | re.DOTALL)]


def plain(body: str) -> str:
    """Extract one paragraph, preserving its exact words and Markdown."""
    match = re.search(r"\*\*In plain words:\*\*[ \t]*\n?([^\n]*(?:\n(?!\n|\*\*)[^\n]+)*)", body)
    return match[1].strip() if match else ""


def page_faults(text: str, canonical: dict[str, str], *, catalog: bool = False,
                placeholder: bool = False,
                pending: frozenset | set = frozenset()) -> list[str]:
    """Return observable faults for one marked page."""
    faults = []
    if LANGUAGES not in text.splitlines():
        faults.append("missing Languages line")
    if not text.rstrip().endswith(FOOTER):
        faults.append("missing exact footer")
    if not catalog and not placeholder and "## Release notes" not in text.splitlines():
        faults.append("missing Release notes section")
    front, marker, notes = text.partition("\n## Technical notes\n")
    for line in text.splitlines():
        # Platform tables can state which rows lack ready packages; keep those rows intact.
        if line.lstrip().startswith("|"):
            continue
        faults.extend(f"registry absence claim: {match.group(0).strip()}"
                      for match in REGISTRY_ABSENCE.finditer(line))
    if marker and re.search(r"^## ", notes, re.MULTILINE):
        faults.append("Technical notes must be the last section")
    faults.extend(f"banned text: {word}" for word in BANNED if word.casefold() in front.casefold())
    if placeholder:
        return faults
    return faults + coverage_faults(front, canonical, catalog=catalog, pending=pending)


def named_page_faults(text: str, page_name: str, canonical: dict[str, str], *,
                      catalog: bool = False, placeholder: bool = False,
                      pending: frozenset | set = frozenset()) -> list[str]:
    """Add the user-page path to each fault so failures identify the page to fix."""
    return [f"{page_name}: {fault}" for fault in page_faults(
        text, canonical, catalog=catalog, placeholder=placeholder, pending=pending)]


def coverage_faults(front: str, canonical: dict[str, str], *, catalog: bool,
                    pending: frozenset | set = frozenset()) -> list[str]:
    """Check function sections and explicit omissions against the shared text."""
    faults = []
    omitted = set()
    for line in re.findall(r"^Not in this language: (.+)$", front, re.MULTILINE):
        omitted.update(normal(n) for n in re.findall(r"\w+", line))
    faults.extend(f"unknown omitted function: {n}" for n in sorted(omitted - canonical.keys()))
    seen = set()
    for name, body in sections(front):
        key = normal(name)
        if key not in canonical and key.startswith("new"):
            key = key[3:]
        key = GO_NAMES.get(key, key)
        if key not in canonical:
            continue
        if key in seen:
            faults.append(f"duplicate function: {name}")
        seen.add(key)
        if not plain(body) or plain(body) != canonical[key]:
            faults.append(f"{name}: missing or changed In plain words paragraph")
        if catalog:
            faults.extend(f"{name}: missing {field}" for field in FIELDS
                          if f"**{field}:**" not in body)
    faults.extend(f"missing function: {n}"
                  for n in sorted(canonical.keys() - seen - omitted - pending))
    if catalog and omitted:
        faults.append("catalog cannot omit functions")
    return faults


def pending_for(page: pathlib.Path, path: pathlib.Path, root: pathlib.Path) -> set:
    """Functions a page may leave out for now."""
    pending = set() if page in (path, root / "README.md") else RUST_ONLY.copy()
    return pending | (GO_PENDING.copy() if page == root / "go/README.md" else set())


def check(root: pathlib.Path) -> list[str]:
    """Check the catalog and each opted-in user page."""
    path = root / "docs/pages/functions.md"
    if not path.is_file():
        return ["docs/pages/functions.md: missing catalog"]
    text = path.read_text(encoding="utf-8")
    entries = {normal(n): plain(b) for n, b in sections(text)}
    canonical = {normal(n): entries.get(normal(n), "") for n in public_names(root)}
    paths = {root / p for p in ("README.md", "python/README.md", "wasm/js/README.md",
                               "go/README.md", "r/README.md", "java/README.md", "csharp/README.md",
                               "cobol/README.md", "kotlin/README.md", "php/README.md",
                               "swift/README.md", "vb/README.md")}
    paths.update((root / "docs").glob("*.md"))
    paths.update((root / "docs/pages").glob("*.md"))
    paths.add(root / "docs/guide/numbers-with-an-uncertainty.md")
    faults = []
    for page in sorted(paths):
        if not page.is_file():
            continue
        content = page.read_text(encoding="utf-8")
        if page == path or "<!-- user-page -->" in content.splitlines():
            faults.extend(named_page_faults(
                content, str(page.relative_to(root)), canonical, catalog=page == path,
                placeholder=(page.name in PLACEHOLDERS
                             or IN_PREPARATION in content.splitlines()),
                pending=pending_for(page, path, root)))
    return faults


def self_test() -> None:
    """Given broken pages, when checked, then identify every required fault."""
    body = "**In plain words:** Tells you where the Sun is.\n\n"
    page = f"# Example\n{LANGUAGES}\n\n## Release notes\n\n### solar_position\n{body}\n{FOOTER}"
    canonical = {"solarposition": "Tells you where the Sun is."}
    assert not page_faults(page, canonical)
    for changed, fault in (
        (page.replace("### solar_position", "### other"), "missing function"),
        (page.replace("where the Sun is", "something else"), "changed In plain words"),
        (page.replace(FOOTER, "<!-- user-page -->"), "footer"),
        (page.replace(LANGUAGES, ""), "Languages"),
        (page.replace("## Release notes", "## Changes"), "Release notes"),
        (page + "\n## Technical notes\nx\n## Later\n", "last section"),
    ):
        assert any(fault in f for f in page_faults(changed, canonical)), fault
    # A page naming none of the single-diode functions fails; a section or omission line fixes it.
    sd = {"currentatvoltage": "Finds the current."}
    sd_page = page.replace("### solar_position", "### current_at_voltage").replace(
        "Tells you where the Sun is.", "Finds the current.")
    assert not page_faults(sd_page, sd)
    assert any("currentatvoltage" in f for f in page_faults(page, canonical | sd))
    assert not page_faults(
        page.replace("## Release notes",
                     "Not in this language: current_at_voltage\n\n## Release notes"),
        canonical | sd)
    assert not any("single" in n for n in RUST_ONLY)
    assert "currentatvoltage" not in RUST_ONLY
    for word in BANNED:
        assert any("banned text" in f for f in page_faults(word + "\n" + page, canonical))
        allowed = page.replace(FOOTER, f"## Technical notes\n{word}\n\n{FOOTER}")
        assert not page_faults(allowed, canonical)
    for spelling in ("SolarPosition", "solarPosition", "NewSolarPosition", "`solar_position`"):
        assert not page_faults(page.replace("solar_position", spelling), canonical)
    omitted = page.replace("### solar_position\n" + body, "Not in this language: solar_position\n")
    assert not page_faults(omitted, canonical)
    assert page_faults(page.replace(body, ""), canonical)
    assert page_faults(page + "\n### solar_position\n" + body, canonical)
    assert page_faults(page, canonical, catalog=True)
    absence = page.replace(
        "## Release notes", "The package is not on NuGet yet.\n\n## Release notes")
    assert any("csharp/README.md: registry absence claim" in fault and "NuGet" in fault
               for fault in named_page_faults(absence, "csharp/README.md", canonical))
    assert not page_faults(f"{LANGUAGES}\n{FOOTER}", canonical, placeholder=True)
    catalog = (ROOT / "docs/pages/functions.md").read_text(encoding="utf-8")
    assert catalog.startswith("# ricemath-solar\n" + LANGUAGES)
    intro = catalog.split("## In plain words\n", 1)[1].split("## Words to know", 1)[0]
    assert 3 <= len(re.findall(r"[.!?](?:\s|$)", intro)) <= 8
    assert "For example" in intro
    # A language page in preparation needs no functions; without the marker it does.
    prep = f"# Kotlin\n{LANGUAGES}\n\n{IN_PREPARATION}\n\n## Release notes\n\n{FOOTER}"
    assert not page_faults(prep, canonical, placeholder=IN_PREPARATION in prep.splitlines())
    done = prep.replace(IN_PREPARATION + "\n\n", "")
    assert page_faults(done, canonical, placeholder=IN_PREPARATION in done.splitlines())
    releases = (ROOT / "CHANGELOG.md").read_text(encoding="utf-8")
    for release in ("Rust 0.1.0 — 2026-12-08", "Rust 0.1.1 — 2026-12-08",
                    "Rust 0.1.2 and Python 0.1.2 — 2026-12-14",
                    "Python 0.1.1 — 2026-12-11", "JavaScript 0.1.1 — 2026-12-10"):
        assert f"## {release}\n" in releases
    assert "not yet published" not in releases.casefold()


def main() -> None:
    """Run the page checks or their regression tests."""
    if sys.argv[1:] == ["--self-test"]:
        self_test()
        print("check_pages: self-test ok")
        return
    faults = check(ROOT)
    for fault in faults:
        print(f"check_pages: {fault}")
    if faults:
        sys.exit(1)
    print("check_pages: ok")


if __name__ == "__main__":
    main()
