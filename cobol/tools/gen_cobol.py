"""Write the COBOL copybooks and the replay call table from capi/include/ricemath_solar.h.

Use: python3 -I cobol/tools/gen_cobol.py [--check]
The input is the C header and the list of function names in wasm/src/lib.rs.
"""

import importlib
import pathlib
import re
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
gen_cobol_u = importlib.import_module("gen_cobol_u")

ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
HEADER = (ROOT / "capi/include/ricemath_solar.h").read_text(encoding="utf-8")
LIB = (ROOT / "wasm/src/lib.rs").read_text(encoding="utf-8")


def cname(text: str) -> str:
    """Make a COBOL name from a C name."""
    text = text.replace("rm_solar_", "RM-", 1) if text.startswith("rm_solar_") else text
    return text.upper().replace("_", "-")


def structs() -> dict[str, list[tuple[str, str, str]]]:
    """Read the typedef structs in header order: name -> [(type, field, size)]."""
    found = {}
    for name, body in re.findall(r"typedef struct (\w+) \{(.*?)\} \w+;", HEADER):
        # The forms of this language come with its own task.
        if name == "rm_ratio":
            continue
        fields = []
        for ctype, field, size in re.findall(r"(\w+) (\w+)(?:\[(\d+)\])?;", body):
            fields.append((ctype, field, size))
        found[name] = fields
    return found


STRUCTS = structs()
PIC = {
    "double": "COMP-2",
    "float": "COMP-1",
    "int32_t": "PIC S9(9) COMP-5",
    "uint32_t": "PIC 9(9) COMP-5",
    "uint64_t": "PIC 9(18) COMP-5",
}


def item_count(name: str) -> int:
    """Count 8-byte (or 4-byte) items; two trailing int32_t flags share one item."""
    kinds = [c for c, _f, _s in STRUCTS[name]]
    flags = kinds.count("int32_t")
    return len(kinds) - flags + (flags + 1) // 2


def record(name: str) -> tuple[list[str], str]:
    """Return the lines of one record for a C struct."""
    prefix = "RM-ERROR-DETAIL" if name == "rm_solar_error_detail" else cname(name)
    lines = [f"01 {prefix}."]
    for ctype, field, size in STRUCTS[name]:
        fname = f"{prefix}-{field.upper().replace('_', '-')}"
        if ctype == "char":
            lines.append(f"    05 {fname} PIC X({size}).")
        else:
            lines.append(f"    05 {fname} {PIC[ctype]}.")
    kinds = {c for c, _f, _s in STRUCTS[name]}
    items = item_count(name)
    if kinds <= {"double"} or kinds <= {"float"}:
        width = 8 if "double" in kinds else 4
        lines.extend(
            (
                f"01 {prefix}-BYTES REDEFINES {prefix}.",
                f"    05 {prefix}-B PIC X({width}) OCCURS {items}.",
            )
        )
    elif kinds == {"double", "int32_t"}:
        # Pad trailing int32_t flags to a multiple of 8 bytes, matching C.
        flags = sum(1 for c, _f, _s in STRUCTS[name] if c == "int32_t")
        if flags % 2:
            lines.append(f"    05 {prefix}-PAD PIC X(4).")
        lines.extend(
            (
                f"01 {prefix}-BYTES REDEFINES {prefix}.",
                f"    05 {prefix}-B PIC X(8) OCCURS {items}.",
            )
        )
    return lines, prefix


def copybooks() -> tuple[str, str]:
    """Return the two copybooks."""
    consts = [
        "*> Status kinds, detail bits and sizes of ricemath_solar.h (generated).",
        "*> A status is 0, or kind + 256 * (position + 1), or kind alone.",
    ]
    for name, value in re.findall(r"#define (RM_SOLAR_\w+) (\d+)U?\n", HEADER):
        consts.append(f"78 {cname(name).replace('RM-SOLAR-', 'RM-')} VALUE {value}.")
    recs = [
        "*> Records for the C structs of ricemath_solar.h (generated).",
        "*> Fields are COMP-2 (double) or COMP-1 (float) with no padding, as in C.",
    ]
    for name in STRUCTS:
        recs.extend(record(name)[0])
    return "\n".join(consts) + "\n", "\n".join(recs) + "\n"


def prototypes() -> dict[str, tuple[str, list[tuple[str, bool, bool, str]]]]:
    """Read the functions: name -> (return type, [(ctype, pointer, const, name)])."""
    result = {}
    pattern = r"^(\S[^(\n]*?)\s*\*?(rm_solar_\w+)\(([^)]*)\);$"
    for ret, name, args in re.findall(pattern, HEADER, re.MULTILINE):
        # The forms of this language come with its own task.
        if name.endswith(("_ratio", "_i64")) or name in (
            "rm_solar_julian_day_f32", "rm_solar_unix_to_julian_day_f32",
        ):
            continue
        params = []
        if args.strip() != "void":
            for arg in args.split(","):
                match = re.fullmatch(r"\s*(const )?(\w+) (\*?)(\w+)\s*", arg)
                params.append((match[2], bool(match[3]), bool(match[1]), match[4]))
        result[name] = (ret, params)
    return result


def function_names() -> list[str]:
    """Read the 54 base names in the order of the replay rows."""
    block = LIB.split("pub const FUNCTION_NAMES", 1)[1].split("];", 1)[0]
    # The Perez and DISC functions have their own replay files, not the shared fixture rows.
    own = {"airmass_kasten1966", "disc_kn", "disc"}
    return [
        n for n in re.findall(r'c"(\w+)"', block) if not n.startswith("perez_") and n not in own
    ]


def _out_param(ctype: str, call: list[str]) -> list[str]:
    """Add the result argument of a call and return the result byte fields."""
    if ctype in ("double", "float"):
        call.append("BY REFERENCE " + ("O-F" if ctype == "float" else "O-D"))
        return ["O-FB" if ctype == "float" else "O-DB"]
    pre = record(ctype)[1]
    call.append(f"BY REFERENCE {pre}")
    return [f"{pre}-B({i})" for i in range(1, item_count(ctype) + 1)]


def _struct_in(ctype: str, k: int, out: list[str], call: list[str]) -> int:
    """Add a struct input argument; return the new argument counter."""
    pre = record(ctype)[1]
    base = k
    for _ in range(item_count(ctype)):
        k += 1
        out.append(f"MOVE L-ARG-B({k}) TO {pre}-B({k - base})")
    call.append(f"BY REFERENCE {pre}")
    return k


def _array_in(pname: str, *, f32: bool, out: list[str], call: list[str]) -> None:
    """Add an array input argument."""
    if pname == "b":
        out.extend(("MOVE 0 TO W-M", "PERFORM VARYING W-J FROM 1 BY 1 UNTIL W-J > L-NARGS - 1"))
        move = "L-ARGF-B(W-J + 1) TO A-F-B" if f32 else "L-ARG-B(W-J + 1) TO A-D-B"
        out.extend(("   MOVE " + move + "(W-J)", "END-PERFORM"))
        call.append("BY REFERENCE " + ("A-F" if f32 else "A-D") + "-TABLE")
        return
    src = "angles" if pname == "angles" else "values"
    arr = ("A" if pname == "angles" else "B") + ("-F" if f32 else "-D")
    off = "1" if src == "angles" else "W-M + 1"
    out.extend(
        (
            "COMPUTE W-M = (L-NARGS - 1) / 2",
            "PERFORM VARYING W-J FROM 1 BY 1 UNTIL W-J > W-M",
        )
    )
    srcb = "L-ARGF-B" if f32 else "L-ARG-B"
    out.extend((f"   MOVE {srcb}(W-J + {off}) TO {arr}-B(W-J)", "END-PERFORM"))
    call.append(f"BY REFERENCE {arr}-TABLE")


def _int_in(ctype: str, pname: str, k: int, out: list[str], call: list[str]) -> int:
    """Add an integer input argument; return the new argument counter."""
    if pname.endswith("_len"):
        call.append("BY VALUE W-M")
        return k
    k += 1
    var = "I-1" if ctype == "int32_t" else "U-1"
    out.extend((f"MOVE L-ARG-B({k}) TO W-DB", f"MOVE W-DV TO {var}"))
    call.append(f"BY VALUE {var}")
    return k


def body(name: str, *, f32: bool) -> tuple[str, list[str]]:
    """Write the paragraph that calls one C function from the table of numbers."""
    cfun = "rm_solar_" + name + ("_f32" if f32 else "")
    params = prototypes()[cfun][1]
    q = "Q" if f32 else "P"
    out: list[str] = []
    call: list[str] = []
    k = 0
    nres = None
    for ctype, pointer, _const, pname in params:
        if pname == "detail":
            call.append("BY REFERENCE RM-ERROR-DETAIL")
        elif pname == "out":
            nres = _out_param(ctype, call)
        elif pointer and ctype.startswith("rm_solar_"):
            k = _struct_in(ctype, k, out, call)
        elif pointer:  # array of values
            _array_in(pname, f32=f32, out=out, call=call)
        elif ctype in ("int32_t", "uint32_t"):
            k = _int_in(ctype, pname, k, out, call)
        else:
            k += 1
            out.append(f"MOVE {'L-ARGF-B' if f32 else 'L-ARG-B'}({k}) TO {q}-B({k})")
            # GnuCOBOL passes a float BY VALUE as a double, so the f32 calls go through the C shim.
            call.append(f"BY REFERENCE {q}-{k}" if f32 else f"BY VALUE {q}-{k}")
    if nres is None:
        raise ValueError(cfun)
    para = "F-" + name.upper().replace("_", "-") + ("-F32" if f32 else "")
    lines = [f"{para}.", "    MOVE 0 TO W-M"]
    lines += ["    " + x for x in out]
    target = shim_name(cfun) if f32 and shim_params(cfun) else cfun
    lines.append(f'    CALL "{target}" USING')
    lines += ["        " + c for c in call]
    lines.extend(("        RETURNING L-STATUS", "    IF L-STATUS = 0"))
    for i, field in enumerate(nres, 1):
        lines.append(f"        MOVE {field} TO L-RES-B({i})")
    lines.extend((f"        MOVE {len(nres)} TO L-NRES", "    END-IF."))
    return para, lines


def shim_name(cfun: str) -> str:
    """Name of the C shim that takes the float inputs by reference."""
    return "rmcob_" + cfun.removeprefix("rm_solar_")


def shim_params(cfun: str) -> bool:
    """Return whether the f32 function has a float input passed by value."""
    return any(c == "float" and not ptr and n != "out" for c, ptr, _k, n in prototypes()[cfun][1])


def shim_source() -> str:
    """Write the C file with one wrapper per f32 function that has a float input by value."""
    out = [
        (
            "/* Wrappers for the f32 calls: each float input is read through "
            "a pointer (generated). */"
        ),
        (
            "/* GnuCOBOL passes BY VALUE floats as doubles, which the C float "
            "parameter cannot read. */"
        ),
        '#include "ricemath_solar.h"',
        "",
    ]
    for cfun, (ret, params) in prototypes().items():
        if not cfun.endswith("_f32") or not shim_params(cfun):
            continue
        decl, call = [], []
        for ctype, ptr, const, pname in params:
            scalar = ctype == "float" and not ptr
            decl.append(
                f"const float *{pname}"
                if scalar
                else f"{'const ' if const else ''}{ctype} {'*' if ptr else ''}{pname}"
            )
            call.append(f"*{pname}" if scalar else pname)
        out.extend(
            (
                f"{ret} {shim_name(cfun)}({', '.join(decl)});",
                f"{ret} {shim_name(cfun)}({', '.join(decl)})",
                f"{{\n    return {cfun}({', '.join(call)});\n}}\n",
            )
        )
    return "\n".join(out)


def calls() -> str:
    """Return the generated replay call program."""
    names = function_names()
    head = f"""*> Replay call table for the fixture results (generated by cobol/tools/gen_cobol.py).
*> Each row gives a function name, its numbers in L-ARG and the results in L-RES.
IDENTIFICATION DIVISION.
PROGRAM-ID. RMCALLS.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY RMSOLAR-STRUCTS.
01 P-AREA.
{"".join(f"    05 P-{i} COMP-2.{chr(10)}" for i in range(1, 13))}01 P-AREA-BYTES REDEFINES P-AREA.
    05 P-B PIC X(8) OCCURS 12.
01 Q-AREA.
{"".join(f"    05 Q-{i} COMP-1.{chr(10)}" for i in range(1, 13))}01 Q-AREA-BYTES REDEFINES Q-AREA.
    05 Q-B PIC X(4) OCCURS 12.
01 O-D COMP-2.
01 O-DB REDEFINES O-D PIC X(8).
01 O-F COMP-1.
01 O-FB REDEFINES O-F PIC X(4).
01 W-DV COMP-2.
01 W-DB REDEFINES W-DV PIC X(8).
01 I-1 PIC S9(9) COMP-5.
01 U-1 PIC 9(9) COMP-5.
01 W-M PIC S9(9) COMP-5.
01 W-J PIC S9(9) COMP-5.
01 A-D-TABLE.
    05 A-D-ITEM COMP-2 OCCURS 64.
01 A-D-BYTES REDEFINES A-D-TABLE.
    05 A-D-B PIC X(8) OCCURS 64.
01 B-D-TABLE.
    05 B-D-ITEM COMP-2 OCCURS 64.
01 B-D-BYTES REDEFINES B-D-TABLE.
    05 B-D-B PIC X(8) OCCURS 64.
01 A-F-TABLE.
    05 A-F-ITEM COMP-1 OCCURS 64.
01 A-F-BYTES REDEFINES A-F-TABLE.
    05 A-F-B PIC X(4) OCCURS 64.
01 B-F-TABLE.
    05 B-F-ITEM COMP-1 OCCURS 64.
01 B-F-BYTES REDEFINES B-F-TABLE.
    05 B-F-B PIC X(4) OCCURS 64.
LINKAGE SECTION.
01 L-NAME PIC X(40).
01 L-NARGS PIC S9(9) COMP-5.
01 L-ARGS.
    05 L-ARG-B PIC X(8) OCCURS 64.
01 L-ARGSF.
    05 L-ARGF-B PIC X(4) OCCURS 64.
01 L-NRES PIC S9(9) COMP-5.
01 L-RESULTS.
    05 L-RES-B PIC X(8) OCCURS 16.
01 L-STATUS PIC S9(9) COMP-5.
01 L-FIELD PIC X(32).
01 L-KNOWN PIC 9.
PROCEDURE DIVISION USING L-NAME L-NARGS L-ARGS L-ARGSF L-NRES L-RESULTS L-STATUS L-FIELD L-KNOWN.
MAIN-LOGIC.
    MOVE 1 TO L-KNOWN
    MOVE 0 TO L-NRES
    MOVE 0 TO L-STATUS
    MOVE LOW-VALUES TO RM-ERROR-DETAIL-FIELD
    EVALUATE L-NAME
"""
    whens, paras = [], []
    for name in names:
        for f32 in (False, True):
            if f32 and "rm_solar_" + name + "_f32" not in prototypes():
                continue
            para, lines = body(name, f32=f32)
            suffix = "_f32" if f32 else ""
            whens.append(f'        WHEN "{name}{suffix}"\n            PERFORM {para}')
            paras.append("\n".join(lines))
    tail = """        WHEN OTHER
            MOVE 0 TO L-KNOWN
    END-EVALUATE
    MOVE RM-ERROR-DETAIL-FIELD TO L-FIELD
    GOBACK.

"""
    return head + "\n".join(whens) + "\n" + tail + "\n\n".join(paras) + "\n\nEND PROGRAM RMCALLS.\n"


def names_copybook() -> str:
    """Return the copybook that maps a function number to its name."""
    names = function_names()
    lines = [
        "*> Function numbers of the fixture result rows (generated).",
        f"78 RM-NAME-COUNT VALUE {len(names)}.",
        "01 RM-NAME-VALUES.",
    ]
    lines += [f'    05 FILLER PIC X(40) VALUE "{n}".' for n in names]
    lines += [
        "01 RM-NAME-TABLE REDEFINES RM-NAME-VALUES.",
        f"    05 RM-NAME PIC X(40) OCCURS {len(names)}.",
    ]
    return "\n".join(lines) + "\n"


def main() -> int:
    """Write the generated files, or check them with --check."""
    consts, recs = copybooks()
    files = {
        "cobol/copy/RMSOLAR-CONSTANTS.cpy": consts,
        "cobol/copy/RMSOLAR-STRUCTS.cpy": recs,
        "cobol/copy/RMSOLAR-NAMES.cpy": names_copybook(),
        "cobol/tests/rmcalls.cob": calls(),
        "cobol/src/rmsolar_f32.c": shim_source(),
        "cobol/copy/RMSOLAR-UNCERTAIN.cpy": gen_cobol_u.copybook(),
        "cobol/src/rmsolar_u.cob": gen_cobol_u.program(),
    }
    bad = 0
    for path, text in files.items():
        target = ROOT / path
        if "--check" in sys.argv:
            if not target.exists() or target.read_text(encoding="utf-8") != text:
                print(f"out of date: {path}")
                bad = 1
        else:
            target.write_text(text, encoding="utf-8")
    return bad


if __name__ == "__main__":
    sys.exit(main())
