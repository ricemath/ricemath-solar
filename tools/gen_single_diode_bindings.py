"""Add the single-diode exports of the C header to the language bindings (run once per language)."""

import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
NAMES = [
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
    for kind, cname, ctype in (
        ("desoto", "DesotoParameters", "desoto"),
        ("mpp", "MaxPowerPoint", "max_power"),
    ):
        for sfx, cs in (("", "double"), ("_f32", "float")):
            fields = ", ".join(f"{cs} {pascal(f)}" for f in FIELDS[kind])
            types.append(
                f"/// <summary>Record of the C struct rm_solar_{ctype}{sfx}.</summary>\n"
                f"[StructLayout(LayoutKind.Sequential)]\n"
                f"public readonly record struct {cname}{'F32' if sfx else ''}({fields});\n"
            )
    for name, args, kind in FUNCTIONS:
        for sfx, cs in (("", "double"), ("_f32", "float")):
            out = {
                "scalar": cs,
                "desoto": "DesotoParameters" + ("F32" if sfx else ""),
                "mpp": "MaxPowerPoint" + ("F32" if sfx else ""),
            }[kind]
            native.append(
                f'    [LibraryImport(Library, EntryPoint = "rm_solar_{name}{sfx}")]\n'
                f"    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]\n"
                f"    internal static partial int rm_solar_{name}{sfx}("
                + ", ".join(f"{cs} {a}" for a in args)
                + f", out {out} result, ref ErrorDetail detail);\n"
            )
            call = ", ".join(camel(a) for a in args)
            solar.append(
                f"    /// <summary>Calls the C function rm_solar_{name}{sfx}. The "
                f"user page gives inputs, units and result.</summary>\n"
                f"    public static {out} {pascal(name)}("
                + ", ".join(f"{cs} {camel(a)}" for a in args)
                + ")\n"
                "    {\n        var detail = default(ErrorDetail);\n"
                f"        int status = Native.rm_solar_{name}{sfx}({call}, out "
                f"{out} result, ref detail);\n"
                "        if (status != 0)\n        "
                "{\n            throw new SolarException(status, in detail);\n        }\n\n"
                "        return result;\n    }\n"
            )
    base = ROOT / "csharp/src"
    for file, text, _tail in (
        ("Native.cs", "\n".join(native), True),
        ("Solar.cs", "\n".join(solar), True),
    ):
        path = base / file
        source = path.read_text(encoding="utf-8").rstrip()
        assert source.endswith("}")
        path.write_text(source[:-1].rstrip() + "\n\n" + text + "\n}\n", encoding="utf-8")
    path = base / "Types.cs"
    path.write_text(
        path.read_text(encoding="utf-8").rstrip() + "\n\n" + "\n".join(types), encoding="utf-8"
    )


def java() -> None:
    """Generate records and methods for Java."""
    path = ROOT / "java/src/main/java/com/ricemath/solar/Solar.java"
    source = path.read_text(encoding="utf-8")
    records, methods = [], []
    for kind, cname, ctype in (
        ("desoto", "DesotoParameters", "desoto"),
        ("mpp", "MaxPowerPoint", "max_power"),
    ):
        for sfx, jt in (("", "double"), ("_f32", "float")):
            f = ", ".join(f"{jt} {camel(x)}" for x in FIELDS[kind])
            doc = "".join(f"     * @param {camel(x)} {x}\n" for x in FIELDS[kind])
            records.append(
                f"    /** Value copied from the native "
                f"rm_solar_{ctype}{sfx}.\n{doc}     */\n"
                f"    public record {cname}{'F32' if sfx else ''}({f}) {{}}\n"
            )
    for name, args, kind in FUNCTIONS:
        for sfx, jt in (("", "double"), ("_f32", "float")):
            params = ", ".join(f"{jt} {camel(a)}" for a in args)
            doc = "".join(
                f"     * @param {camel(a)} {a}; see the user page for units and ranges\n"
                for a in args
            )
            head = (
                f"    /** Calls rm_solar_{name}{sfx}.\n{doc}     *\n"
                "     * @return the calculated value, copied into Java memory\n"
                "     * @throws SolarException if the native library rejects an "
                "input or cannot produce a value\n     */\n"
            )
            call = ", ".join(camel(a) for a in args)
            if kind == "scalar":
                conv = "doubleValue" if not sfx else "floatValue"
                body = (
                    f"    public static {jt} {camel(name)}({params}) {{\n"
                    f'        return Native.scalar("rm_solar_{name}{sfx}", '
                    f"{'true' if sfx else 'false'}, {call}).{conv}();\n    }}\n"
                )
            else:
                n = len(FIELDS[kind])
                width = 4 if sfx else 8
                rec = {"desoto": "DesotoParameters", "mpp": "MaxPowerPoint"}[kind] + (
                    "F32" if sfx else ""
                )
                getter = "JAVA_FLOAT" if sfx else "JAVA_DOUBLE"
                reads = ", ".join(f"out.get({getter}, {i * width})" for i in range(n))
                body = (
                    f"    public static {rec} {camel(name)}({params}) {{\n"
                    "        try (Arena arena = Arena.ofConfined()) {\n"
                    f"            MemorySegment out = arena.allocate({n * width}, {width});\n"
                    "            MemorySegment detail = arena.allocate(208, 8);\n"
                    f'            Native.check(Native.call("rm_solar_{name}{sfx}", '
                    f"{call}, out, detail), detail);\n"
                    f"            return new {rec}({reads});\n        }}\n    }}\n"
                )
            methods.append(head + body)
    anchor = "    public record ComponentsF32(float ghi, float dni, float dhi) {}\n"
    assert anchor in source
    source = source.replace(anchor, anchor + "".join(records), 1)
    source = source.rstrip()
    assert source.endswith("}")
    path.write_text(source[:-1] + "".join(methods) + "}\n", encoding="utf-8")


if __name__ == "__main__":
    {"csharp": csharp, "java": java}[sys.argv[1]]()
