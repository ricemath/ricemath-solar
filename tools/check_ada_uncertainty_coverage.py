"""List the C uncertainty functions that have no Ada Measured form.

Standard library only. Reads capi/include/ricemath_solar_uncertain.h and ada/src/*.ads.
A C function is a name with a _u or _propagate entry point; the _f32 entry points count
with the f64 form as one function. An Ada Measured form is a function whose parameter
list names the type Measured. Exit 0 when none is missing, else 1.
With --half the list is cut to its first half (the larger half for an odd count).
"""
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent


def c_names() -> set[str]:
    """Return the function names that have a _u or _propagate entry point."""
    text = (ROOT / "capi/include/ricemath_solar_uncertain.h").read_text()
    pattern = r"rm_solar_([a-z0-9_]+?)(?:_f32)?_(?:u|propagate)\("
    return {m.group(1) for m in re.finditer(pattern, text)}


def ada_names() -> set[str]:
    """Return the names of the Ada functions that take a Measured argument."""
    names = set()
    for path in sorted((ROOT / "ada/src").glob("*.ads")):
        text = path.read_text()
        for m in re.finditer(r"function\s+(\w+)\s*(\(.*?\))?\s*return", text, re.DOTALL):
            if m.group(2) and "Measured" in m.group(2):
                names.add(m.group(1).lower())
    return names


def missing() -> list[str]:
    """Return the sorted names with no Ada Measured form."""
    return sorted(c_names() - ada_names())


def main(argv: list[str]) -> int:
    """Print the missing names; return 1 when any is missing."""
    miss = missing()
    if "--half" in argv:
        miss = miss[: (len(miss) + 1) // 2]
    sys.stdout.write("".join(f"{n}: no Ada Measured form\n" for n in miss))
    sys.stdout.write(f"{len(miss)} missing\n")
    return 1 if miss else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
