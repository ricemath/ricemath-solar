"""Write the Kotlin wrapper files, the function table and the list of unwrapped C functions.

The Java sources are the input. Run it without an option to write the files, or with --check to
fail when a file differs from what it would write.
"""
import argparse
import importlib
import pathlib
import re
import sys
import types
from dataclasses import dataclass
from itertools import chain

ROOT = pathlib.Path(__file__).resolve().parent.parent
JAVA = ROOT / "java/src/main/java/com/ricemath/solar"
OUT = ROOT / "kotlin/src/main/kotlin/com/ricemath/solar/kotlin"
PAGE = ROOT / "kotlin/README.md"
TSV = ROOT / "kotlin/not-in-this-package.tsv"
BEGIN = "<!-- functions:begin -->"
END = "<!-- functions:end -->"
HEADER = (
    "// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.\n"
    "// Change the Java package or the generator, then run the generator again.\n"
)
KEYWORDS = {"in", "is", "as", "fun", "val", "var", "when", "object", "typeof", "class"}
SCALARS = {
    "double": "Double", "float": "Float", "int": "Int", "long": "Long", "boolean": "Boolean",
    "String": "String", "void": "Unit",
}
BULK_NAMES = {"call": "bulkCall", "callStats": "bulkCallStats", "merge": "bulkMerge",
              "callsMade": "bulkCallsMade"}
BULK_TAGS = {
    "call": ["bulk_call", "bulk_function_id"],
    "callStats": ["bulk_call_stats"],
    "merge": ["bulk_stats_merge"],
}
REASONS = {
    "propagate": "The Java package has no Propagate call for several outputs.",
    "f32u": "The Java package has no float form with a standard deviation.",
    "bulk_f32": "The Java package has bulk calls for double only.",
    "note_text": "The text is in UncertainResult, field unavailableReason.",
    "measured": "The Java package has no standard deviation form for several outputs.",
    "other": "The Java package has no method for this function.",
}


@dataclass(frozen=True)
class Method:
    """One public static Java method."""

    owner: str
    name: str
    ret: str
    params: tuple[tuple[str, str], ...]
    doc: str


def camel(snake: str) -> str:
    """Return the lower camel case spelling of a snake case name."""
    head, *tail = snake.split("_")
    return head + "".join(part[:1].upper() + part[1:] for part in tail)


def read_java(name: str) -> str:
    """Read one Java source file."""
    return (JAVA / f"{name}.java").read_text(encoding="utf-8")


def parse_methods(owner: str) -> list[Method]:
    """Read the public static methods of one Java class."""
    pattern = re.compile(
        r"((?:/\*\*(?:(?!\*/).)*\*/\s*)?)public static ([\w.<>\[\]]+) (\w+)\(([^)]*)\)"
        r"\s*(?:throws [\w, .]+)?\{", re.DOTALL)
    found = []
    for match in pattern.finditer(read_java(owner)):
        params = []
        for item in filter(None, (p.strip() for p in match[4].split(","))):
            type_name, name = item.rsplit(" ", 1)
            params.append((type_name.strip(), name))
        found.append(Method(owner, match[3], match[2], tuple(params), match[1]))
    return found


def kotlin_type(java: str) -> str:
    """Return the Kotlin spelling of a Java type."""
    if java.endswith("[][]"):
        return f"Array<{kotlin_type(java[:-4] + '[]')}>"
    if java.endswith("[]"):
        base = java[:-2]
        arrays = {"double": "DoubleArray", "float": "FloatArray", "int": "IntArray",
                  "long": "LongArray"}
        return arrays.get(base, f"Array<{kotlin_type(base)}>")
    if java in SCALARS:
        return SCALARS[java]
    if java == "SolarException.Kind":
        return "com.ricemath.solar.SolarException.Kind"
    return java.rsplit(".", 1)[-1]


def kdoc(doc: str, tags: list[str], indent: str = "") -> list[str]:
    """Return KDoc lines made from a Javadoc comment and the C function tags."""
    body = re.sub(r"^/\*\*|\*/$", "", doc.strip()).replace("/*", "/ *")
    body = re.sub(r"\{@(?:link|code)\s+#?([^}]+)\}", r"`\1`", body)
    lines = [re.sub(r"^\s*(?:\* ?)?", "", ln).rstrip() for ln in body.splitlines()]
    lines = [ln for ln in lines if ln.strip() or ln]
    while lines and not lines[0].strip():
        lines.pop(0)
    split = next((i for i, ln in enumerate(lines) if ln.startswith("@")), len(lines))
    head, rest = lines[:split], lines[split:]
    if not head:
        head = ["Calls the Java method of the same name."]
    if tags:
        head += ["", "C function: " + ", ".join(f"`rm_solar_{t}`" for t in tags) + "."]
    out = ["/**"] + [f" * {ln}".rstrip() for ln in head + rest] + [" */"]
    return [indent + ln for ln in out]


def kind_of(method: Method) -> str:
    """Return the form of a method: plain, f32, measured or propagate."""
    types = [t for t, _ in method.params]
    if method.owner == "Uncertain":
        return "propagate"
    if "Measured" in types:
        return "measured"
    if any("float" in t or t.endswith("F32") for t in types) or method.ret.endswith("F32"):
        return "f32"
    return "plain"


def header_names() -> list[str]:
    """Read the function names of the C headers, without the prefix."""
    names: set[str] = set()
    for path in sorted((ROOT / "capi/include").glob("*.h")):
        names.update(re.findall(r"\brm_solar_(\w+)\(", path.read_text(encoding="utf-8")))
    return sorted(names)


def classify(name: str) -> tuple[str, str]:
    """Return the Java name and the form of a C function name."""
    if name.endswith("_propagate"):
        return camel(name[:-10]) + "Propagate", "propagate"
    if name.endswith("_f32_u"):
        return camel(name[:-6]), "f32u"
    if name.endswith("_u"):
        return camel(name[:-2]), "measured"
    if name.endswith("_f32"):
        return camel(name[:-4]), "f32"
    return camel(name), "plain"


@dataclass
class Model:
    """The methods, the C tags of each method and the C functions that have no method."""

    methods: list[Method]
    tags: dict[tuple[str, str, str], list[str]]
    missing: list[tuple[str, str]]


def build_model() -> Model:
    """Match the C names of the headers with the Java methods."""
    methods = []
    for owner in ("Solar", "Uncertain", "Bulk"):
        methods += [m for m in parse_methods(owner) if m.name != "callsMade"
                    and (owner != "Bulk" or m.name in BULK_NAMES)]
    keys = {(m.owner, m.name, kind_of(m)) for m in methods if m.owner != "Bulk"}
    tags: dict[tuple[str, str, str], list[str]] = {}
    missing = []
    bulk_c = set(chain.from_iterable(BULK_TAGS.values()))
    for name in header_names():
        if name in bulk_c:
            owner_key = next(("Bulk", j, "plain") for j, cs in BULK_TAGS.items() if name in cs)
            tags.setdefault(owner_key, []).append(name)
            continue
        java, kind = classify(name)
        owner = "Uncertain" if kind == "propagate" else "Solar"
        if (owner, java, kind) in keys:
            tags.setdefault((owner, java, kind), []).append(name)
        else:
            missing.append((name, reason_for(name, kind)))
    return Model(methods, tags, missing)


def reason_for(name: str, kind: str) -> str:
    """Return the reason that a C function has no Kotlin call."""
    if name.endswith(("_ratio", "_i64")) or name in ("julian_day_f32", "unix_to_julian_day_f32"):
        return "the forms of this language come with its own task"
    if name.startswith("bulk_"):
        return REASONS["bulk_f32"]
    if name == "note_text":
        return REASONS["note_text"]
    return REASONS.get(kind, REASONS["other"])


def kotlin_name(method: Method) -> str:
    """Return the Kotlin function name of a method."""
    return BULK_NAMES[method.name] if method.owner == "Bulk" else method.name


def param_text(method: Method) -> str:
    """Return the Kotlin parameter list of a method."""
    parts = []
    for java, name in method.params:
        safe = f"`{name}`" if name in KEYWORDS else name
        if method.owner == "Uncertain" and name == "corr":
            parts.append(f"{safe}: DoubleArray? = null")
        elif method.name == "callStats" and name == "options":
            parts.append(f"{safe}: StatsOptions = statsOptions()")
        else:
            parts.append(f"{safe}: {kotlin_type(java)}")
    return ", ".join(parts)


def function_source(method: Method, model: Model) -> list[str]:
    """Return the Kotlin lines of one wrapper function."""
    kind = "plain" if method.owner == "Bulk" else kind_of(method)
    tags = model.tags.get((method.owner, method.name, kind), [])
    args = ", ".join(f"`{n}`" if n in KEYWORDS else n for _, n in method.params)
    ret = kotlin_type(method.ret)
    suffix = "" if ret == "Unit" else f": {ret}"
    lines = kdoc(method.doc, tags)
    lines.extend((
        f"fun {kotlin_name(method)}({param_text(method)}){suffix} =",
        f"    Java{method.owner}.{method.name}({args})",
    ))
    return lines


def nested_types(owner: str) -> list[str]:
    """Return the names of the public records of a Java class."""
    return re.findall(r"public record (\w+)", read_java(owner))


def types_source() -> str:
    """Return the type aliases file."""
    lines = [HEADER.rstrip("\n"), "", "package com.ricemath.solar.kotlin", "",
             "// The results are the records of the Java package; these names are its types.", ""]
    seen: set[str] = set()
    pairs = [("Solar", n) for n in nested_types("Solar")]
    pairs += [("Bulk", n) for n in nested_types("Bulk")]
    for owner, name in pairs:
        if name in seen:
            message = f"duplicate type name {name}"
            raise SystemExit(message)
        seen.add(name)
        lines += [f"/** The Java record `{owner}.{name}`. */",
                  f"typealias {name} = com.ricemath.solar.{owner}.{name}", ""]
    for name in ("Measured", "UncertainResult", "SolarException"):
        lines += [f"/** The Java class `{name}`. */",
                  f"typealias {name} = com.ricemath.solar.{name}", ""]
    return "\n".join(lines)


STATS_OPTIONS = """
/**
 * Makes the statistics options with named arguments; with no argument it asks for none.
 *
 * @param summary true for count, failed rows, mean, standard deviation, smallest and largest value
 * @param limits limits for the rows below and at or above, or null
 * @param histogramLow low edge of the histogram
 * @param histogramHigh high edge of the histogram
 * @param histogramBins number of bins; 0 for no histogram
 * @param groups number of groups; 0 for none
 * @param groupIds one group number for each row, or null
 * @param firstRow the number of the first row of the call in the whole table
 */
fun statsOptions(
    summary: Boolean = false,
    limits: DoubleArray? = null,
    histogramLow: Double = 0.0,
    histogramHigh: Double = 0.0,
    histogramBins: Long = 0,
    groups: Long = 0,
    groupIds: IntArray? = null,
    firstRow: Long = 0,
): StatsOptions =
    StatsOptions(summary, limits, histogramLow, histogramHigh, histogramBins, groups, groupIds,
        firstRow)
"""

BULK_CALLS_MADE = """
/** Returns the number of calls of the bulk C function since the program started (for tests). */
fun bulkCallsMade(): Long = JavaBulk.callsMade()
"""


def file_source(owner: str, model: Model) -> str:
    """Return the source of one wrapper file."""
    imports = {"Solar": "import com.ricemath.solar.Solar as JavaSolar",
               "Uncertain": "import com.ricemath.solar.Uncertain as JavaUncertain",
               "Bulk": "import com.ricemath.solar.Bulk as JavaBulk"}
    lines = [HEADER.rstrip("\n"), "", "package com.ricemath.solar.kotlin", "", imports[owner], ""]
    for method in (m for m in model.methods if m.owner == owner):
        lines += [*function_source(method, model), ""]
    text = "\n".join(lines)
    if owner == "Bulk":
        text += STATS_OPTIONS + BULK_CALLS_MADE
    return text.rstrip("\n") + "\n"


def tsv_source(model: Model) -> str:
    """Return the list of C functions that have no Kotlin call."""
    return "".join(f"{name}\t{reason}\n" for name, reason in model.missing)


def load_checker() -> types.ModuleType:
    """Load the page checker module for its parsing functions."""
    sys.path.insert(0, str(ROOT / "tools"))
    return importlib.import_module("check_pages")


def catalog_entries(checker: types.ModuleType) -> dict[str, str]:
    """Read the body of each function section of the shared catalog."""
    text = (ROOT / "docs/pages/functions.md").read_text(encoding="utf-8")
    return {checker.normal(n): b for n, b in checker.sections(text)}


def short(text: str) -> str:
    """Return the first sentence of a text, without a pipe."""
    first = re.split(r"(?<=[a-z0-9)`])\.(?:\s|$)", text.strip(), maxsplit=1)[0]
    return first.replace("|", "/").replace("\n", " ").strip()


def table_inputs(body: str) -> str:
    """Return the inputs of a catalog entry with their units."""
    items = []
    for name, text in re.findall(r"^- `(\w+)`: (.*)$", body, re.MULTILINE):
        unit = text.split(";")[0].strip()
        items.append(f"`{camel(name)}` ({unit})")
    return ", ".join(items) if items else "none"


def table_result(body: str) -> str:
    """Return the result text of a catalog entry."""
    found = re.search(r"^\*\*Result:\*\* (.*)$", body, re.MULTILINE)
    return short(found[1]) if found else "see the function"


def signature(method: Method) -> str:
    """Return the Kotlin signature of a method."""
    ret = kotlin_type(method.ret)
    return f"{kotlin_name(method)}({param_text(method)}): {ret}"


def forms_text(kinds: set[str], name: str) -> str:
    """Return the words for the forms of a function."""
    words = ["`Double`"]
    if "f32" in kinds:
        words.append("`Float`")
    if "measured" in kinds:
        words.append("`Measured` (result with a standard deviation)")
    if "propagate" in kinds:
        words.append(f"`{name}Propagate` (arrays)")
    return ", ".join(words)


def solar_rows(
    model: Model, entries: dict[str, str], checker: types.ModuleType,
) -> list[tuple[str, str]]:
    """Return the table lines and the section text of the Solar functions."""
    groups: dict[str, list[Method]] = {}
    for method in model.methods:
        if method.owner == "Solar":
            groups.setdefault(method.name, []).append(method)
    propagate = {m.name for m in model.methods if m.owner == "Uncertain"}
    rows = []
    for name, group in groups.items():
        kinds = {kind_of(m) for m in group}
        if name + "Propagate" in propagate:
            kinds.add("propagate")
        body = entries.get(checker.normal(name), "")
        first = next(m for m in group if kind_of(m) in ("plain", "f32"))
        inputs = table_inputs(body) if body else ", ".join(f"`{n}`" for _, n in first.params)
        result = table_result(body) if body else short(re.sub(r"[/*{}@]", " ", first.doc))
        line = f"| `{name}` | {inputs} | {result} | {forms_text(kinds, name)} |"
        rows.append((line, section_text(name, group, body, checker)))
    return rows


def section_text(name: str, group: list[Method], body: str, checker: types.ModuleType) -> str:
    """Return the page section of one function."""
    plain = checker.plain(body) if body else ""
    out = [f"### {name}", ""]
    if plain:
        out += [f"**In plain words:** {plain}", ""]
    out += ["Calls:", "", "```kotlin"] + [signature(m) for m in group] + ["```", ""]
    return "\n".join(out)


def bulk_rows(model: Model) -> list[str]:
    """Return the table lines of the bulk calls."""
    rows = []
    for method in model.methods:
        if method.owner == "Bulk":
            about = short(re.sub(r"[/*{}@]|\n", " ", method.doc.replace("/**", "")))
            rows.append(f"| `{kotlin_name(method)}` | {about} |")
    rows.append("| `bulkCallsMade` | Returns the number of bulk C calls so far. |")
    return rows


def omitted_names(model: Model, checker: types.ModuleType) -> list[str]:
    """Return the Rust function names that this package does not have."""
    have = {checker.normal(m.name) for m in model.methods}
    return sorted(n for n in checker.public_names(ROOT) if checker.normal(n) not in have)


def page_block(model: Model) -> str:
    """Return the generated part of the page."""
    checker = load_checker()
    entries = catalog_entries(checker)
    rows = solar_rows(model, entries, checker)
    intro = ("Each name is a function of the package `com.ricemath.solar.kotlin`. "
             "The `Float` form takes `Float` inputs and gives a `Float` result. "
             "The `Measured` form takes a value and a standard deviation for each input.")
    lines = [BEGIN, "", "## Function table", "", intro, "",
             "| Function | Inputs | Result | Forms |", "| --- | --- | --- | --- |"]
    lines += [line for line, _ in rows]
    lines += ["", "## Bulk calls", "", "| Function | What it does |", "| --- | --- |"]
    lines += [*bulk_rows(model), "", "## Functions", ""]
    lines += [section for _, section in rows]
    gaps = omitted_names(model, checker)
    if gaps:
        lines += [f"Not in this language: {', '.join(gaps)}", ""]
    lines += ["## C functions that this package does not call", "",
              "| C function | Reason |", "| --- | --- |"]
    lines += [f"| `rm_solar_{n}` | {r} |" for n, r in model.missing]
    lines += ["", END]
    return "\n".join(lines)


def replace_block(page: str, block: str) -> str:
    """Return the page with the generated block replaced."""
    start = page.index(BEGIN)
    end = page.index(END) + len(END)
    return page[:start] + block + page[end:]


def outputs() -> dict[pathlib.Path, str]:
    """Return the text of each file that the generator owns."""
    model = build_model()
    files = {OUT / "Types.kt": types_source() + "\n"}
    for owner in ("Solar", "Uncertain", "Bulk"):
        files[OUT / f"{owner}.kt"] = file_source(owner, model)
    files[TSV] = tsv_source(model)
    files[PAGE] = replace_block(PAGE.read_text(encoding="utf-8"), page_block(model))
    return files


def main() -> int:
    """Write the files, or with --check compare them."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="fail when a file differs")
    args = parser.parse_args()
    bad = 0
    for path, text in outputs().items():
        have = path.read_text(encoding="utf-8") if path.is_file() else None
        if args.check:
            if have != text:
                print(f"gen_kotlin: {path.relative_to(ROOT)} differs; run tools/gen_kotlin.py")
                bad = 1
        elif have != text:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
    return bad


if __name__ == "__main__":
    sys.exit(main())
