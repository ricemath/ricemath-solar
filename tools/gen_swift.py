"""Write the Swift wrapper files, the function table of the page and the list of unwrapped functions.

The C headers in capi/include are the input. Run it without an option to write the files, or with
--check to fail when a file differs from what it would write. It uses the standard library only.
"""
import argparse
import importlib
import pathlib
import re
import sys
import types
from dataclasses import dataclass

ROOT = pathlib.Path(__file__).resolve().parent.parent
INCLUDE = ROOT / "capi/include"
OUT = ROOT / "swift/Sources/RiceMathSolar"
PAGE = ROOT / "swift/README.md"
TSV = ROOT / "swift/not-in-this-package.tsv"
BEGIN = "<!-- functions:begin -->"
END = "<!-- functions:end -->"
HEADER = (
    "// DO NOT EDIT: written by tools/gen_swift.py from the C headers.\n"
    "// Change the headers or the generator, then run the generator again.\n"
)
KEYWORDS = {"in", "is", "as", "func", "let", "var", "where", "init", "self", "default", "repeat"}
SCALARS = {"double": "Double", "float": "Float", "int32_t": "Int32", "uint32_t": "UInt32"}
FIXED_ARRAYS = {("sapm_iam", "b"): 6}
BOOL_PARAMS = {"backtrack"}
BULK_PREFIX = "bulk_"
NO_DETAIL = {"error_kind", "error_kind_name", "version", "note_text"}
PLAIN_ONLY_REASON = "The bulk calls are written by hand in Bulk.swift."


@dataclass(frozen=True)
class Param:
    """One C parameter."""

    ctype: str
    name: str


@dataclass(frozen=True)
class Func:
    """One C function of a header."""

    name: str
    ret: str
    params: tuple[Param, ...]
    n_in: int
    n_out: int


def camel(snake: str) -> str:
    """Return the lower camel case spelling of a snake case name."""
    head, *tail = snake.split("_")
    return head + "".join(part[:1].upper() + part[1:] for part in tail)


def upper_camel(snake: str) -> str:
    """Return the upper camel case spelling of a snake case name."""
    return "".join(part[:1].upper() + part[1:] for part in snake.split("_"))


def swift_ident(name: str) -> str:
    """Return a safe Swift identifier for a C parameter name."""
    text = camel(name)
    return f"`{text}`" if text in KEYWORDS else text


def parse_param(text: str) -> Param:
    """Split one C parameter into its type and name."""
    text = text.strip()
    match = re.match(r"^(.*?)(\w+)$", text)
    if match is None:
        message = f"cannot read the parameter: {text}"
        raise SystemExit(message)
    return Param(match[1].strip(), match[2])


def read_functions() -> list[Func]:
    """Read every function prototype of the C headers."""
    found = []
    pattern = re.compile(r"^(int32_t|const char \*)\s*rm_solar_(\w+)\((.*)\);$")
    for path in sorted(INCLUDE.glob("*.h")):
        counts = (0, 0)
        for line in path.read_text(encoding="utf-8").splitlines():
            note = re.match(r"^/\* (\d+) inputs, (\d+) outputs \*/$", line)
            if note:
                counts = (int(note[1]), int(note[2]))
            match = pattern.match(line)
            if not match:
                continue
            raw = [] if match[3] == "void" else match[3].split(", ")
            params = tuple(parse_param(p) for p in raw)
            found.append(Func(match[2], match[1].strip(), params, *counts))
    return found


def read_structs() -> list[tuple[str, list[tuple[str, str]]]]:
    """Read the one-line struct typedefs of the C headers (not the detail or bulk structs)."""
    found = []
    pattern = re.compile(r"^typedef struct (\w+) \{ (.*) \} \w+;$")
    for path in sorted(INCLUDE.glob("*.h")):
        for line in path.read_text(encoding="utf-8").splitlines():
            match = pattern.match(line)
            if not match or "[" in match[2] or match[1] == "rm_solar_error_detail":
                continue
            fields = []
            for item in filter(None, (p.strip() for p in match[2].split(";"))):
                ctype, name = item.rsplit(" ", 1)
                fields.append((ctype, name))
            found.append((match[1], fields))
    return found


def struct_name(ctype: str) -> str:
    """Return the Swift type name of a C struct type name."""
    base = ctype.removeprefix("rm_solar_").removeprefix("rm_")
    return upper_camel(base)


def swift_type(ctype: str) -> str:
    """Return the Swift type of a C scalar or struct type."""
    return SCALARS.get(ctype, "") or struct_name(ctype)


HAND_STRUCTS = ("rm_measured", "rm_measured_out", "rm_measured_f32", "rm_measured_out_f32")


def struct_source(cname: str, fields: list[tuple[str, str]]) -> list[str]:
    """Return the Swift lines of one result or input struct."""
    name = struct_name(cname)
    lines = [f"public struct {name}: Sendable, Equatable {{"]
    lines += [f"    public var {swift_ident(n)}: {swift_type(t)}" for t, n in fields]
    args = ", ".join(f"{swift_ident(n)}: {swift_type(t)}" for t, n in fields)
    lines.append(f"    public init({args}) {{")
    lines += [f"        self.{swift_ident(n)} = {swift_ident(n)}" for _, n in fields]
    lines.append("    }")
    lines.append(f"    init(_ c: {cname}) {{")
    for ctype, fname in fields:
        conv = f"{swift_type(ctype)}(c.{fname})"
        lines.append(f"        self.{swift_ident(fname)} = {conv}")
    lines += ["    }", f"    var c: {cname} {{", f"        {cname}("]
    parts = []
    for ctype, fname in fields:
        value = swift_ident(fname) + ("" if ctype in SCALARS else ".c")
        parts.append(f"            {fname}: {value}")
    lines += [",\n".join(parts), "        )", "    }", "}"]
    return lines


def types_source() -> str:
    """Return the Types.swift source."""
    lines = [HEADER.rstrip("\n"), "", "import CRiceMathSolar", ""]
    for cname, fields in read_structs():
        if cname in HAND_STRUCTS:
            continue
        lines += [*struct_source(cname, fields), ""]
    return "\n".join(lines)


MEASURED = """
/// A number with its standard deviation ({cname}).
public struct {name}: Sendable, Equatable {{
    public var value: {real}
    public var stdDev: {real}{extra_decl}
    public init(value: {real}, stdDev: {real}{extra_arg}) {{
        self.value = value
        self.stdDev = stdDev{extra_set}
    }}
    init(_ c: {cname}) {{
        self.init(value: c.value, stdDev: c.std_dev{extra_c})
    }}
    var c: {cname} {{
        {cname}(value: value, std_dev: stdDev{extra_to})
    }}
}}
"""


def measured_source() -> str:
    """Return the Swift lines of the four measured number types."""
    text = []
    for cname in HAND_STRUCTS:
        real = "Float" if cname.endswith("_f32") else "Double"
        with_note = "_out" in cname
        text.append(MEASURED.format(
            cname=cname, name=struct_name(cname), real=real,
            extra_decl="\n    public var note: Int32" if with_note else "",
            extra_arg=", note: Int32 = 0" if with_note else "",
            extra_set="\n        self.note = note" if with_note else "",
            extra_c=", note: c.note" if with_note else "",
            extra_to=", note: note" if with_note else "",
        ))
    return "".join(text)


SUPPORT = """
import CRiceMathSolar

/// The kind of a failed call.
public enum ErrorKind: Int32, Sendable, Equatable {
    case invalidInput = 1
    case noValue = 2
    case nullPointer = 3
    case panic = 4
    case unknownError = 5
}

/// The error of a failed call.
public struct SolarError: Error, Sendable, Equatable, CustomStringConvertible {
    /// The kind of the error.
    public let kind: ErrorKind
    /// The status number of the C call.
    public let code: Int32
    /// The zero-based position of the argument, or nil.
    public let position: Int?
    /// The name of the field or the argument, or an empty text.
    public let field: String
    /// The reason in words.
    public let reason: String

    /// Makes an error for an argument that the wrapper itself refuses.
    public init(field: String, reason: String) {
        self.kind = .invalidInput
        self.code = 1
        self.position = nil
        self.field = field
        self.reason = reason
    }

    init(code: Int32, detail: rm_solar_error_detail) {
        self.kind = ErrorKind(rawValue: code & 255) ?? .unknownError
        self.code = code
        self.position = code >= 256 ? Int(code >> 8) - 1 : nil
        self.field = fixedText(detail.field)
        self.reason = fixedText(detail.reason)
    }

    public var description: String {
        "\\(kind): \\(field)" + (reason.isEmpty ? "" : " (\\(reason))")
    }
}

func fixedText<T>(_ value: T) -> String {
    withUnsafeBytes(of: value) { raw in
        let bytes = raw.prefix { $0 != 0 }
        return String(decoding: bytes, as: UTF8.self)
    }
}

func check(_ code: Int32, _ detail: rm_solar_error_detail) throws {
    if code != 0 { throw SolarError(code: code, detail: detail) }
}

func text(_ pointer: UnsafePointer<CChar>?) -> String {
    pointer.map { String(cString: $0) } ?? ""
}

/// The kind of a note of a measured result.
public enum NoteKind: Int32, Sendable, Equatable {
    case none = 0
    case nearLimit = 1
    case unavailable = 2
}

/// Returns the kind of a note. A note is the kind plus 256 times the input position plus 1.
public func noteKind(_ note: Int32) -> NoteKind {
    NoteKind(rawValue: note & 255) ?? .none
}

/// Returns the zero-based input position of a note, or nil.
public func notePosition(_ note: Int32) -> Int? {
    note >= 256 ? Int(note >> 8) - 1 : nil
}

/// The result of a call that takes arrays of values with their standard deviations.
public struct PropagateResult: Sendable, Equatable {
    /// The value of each output.
    public var value: [Double]
    /// The standard deviation of each output.
    public var stdDev: [Double]
    /// The note of each output.
    public var note: [Int32]
    /// The gradient (outputs by inputs, row-major), or nil when it was not asked for.
    public var gradient: [Double]?
}

/// Returns the version of the C library.
public func version() -> String {
    text(rm_solar_version())
}

/// Returns the kind number of a status number.
public func errorKindNumber(_ code: Int32) -> Int32 {
    rm_solar_error_kind(code)
}

/// Returns the name of the kind of a status number.
public func errorKindName(_ code: Int32) -> String {
    text(rm_solar_error_kind_name(code))
}

/// Returns the words for a note of a measured result.
public func noteText(_ note: Int32) -> String {
    text(rm_solar_note_text(note))
}
"""


def support_source() -> str:
    """Return the Support.swift source."""
    return HEADER + SUPPORT + measured_source()


def classify(func: Func) -> tuple[str, str]:
    """Return the Swift name and the form of a C function."""
    name = func.name
    forms = (("_propagate", "propagate"), ("_f32_u", "measured32"), ("_u", "measured"),
             ("_f32", "float"))
    for suffix, form in forms:
        if name.endswith(suffix):
            return camel(name.removesuffix(suffix)), form
    return camel(name), "double"


def param_decl(func: Func, param: Param, ctx: list[Param]) -> tuple[str, str, list[str]]:
    """Return the Swift parameter, the call text and the lines before the call."""
    ident = swift_ident(param.name)
    ctype = param.ctype
    fixed = FIXED_ARRAYS.get((func.name, param.name))
    if ctype.startswith("const ") and ctype.endswith("*"):
        base = ctype[6:-1].strip()
        if base in ("double", "float"):
            real = SCALARS[base]
            return _array_param(func, param, ctx, (ident, real, fixed))
        struct = struct_name(base)
        return f"{ident}: {struct}", f"&c_{param.name}", [f"var c_{param.name} = {ident}.c"]
    if param.name in BOOL_PARAMS:
        return f"{ident}: Bool", f"({ident} ? 1 : 0)", []
    if ctype in SCALARS:
        return f"{ident}: {SCALARS[ctype]}", ident, []
    return f"{ident}: {struct_name(ctype)}", f"{ident}.c", []


def _array_param(
    func: Func, param: Param, ctx: list[Param], info: tuple[str, str, int | None],
) -> tuple[str, str, list[str]]:
    """Return the declaration of an array parameter."""
    ident, real, fixed = info
    pre = []
    if fixed is not None:
        pre.append(
            f'guard {ident}.count == {fixed} else {{ throw SolarError(field: "{param.name}", '
            f'reason: "{param.name} needs {fixed} numbers") }}')
    elif any(p.name == param.name + "_len" for p in ctx):
        pre.append("")
    del func
    return f"{ident}: [{real}]", ident, [p for p in pre if p]


def out_source(out: Param) -> tuple[str, str, str]:
    """Return the result type, the first lines and the return expression of an out parameter."""
    base = out.ctype.rstrip("*").strip()
    if base in ("double", "float"):
        return SCALARS[base], f"var out: {SCALARS[base]} = 0", "out"
    return struct_name(base), f"var out = {base}()", f"{struct_name(base)}(out)"


def call_arguments(func: Func, ins: list[Param]) -> tuple[list[str], list[str], list[str]]:
    """Return the Swift parameters, the call arguments and the lines before the call."""
    decls: list[str] = []
    args: list[str] = []
    pre: list[str] = []
    skip = {p.name for p in ins if p.name.endswith("_len")}
    for param in ins:
        if param.name in skip:
            args.append(f"UInt32(truncatingIfNeeded: {swift_ident(param.name[:-4])}.count)")
            continue
        decl, arg, lines = param_decl(func, param, ins)
        decls.append(decl)
        args.append(arg)
        pre += lines
    return decls, args, pre


def plain_source(func: Func) -> list[str]:
    """Return the Swift lines of a plain, float or measured wrapper."""
    name, _ = classify(func)
    out = next(p for p in func.params if p.name == "out")
    ins = [p for p in func.params if p.name not in ("out", "detail")]
    decls, args, pre = call_arguments(func, ins)
    ret, first, result = out_source(out)
    lines = [f"/// Calls `rm_solar_{func.name}`.",
             f"public func {name}({', '.join(decls)}) throws -> {ret} {{"]
    lines += [f"    {line}" for line in pre]
    lines += [f"    {first}", "    var detail = rm_solar_error_detail()"]
    call = ", ".join([*args, "&out", "&detail"])
    lines += [f"    let code = rm_solar_{func.name}({call})", "    try check(code, detail)",
              f"    return {result}", "}"]
    return lines


def propagate_source(func: Func) -> list[str]:
    """Return the Swift lines of a propagate wrapper."""
    name, _ = classify(func)
    extra = [p for p in func.params if p.name in BOOL_PARAMS]
    extra_decl = "".join(f"{swift_ident(p.name)}: Bool, " for p in extra)
    extra_arg = "".join(f"({swift_ident(p.name)} ? 1 : 0), " for p in extra)
    n_in, n_out = func.n_in, func.n_out
    arguments = f"value: [Double], stdDev: [Double], corr: [Double]? = nil, {extra_decl}"
    lines = [
        f"/// Calls `rm_solar_{func.name}`: {n_in} inputs, {n_out} outputs.",
        f"public func {name}Propagate({arguments}wantGradient: Bool = false) throws"
        " -> PropagateResult {",
        f"    try checkPropagate(value, stdDev, corr, inputs: {n_in})",
        f"    var outValue = [Double](repeating: 0, count: {n_out})",
        f"    var outStd = [Double](repeating: 0, count: {n_out})",
        f"    var outNote = [Int32](repeating: 0, count: {n_out})",
        f"    var grad = [Double](repeating: 0, count: {n_in * n_out})",
        "    var detail = rm_solar_error_detail()",
        "    let code = grad.withUnsafeMutableBufferPointer { g in",
        f"        rm_solar_{func.name}(value, stdDev, corr, {extra_arg}&outValue, &outStd,",
        "            &outNote, wantGradient ? g.baseAddress : nil, &detail)",
        "    }",
        "    try check(code, detail)",
        "    return PropagateResult(value: outValue, stdDev: outStd, note: outNote,",
        "        gradient: wantGradient ? grad : nil)",
        "}",
    ]
    return lines


CHECK_PROPAGATE = """
func checkPropagate(_ value: [Double], _ stdDev: [Double], _ corr: [Double]?,
                    inputs: Int) throws {
    if value.count != inputs {
        throw SolarError(field: "value", reason: "value needs \\(inputs) numbers")
    }
    if stdDev.count != inputs {
        throw SolarError(field: "std_dev", reason: "std_dev needs \\(inputs) numbers")
    }
    if let corr, corr.count != inputs * inputs {
        throw SolarError(field: "corr", reason: "corr needs \\(inputs * inputs) numbers")
    }
}
"""


def dispatch_source(funcs: list[Func]) -> list[str]:
    """Return the Swift lines of the call by C name for the propagate functions."""
    lines = [
        "/// Calls a propagate function by the C name of the plain function (for example"
        " `ross_temperature`).",
        "public func propagateByName(_ name: String, value: [Double], stdDev: [Double],",
        "                            corr: [Double]? = nil, backtrack: Bool = false,",
        "                            wantGradient: Bool = false) throws -> PropagateResult {",
        "    switch name {",
    ]
    for func in funcs:
        base = func.name.removesuffix("_propagate")
        extra = "backtrack: backtrack, " if any(p.name in BOOL_PARAMS for p in func.params) else ""
        lines += [
            f'    case "{base}":',
            f"        return try {camel(base)}Propagate(value: value, stdDev: stdDev, corr: corr,",
            f"            {extra}wantGradient: wantGradient)",
        ]
    lines += ['    default:', '        throw SolarError(field: "name", reason: "unknown function")',
              "    }", "}"]
    return lines


def file_source(title: str, funcs: list[Func], extra: str = "") -> str:
    """Return the source of one wrapper file."""
    lines = [HEADER.rstrip("\n"), "", "import CRiceMathSolar", ""]
    for func in funcs:
        form = classify(func)[1]
        body = propagate_source(func) if form == "propagate" else plain_source(func)
        lines += [*body, ""]
    del title
    return "\n".join(lines) + extra


def split_functions() -> tuple[list[Func], list[Func], list[Func]]:
    """Return the plain, the measured and the propagate functions with a status number."""
    plain, measured, propagate = [], [], []
    for func in read_functions():
        if func.name in NO_DETAIL or func.name.startswith(BULK_PREFIX):
            continue
        form = classify(func)[1]
        if form == "propagate":
            propagate.append(func)
        elif form.startswith("measured"):
            measured.append(func)
        else:
            plain.append(func)
    return plain, measured, propagate


def tsv_source() -> str:
    """Return the list of C functions that have no Swift call (none when all are written)."""
    return "".join(f"{name}\t{reason}\n" for name, reason in EXTRA_REASONS.items())


# The C functions that the package leaves out: none today.
EXTRA_REASONS: dict[str, str] = {}


def load_checker() -> types.ModuleType:
    """Load the page checker module for its parsing functions."""
    sys.path.insert(0, str(ROOT / "tools"))
    return importlib.import_module("check_pages")


def short(text: str) -> str:
    """Return the first sentence of a text, without a pipe."""
    first = re.split(r"(?<=[a-z0-9)`])\.(?:\s|$)", text.strip(), maxsplit=1)[0]
    return first.replace("|", "/").replace("\n", " ").strip()


def table_inputs(body: str) -> str:
    """Return the inputs of a catalog entry with their units."""
    items = []
    for name, text in re.findall(r"^- `(\w+)`: (.*)$", body, re.MULTILINE):
        items.append(f"`{camel(name)}` ({text.split(';')[0].strip()})")
    return ", ".join(items) if items else "none"


def table_result(body: str) -> str:
    """Return the result text of a catalog entry."""
    found = re.search(r"^\*\*Result:\*\* (.*)$", body, re.MULTILINE)
    return short(found[1]) if found else "see the function"


def forms_text(name: str, forms: set[str]) -> str:
    """Return the words for the forms of a function."""
    words = ["`Double`"]
    if "float" in forms:
        words.append("`Float`")
    if "measured" in forms:
        words.append("`Measured` (value and standard deviation in, `MeasuredOut` with a note out)")
    if "propagate" in forms:
        words.append(f"`{name}Propagate` (arrays)")
    return ", ".join(words)


def function_rows(checker: types.ModuleType) -> list[str]:
    """Return the table lines, one for each function."""
    text = (ROOT / "docs/pages/functions.md").read_text(encoding="utf-8")
    entries = {checker.normal(n): b for n, b in checker.sections(text)}
    groups: dict[str, set[str]] = {}
    plain, measured, propagate = split_functions()
    for func in plain + measured + propagate:
        name, form = classify(func)
        groups.setdefault(name, set()).add("measured" if form.startswith("measured") else form)
    rows = []
    for name in sorted(groups):
        body = entries.get(checker.normal(name), "")
        inputs = table_inputs(body) if body else "see the function"
        result = table_result(body) if body else "see the function"
        rows.append(f"| `{name}` | {inputs} | {result} | {forms_text(name, groups[name])} |")
    return rows


BULK_ROWS = (
    ("bulkFunctionID", "Finds the number of a bulk function from the name of the plain function."),
    ("bulkCall", "Runs one function on many rows of `Double` (the batch form)."),
    ("bulkCallF32", "Runs one function on many rows of `Float` (the batch form)."),
    ("bulkCallStats", "Runs one function on many rows of `Double` and also gives a summary."),
    ("bulkCallStatsF32", "Runs one function on many rows of `Float` and also gives a summary."),
    ("bulkStatsMerge", "Adds the summary of one chunk of rows to the summary of another."),
)


def page_block() -> str:
    """Return the generated part of the page."""
    checker = load_checker()
    lines = [BEGIN, "", "## Function table", "",
             "Each name is a function of the module `RiceMathSolar`. The `Float` form takes `Float`"
             " inputs and gives a `Float` result. The `Measured` form takes a value and a standard"
             " deviation for each input.", "",
             "| Function | Inputs | Result | Forms |", "| --- | --- | --- | --- |"]
    lines += function_rows(checker)
    lines += ["", "## Bulk calls", "", "| Function | What it does |", "| --- | --- |"]
    lines += [f"| `{n}` | {d} |" for n, d in BULK_ROWS]
    lines += ["", "## Functions", ""]
    have = {checker.normal(classify(f)[0]) for f in split_functions()[0]}
    text = (ROOT / "docs/pages/functions.md").read_text(encoding="utf-8")
    for name, body in checker.sections(text):
        key = checker.normal(name)
        if key in have:
            plain = checker.plain(body)
            lines += [f"### {camel(name)}", "", f"**In plain words:** {plain}", ""]
    gaps = sorted(n for n in checker.public_names(ROOT) if checker.normal(n) not in have)
    if gaps:
        lines += [f"Not in this language: {', '.join(gaps)}", ""]
    lines.append(END)
    return "\n".join(lines)


def replace_block(page: str, block: str) -> str:
    """Return the page with the generated block replaced."""
    start = page.index(BEGIN)
    end = page.index(END) + len(END)
    return page[:start] + block + page[end:]


def outputs() -> dict[pathlib.Path, str]:
    """Return the text of each file that the generator owns."""
    plain, measured, propagate = split_functions()
    files = {
        OUT / "Support.swift": support_source(),
        OUT / "Types.swift": types_source() + "\n",
        OUT / "Solar.swift": file_source("Solar", plain),
        OUT / "Measured.swift": file_source("Measured", measured),
        OUT / "Propagate.swift": file_source(
            "Propagate", propagate, CHECK_PROPAGATE + "\n" + "\n".join(dispatch_source(propagate))
            + "\n"),
        TSV: tsv_source(),
    }
    if PAGE.is_file() and BEGIN in PAGE.read_text(encoding="utf-8"):
        files[PAGE] = replace_block(PAGE.read_text(encoding="utf-8"), page_block())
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
                print(f"gen_swift: {path.relative_to(ROOT)} differs; run tools/gen_swift.py")
                bad = 1
        elif have != text:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
    return bad


if __name__ == "__main__":
    sys.exit(main())
