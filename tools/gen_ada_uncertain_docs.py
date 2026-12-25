"""Write the section 'Functions with an uncertainty form' of docs/ada.md.

Standard library only. Reads ada/src/*.ads. For each function that has a
Measured overload, the section shows one plain call and one call with Measured
inputs, with the argument names and the return types of the real signatures.
The text between the two marker lines of docs/ada.md is replaced; nothing else
is changed. With --check the file is not written: exit 1 when it differs.
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
BEGIN = (
    "<!-- ada-uncertain-functions begin: "
    "written by tools/gen_ada_uncertain_docs.py -->"
)
END = "<!-- ada-uncertain-functions end -->"
FUNC = re.compile(r"function\s+(\w+)\s*(\(.*?\))?\s*return\s+([\w.]+)\s*;", re.DOTALL)


def params(text: str) -> list[tuple[list[str], str]]:
    """Split a parameter list into (names, type) pairs."""
    body = text.strip()[1:-1]
    out = []
    for part in body.split(";"):
        if ":" not in part:
            continue
        names, typ = part.split(":", 1)
        typ = " ".join(typ.split()).split(":=")[0].strip()
        out.append(([n.strip() for n in names.split(",")], typ))
    return out


def collect(root: pathlib.Path = ROOT) -> dict[str, dict]:
    """Return {Name: info} for the functions that have a Measured overload."""
    plain: dict[tuple[str, str], tuple[list[tuple[list[str], str]], str]]
    plain = {}
    meas: dict[str, dict] = {}
    for path in sorted((root / "ada/src").glob("*.ads")):
        if "-" not in path.stem:
            continue
        words = path.stem.split("-", 1)[1].split("_")
        pkg = "Ricemath_Solar." + "_".join(w.capitalize() for w in words)
        for m in FUNC.finditer(path.read_text()):
            name, plist, ret = m.group(1), m.group(2), m.group(3)
            ps = params(plist) if plist else []
            if any("Measured" in t for _, t in ps):
                meas[name] = {"pkg": pkg, "params": ps, "ret": ret}
            else:
                plain[(pkg, name)] = (ps, ret)
    for name, info in meas.items():
        p = plain.get((info["pkg"], name))
        info["plain_ret"] = p[1] if p else "Result"
        info["plain_names"] = [n for ns, _ in p[0] for n in ns] if p else None
    return meas


def render(root: pathlib.Path = ROOT) -> str:
    """Return the generated section text."""
    meas = collect(root)
    lines = [
        BEGIN, "",
        "## Functions with an uncertainty form", "",
        (
            f"These {len(meas)} functions have a `Measured` overload with the "
            "same name and the same argument order. Each `Measured` is a "
            "`Value` and a `Std_Dev`; `M.Exact (X)` is a number with no "
            "uncertainty. The last argument `R` is an optional correlation "
            "matrix. A result that is `Ok` has the value, the standard "
            "deviation, the gradient and the note, as described in the "
            "section above. In the examples, each argument of the second "
            "call is a `Measured` such as `(800.0, 10.0)`."
        ),
        "",
    ]
    for name in sorted(meas):
        info = meas[name]
        args = []
        for names, typ in info["params"]:
            args += [n for n in names if n != "R" or "Correlation" not in typ]
        call = ", ".join(args)
        pn = info["plain_names"]
        plain_args = ", ".join(pn if pn is not None else args)
        pkg = info["pkg"]
        lines += [
            f"### {name} (uncertainty)", "",
            (
                f"Package `{pkg}`. Plain call, then the call with "
                "`Measured` inputs:"
            ), "",
            "```ada",
            (
                f"Plain : constant {info['plain_ret']} := "
                f"{name} ({plain_args});"
            ),
            f"Meas  : constant {info['ret']} := {name} ({call});",
            "```", "",
        ]
    lines += [END]
    return "\n".join(lines)


def main(argv: list[str]) -> int:
    """Write or check the section of docs/ada.md; return the exit code."""
    path = ROOT / "docs/ada.md"
    text = path.read_text()
    section = render()
    if BEGIN in text:
        head, rest = text.split(BEGIN, 1)
        tail = rest.split(END, 1)[1]
        new = head + section + tail
    else:
        anchor = "## Numbers with an uncertainty"
        i = text.index(anchor)
        j = text.index("\n## ", i + 5)
        new = text[:j] + "\n" + section + "\n" + text[j:]
    if "--check" in argv:
        return 0 if new == text else 1
    path.write_text(new)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
