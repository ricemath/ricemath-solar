"""Lint standard v1 check (standard library only): python3 -I tools/lint/check_lints.py.

Rules (ricemathplan file 29, section 1.9):
R1 the root Cargo.toml holds the two [workspace.lints.*] tables exactly; every Cargo.toml has
   `[lints]` with `workspace = true` and no `[lints.*]` table; src/lib.rs forbids unsafe code.
R2 tools/lint/clippy.toml, ruff.toml, clang-tidy.yaml and .cargo/config.toml equal the texts
   below (blank and comment lines ignored); the compilerOptions of tsconfig.lint.json are equal.
R3 no allow lint attribute (also in cfg_attr) in .rs files; each expect attribute has a reason;
   no ruff suppression comment in .py files.
R4 per file, the lint names in expect attributes plus each NOLINT, NOLINTNEXTLINE,
   cppcheck-suppress and Go nolint marker equal the counts of tools/lint/baseline.txt.
R5 tools/lint/ruff-baseline.toml holds only `extend` and `[lint.extend-per-file-ignores]`; when
   ruff is on PATH, its (file, code) pairs over tools/ and tests/ equal the findings of ruff.
R6 --self-test: a copy of the repository passes, and fails after each injected fault.
Prints `check_lints: <path>: <fault>` per fault and exits 1; else prints the count of baseline
exceptions.
"""

from __future__ import annotations

import asyncio
import json
import pathlib
import re
import shutil
import sys
import tempfile
import tomllib

ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
SKIP = {"target", ".git", "node_modules"}

RUST_LINTS = """
rust_2018_idioms = { level = "deny", priority = -1 }
missing_docs = "deny"
missing_debug_implementations = "deny"
unreachable_pub = "deny"
trivial_casts = "deny"
trivial_numeric_casts = "deny"
unused_qualifications = "deny"
unsafe_op_in_unsafe_fn = "deny"
"""
CLIPPY_LINTS = """
all = { level = "deny", priority = -1 }
pedantic = { level = "deny", priority = -1 }
many_single_char_names = "allow"
allow_attributes = "deny"
allow_attributes_without_reason = "deny"
cognitive_complexity = "deny"
dbg_macro = "deny"
expect_used = "deny"
float_cmp_const = "deny"
indexing_slicing = "deny"
lossy_float_literal = "deny"
multiple_unsafe_ops_per_block = "deny"
panic = "deny"
print_stderr = "deny"
print_stdout = "deny"
std_instead_of_core = "deny"
todo = "deny"
undocumented_unsafe_blocks = "deny"
unimplemented = "deny"
unreachable = "deny"
unwrap_used = "deny"
"""
TEXTS = {
    ".cargo/config.toml": """
[env]
CLIPPY_CONF_DIR = { value = "tools/lint", relative = true }
""",
    "tools/lint/clippy.toml": """
cognitive-complexity-threshold = 20
too-many-lines-threshold = 80
too-many-arguments-threshold = 8
allow-unwrap-in-tests = true
allow-expect-in-tests = true
allow-panic-in-tests = true
allow-indexing-slicing-in-tests = true
allow-print-in-tests = true
""",
    "tools/lint/ruff.toml": """
line-length = 100
[lint]
select = ["ALL"]
ignore = ["D203", "D213", "COM812", "ISC001", "N802", "N803", "N806", "PLR2004", "CPY001", \
"INP001", "S101", "T201"]
""",
    "tools/lint/clang-tidy.yaml": """
Checks: '-*,bugprone-*,cert-*,clang-analyzer-*,performance-*,portability-*,readability-*,\
-bugprone-easily-swappable-parameters,-readability-identifier-length,-readability-magic-numbers,\
-readability-math-missing-parentheses,-readability-uppercase-literal-suffix,-cert-err33-c,\
-clang-analyzer-security.insecureAPI.DeprecatedOrUnsafeBufferHandling'
WarningsAsErrors: '*'
HeaderFilterRegex: 'capi/'
CheckOptions:
  readability-function-cognitive-complexity.Threshold: 20
  readability-function-size.LineThreshold: 80
""",
}
TSCONFIG = {"strict": True, "allowJs": True, "checkJs": True, "noEmit": True,
            "noUnusedLocals": True, "noUnusedParameters": True, "noImplicitReturns": True,
            "noFallthroughCasesInSwitch": True, "exactOptionalPropertyTypes": True,
            "noImplicitOverride": True, "target": "es2022", "lib": ["es2022", "dom"],
            "module": "nodenext", "moduleResolution": "nodenext", "types": []}
# Marker texts are built from parts, so that this file does not match its own rules.
ATTRIBUTE = re.compile(r'#!?\[(?:[^"\]]|"(?:\\.|[^"\\])*")*\]', re.DOTALL)
ATTRIBUTE_TOKEN = re.compile(r'"(?:\\.|[^"\\])*"|\b(?:allow|expect)\s*\(|[()]')
SUPPRESS_PY = "# no" + "qa"
MARKERS = re.compile("NO" + "LINT(?:NEXTLINE)?|cppcheck" + "-suppress|//no" + "lint:")


def lines_of(text: str) -> list[str]:
    """Return the lines of a text without blank and comment lines, stripped."""
    return [s.strip() for s in text.replace("\\\n", "").splitlines()
            if s.strip() and not s.strip().startswith("#")]


def files(root: pathlib.Path, suffixes: tuple[str, ...]) -> list[pathlib.Path]:
    """Return the files with these suffixes, outside target/, .git/ and node_modules/."""
    return sorted(p for p in root.rglob("*") if p.is_file() and p.suffix in suffixes
                  and not SKIP & set(p.relative_to(root).parts))


def table(text: str, header: str) -> list[str] | None:
    """Return the lines of one table of a TOML text, or None when it is missing."""
    out, inside, found = [], False, False
    for s in lines_of(text):
        if s.startswith("["):
            inside = s == f"[{header}]"
            found = found or inside
        elif inside:
            out.append(s)
    return out if found else None


UNSAFE_POLICY = ('#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]\n'
                 '#![cfg_attr(feature = "simd", deny(unsafe_code))]')
SIMD_MODULE = ('#[cfg(feature = "simd")]'
               '#[cfg_attr(any(target_arch = "x86_64", target_arch = "aarch64"), '
               'expect(unsafe_code, reason = "SIMD kernels: std::arch intrinsics, '
               'scalar kernels are the reference"))]mod simd;')


def r1(root: pathlib.Path) -> list[str]:
    """Return the faults of rule R1."""
    errors = []
    text = (root / "Cargo.toml").read_text(encoding="utf-8")
    pairs = [("workspace.lints.rust", RUST_LINTS), ("workspace.lints.clippy", CLIPPY_LINTS)]
    for header, want in pairs:
        if table(text, header) != lines_of(want):
            errors.append(f"Cargo.toml: [{header}] differs from lint standard v1")
    for cargo in files(root, (".toml",)):
        if cargo.name != "Cargo.toml":
            continue
        t = cargo.read_text(encoding="utf-8")
        rel = cargo.relative_to(root)
        if table(t, "lints") != ["workspace = true"]:
            errors.append(f"{rel}: needs [lints] with workspace = true only")
        if re.search(r"^\[lints\.", t, re.MULTILINE):
            errors.append(f"{rel}: has its own [lints.*] table")
    lib = (root / "src" / "lib.rs").read_text(encoding="utf-8")
    if UNSAFE_POLICY not in lib or "#![deny(unsafe_code)]" in lib:
        errors.append("src/lib.rs: needs the feature-gated unsafe policy")
    if re.sub(r"\s+", "", SIMD_MODULE) not in re.sub(r"\s+", "", lib):
        errors.append("src/lib.rs: needs the gated SIMD module exception")
    exceptions = [p for p in files(root / "src", (".rs",))
                  for body in attributes(p.read_text(encoding="utf-8"))
                  if "unsafe_code" in body.split("reason", 1)[0]]
    if exceptions != [root / "src" / "lib.rs"]:
        errors.append("src/: unsafe_code exception must occur only on mod simd")
    return errors


def r2(root: pathlib.Path) -> list[str]:
    """Return the faults of rule R2."""
    errors = []
    for rel, want in TEXTS.items():
        path = root / rel
        if not path.is_file() or lines_of(path.read_text(encoding="utf-8")) != lines_of(want):
            errors.append(f"{rel}: differs from lint standard v1")
    ts = root / "tools" / "lint" / "tsconfig.lint.json"
    try:
        options = json.loads(ts.read_text(encoding="utf-8")).get("compilerOptions")
    except (OSError, ValueError):
        options = None
    if options != TSCONFIG:
        errors.append("tools/lint/tsconfig.lint.json: compilerOptions differ from lint standard v1")
    return errors


def attributes(text: str, name: str = "expect") -> list[str]:
    """Return each named lint attribute body, including nested cfg_attr entries."""
    out = []
    for attribute in ATTRIBUTE.finditer(text):
        tokens = list(ATTRIBUTE_TOKEN.finditer(attribute.group()))
        for i, token in enumerate(tokens):
            if not token.group().startswith(name):
                continue
            depth = 1
            for closing in tokens[i + 1:]:
                value = closing.group()
                if value.startswith('"'):
                    continue
                depth += -1 if value == ")" else 1
                if depth == 0:
                    out.append(attribute.group()[token.end():closing.start()])
                    break
    return out


def r3_r4(root: pathlib.Path) -> tuple[list[str], dict[str, int]]:
    """Return the faults of rule R3 and the exception count of each file (rule R4)."""
    errors, counts = [], {}
    for path in files(root, (".rs",)):
        rel, text = str(path.relative_to(root)), path.read_text(encoding="utf-8")
        if attributes(text, "allow"):
            errors.append(f"{rel}: an allow attribute (use expect with a reason)")
        n = 0
        for body in attributes(text):
            if 'reason = "' not in body:
                errors.append(f"{rel}: an expect attribute without a reason")
            names = body.split("reason", 1)[0]
            n += len([x for x in names.replace("\n", " ").split(",") if x.strip()])
        if n:
            counts[rel] = n
    for path in files(root, (".c", ".h", ".go")):
        n = len(MARKERS.findall(path.read_text(encoding="utf-8")))
        if n:
            counts[str(path.relative_to(root))] = n
    errors += [f"{p.relative_to(root)}: a ruff suppression comment"
               for p in files(root, (".py",)) if SUPPRESS_PY in p.read_text(encoding="utf-8")]
    return errors, counts


def r4(root: pathlib.Path, counts: dict[str, int]) -> list[str]:
    """Return the faults of rule R4."""
    want = {}
    for s in lines_of((root / "tools" / "lint" / "baseline.txt").read_text(encoding="utf-8")):
        path, n = s.rsplit(None, 1)
        want[path] = int(n)
    if want == counts:
        return []
    return [f"{p}: {counts.get(p, 0)} exceptions, tools/lint/baseline.txt says {want.get(p, 0)}"
            for p in sorted(set(want) | set(counts)) if want.get(p, 0) != counts.get(p, 0)]


async def _ruff_json(ruff: str, root: pathlib.Path, py: list[str]) -> str:
    """Return the JSON report that ruff writes for the Python files."""
    proc = await asyncio.create_subprocess_exec(
        ruff, "check", "--config", "tools/lint/ruff.toml", "--output-format", "json",
        "--no-cache", *py, cwd=root, stdout=asyncio.subprocess.PIPE)
    out, _ = await proc.communicate()
    return out.decode("utf-8")


def r5(root: pathlib.Path) -> list[str]:
    """Return the faults of rule R5."""
    path = root / "tools" / "lint" / "ruff-baseline.toml"
    data = tomllib.loads(path.read_text(encoding="utf-8"))
    lint = data.get("lint", {})
    if set(data) - {"extend", "lint"} or data.get("extend") != "ruff.toml" or set(lint) - {
            "extend-per-file-ignores"}:
        return ["tools/lint/ruff-baseline.toml: only extend and [lint.extend-per-file-ignores]"]
    want = {(f, c) for f, codes in lint.get("extend-per-file-ignores", {}).items() for c in codes}
    ruff = shutil.which("ruff")
    if ruff is None:
        return ["MISSING TOOL: ruff"]
    py = [str(p.relative_to(root)) for p in files(root, (".py",))
          if p.relative_to(root).parts[0] in ("tools", "tests")]
    stdout = asyncio.run(_ruff_json(ruff, root, py))
    found = {(str(pathlib.Path(d["filename"]).resolve().relative_to(root.resolve())), d["code"])
             for d in json.loads(stdout or "[]")}
    return [f"{f}: ruff {c} is {'not in' if (f, c) in found else 'listed in'} "
            f"tools/lint/ruff-baseline.toml" for f, c in sorted(found ^ want)]


def check(root: pathlib.Path) -> tuple[list[str], int]:
    """Return every fault and the number of baseline exceptions."""
    errors, counts = r3_r4(root)
    return r1(root) + r2(root) + errors + r4(root, counts) + r5(root), sum(counts.values())


def self_test() -> list[str]:
    """Return the faults of rule R6 (a copy passes, and fails after each injected fault)."""
    faults = [
        ("src/float.rs", lambda t: t + "\n#[ex" + 'pect(unsafe_code, reason = "x")]\n'),
        ("src/lib.rs", lambda t: t.replace(UNSAFE_POLICY, "#![deny(unsafe_code)]")),
        ("src/lib.rs", lambda t: t.replace('#[cfg(feature = "simd")]\n', "")),
        ("src/lib.rs", lambda t: t.replace(
            '#![cfg_attr(feature = "simd", deny(unsafe_code))]\n', "")),
        ("src/lib.rs", lambda t: t + "\n#[" + "al" + "low(dead_code)]\nfn probe() {}\n"),
        ("src/lib.rs", lambda t: t + "\n#[cfg_attr(test, derive(Debug), al"
         + "low(dead_code))]\nstruct Probe;\n"),
        ("src/lib.rs", lambda t: t + "\n#[cfg_attr(test, ex"
         + "pect(dead_code))]\nfn probe() {}\n"),
        ("Cargo.toml", lambda t: t.replace('pedantic = { level = "deny"',
                                           'pedantic = { level = "warn"')),
        ("src/lib.rs", lambda t: t + "\n#[ex" + 'pect(clippy::unwrap_used, reason = "x")]\n'
         "fn probe() {}\n"),
    ]
    errors = []
    nested = ("#[cfg_attr(test, ex" + 'pect(dead_code, reason = "first"), '
              'ex' + 'pect(unused_imports, reason = "second"))]')
    if attributes(nested) != ['dead_code, reason = "first"',
                              'unused_imports, reason = "second"']:
        errors.append("self-test: nested lint exceptions are not counted separately")
    quoted = '#[doc = "ex' + "pect(dead_code) and al" + 'low(dead_code)"]'
    if attributes(quoted) or attributes(quoted, "allow"):
        errors.append("self-test: documentation text is counted as a lint attribute")
    with tempfile.TemporaryDirectory() as tmp:
        copy = pathlib.Path(tmp) / "repo"
        shutil.copytree(ROOT, copy, ignore=shutil.ignore_patterns(*SKIP))
        if check(copy)[0]:
            errors.append("self-test: the copy of the repository does not pass")
        for index, (rel, change) in enumerate(faults):
            path = copy / rel
            original = path.read_text(encoding="utf-8")
            path.write_text(change(original), encoding="utf-8")
            if index < 4 and not r1(copy):
                errors.append(f"self-test: unsafe policy fault in {rel} is not found by R1")
            if not check(copy)[0]:
                errors.append(f"self-test: a fault in {rel} is not found")
            path.write_text(original, encoding="utf-8")
    return errors


def main() -> None:
    """Run the checks (or the self-test) and print the result."""
    if sys.argv[1:] == ["--self-test"]:
        errors = self_test()
        n = None
    else:
        errors, n = check(ROOT)
    for e in errors:
        print(f"check_lints: {e}")
    if errors:
        sys.exit(1)
    if n is None:
        print("lint standard v1: self-test ok")
    else:
        print(f"lint standard v1: ok, {n} baseline exceptions")


if __name__ == "__main__":
    main()
