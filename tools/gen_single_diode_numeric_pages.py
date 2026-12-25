"""Add the single-diode sections to the R, Fortran, COBOL and Excel pages (run once).

The text comes from docs/pages/functions.md. The example outputs are those of the
Perl and MATLAB pages, which call the same C library.
"""

import pathlib
import re
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from gen_single_diode_docs import EXAMPLES, ROOT, catalog  # noqa: E402

OUT = {
    "desoto_parameters": ("il: 6, rsh: 300", ("il", "rsh")),
    "current_at_voltage": ("5.889492", None),
    "voltage_at_current": ("42.435207", None),
    "open_circuit_voltage": ("44.626510", None),
    "short_circuit_current": ("5.994006", None),
    "max_power_point": ("v_mp 37.447842, i_mp 5.594075, p_mp 209.486018, fill_factor 0.783150", None),
}
SHOWN = {
    "desoto_parameters": "il 6.000000\nrsh 300.000000\n",
    "current_at_voltage": "5.889492\n",
    "voltage_at_current": "42.435207\n",
    "open_circuit_voltage": "44.626510\n",
    "short_circuit_current": "5.994006\n",
    "max_power_point": "v_mp 37.447842\ni_mp 5.594075\np_mp 209.486018\nfill_factor 0.783150\n",
}
RECORD = {"desoto_parameters": "il, i0, a, rs, rsh", "max_power_point": "v_mp, i_mp, p_mp, i_sc, v_oc, fill_factor"}


def names(fields):
    """Input names in order."""
    return re.findall(r"^- `(\w+)`", fields["Inputs"], re.MULTILINE)


def common(fields, head):
    """The shared paragraphs of a section."""
    return (f"**In plain words:** {fields['In plain words']}\n\n**Inputs:**\n\n{fields['Inputs']}\n\n"
            f"**Result:** {fields['Result']}\n\n**It fails when:** {fields['It fails when']}")


def r_section(name, f):
    args = ", ".join(names(f))
    ex = EXAMPLES[name][0].replace("1e-10", "1e-10")
    keys = EXAMPLES[name][1]
    show = ("".join(f'cat("{k}", format(r[["{k}"]], nsmall = 6), "\\n")\n' for k in keys)
            if keys else 'cat(format(r, nsmall = 6), "\\n")\n')
    shown = "".join(f"{k} {v}\n" for k, v in [x.split() for x in SHOWN[name].splitlines()]) if keys else SHOWN[name]
    code = f"library(ricemathsolar)\nr <- {name}({ex})\n{show}"
    rec = ("A named numeric vector with " + ", ".join(f"`{k}`" for k in RECORD[name].split(", ")) + ".\n\n"
           if name in RECORD else "")
    return (f"### {name}\n\n**Call:** `{name}({args})`. R has double precision only, so there is no `_f32` form.\n\n"
            + common(f, "") + (f"\n\n**Record result:** {rec}".rstrip() + "\n" if rec else "")
            + " R stops with an error that names the input.\n\n"
            f"**Example:**\n\n```r\n{code}```\n\n```text\n{shown}```\n\n")


def fortran_section(name, f):
    return (f"### {name}\n\nFortran name: `rm_solar_{name}`. The `_f32` version takes and gives `real(c_float)`."
            + (f" The result is the type `rm_solar_{'desoto' if name == 'desoto_parameters' else 'max_power'}` "
               f"with the fields {RECORD[name]}; the `_f32` version uses `..._f32`." if name in RECORD else
               " The result is the argument `out`; the status is the return value.")
            + "\n\n" + common(f, "") + "\n\n")


def cobol_section(name, f):
    typ = "RM-DESOTO" if name == "desoto_parameters" else "RM-MAX-POWER"
    return (f"### {name}\n\nCOBOL name: `rm_solar_{name}`. The `_f32` version takes and gives `COMP-1`. "
            + (f"The result is the record `{typ}` from `RMSOLAR-STRUCTS.cpy`, with fields {RECORD[name]}, "
               "and it is the last argument before the error record; " if name in RECORD else
               "The result is the last argument before the error record; ")
            + "the status is the return value.\n\n" + common(f, "") + "\n\n")


def excel_section(name, f):
    up = name.upper()
    ins = [m for m in re.findall(r"^- `(\w+)`: ([^;]*); ([^;]*); (.*?)\.?$", f["Inputs"], re.MULTILINE)]
    table = "".join(f"  | `{n}` | number | {u} | {m} | {l.rstrip('.')}. |\n" for n, u, m, l in ins)
    args = ",".join(EXAMPLES[name][0].replace(" ", "").split(","))
    out = {"desoto_parameters": "6, 1.8, 0.3, 300 ...", }
    shown = {"desoto_parameters": "il, i0, a, rs, rsh in five cells",
             "max_power_point": "v_mp, i_mp, p_mp, i_sc, v_oc, fill_factor in six cells"}.get(name)
    value = {"current_at_voltage": "5.889492", "voltage_at_current": "42.435207",
             "open_circuit_voltage": "44.626510", "short_circuit_current": "5.994006"}.get(name)
    if name == "desoto_parameters":
        shown_text = "-> il 6.000000000, rsh 300.000000000 (first and fifth cell)"
    elif name == "max_power_point":
        shown_text = "-> v_mp 37.447842, i_mp 5.594075, p_mp 209.486018, fill_factor 0.783150 (cells 1, 2, 3 and 6)"
    else:
        shown_text = f"-> {value}"
    res = f["Result"] + (f" In Excel the result fills a row of adjacent cells: {RECORD[name]}. Leave the cells to the right empty."
                         if name in RECORD else "")
    return (f"### `{up}`\n\n- **In plain words:** {f['In plain words']}\n\n- **Call:** `=SOLAR.{up}({', '.join(names(f))})`\n"
            f"- **Inputs:**\n\n  | Name | Type | Unit | Meaning | Limits |\n  | --- | --- | --- | --- | --- |\n{table}\n"
            f"- **Result:** {res}\n- **Errors:**\n  - `#NUM!`: an input is outside its limits, or the result has no finite value. "
            f"The hover message names the input. Change that input to a value in its limits.\n"
            f"- **Example:**\n\n  ```text\n  =SOLAR.{up}({args})\n  {shown_text}\n  ```\n\n- **Method:** {f['Method']}\n\n")


def insert(path, marker, text):
    p = ROOT / path
    s = p.read_text(encoding="utf-8")
    head, tail = s.split(marker, 1)
    p.write_text(head.rstrip() + "\n\n" + text + marker + tail, encoding="utf-8")


def main():
    cat = catalog()
    insert("r/README.md", "## Uncertain numbers", "".join(r_section(n, cat[n]) for n in EXAMPLES))
    insert("fortran/README.md", "## Errors", "".join(fortran_section(n, cat[n]) for n in EXAMPLES))
    insert("cobol/README.md", "## Errors", "".join(cobol_section(n, cat[n]) for n in EXAMPLES))
    insert("docs/excel.md", "## Errors", "".join(excel_section(n, cat[n]) for n in EXAMPLES))
    p = ROOT / "docs/excel.md"
    s = p.read_text(encoding="utf-8")
    anchor = "| `SOLAR.KING_SKY_DIFFUSE` |"
    line = next(x for x in s.splitlines() if x.startswith(anchor))
    rows = "".join(f"| `SOLAR.{n.upper()}` | [details](#{n}) | {cat[n]['In plain words']} |\n" for n in EXAMPLES)
    p.write_text(s.replace(line + "\n", line + "\n" + rows, 1), encoding="utf-8")
    p = ROOT / "docs/excel-xll.md"
    s = p.read_text(encoding="utf-8")
    sigs = {"desoto_parameters": "s (W/m^2); t_cell (deg C); alpha_sc (A/K); a_ref (V); il_ref (A); i0_ref (A); rsh_ref (ohm); rs (ohm); eg_ref (eV); deg_dt (1/K)",
            "current_at_voltage": "v (V); il (A); i0 (A); a (V); rs (ohm); rsh (ohm)",
            "voltage_at_current": "i (A); il (A); i0 (A); a (V); rs (ohm); rsh (ohm)",
            "open_circuit_voltage": "il (A); i0 (A); a (V); rs (ohm); rsh (ohm)",
            "short_circuit_current": "il (A); i0 (A); a (V); rs (ohm); rsh (ohm)",
            "max_power_point": "il (A); i0 (A); a (V); rs (ohm); rsh (ohm)"}
    anchor = "| `SOLAR.PEREZ_SKY_DIFFUSE` |"
    line = next(x for x in s.splitlines() if x.startswith(anchor))
    rows = "".join(f"| `SOLAR.{n.upper()}` | {sigs[n]} | `rm_solar_{n}` |\n" for n in EXAMPLES)
    p.write_text(s.replace(line + "\n", line + "\n" + rows, 1), encoding="utf-8")


main()
