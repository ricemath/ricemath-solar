"""Add the six single-diode functions to the R package (run once; edited by hand later)."""

import pathlib

ROOT = pathlib.Path(__file__).resolve().parents[2]
CIRCUIT = ["il", "i0", "a", "rs", "rsh"]
DESOTO = [
    "s",
    "t_cell",
    "alpha_sc",
    "a_ref",
    "il_ref",
    "i0_ref",
    "rsh_ref",
    "rs",
    "eg_ref",
    "deg_dt",
]
FUNCTIONS = [
    ("desoto_parameters", DESOTO, "rm_solar_desoto", ["il", "i0", "a", "rs", "rsh"]),
    ("current_at_voltage", ["v", *CIRCUIT], None, None),
    ("voltage_at_current", ["i", *CIRCUIT], None, None),
    ("open_circuit_voltage", CIRCUIT, None, None),
    ("short_circuit_current", CIRCUIT, None, None),
    (
        "max_power_point",
        CIRCUIT,
        "rm_solar_max_power",
        ["v_mp", "i_mp", "p_mp", "i_sc", "v_oc", "fill_factor"],
    ),
]


def main() -> None:
    """Append the C wrappers, registrations, R functions, exports and manual entries."""
    c_code, reg, r_code, ns, alias, usage = [], [], [], [], [], []
    for name, args, struct, fields in FUNCTIONS:
        sexp = ", ".join(f"SEXP {a}" for a in args)
        call = ", ".join(f'num({a}, "{a}")' for a in args)
        if struct is None:
            decl, ret = "  double o = 0;", "  return Rf_ScalarReal(o);"
        else:
            names = ", ".join(f'"{f}"' for f in fields)
            decl = f"  {struct} o;\n  memset(&o, 0, sizeof o);"
            ret = (
                f"  static const char *const names[] = {{{names}}};\n"
                f"  return named((const double *)&o, names, {len(fields)});"
            )
        c_code.append(
            f"SEXP C_{name}({sexp}) {{\n  rm_solar_error_detail d;\n"
            f"  memset(&d, 0, sizeof d);\n{decl}\n"
            f"  check(rm_solar_{name}({call}, &o, &d), &d);\n{ret}\n}}\n"
        )
        reg.append(f'  {{"C_{name}", (DL_FUNC)&C_{name}, {len(args)}}},\n')
        joined = ", ".join(args)
        r_code.append(f"{name} <- function({joined}) .Call(C_{name}, {joined})\n")
        ns.append(f"export({name})\n")
        alias.append(f"\\alias{{{name}}}\n")
        usage.append(f"{name}({joined})\n")
    path = ROOT / "r/src/ricemathsolar.c"
    text = path.read_text(encoding="utf-8")
    anchor = "SEXP C_klucher_sky_diffuse("
    text = text.replace(anchor, "\n".join(c_code) + "\n" + anchor, 1)
    reg_anchor = '  {"C_clearness_index"'
    text = text.replace(reg_anchor, "".join(reg) + reg_anchor, 1)
    path.write_text(text, encoding="utf-8")
    path = ROOT / "r/R/functions.R"
    path.write_text(
        path.read_text(encoding="utf-8").rstrip("\n") + "\n" + "".join(r_code), encoding="utf-8"
    )
    path = ROOT / "r/NAMESPACE"
    path.write_text(path.read_text(encoding="utf-8") + "".join(ns), encoding="utf-8")
    path = ROOT / "r/man/ricemathsolar.Rd"
    text = path.read_text(encoding="utf-8")
    text = text.replace(
        "\\alias{clearness_index}\n", "".join(alias) + "\\alias{clearness_index}\n", 1
    )
    text = text.replace(
        "clearness_index(ghi, zenith, dni_extra)\n",
        "".join(usage) + "clearness_index(ghi, zenith, dni_extra)\n",
        1,
    )
    path.write_text(text, encoding="utf-8")


main()
