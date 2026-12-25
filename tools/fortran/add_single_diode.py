"""Add the single-diode interfaces to fortran/src/ricemath_solar.f90 (run once)."""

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
    ("desoto_parameters", DESOTO, "rm_solar_desoto"),
    ("current_at_voltage", ["v", *CIRCUIT], None),
    ("voltage_at_current", ["i", *CIRCUIT], None),
    ("open_circuit_voltage", CIRCUIT, None),
    ("short_circuit_current", CIRCUIT, None),
    ("max_power_point", CIRCUIT, "rm_solar_max_power"),
]
TYPES = {
    "rm_solar_desoto": ["il", "i0", "a", "rs", "rsh"],
    "rm_solar_max_power": ["v_mp", "i_mp", "p_mp", "i_sc", "v_oc", "fill_factor"],
}


def main() -> None:
    """Insert types, interface bodies and public names."""
    path = ROOT / "fortran/src/ricemath_solar.f90"
    text = path.read_text(encoding="utf-8")
    types = []
    for tname, fields in TYPES.items():
        for sfx, kind in (("", "c_double"), ("_f32", "c_float")):
            body = "".join(f"    real({kind}) :: {f}\n" for f in fields)
            types.append(
                f"  type, bind(C), public :: {tname}{sfx}\n{body}  end type {tname}{sfx}\n\n"
            )
    anchor = "  type, bind(C), public :: rm_solar_error_detail\n"
    assert anchor in text
    text = text.replace(anchor, "".join(types) + anchor, 1)
    bodies, names = [], []
    for name, args, struct in FUNCTIONS:
        for sfx, kind in (("", "c_double"), ("_f32", "c_float")):
            full = f"rm_solar_{name}{sfx}"
            names.append(full)
            decl = "".join(f"      real({kind}), value :: {a}\n" for a in args)
            out = (
                f"real({kind}), intent(out) :: out"
                if struct is None
                else f"type({struct}{sfx}), intent(out) :: out"
            )
            arglist = "".join(f"      {a}, &\n" for a in args)
            bodies.append(
                f"    function {full}( &\n{arglist}      out, &\n      detail) &\n"
                f'      bind(C, name="{full}") result(status)\n      import\n'
                f"      integer(c_int32_t) :: status\n{decl}      {out}\n"
                "      type(rm_solar_error_detail), optional, intent(inout) :: detail\n"
                f"    end function {full}\n"
            )
    anchor = "    function c_error_kind(code)"
    assert anchor in text
    text = text.replace(anchor, "".join(bodies) + anchor, 1)
    marker = "  public :: c_error_kind, c_error_kind_name, c_version\n"
    assert marker in text
    text = text.replace(marker, marker + "".join(f"  public :: {n}\n" for n in names), 1)
    path.write_text(text, encoding="utf-8")


main()
