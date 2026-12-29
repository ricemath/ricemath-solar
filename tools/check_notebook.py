"""Check notebooks/first_steps.ipynb against the package that the gate builds (standard library).

The code cells run in plain Python in one namespace (no Jupyter). Each stored output must agree
with the new output: the words are equal and each number agrees to 1e-12 relative. Anchor
results are also compared with the fixtures in tests/fixtures/ and with the guide pages.
Usage: check_notebook.py [--self-test]. Set PYTHONPATH and RICEMATH_SOLAR_LIB as the gate does.
"""

import importlib
import json
import os
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "tools"))

NOTEBOOK = ROOT / "notebooks" / "first_steps.ipynb"
NUMBER = re.compile(r"[-+]?(?:\d+\.?\d*|\.\d+)(?:[eE][-+]?\d+)?")
REL = 1e-12


def agree(stored: str, fresh: str) -> str | None:
    """Return None when the texts agree, else a short reason."""
    a, b = NUMBER.findall(stored), NUMBER.findall(fresh)
    if NUMBER.sub("#", stored) != NUMBER.sub("#", fresh) or len(a) != len(b):
        return f"text differs: stored {stored!r}, new {fresh!r}"
    for x, y in zip(a, b, strict=True):
        fx, fy = float(x), float(y)
        if abs(fx - fy) > REL * max(abs(fx), abs(fy)):
            return f"number {x} differs from {y}"
    return None


def stored_text(cell: dict) -> str:
    """Join the stored output text of one cell."""
    text = ""
    for output in cell.get("outputs", []):
        if output["output_type"] == "stream":
            text += "".join(output["text"])
        else:
            text += "".join(output["data"]["text/plain"])
    return text


def fixture(function: str, variant: str, args: list[float]) -> float:
    """Return the expected value of a fixture row."""
    for line in (ROOT / "tests/fixtures/values.tsv").read_text(encoding="utf-8").splitlines():
        if line.startswith("#"):
            continue
        f = line.split("\t")
        if f[0] != function or f[1] != variant or f[12] != "-":
            continue
        row = [float(v) for v in f[2:12] if v != "-"]
        if row == args:
            return float(f[13])
    msg = f"no fixture row for {function} {variant} {args}"
    raise SystemExit(msg)


# label printed in the notebook -> fixture row (function, variant, arguments)
SPA_ARGS = [2452930.312847222, 67.0, 39.742476, -105.1786, 1830.14, 820.0, 11.0, 0.5667]
ANCHORS = {
    "zenith": ("solar_position", "zenith", SPA_ARGS),
    "azimuth": ("solar_position", "azimuth", SPA_ARGS),
    "relative air mass": ("relative_air_mass", "-", [60.0]),
    "haurwitz ghi": ("haurwitz_ghi", "-", [60.0]),
    "sky diffuse": ("isotropic_sky_diffuse", "-", [30.0, 500.0]),
    "ground": ("ground_diffuse", "-", [30.0, 800.0, 0.2]),
    "beam": ("beam_component", "-", [30.0, 180.0, 30.0, 180.0, 800.0]),
}
# numbers printed on docs/guide/numbers-with-an-uncertainty.md (four decimals)
GUIDE = ("plain:     46.6216", "uncertain: 46.6216 +/- 0.1351")


def anchors(fresh: dict[str, str]) -> list[str]:
    """Compare printed anchor numbers with the fixtures and the guide page."""
    faults = []
    printed = {}
    for text in fresh.values():
        for line in text.splitlines():
            for label in ANCHORS:
                if line.startswith(label + " ") and NUMBER.fullmatch(line[len(label) + 1:]):
                    printed[label] = float(line[len(label) + 1:])
    for label, (function, variant, args) in ANCHORS.items():
        want = fixture(function, variant, args)
        got = printed.get(label)
        if got is None or abs(got - want) > REL * abs(want):
            faults.append(f"anchor {label}: notebook {got}, fixture {want}")
    guide = (ROOT / "docs/guide/numbers-with-an-uncertainty.md").read_text(encoding="utf-8")
    joined = "\n".join(fresh.values())
    faults.extend(
        f"guide line {line!r} not in the guide page or in the notebook"
        for line in GUIDE
        if line not in guide or line not in joined
    )
    return faults


def main() -> int:
    """Run the checks; return the exit code."""
    if "--self-test" in sys.argv[1:]:
        assert agree("a 1.5 b 2e3\n", "a 1.5000000000001 b 2e3\n") is None
        assert agree("a 1.5\n", "a 1.6\n") is not None
        assert agree("a 1.5\n", "b 1.5\n") is not None
        assert agree("a 1.5\n", "a 1.5 2\n") is not None
        return 0
    os.environ["MPLBACKEND"] = "Agg"
    gen_notebook = importlib.import_module("gen_notebook")
    notebook = json.loads(NOTEBOOK.read_text(encoding="utf-8"))
    namespace: dict = {"__name__": "__notebook__"}
    faults: list[str] = []
    fresh: dict[str, str] = {}
    for cell in notebook["cells"]:
        if cell["cell_type"] != "code":
            continue
        text, value = gen_notebook.run("".join(cell["source"]), namespace)
        new = text + ("" if value is None else value)
        fresh[cell["id"]] = new
        reason = agree(stored_text(cell), new)
        if reason:
            faults.append(f"{cell['id']}: {reason}")
    faults += anchors(fresh)
    for fault in faults:
        sys.stderr.write(f"check_notebook: {fault}\n")
    return 1 if faults else 0


if __name__ == "__main__":
    sys.exit(main())
