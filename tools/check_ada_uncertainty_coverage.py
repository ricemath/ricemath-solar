"""Check that each C uncertainty function has an Ada Measured form.

Standard library only. Reads capi/include/ricemath_solar_uncertain.h and ada/src/*.ads.
A C function is a name with a _u or _propagate entry point; the _f32 entry points count
with the f64 form as one function. An Ada Measured form is a function whose parameter
list names the type Measured. A function that cannot have an Ada form is in EXCEPTIONS
with its reason. Exit 0 when none is missing, else 1.
With --half the list is cut to its first half (the larger half for an odd count).
With --self-test the checker proves, in a temporary copy of the input, that it fails.
"""

import pathlib
import re
import shutil
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parent.parent
HEADER = "capi/include/ricemath_solar_uncertain.h"

# Function name -> reason it cannot have an Ada Measured form. 'Not written yet' is no reason.
EXCEPTIONS: dict[str, str] = {
    "airmass_kasten1966": (
        "Ada has no plain airmass_kasten1966: Relative_Air_Mass is the Kasten-Young 1989 "
        "formula, a different function, so a Measured form has no plain value to match"
    ),
}

NAME_PATTERN = r"rm_solar_([a-z0-9_]+?)(?:_f32)?_(?:u|propagate)\("
BAD_REASONS = ("not written yet", "not yet written", "todo", "later")


def c_names(root: pathlib.Path = ROOT) -> set[str]:
    """Return the function names that have a _u or _propagate entry point."""
    text = (root / HEADER).read_text()
    return {m.group(1) for m in re.finditer(NAME_PATTERN, text)}


def ada_names(root: pathlib.Path = ROOT) -> set[str]:
    """Return the names of the Ada functions that take a Measured argument."""
    names = set()
    for path in sorted((root / "ada/src").glob("*.ads")):
        text = path.read_text()
        for m in re.finditer(r"function\s+(\w+)\s*(\(.*?\))?\s*return", text, re.DOTALL):
            if m.group(2) and "Measured" in m.group(2):
                names.add(m.group(1).lower())
    return names


def bad_exceptions(exceptions: dict[str, str]) -> list[str]:
    """Return the exception entries whose reason is empty or is 'not written yet'."""
    return sorted(
        name
        for name, reason in exceptions.items()
        if not reason.strip() or reason.strip().lower().rstrip(".") in BAD_REASONS
    )


def missing(root: pathlib.Path = ROOT, exceptions: dict[str, str] | None = None) -> list[str]:
    """Return the sorted names with no Ada Measured form and no valid reason."""
    listed = EXCEPTIONS if exceptions is None else exceptions
    bad = set(bad_exceptions(listed))
    allowed = set(listed) - bad
    return sorted(c_names(root) - ada_names(root) - allowed)


def self_test() -> int:
    """Prove the checker can fail, in a temporary copy of the input."""
    fails: list[str] = []
    names = sorted(c_names() & ada_names())
    if not names:
        return 1
    victim = names[0]
    with tempfile.TemporaryDirectory() as tmp:
        copy = pathlib.Path(tmp)
        (copy / "capi/include").mkdir(parents=True)
        shutil.copy(ROOT / HEADER, copy / HEADER)
        shutil.copytree(ROOT / "ada/src", copy / "ada/src")
        for path in (copy / "ada/src").glob("*.ads"):
            text = path.read_text()
            cut = re.sub(
                rf"function\s+{victim}\b", f"function Removed_{victim}", text, flags=re.IGNORECASE
            )
            path.write_text(cut)
        if victim not in missing(copy, {}):
            fails.append("a removed Ada form is not reported")
    if missing(ROOT, {}) != missing(ROOT, {}):
        fails.append("the result is not stable")
    if bad_exceptions({"a": "not written yet", "b": "", "c": "takes a slice"}) != ["a", "b"]:
        fails.append("a bad reason is not rejected")
    if bad_exceptions(EXCEPTIONS):
        fails.append("the exception list has a bad reason")
    pair = "rm_solar_x_u( rm_solar_x_f32_u( rm_solar_y_f32_propagate("
    found = {m.group(1) for m in re.finditer(NAME_PATTERN, pair)}
    if found != {"x", "y"}:
        fails.append("an _f32 and f64 pair does not count as one function")
    sys.stdout.write("".join(f"self-test: {f}\n" for f in fails))
    return 1 if fails else 0


def main(argv: list[str]) -> int:
    """Print the missing names; return 1 when any is missing."""
    if "--self-test" in argv:
        return self_test()
    miss = missing()
    bad = bad_exceptions(EXCEPTIONS)
    if "--half" in argv:
        miss = miss[: (len(miss) + 1) // 2]
    sys.stdout.write("".join(f"{n}: no Ada Measured form\n" for n in miss))
    sys.stdout.write("".join(f"{n}: exception has no valid reason\n" for n in bad))
    sys.stdout.write(f"{len(miss)} missing\n")
    return 1 if miss or bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
