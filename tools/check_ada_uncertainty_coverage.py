"""Check Ada coverage of the C uncertainty functions.

Every C function with an uncertainty form (_u or _propagate, the _f32 form counted with its f64
form) must have a Measured overload in ada/src, or be in EXCEPTIONS with a reason. The check reads
only repo files and keeps no state. Usage: check_ada_uncertainty_coverage.py [--self-test]
"""

import re
import shutil
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADER = "capi/include/ricemath_solar_uncertain.h"
ADA_DIR = "ada/src"

# Function name -> reason it cannot have an Ada form. "Not written yet" is not a reason.
EXCEPTIONS: dict[str, str] = {}

BAD_REASONS = ("not written yet", "not yet written", "todo", "later")

FORM = re.compile(r"\brm_solar_([a-z0-9_]+?)(?:_f32)?_(?:u|propagate)(?:_f32)?\(")


def c_functions(header_text: str) -> list[str]:
    """Return the function names with an uncertainty form; f32 counts with f64."""
    return sorted({m.group(1) for m in FORM.finditer(header_text)})


def ada_has(name: str, ada_text: str) -> bool:
    """Return True when the Ada text declares a Measured form of the function."""
    pat = r"function\s+" + re.escape(name) + r"\b[^;]*?\bmeasured\b"
    return re.search(pat, ada_text, re.DOTALL | re.IGNORECASE) is not None


def check_exceptions(exceptions: dict[str, str]) -> list[str]:
    """Return the errors for empty or rejected exception reasons."""
    errors = []
    for name, reason in exceptions.items():
        if not reason.strip():
            errors.append(f"exception {name} has an empty reason")
        elif reason.strip().lower().rstrip(".") in BAD_REASONS:
            errors.append(f"exception {name}: reason {reason!r} is not accepted")
    return errors


def check(root: Path, exceptions: dict[str, str] | None = None) -> tuple[list[str], list[str]]:
    """Return the function names and the coverage errors for the tree at root."""
    exceptions = EXCEPTIONS if exceptions is None else exceptions
    funcs = c_functions((root / HEADER).read_text(encoding="utf-8"))
    ada = ""
    for f in sorted((root / ADA_DIR).glob("*.ads")):
        ada += f.read_text(encoding="utf-8") + "\n"
    errors = check_exceptions(exceptions)
    errors += [
        f"no Ada Measured form: {n}" for n in funcs if n not in exceptions and not ada_has(n, ada)
    ]
    return funcs, errors


def _fail(message: str) -> None:
    """Stop the self-test with a message."""
    raise SystemExit(message)


def self_test() -> None:
    """Prove that the check passes on good input and fails, by name, on removed forms."""
    sample = "rm_solar_a_u(x); rm_solar_a_f32_u(x); rm_solar_b_propagate(x);"
    if c_functions(sample) != ["a", "b"]:
        _fail("self-test: f32 and f64 forms must count as one function")
    if c_functions("rm_solar_a_propagate_f32(x);") != ["a"]:
        _fail("self-test: propagate f32 form not counted")
    if not (check_exceptions({"x": ""}) and check_exceptions({"x": "Not written yet"})):
        _fail("self-test: bad reasons must be rejected")
    if check_exceptions({"x": "takes ranges, not scalars"}):
        _fail("self-test: a real reason must be accepted")
    with tempfile.TemporaryDirectory() as tmp:
        tmp_root = Path(tmp)
        for rel in (HEADER, ADA_DIR):
            src = ROOT / rel
            dst = tmp_root / rel
            dst.parent.mkdir(parents=True, exist_ok=True)
            if src.is_dir():
                shutil.copytree(src, dst)
            else:
                shutil.copy(src, dst)
        funcs, errs = check(tmp_root, {})
        covered = [n for n in funcs if f"no Ada Measured form: {n}" not in errs]
        if not covered:
            _fail("self-test: no covered function to remove")
        with (tmp_root / HEADER).open("a", encoding="utf-8") as fh:
            fh.write("\nint rm_solar_zz_fake_function_u(void);\n")
        _, errs = check(tmp_root, {})
        if "no Ada Measured form: zz_fake_function" not in errs:
            _fail(f"self-test: fake function not reported: {errs}")
        vic = covered[0]
        for p in (tmp_root / ADA_DIR).glob("*.ads"):
            text = p.read_text(encoding="utf-8")
            p.write_text(
                re.sub(r"(?i)function\s+" + re.escape(vic) + r"\b", "function Renamed_" + vic, text),
                encoding="utf-8",
            )
        _, errs = check(tmp_root, {})
        if f"no Ada Measured form: {vic}" not in errs:
            _fail(f"self-test: removed form not reported: {errs}")
    print("self-test ok")


def main() -> int:
    """Run the coverage check or its self-test."""
    if "--self-test" in sys.argv:
        self_test()
        return 0
    funcs, errors = check(ROOT)
    if errors:
        print(f"Ada uncertainty coverage: FAIL ({len(errors)} of {len(funcs)} functions)")
        for e in errors:
            print("  " + e)
        return 1
    print(f"Ada uncertainty coverage ok: {len(funcs)} functions")
    return 0


if __name__ == "__main__":
    sys.exit(main())
