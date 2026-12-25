"""Gate check of the uncertainty scope page against the C header.

Each function that docs/uncertainty-scope.md names as in scope needs a _u or _propagate form
in capi/include/ricemath_solar_uncertain.h. Standard library only.
"""
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
PAGE = ROOT / "docs/uncertainty-scope.md"
HEADER = ROOT / "capi/include/ricemath_solar_uncertain.h"


def in_scope(page: str) -> list[str]:
    """Names (the part after the module path) of the rows whose scope cell is `in scope`."""
    names: list[str] = []
    for line in page.splitlines():
        cells = [c.strip() for c in line.split("|")]
        if len(cells) > 3 and cells[2] == "in scope":
            m = re.fullmatch(r"`(?:\w+::)*(\w+)`", cells[1])
            if m and m[1] not in names:
                names.append(m[1])
    return names


def missing(page: str, header: str) -> list[str]:
    """In-scope names with no rm_solar_<name>_u, _propagate (or f32 form) in the header."""
    found = set(re.findall(r"\brm_solar_(\w+?)(?:_f32)?(?:_u|_propagate)\(", header))
    return [n for n in in_scope(page) if n not in found]


def main() -> int:
    """Print each gap and return 1 when there is one."""
    header = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else HEADER
    gaps = missing(PAGE.read_text(encoding="utf-8"), header.read_text(encoding="utf-8"))
    for name in gaps:
        print(f"no _u or _propagate form in the C header for in-scope function: {name}",
              file=sys.stderr)
    return 1 if gaps else 0


if __name__ == "__main__":
    sys.exit(main())
