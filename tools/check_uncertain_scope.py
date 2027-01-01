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

# In-scope functions whose plain C function is not in the header yet. Their rows add the plain
# and the uncertain C forms together; the Rust forms exist. A name leaves this list when its C
# forms arrive, and the check fails while a listed name already has a form.
PENDING_C_BINDINGS: dict[str, str] = {}

# Rust functions with a _u or _propagate form, a plain C function and no uncertain C call. One
# line each, with a technical reason ("not written yet" is not a reason).
RUST_FORM_EXCEPTIONS: dict[str, str] = {
    "disc_kn": "Rust measured adapter; the C ABI requires its own binding task",
    "disc": "Rust measured adapter; the C ABI requires its own binding task",
    "current_at_voltage": "Rust measured adapter; the C ABI requires its own binding task",
    "voltage_at_current": "Rust measured adapter; the C ABI requires its own binding task",
    "open_circuit_voltage": "Rust measured adapter; the C ABI requires its own binding task",
    "short_circuit_current": "Rust measured adapter; the C ABI requires its own binding task",
    "julian_day": "Rust measured adapter; the C ABI requires its own binding task",
    "sapm_iam": "Rust measured adapter; the C ABI requires its own binding task",
    "desoto_parameters": "Rust measured adapter; the C ABI requires its own binding task",
    "max_power_point": "Rust measured adapter; the C ABI requires its own binding task",
    "panel_energy_day": "Rust measured adapter; the C ABI requires its own binding task",
}

PLAIN_HEADER = ROOT / "capi/include/ricemath_solar.h"
SRC = ROOT / "src"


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
    gaps = [n for n in in_scope(page) if n not in found and n not in PENDING_C_BINDINGS]
    gaps += [
        f"{n} (listed as pending but it has a C form: remove it from the list)"
        for n in PENDING_C_BINDINGS
        if n in found
    ]
    return gaps


def rust_forms(src: pathlib.Path) -> set[str]:
    """Plain names of the public Rust `<name>_u` and `<name>_propagate` functions in `src`."""
    names: set[str] = set()
    for path in sorted(src.rglob("*.rs")):
        text = path.read_text(encoding="utf-8")
        use_re = r"^pub use [\w:]*uncertain_forms::\{(.*?)\};"
        for block in re.findall(use_re, text, re.MULTILINE | re.DOTALL):
            names.update(re.findall(r"\b([a-z0-9_]+?)_(?:u|propagate)\b", block))
        names.update(
            re.findall(r"^pub fn ([a-z0-9_]+?)_(?:u|propagate)\b", text, re.MULTILINE)
        )
    return names


def rust_gaps(forms: set[str], plain: str, header: str) -> list[str]:
    """Rust functions with a form whose plain function is in the C header and the form is not."""
    in_plain = set(re.findall(r"\brm_solar_(\w+?)(?:_f32)?\(", plain))
    in_header = set(
        re.findall(r"\brm_solar_(\w+?)(?:_f32)?(?:_u|_propagate)\(", header)
    )
    gaps = [
        f"{n}: the plain function is in the C header and its _u or _propagate call is not"
        for n in sorted(forms)
        if n in in_plain and n not in in_header and n not in RUST_FORM_EXCEPTIONS
    ]
    gaps += [
        f"{n}: listed as an exception but the C header has its call: remove it"
        for n in sorted(RUST_FORM_EXCEPTIONS)
        if n in in_header
    ]
    return gaps


def main() -> int:
    """Print each gap and return 1 when there is one."""
    header = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else HEADER
    gaps = missing(PAGE.read_text(encoding="utf-8"), header.read_text(encoding="utf-8"))
    for name in gaps:
        print(
            f"no _u or _propagate form in the C header for in-scope function: {name}",
            file=sys.stderr,
        )
    extra = rust_gaps(
        rust_forms(SRC),
        PLAIN_HEADER.read_text(encoding="utf-8"),
        header.read_text(encoding="utf-8"),
    )
    for line in extra:
        print(f"Rust form without a C call: {line}", file=sys.stderr)
    gaps += extra
    return 1 if gaps else 0


if __name__ == "__main__":
    sys.exit(main())
