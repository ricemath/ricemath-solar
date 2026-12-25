"""Add the single-diode exports of the C header to the language bindings (run once per language)."""

import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
NAMES = ["s", "t_cell", "alpha_sc", "a_ref", "il_ref", "i0_ref", "rsh_ref", "rs", "eg_ref", "deg_dt"]
CIRCUIT = ["il", "i0", "a", "rs", "rsh"]
# name, arguments, result kind: scalar, desoto or mpp.
FUNCTIONS = [
    ("desoto_parameters", NAMES, "desoto"),
    ("current_at_voltage", ["v", *CIRCUIT], "scalar"),
    ("voltage_at_current", ["i", *CIRCUIT], "scalar"),
    ("open_circuit_voltage", CIRCUIT, "scalar"),
    ("short_circuit_current", CIRCUIT, "scalar"),
    ("max_power_point", CIRCUIT, "mpp"),
]
FIELDS = {
    "desoto": ["il", "i0", "a", "rs", "rsh"],
    "mpp": ["v_mp", "i_mp", "p_mp", "i_sc", "v_oc", "fill_factor"],
}
STRUCT = {"desoto": "desoto", "mpp": "max_power"}


def pascal(name: str) -> str:
    """Return PascalCase."""
    return "".join(w.capitalize() for w in name.split("_"))


def camel(name: str) -> str:
    """Return camelCase."""
    p = pascal(name)
    return p[0].lower() + p[1:]


def csharp() -> None:
    """Native imports, public methods and record types for C#."""
    native, solar, types = [], [], []
    for kind, cname, ctype in (("desoto", "DesotoParameters", "desoto"), ("mpp", "MaxPowerPoint", "max_power")):
        for sfx, cs, scalar in (("", "double", "Double"), ("_f32", "float", "Single")):
            fields = ", ".join(f"{cs} {pascal(f)}" for f in FIELDS[kind])
            types.append(
                f"/// <summary>Record of the C struct rm_solar_{ctype}{sfx}.</summary>\n"
                f"[StructLayout(LayoutKind.Sequential)]\n"
                f"public readonly record struct {cname}{'F32' if sfx else ''}({fields});\n"
            )
    for name, args, kind in FUNCTIONS:
        for sfx, cs in (("", "double"), ("_f32", "float")):
            out = {"scalar": cs, "desoto": "DesotoParameters" + ("F32" if sfx else ""),
                   "mpp": "MaxPowerPoint" + ("F32" if sfx else "")}[kind]
            native.append(
                f'    [LibraryImport(Library, EntryPoint = "rm_solar_{name}{sfx}")]\n'
                f"    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]\n"
                f"    internal static partial int rm_solar_{name}{sfx}("
                + ", ".join(f"{cs} {a}" for a in args)
                + f", out {out} result, ref ErrorDetail detail);\n"
            )
            call = ", ".join(camel(a) for a in args)
            solar.append(
                f"    /// <summary>Calls the C function rm_solar_{name}{sfx}. The user page gives inputs, units and result.</summary>\n"
                f"    public static {out} {pascal(name)}(" + ", ".join(f"{cs} {camel(a)}" for a in args) + ")\n"
                "    {\n        var detail = default(ErrorDetail);\n"
                f"        int status = Native.rm_solar_{name}{sfx}({call}, out {out} result, ref detail);\n"
                "        if (status != 0)\n        {\n            throw new SolarException(status, in detail);\n        }\n\n"
                "        return result;\n    }\n"
            )
    base = ROOT / "csharp/src"
    for file, text, tail in (("Native.cs", "\n".join(native), True), ("Solar.cs", "\n".join(solar), True)):
        path = base / file
        source = path.read_text(encoding="utf-8").rstrip()
        assert source.endswith("}")
        path.write_text(source[:-1].rstrip() + "\n\n" + text + "\n}\n", encoding="utf-8")
    path = base / "Types.cs"
    path.write_text(path.read_text(encoding="utf-8").rstrip() + "\n\n" + "\n".join(types), encoding="utf-8")


if __name__ == "__main__":
    {"csharp": csharp}[sys.argv[1]]()
