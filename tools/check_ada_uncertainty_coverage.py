"""Coverage check: every C function with an uncertainty form (_u or _propagate, the _f32 form
counted with its f64 form) must have a Measured overload in ada/src, or be in EXCEPTIONS with a
reason. Reads only repo files; keeps no state. Usage: check_ada_uncertainty_coverage.py [--self-test]
"""
import os
import re
import sys
import tempfile
from pathlib import Path

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
HEADER = "capi/include/ricemath_solar_uncertain.h"
ADA_DIR = "ada/src"

# function name -> reason it cannot have an Ada form. "Not written yet" is not a reason.
EXCEPTIONS = {}

BAD_REASONS = ("not written yet", "not yet written", "todo", "later")

FORM = re.compile(r"\brm_solar_([a-z0-9_]+?)(?:_f32)?_(?:u|propagate)(?:_f32)?\(")


def c_functions(header_text):
    """Function names with an uncertainty form; the _f32 form counts with its f64 form."""
    return sorted({m.group(1) for m in FORM.finditer(header_text)})


def ada_has(name, ada_text):
    pat = r"function\s+" + re.escape(name) + r"\b[^;]*?\bmeasured\b"
    return re.search(pat, ada_text, re.DOTALL | re.IGNORECASE) is not None


def check_exceptions(exceptions):
    errors = []
    for name, reason in exceptions.items():
        if not reason.strip():
            errors.append(f"exception {name} has an empty reason")
        elif reason.strip().lower().rstrip(".") in BAD_REASONS:
            errors.append(f"exception {name}: reason {reason!r} is not accepted")
    return errors


def check(root, exceptions=None):
    exceptions = EXCEPTIONS if exceptions is None else exceptions
    with open(os.path.join(root, HEADER), encoding="utf-8") as fh:
        funcs = c_functions(fh.read())
    ada = ""
    d = os.path.join(root, ADA_DIR)
    for f in sorted(os.listdir(d)):
        if f.endswith(".ads"):
            with open(os.path.join(d, f), encoding="utf-8") as fh:
                ada += fh.read() + "\n"
    errors = check_exceptions(exceptions)
    for n in funcs:
        if n not in exceptions and not ada_has(n, ada):
            errors.append(f"no Ada Measured form: {n}")
    return funcs, errors


def self_test():
    import shutil

    # the f32 and f64 forms count as one function
    assert c_functions("rm_solar_a_u(x); rm_solar_a_f32_u(x); rm_solar_b_propagate(x);") == ["a", "b"]
    assert c_functions("rm_solar_a_propagate_f32(x);") == ["a"]
    # reasons
    assert check_exceptions({"x": ""}) and check_exceptions({"x": "Not written yet"})
    assert not check_exceptions({"x": "takes ranges, not scalars"})
    # a removed form is reported by name, in a temporary copy
    with tempfile.TemporaryDirectory() as tmp:
        for rel in (HEADER, ADA_DIR):
            src = os.path.join(ROOT, rel)
            dst = os.path.join(tmp, rel)
            Path(dst).parent.mkdir(parents=True, exist_ok=True)
            if os.path.isdir(src):
                shutil.copytree(src, dst)
            else:
                shutil.copy(src, dst)
        funcs, _ = check(tmp, {})
        covered = [n for n in funcs if _ == [] or (f"no Ada Measured form: {n}") not in _]
        if not covered:
            print("self-test: no covered function to remove (skipping removal case)")
        else:
            victim = covered[0]
            with open(os.path.join(tmp, HEADER), "a", encoding="utf-8") as fh:
                fh.write("\nint rm_solar_zz_fake_function_u(void);\n")
            _, errs = check(tmp, {})
            assert "no Ada Measured form: zz_fake_function" in errs, errs
            del victim
            # remove one real Ada form
            vic = covered[0]
            d = os.path.join(tmp, ADA_DIR)
            for f in os.listdir(d):
                p = os.path.join(d, f)
                if f.endswith(".ads"):
                    t = Path(p).read_text(encoding="utf-8")
                    t2 = re.sub(r"(?i)function\s+" + re.escape(vic) + r"\b", "function Renamed_" + vic, t)
                    Path(p).write_text(t2, encoding="utf-8")
            _, errs = check(tmp, {})
            assert f"no Ada Measured form: {vic}" in errs, errs
    print("self-test ok")


def main():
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
