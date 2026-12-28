"""Write the PHP declarations, the wrapper classes, the function table and the list of gaps.

The C headers in capi/include are the input. Run it without an option to write the files, or with
--check to fail when a file differs from what it would write.
"""
import argparse
import importlib
import pathlib
import re
import sys
import types
from dataclasses import dataclass

ROOT = pathlib.Path(__file__).resolve().parent.parent
HEADERS = ("ricemath_solar.h", "ricemath_solar_bulk.h", "ricemath_solar_uncertain.h")
SRC = ROOT / "php/src"
PAGE = ROOT / "php/README.md"
TSV = ROOT / "php/not-in-this-package.tsv"
BEGIN = "<!-- functions:begin -->"
END = "<!-- functions:end -->"
PREFIX = "rm_solar_"
SCALARS = {
    "double": "float", "float": "float", "int32_t": "int", "uint32_t": "int", "uint64_t": "int",
}
HAND_WRITTEN = {"bulk_function_id", "bulk_call", "bulk_call_f32", "bulk_call_stats",
                "bulk_call_stats_f32", "bulk_stats_merge"}
NOT_WRAPPED = {"rm_solar_error_detail", "rm_solar_summary", "rm_solar_limit",
               "rm_solar_histogram", "rm_solar_bulk_stats"}
PHP_HEAD = (
    "<?php\n"
    "// DO NOT EDIT: written by tools/gen_php.py from the C headers.\n"
    "// Change the headers or the generator, then run the generator again.\n"
    "\n"
    "declare(strict_types=1);\n"
    "\n"
    "namespace RiceMath\\Solar;\n"
)


@dataclass(frozen=True)
class Param:
    """One parameter of a C function."""

    ctype: str
    name: str


@dataclass(frozen=True)
class Func:
    """One C function of the headers."""

    name: str
    ret: str
    params: tuple[Param, ...]


@dataclass(frozen=True)
class Struct:
    """One C structure type."""

    name: str
    text: str
    fields: tuple[Param, ...]


def camel(snake: str) -> str:
    """Return the lower camel case spelling of a snake case name."""
    head, *tail = snake.split("_")
    return head + "".join(part[:1].upper() + part[1:] for part in tail)


def upper_camel(snake: str) -> str:
    """Return the upper camel case spelling of a snake case name."""
    return "".join(part[:1].upper() + part[1:] for part in snake.split("_"))


def clean(text: str) -> str:
    """Remove comments, preprocessor lines and the extern block of a header."""
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.DOTALL)
    text = re.sub(r"^\s*#.*$", "", text, flags=re.MULTILINE)
    text = re.sub(r'^extern "C" \{$', "", text, flags=re.MULTILINE)
    return re.sub(r"^\}$", "", text, flags=re.MULTILINE)


def split_param(text: str) -> Param:
    """Split a C parameter or field into its type and its name."""
    match = re.match(r"^(.*?)(\w+(?:\[\d+\])?)$", text.strip())
    if match is None:
        message = f"cannot read the C parameter: {text}"
        raise SystemExit(message)
    return Param(" ".join(match[1].split()), match[2])


def parse_fields(body: str) -> tuple[Param, ...]:
    """Read the fields of a structure body, one field for each name."""
    fields = []
    for item in filter(None, (s.strip() for s in body.split(";"))):
        first, *others = (s.strip() for s in item.split(","))
        head = split_param(first)
        fields.append(head)
        base = head.ctype.rstrip("* ")
        fields.extend(Param(base, name) for name in others)
    return tuple(fields)


def parse_header(text: str) -> tuple[list[Struct], list[Func]]:
    """Read the structures and the functions of one header."""
    text = clean(text)
    structs = []
    pattern = re.compile(r"typedef struct (\w+)?\s*\{(.*?)\}\s*(\w+);", re.DOTALL)
    for match in pattern.finditer(text):
        body = " ".join(match[2].split())
        tag = f"{match[1]} " if match[1] else ""
        line = f"typedef struct {tag}{{ {body} }} {match[3]};"
        structs.append(Struct(match[3], line, parse_fields(match[2])))
    funcs = []
    for statement in pattern.sub("", text).split(";"):
        found = re.match(r"^\s*(.*?)\b" + PREFIX + r"(\w+)\((.*)\)\s*$", statement, re.DOTALL)
        if found is None:
            continue
        raw = found[3].strip()
        params = () if raw == "void" else tuple(split_param(p) for p in raw.split(","))
        funcs.append(Func(found[2], " ".join(found[1].split()), params))
    return structs, funcs


def read_headers() -> tuple[list[Struct], list[Func]]:
    """Read the three headers; each structure comes one time."""
    structs: dict[str, Struct] = {}
    funcs: dict[str, Func] = {}
    for name in HEADERS:
        found_structs, found_funcs = parse_header(
            (ROOT / "capi/include" / name).read_text(encoding="utf-8"))
        for struct in found_structs:
            structs.setdefault(struct.name, struct)
        for func in found_funcs:
            funcs.setdefault(func.name, func)
    return list(structs.values()), list(funcs.values())


def declarations_source(structs: list[Struct], funcs: list[Func]) -> str:
    """Return the text of declarations.h."""
    lines = ["/* DO NOT EDIT: written by tools/gen_php.py from the C headers. */"]
    lines += [s.text for s in structs]
    for func in funcs:
        params = ", ".join(f"{p.ctype}{'' if p.ctype.endswith('*') else ' '}{p.name}"
                           for p in func.params) or "void"
        lines.append(f"{func.ret} {PREFIX}{func.name}({params});")
    return "\n".join(lines) + "\n"


def class_name(ctype: str) -> str:
    """Return the PHP class name of a C structure type."""
    base = re.sub(r"^rm_(solar_)?", "", ctype.replace("const ", "").strip(" *"))
    return upper_camel(base.removesuffix("_f32"))


def scalar_php(ctype: str) -> str:
    """Return the PHP type of a C scalar type, or an empty text."""
    return SCALARS.get(ctype.replace("const ", "").strip(), "")


def field_php(ctype: str) -> str:
    """Return the PHP type of a structure field."""
    return scalar_php(ctype) or class_name(ctype)


def wrapped_structs(structs: list[Struct]) -> list[Struct]:
    """Return the structures that get a PHP class, without the f32 duplicates."""
    seen: set[str] = set()
    out = []
    for struct in structs:
        odd = any("*" in f.ctype or "[" in f.name for f in struct.fields)
        if struct.name in NOT_WRAPPED or odd:
            continue
        name = class_name(struct.name)
        if name not in seen:
            seen.add(name)
            out.append(struct)
    return out


def struct_class(struct: Struct) -> list[str]:
    """Return the PHP lines of the class of one structure."""
    fields = [(camel(f.name), f.name, field_php(f.ctype), scalar_php(f.ctype) == "")
              for f in struct.fields]
    lines = [f"final readonly class {class_name(struct.name)}", "{",
             "    public function __construct("]
    lines += [f"        public {php} ${prop}," for prop, _, php, _ in fields]
    lines += ["    ) {", "    }", "",
              "    /** Write the fields into a C structure. */",
              "    public function fillC(\\FFI\\CData $c): void", "    {"]
    for prop, c_name, _, nested in fields:
        lines.append(f"        $this->{prop}->fillC($c->{c_name});" if nested
                     else f"        $c->{c_name} = $this->{prop};")
    lines += ["    }", "", "    /** Read the fields of a C structure. */",
              "    public static function fromC(\\FFI\\CData $c): self", "    {",
              "        return new self("]
    for _, c_name, php, nested in fields:
        lines.append(f"            {php}::fromC($c->{c_name})," if nested
                     else f"            $c->{c_name},")
    lines += ["        );", "    }"]
    if any(f.name == "note" for f in struct.fields):
        lines += ["", "    /** Return the text of the note; an empty text for no note. */",
                  "    public function noteText(): string", "    {",
                  "        return $this->note === 0 ? '' : Solar::noteText($this->note);",
                  "    }"]
    return [*lines, "}", ""]


def types_source(structs: list[Struct]) -> str:
    """Return the PHP file with the result and input classes."""
    lines = [PHP_HEAD]
    for struct in wrapped_structs(structs):
        lines += struct_class(struct)
    return "\n".join(lines).rstrip("\n") + "\n"


def php_name(name: str) -> str:
    """Return the PHP method name of a C function name."""
    for suffix, tail in (("_f32_u", "F32Measured"), ("_u", "Measured"), ("_f32", "F32"),
                         ("_propagate", "Propagate")):
        if name.endswith(suffix):
            return camel(name.removesuffix(suffix)) + tail
    return camel(name)


def base_name(name: str) -> str:
    """Return the C name of the plain function of a C function name."""
    for suffix in ("_f32_u", "_u", "_f32", "_propagate"):
        if name.endswith(suffix):
            return name.removesuffix(suffix)
    return name


def form_of(name: str) -> str:
    """Return the form of a function: plain, f32, measured, f32_measured or propagate."""
    for suffix, form in (("_f32_u", "f32_measured"), ("_u", "measured"), ("_f32", "f32"),
                         ("_propagate", "propagate")):
        if name.endswith(suffix):
            return form
    return "plain"


@dataclass
class Piece:
    """The PHP parameter, the set-up lines and the C argument of one C parameter."""

    php_param: str
    prelude: list[str]
    arg: str


def piece(param: Param) -> Piece:
    """Return the conversion of one input parameter."""
    var = "$" + camel(param.name)
    ctype = param.ctype.replace("const ", "").strip()
    if param.name.endswith("_len") and ctype == "uint32_t":
        return Piece("", [], f"count(${camel(param.name.removesuffix('_len'))})")
    if scalar_php(ctype):
        return Piece(f"{scalar_php(ctype)} {var}", [], var)
    if ctype.endswith("*"):
        base = ctype[:-1].strip()
        if base in SCALARS:
            line = f"$c_{param.name} = Library::array('{base}', {var});"
            return Piece(f"array {var}", [line], f"$c_{param.name}")
        cls = class_name(base)
        lines = [f"$c_{param.name} = $f->new('{base}');", f"{var}->fillC($c_{param.name});"]
        return Piece(f"{cls} {var}", lines, f"\\FFI::addr($c_{param.name})")
    lines = [f"$c_{param.name} = $f->new('{ctype}');", f"{var}->fillC($c_{param.name});"]
    return Piece(f"{class_name(ctype)} {var}", lines, f"$c_{param.name}")


def outputs_of(func: Func, by_name: dict[str, Func]) -> int:
    """Return the number of results of the plain function of a propagate function."""
    plain = by_name[base_name(func.name)]
    out = next(p for p in plain.params if p.name == "out")
    base = out.ctype.rstrip("* ")
    if base in SCALARS:
        return 1
    return len(STRUCTS[base].fields)


STRUCTS: dict[str, Struct] = {}


def propagate_method(func: Func, by_name: dict[str, Func]) -> tuple[str, list[str]]:
    """Return the signature and the body lines of a propagate method."""
    plain = by_name[base_name(func.name)]
    reals = [p for p in plain.params if p.ctype == "double"]
    extras = [p for p in plain.params if p.ctype in ("int32_t", "uint32_t")]
    params = ["array $values", "array $stdDevs"]
    params += [f"int ${camel(p.name)}" for p in extras]
    params += ["?array $corr = null", "bool $gradient = false"]
    extra = ", ".join(f"${camel(p.name)}" for p in extras)
    signature = f"({', '.join(params)}): PropagateResult"
    call = f"Propagate::call('{PREFIX}{func.name}', {len(reals)}, {outputs_of(func, by_name)}"
    body = [f"return {call}, $values, $stdDevs, $corr, $gradient, [{extra}]);"]
    return signature, body


def status_method(func: Func) -> tuple[str, list[str]]:
    """Return the signature and the body lines of a method that writes a result."""
    inputs = func.params[:-2]
    out = func.params[-2]
    pieces = [piece(p) for p in inputs]
    out_base = out.ctype.rstrip("* ")
    scalar = scalar_php(out_base)
    result = scalar or class_name(out_base)
    params = ", ".join(p.php_param for p in pieces if p.php_param)
    body = ["$f = Library::ffi();"]
    for each in pieces:
        body += each.prelude
    args = ", ".join([*(p.arg for p in pieces), "\\FFI::addr($out)", "\\FFI::addr($detail)"])
    body += [f"$out = $f->new('{out_base}');", "$detail = $f->new('rm_solar_error_detail');",
             f"$code = $f->{PREFIX}{func.name}({args});", "if ($code !== 0) {",
             "    throw SolarException::fromDetail($code, $detail);", "}",
             "return $out->cdata;" if scalar else f"return {result}::fromC($out);"]
    return f"({params}): {result}", body


def direct_method(func: Func) -> tuple[str, list[str]]:
    """Return the signature and the body lines of a method with no status."""
    pieces = [piece(p) for p in func.params]
    params = ", ".join(p.php_param for p in pieces if p.php_param)
    call = f"Library::ffi()->{PREFIX}{func.name}({', '.join(p.arg for p in pieces)})"
    if "char" in func.ret:
        return f"({params}): string", [f"return {call};"]
    return f"({params}): int", [f"return {call};"]


def method_lines(func: Func, by_name: dict[str, Func]) -> tuple[list[str], str]:
    """Return the PHP lines of one wrapper method and its signature."""
    if func.name.endswith("_propagate"):
        signature, body = propagate_method(func, by_name)
    elif func.params and func.params[-1].name == "detail":
        signature, body = status_method(func)
    else:
        signature, body = direct_method(func)
    name = php_name(func.name)
    lines = [f"    /** Call the C function `{PREFIX}{func.name}`. */",
             f"    public static function {name}{signature}", "    {"]
    lines += [("        " + line).rstrip() for line in body]
    return [*lines, "    }", ""], f"{name}{signature}"


def solar_source(funcs: list[Func]) -> tuple[str, dict[str, str]]:
    """Return the Solar class file and the signature of each method."""
    by_name = {f.name: f for f in funcs}
    lines = [PHP_HEAD, "/** One static method for each C function of the three headers. */",
             "final class Solar", "{"]
    signatures: dict[str, str] = {}
    for func in funcs:
        if func.name in HAND_WRITTEN:
            continue
        method, signature = method_lines(func, by_name)
        if php_name(func.name) in signatures:
            message = f"two C functions give the PHP name {php_name(func.name)}"
            raise SystemExit(message)
        signatures[func.name] = signature
        lines += method
    return "\n".join(lines).rstrip("\n") + "\n}\n", signatures


def load_checker() -> types.ModuleType:
    """Load the page checker module for its parsing functions."""
    sys.path.insert(0, str(ROOT / "tools"))
    return importlib.import_module("check_pages")


def short(text: str) -> str:
    """Return the first sentence of a text, without a pipe."""
    first = re.split(r"(?<=[a-z0-9)`])\.(?:\s|$)", text.strip(), maxsplit=1)[0]
    return first.replace("|", "/").replace("\n", " ").strip()


def table_inputs(body: str, names: list[str]) -> str:
    """Return the inputs of a catalog entry with their units."""
    items = []
    for name, text in re.findall(r"^- `(\w+)`: (.*)$", body, re.MULTILINE):
        unit = text.split(";")[0].strip().rstrip(":")
        items.append(f"`${camel(name)}` ({unit})")
    return ", ".join(items) if items else ", ".join(f"`${n}`" for n in names) or "none"


def table_result(body: str) -> str:
    """Return the result text of a catalog entry."""
    found = re.search(r"^\*\*Result:\*\* (.*)$", body, re.MULTILINE)
    return short(found[1]) if found else "see the function"


@dataclass
class Group:
    """The functions that share one plain function."""

    key: str
    funcs: list[Func]

    @property
    def title(self) -> str:
        """Return the page title of the group."""
        return camel(self.key)


def groups_of(funcs: list[Func]) -> list[Group]:
    """Group the wrapped functions by plain function."""
    groups: dict[str, Group] = {}
    for func in funcs:
        if func.name in HAND_WRITTEN:
            continue
        key = base_name(func.name)
        groups.setdefault(key, Group(key, [])).funcs.append(func)
    return [g for g in groups.values() if any(form_of(f.name) == "plain" for f in g.funcs)]


def forms_text(group: Group) -> str:
    """Return the words for the forms of a function."""
    words = {"plain": "", "f32": " (single precision)",
             "measured": " (value and standard deviation)",
             "f32_measured": " (single precision, value and standard deviation)",
             "propagate": " (arrays)"}
    return ", ".join(f"`{php_name(f.name)}`{words[form_of(f.name)]}" for f in group.funcs)


def group_input_names(group: Group) -> list[str]:
    """Return the PHP names of the inputs of the plain function."""
    plain = next(f for f in group.funcs if form_of(f.name) == "plain")
    return [camel(p.name) for p in plain.params[:-2] if not p.name.endswith("_len")]


def group_row(group: Group, body: str) -> str:
    """Return the table line of one group."""
    inputs = table_inputs(body, group_input_names(group))
    result = table_result(body) if body else "see the section of the function"
    return f"| `{group.title}` | {inputs} | {result} | {forms_text(group)} |"


def group_section(group: Group, body: str, checker: types.ModuleType,
                  signatures: dict[str, str]) -> str:
    """Return the page section of one group."""
    out = [f"### {group.title}", ""]
    if body and checker.plain(body):
        out += [f"**In plain words:** {checker.plain(body)}", ""]
    out += ["Calls:", "", "```php"]
    out += [f"Solar::{signatures[f.name]}" for f in group.funcs] + ["```", ""]
    return "\n".join(out)


def bulk_rows(funcs: list[Func]) -> list[str]:
    """Return the table lines of the bulk calls and check that the class has them."""
    text = (SRC / "Bulk.php").read_text(encoding="utf-8")
    rows = []
    for func in funcs:
        if func.name not in HAND_WRITTEN:
            continue
        method = camel(func.name.removeprefix("bulk_"))
        if f"public static function {method}(" not in text:
            message = f"php/src/Bulk.php has no method {method}"
            raise SystemExit(message)
        rows.append(f"| `Bulk::{method}` | `{PREFIX}{func.name}` |")
    return rows


def batch_rows() -> list[str]:
    """Return the table lines of the batch functions of the Rust crate."""
    names: set[str] = set()
    for path in sorted((ROOT / "src").glob("*.rs")):
        names.update(re.findall(r"^pub fn (\w+_batch\w*)", path.read_text(encoding="utf-8"),
                                re.MULTILINE))
    fixed = {
        "call_batch": "Bulk::call", "call_batch_f32": "Bulk::callF32",
        "call_batch_stats": "Bulk::callStats", "call_batch_stats_f32": "Bulk::callStatsF32",
    }
    rows = []
    for name in sorted(names):
        if name in fixed:
            rows.append(f"| `{name}` | `{fixed[name]}` |")
        else:
            plain = name.removesuffix("_batch")
            rows.append(f"| `{name}` | `Bulk::call('{plain}', $inputs, $rows)` |")
    rows.append("| `function_by_id`, `function_by_name` | `Bulk::functionId` |")
    return rows


def page_block(funcs: list[Func], signatures: dict[str, str]) -> str:
    """Return the generated part of the page."""
    checker = load_checker()
    text = (ROOT / "docs/pages/functions.md").read_text(encoding="utf-8")
    entries = {checker.normal(n): b for n, b in checker.sections(text)}
    groups = groups_of(funcs)
    intro = ("Each name is a static method of the class `RiceMath\\Solar\\Solar`. A name that "
             "ends in `F32` takes and gives single precision numbers. A name that ends in "
             "`Measured` takes a `Measured` object (value and standard deviation) for each "
             "input and gives an object that has a standard deviation and a note. A name that "
             "ends in `Propagate` takes arrays.")
    lines = [BEGIN, "", "## Function table", "", intro, "",
             "| Function | Inputs | Result | Forms |", "| --- | --- | --- | --- |"]
    rows = []
    sections = []
    for group in groups:
        body = entries.get(checker.normal(group.key), "")
        rows.append(group_row(group, body))
        sections.append(group_section(group, body, checker, signatures))
    lines += rows
    lines += ["", "## Table of the bulk calls", "", "| Method | C function |", "| --- | --- |"]
    note = "These batch functions of the Rust crate are done by the bulk calls:"
    lines += [*bulk_rows(funcs), "", note, "", "| Rust function | PHP |", "| --- | --- |"]
    lines += [*batch_rows(), "", "## Functions", ""]
    lines += sections
    have = {checker.normal(g.key) for g in groups}
    gaps = sorted(n for n in checker.public_names(ROOT) if checker.normal(n) not in have)
    if gaps:
        lines += [f"Not in this language: {', '.join(gaps)}", ""]
    return "\n".join([*lines, END])


def replace_block(page: str, block: str) -> str:
    """Return the page with the generated block replaced."""
    start = page.index(BEGIN)
    end = page.index(END) + len(END)
    return page[:start] + block + page[end:]


def gaps_source(funcs: list[Func]) -> str:
    """Return the list of C functions that have no PHP call."""
    lines = []
    for func in funcs:
        out = func.params[-2:-1]
        bad = func.params and func.params[-1].name == "detail" and out and (
            out[0].name != "out" and not func.name.endswith("_propagate")
            and func.name not in HAND_WRITTEN)
        if bad:
            lines.append(f"{func.name}\tThe out parameter has a type that PHP does not read.\n")
    return "".join(lines)


def outputs() -> dict[pathlib.Path, str]:
    """Return the text of each file that the generator owns."""
    structs, funcs = read_headers()
    STRUCTS.update({s.name: s for s in structs})
    solar, signatures = solar_source(funcs)
    files = {
        SRC / "declarations.h": declarations_source(structs, funcs),
        SRC / "Types.php": types_source(structs),
        SRC / "Solar.php": solar,
        TSV: gaps_source(funcs),
    }
    files[PAGE] = replace_block(PAGE.read_text(encoding="utf-8"), page_block(funcs, signatures))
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
                print(f"gen_php: {path.relative_to(ROOT)} differs; run tools/gen_php.py")
                bad = 1
        elif have != text:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
    return bad


if __name__ == "__main__":
    sys.exit(main())
