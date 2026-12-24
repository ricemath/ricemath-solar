"""Add the uncertain overload after the plain signature of each scoped function in the stubs.

Run `python3 -I tools/gen_python_uncertain_stubs.py` to write python/pyrmathsolar/__init__.pyi
and `python3 -I tools/gen_python_uncertain_stubs.py --check` to test that it is current.
The scoped names are the `_propagate` exports of capi/include/ricemath_solar_uncertain.h.
"""

import ast
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
STUBS = ROOT / "python/pyrmathsolar/__init__.pyi"
HEADER = ROOT / "capi/include/ricemath_solar_uncertain.h"
RECORDS = {
    "Components",
    "TrackerSurface",
    "Geocentric",
    "Topocentric",
    "SunTimes",
    "AnalyticPosition",
}
IGNORE = "# pyright: ignore[reportOverlappingOverload]"
LAST_IMPORT ="from ._native import LibraryNotFoundError as LibraryNotFoundError\n"
TYPING = "from typing import Protocol, TypeVar, overload\n"
PRELUDE = """

class UncertainScalar(Protocol):
    @property
    def nominal(self) -> float: ...
    @property
    def std_dev(self) -> float: ...

_U = TypeVar("_U", bound=UncertainScalar)

class NearLimitWarning(UserWarning): ...

"""
RECORD_CLASSES = "".join(
    f"@dataclass(frozen=True)\nclass Uncertain{r}:\n    unavailable: dict[str, str]\n\n"
    for r in sorted(RECORDS)
)


def scoped() -> set[str]:
    """Return the names that have a _propagate export in the C header."""
    text = HEADER.read_text(encoding="utf-8")
    return set(re.findall(r"rm_solar_([a-z_0-9]+)_propagate", text))


def overload_of(node: ast.FunctionDef) -> str:
    """Write the uncertain overload of a plain function stub."""
    params = []
    for arg in node.args.args:
        kind = ast.unparse(arg.annotation) if arg.annotation else "object"
        params.append(f"{arg.arg}: float | _U" if kind == "float" else f"{arg.arg}: {kind}")
    result = ast.unparse(node.returns) if node.returns else "None"
    result = "_U" if result == "float" else f"Uncertain{result}"
    return f"def {node.name}({', '.join(params)}) -> {result}: ..."


def mark(source: str) -> str:
    """Mark each plain overload: a plain float call also fits the uncertain one that follows."""
    lines = source.splitlines()
    for i, line in enumerate(lines[:-1]):
        found = re.match(r"def (\w+)\(", lines[i + 1]) if line == "@overload" else None
        if not found or IGNORE in lines[i + 1]:
            continue
        later = [k for k in range(i + 2, len(lines)) if lines[k] == "@overload"]
        if later and lines[later[0] + 1].startswith(f"def {found[1]}("):
            lines[i + 1] += f"  {IGNORE}"
    return "\n".join(lines) + "\n"


def build(source: str) -> str:
    """Return the stub text with the plain signature first and the overload second."""
    if "@overload" in source:
        return mark(source)
    tree = ast.parse(source)
    lines = source.splitlines()
    names = scoped()
    edits = []
    for node in tree.body:
        if isinstance(node, ast.FunctionDef) and node.name in names:
            plain = "\n".join(lines[node.lineno - 1 : node.end_lineno])
            text = f"@overload\n{plain}\n@overload\n{overload_of(node)}"
            edits.append((node.lineno - 1, node.end_lineno, text))
    for start, end, text in reversed(edits):
        lines[start:end] = text.split("\n")
    out = "\n".join(lines) + "\n"
    marker = "__version__: str\n\n"
    dataclasses = "from dataclasses import dataclass\n"
    out = out.replace(dataclasses, dataclasses + TYPING, 1)
    out = out.replace(marker, marker + RECORD_CLASSES, 1)
    return mark(out.replace(LAST_IMPORT, LAST_IMPORT + "\n" + PRELUDE.rstrip("\n") + "\n", 1))


def main() -> int:
    """Write the stubs, or with --check test that they are current."""
    source = STUBS.read_text(encoding="utf-8")
    result = build(source)
    if "--check" in sys.argv:
        ok = result == source and "@overload" in source
        stale = "stubs stale: run python3 -I tools/gen_python_uncertain_stubs.py"
        print("stubs current" if ok else stale)
        return 0 if ok else 1
    STUBS.write_text(result, encoding="utf-8")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
