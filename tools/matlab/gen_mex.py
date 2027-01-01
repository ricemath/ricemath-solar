"""Generate the MEX gateway table and the ricemath.solar wrappers from the C header.

Usage: python3 -I tools/matlab/gen_mex.py [--check | --list | --list-skipped]
No option: write matlab/generated/. --check: regenerate in memory, fail with a diff.
"""

import difflib
import re
import sys
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
HEADER = ROOT / "capi" / "include" / "ricemath_solar.h"
UNCERTAIN = ROOT / "capi" / "include" / "ricemath_solar_uncertain.h"
PROPAGATE = re.compile(
    r"^/\* (\d+) inputs, (\d+) outputs \*/\nint32_t rm_solar_(\w+)_propagate\(([^)]*)\);$",
    re.MULTILINE,
)
OUT = ROOT / "matlab" / "generated"
PKG = OUT / "+ricemath" / "+solar"
DECL = re.compile(r"^(?:int32_t|const char \*)\s*(rm_solar_\w+)\((.*)\);$")
STRUCT = re.compile(r"^typedef struct (\w+) \{(.*)\} \w+;$")
UNITS = {
    "ghi": "W/m^2",
    "dni": "W/m^2",
    "dhi": "W/m^2",
    "dni_extra": "W/m^2",
    "poa_global": "W/m^2",
    "clearsky_ghi": "W/m^2",
    "solar_constant": "W/m^2",
    "temp_air": "degrees Celsius",
    "wind_speed": "m/s",
    "pressure": "Pa",
    "jd": "days",
    "jd_0h_ut": "days",
    "hours_ut": "hours",
    "seconds": "s",
    "altitude": "m",
    "day_of_year": "days",
}
ANGLES = (
    "zenith",
    "azimuth",
    "tilt",
    "aoi",
    "latitude",
    "longitude",
    "declination",
    "hour_angle",
    "angle",
    "rotation",
)


@dataclass(frozen=True)
class Function:
    """One bound C function: Rust name, argument names and C types, result type, f32 export."""

    name: str
    args: tuple[str, ...]
    types: tuple[str, ...]
    out: str
    has32: bool
    slices: tuple[int, ...] = ()


def unit_of(function: str, argument: str) -> str:
    """Return the unit text of an argument."""
    if function == "delta_t" and argument == "year":
        return "decimal year, finite in [-2000, 6000]"
    if argument == "delta_t":
        return "degrees Celsius" if function.startswith("sandia_cell") else "s"
    if argument in UNITS:
        return UNITS[argument]
    if any(argument.endswith(word) or argument.startswith(word) for word in ANGLES):
        return "degrees"
    return "dimensionless, see docs/c-api.md"


def parse(
    text: str,
) -> tuple[dict[str, list[str]], list[Function], list[tuple[str, str]]]:
    """Return the result structs, the bound functions and the skipped ones with a reason."""
    structs: dict[str, list[str]] = {}
    bound: list[Function] = []
    skipped: list[tuple[str, str]] = []
    for line in text.splitlines():
        match = STRUCT.match(line)
        if match:
            fields = [f.strip().rsplit(" ", 1)[1] for f in match.group(2).split(";") if f.strip()]
            structs[match.group(1)] = [name.split("[")[0] for name in fields]
            continue
        match = DECL.match(line)
        if not match or match.group(1).endswith("_f32"):
            continue
        name = match.group(1).removeprefix("rm_solar_")
        if name.endswith(("_ratio", "_i64")):
            skipped.append((name, "the forms of this language come with its own task"))
            continue
        params = [p.strip() for p in match.group(2).split(",")]
        if params[-1] != "rm_solar_error_detail *detail":
            if name not in ("error_kind", "error_kind_name", "version"):
                skipped.append((name, "no error detail argument"))
            continue
        pointers = [p for p in params[:-2] if "*" in p]
        if any(p.split()[1] not in structs for p in pointers) and name not in (
            "sapm_iam",
            "table_iam",
        ):
            skipped.append((name, "slice, buffer or struct argument: " + pointers[0]))
            continue
        ins = [p.rsplit(" ", 1) for p in params[:-2] if not p.endswith("_len")]
        slices = tuple(i for i, p in enumerate(ins) if "*" in p[1])
        bound.append(
            Function(
                name,
                tuple(p[-1].lstrip("*") for p in ins),
                tuple(p[0] for p in ins),
                params[-2],
                (f"rm_solar_{name}_f32(" in text
                 and name not in ("julian_day", "unix_to_julian_day")),
                slices,
            )
        )
    return structs, bound, skipped


def result_fields(out: str, structs: dict[str, list[str]]) -> list[str] | None:
    """Return the field names of a struct result, or None for a scalar result."""
    if out.startswith(("double *", "float *")):
        return None
    return structs[out.partition(" ")[0]]


def struct_inputs(fn: Function, structs: dict[str, list[str]]) -> list[str]:
    """Copy fixed field vectors into aligned C struct values."""
    lines = []
    for i in fn.slices:
        kind = fn.types[i].removeprefix("const ")
        if kind in structs:
            lines.append(f"  {kind} input_{i};")
            lines += [
                f"  input_{i}.{field} = ((const double *)s[{i}])[{j}];"
                for j, field in enumerate(structs[kind])
            ]
    return lines


def c_function(fn: Function, structs: dict[str, list[str]], *, single: bool) -> str:
    """Return the C adapter of one export: double array in, double array out."""
    suffix = "_f32" if single else ""
    kinds = ["float" if single and kind == "double" else kind for kind in fn.types]
    casts = []
    for i, kind in enumerate(kinds):
        if i in fn.slices and kind.removeprefix("const ") in structs:
            casts.append(f"&input_{i}")
        elif i in fn.slices:
            casts.append(f"(const {'float' if single else 'double'} *)s[{i}]")
            if fn.name == "table_iam":
                casts.append(f"(uint32_t)lengths[{i}]")
        else:
            casts.append(f"({kind})a[{i}]")
    fields = result_fields(fn.out, structs)
    lines = [
        f"static int32_t call_{fn.name}{suffix}(const double *a, double *out,",
        "    const void *const *s, const size_t *lengths, rm_solar_error_detail *d)",
        "{",
    ]
    lines += struct_inputs(fn, structs)
    if len(fn.slices) == len(fn.args):
        lines.append("  (void)a;")
    if not fn.slices:
        lines.append("  (void)s;")
    if fn.name != "table_iam":
        lines.append("  (void)lengths;")
    if fields is None:
        lines.append(f"  {'float' if single else 'double'} r = 0;")
        copy = [f"    out[0] = {'(double)' if single else ''}r;"]
    else:
        lines += [
            f"  {fn.out.split()[0] + suffix} r;",
            "  (void)memset(&r, 0, sizeof r);",
        ]
        copy = [
            f"    out[{i}] = {'(double)' if single else ''}r.{f};" for i, f in enumerate(fields)
        ]
    call = ", ".join([*casts, "&r", "d"])
    lines.append(f"  const int32_t code = rm_solar_{fn.name}{suffix}({call});")
    lines += ["  if (code == 0) {", *copy, "  }", "  return code;", "}"]
    return "\n".join(lines)


def table(structs: dict[str, list[str]], bound: list[Function]) -> str:
    """Return the gateway table header."""
    parts = [
        "/* Generated by python3 -I tools/matlab/gen_mex.py. Do not edit by hand. */",
        "#ifndef RICEMATH_SOLAR_MEX_TABLE_H",
        "#define RICEMATH_SOLAR_MEX_TABLE_H",
        "#include <stddef.h>",
        "#include <string.h>",
        '#include "ricemath_solar.h"',
        "",
        "typedef int32_t (*rm_mex_fn)(const double *a, double *out,",
        "    const void *const *s, const size_t *lengths, rm_solar_error_detail *d);",
        "typedef struct rm_mex_entry {",
        "  const char *name;",
        "  size_t nin;",
        "  size_t nout;",
        "  const char **fields;",
        "  unsigned int slices;",
        "  const size_t *slice_sizes;",
        "  rm_mex_fn f64;",
        "  rm_mex_fn f32;",
        "} rm_mex_entry;",
        "",
    ]
    rows = []
    for fn in bound:
        fields = result_fields(fn.out, structs)
        parts.append(c_function(fn, structs, single=False))
        if fn.has32:
            parts.append(c_function(fn, structs, single=True))
        if fields:
            names = ", ".join(f'"{f}"' for f in fields)
            parts.append(f"static const char *fields_{fn.name}[] = {{{names}}};")
        sizes = [
            6 if fn.name == "sapm_iam" else len(structs.get(kind.removeprefix("const "), []))
            for kind in fn.types
        ]
        size_name = "NULL"
        if fn.slices:
            size_name = f"sizes_{fn.name}"
            parts.append(
                f"static const size_t {size_name}[] = "
                "{" + ", ".join(str(n) + "U" for n in sizes) + "};"
            )
        f32 = f"call_{fn.name}_f32" if fn.has32 else "NULL"
        fld = f"fields_{fn.name}" if fields else "NULL"
        rows.append(
            f'  {{"{fn.name}", {len(fn.args)}U, {len(fields or [0])}U, {fld}, '
            f"{sum(1 << i for i in fn.slices)}U, {size_name}, call_{fn.name}, {f32}}},"
        )
    parts += [
        "",
        "static const rm_mex_entry rm_mex_table[] = {",
        *rows,
        "};",
        "#endif",
        "",
    ]
    return "\n".join(parts)


def real_inputs(fn: Function, structs: dict[str, list[str]]) -> list[str]:
    """Return the names of the real inputs the propagate export takes, in plain order."""
    names: list[str] = []
    for i, arg in enumerate(fn.args):
        kind = fn.types[i].removeprefix("const ")
        if arg == "backtrack":
            continue
        names += structs.get(kind, [arg])
    return names


def propagate_table(structs: dict[str, list[str]], bound: list[Function]) -> str:
    """Return the header with the propagate adapters and the table of measured calls."""
    by_name = {fn.name: fn for fn in bound}
    parts = [
        "/* Generated by python3 -I tools/matlab/gen_mex.py. Do not edit by hand. */",
        "#ifndef RICEMATH_SOLAR_MEX_PROPAGATE_H",
        "#define RICEMATH_SOLAR_MEX_PROPAGATE_H",
        "#include <stddef.h>",
        '#include "ricemath_solar_uncertain.h"',
        "",
        "typedef int32_t (*rm_prop_fn)(const double *value, const double *std_dev,",
        "    int32_t backtrack,",
        "    double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad,",
        "    rm_solar_error_detail *d);",
        "typedef struct rm_prop_entry {",
        "  const char *name;",
        "  size_t nin;",
        "  size_t nout;",
        "  const char **inputs;",
        "  const char **outputs;",
        "  size_t nargs;",
        "  size_t backtrack_arg;",
        "  unsigned int vectors;",
        "  rm_prop_fn fn;",
        "} rm_prop_entry;",
        "",
    ]
    rows = []
    for match in PROPAGATE.finditer(UNCERTAIN.read_text()):
        n_in, n_out, name = int(match.group(1)), int(match.group(2)), match.group(3)
        fn = by_name.get(name)
        if fn is None:
            continue
        inputs = real_inputs(fn, structs)
        outputs = result_fields(fn.out, structs) or [name]
        if len(inputs) != n_in or len(outputs) != n_out:
            continue
        has_bt = "int32_t backtrack" in match.group(4)
        call = "value, std_dev, NULL, " + ("backtrack, " if has_bt else "")
        parts += [
            f"static int32_t prop_{name}(const double *value, const double *std_dev,",
            "    int32_t backtrack, double *out_value, double *out_std_dev, int32_t *out_note,",
            "    double *out_grad, rm_solar_error_detail *d)",
            "{",
            *([] if has_bt else ["  (void)backtrack;"]),
            (
                f"  return rm_solar_{name}_propagate({call}out_value, out_std_dev, "
                "out_note, out_grad, d);"
            ),
            "}",
            "static const char *in_" + name + "[] = {" + ", ".join(f'"{x}"' for x in inputs) + "};",
            "static const char *out_"
            + name
            + "[] = {"
            + ", ".join(f'"{x}"' for x in outputs)
            + "};",
        ]
        backtrack_arg = fn.args.index("backtrack") + 1 if "backtrack" in fn.args else 0
        vectors = sum(1 << i for i in fn.slices)
        rows.append(
            f'  {{"{name}", {n_in}U, {n_out}U, in_{name}, out_{name}, {len(fn.args)}U, '
            f"{backtrack_arg}U, {vectors}U, prop_{name}}},"
        )
    parts += [
        "",
        "static const rm_prop_entry rm_prop_table[] = {",
        *rows,
        "};",
        "#endif",
        "",
    ]
    return "\n".join(parts)


def wrapper(fn: Function, structs: dict[str, list[str]], licence: str) -> str:
    """Return the MATLAB wrapper file of one function."""
    fields = result_fields(fn.out, structs)
    upper = ", ".join(a.upper() for a in fn.args)
    lines = [
        f"function [result, err] = {fn.name}({', '.join(fn.args)})",
        (
            f"%{fn.name.upper()}  Solar {fn.name.replace('_', ' ')} "
            f"(ricemath.solar, C export rm_solar_{fn.name})."
        ),
        f"%   RESULT = ricemath.solar.{fn.name}({upper})",
        "%",
        "%   Inputs (real arrays; scalars broadcast; the input shape is kept):",
    ]
    lines += [
        f"%     {a}  {unit_of(fn.name, a)}"
        + ("; real vector (shared by all angles)" if i in fn.slices else "")
        for i, a in enumerate(fn.args)
    ]
    for i in fn.slices:
        fields_in = structs.get(fn.types[i].removeprefix("const "))
        if fields_in:
            lines.append(f"%   {fn.args[i].upper()} is a vector in this field order:")
            lines += [f"%     {field}" for field in fields_in]
    if fn.name == "sapm_iam":
        lines.append("%   B must contain exactly six coefficients.")
    if fn.name == "table_iam":
        lines.append("%   ANGLES and VALUES must have equal lengths, with at least two knots.")
    lines.append(
        "%   Output: a struct with the fields " + ", ".join(fields) + "."
        if fields
        else "%   Output: an array of the input shape."
    )
    lines.append(
        "%   A single input calls the _f32 export and gives single."
        if fn.has32
        else "%   A single input is converted to double (no _f32 export)."
    )
    call = "".join(", " + a for a in fn.args)
    lines += [
        "%   Errors: ricemath:solar:<kind name> (invalid_input, no_value, ...) with the",
        "%   error detail text; ricemath:solar:nargin, ricemath:solar:type and",
        "%   ricemath:solar:size for a wrong argument count, class or shape.",
        "%",
        f"%   {licence}",
        f"  [result, err] = ricemath_solar_call(nargout, '{fn.name}'{call});",
        "end",
        "",
    ]
    return "\n".join(lines)


def version_wrapper(licence: str) -> str:
    """Return the wrapper of the version command."""
    return "\n".join(
        [
            "function result = version()",
            "%VERSION  Version text of the C library (ricemath.solar).",
            "%   V = ricemath.solar.version()",
            "%",
            f"%   {licence}",
            "  result = ricemath_solar_call('version');",
            "end",
            "",
        ]
    )


def generate() -> tuple[dict[Path, str], list[Function], list[tuple[str, str]]]:
    """Return every generated file with its text, the bound functions and the skipped ones."""
    text = HEADER.read_text()
    lines = (ROOT / "LICENSE-MIT").read_text().splitlines()
    licence = next(x for x in lines if x.startswith("Copyright"))
    structs, bound, skipped = parse(text)
    files = {
        OUT / "ricemath_solar_mex_table.h": table(structs, bound),
        OUT / "ricemath_solar_mex_propagate.h": propagate_table(structs, bound),
        OUT / "miss_hit.cfg": "enable: false\n",
        PKG / "version.m": version_wrapper(licence),
    }
    for fn in bound:
        files[PKG / f"{fn.name}.m"] = wrapper(fn, structs, licence)
    return files, bound, skipped


def check(files: dict[Path, str]) -> bool:
    """Print a diff for each changed or stale file; return True when there is one."""
    bad = False
    for path, text in sorted(files.items()):
        old = path.read_text() if path.exists() else ""
        if old != text:
            bad = True
            sys.stdout.writelines(
                difflib.unified_diff(
                    old.splitlines(keepends=True),
                    text.splitlines(keepends=True),
                    f"{path} (disk)",
                    f"{path} (generated)",
                )
            )
    if OUT.is_dir():
        for stale in sorted({p for p in OUT.rglob("*") if p.is_file()} - set(files)):
            bad = True
            sys.stdout.writelines(
                difflib.unified_diff(
                    stale.read_text().splitlines(keepends=True),
                    [],
                    str(stale),
                    "/dev/null",
                )
            )
    return bad


def main(argv: list[str]) -> int:
    """Run the command line."""
    files, bound, skipped = generate()
    if "--list" in argv:
        print("\n".join(fn.name for fn in bound))
    elif "--list-skipped" in argv:
        sys.stdout.write("".join(f"{name}: {why}\n" for name, why in skipped))
    elif "--check" in argv:
        if check(files):
            print("matlab/generated/ differs: run python3 -I tools/matlab/gen_mex.py")
            return 1
    else:
        for path, text in files.items():
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
