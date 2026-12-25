#!/usr/bin/env python3 -I
"""List the C uncertainty functions that have no Ada Measured form.

Standard library only. Reads capi/include/ricemath_solar_uncertain.h and ada/src/*.ads.
A C function is a name with a _u or _propagate entry point; the _f32 entry points count
with the f64 form as one function. An Ada Measured form is a function whose parameter
list names the type Measured. Exit 0 when none is missing, else 1.
Usage: python3 -I tools/check_ada_uncertainty_coverage.py [--half first]
"""
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent


def c_names():
    text = (ROOT / "capi/include/ricemath_solar_uncertain.h").read_text()
    names = set()
    for m in re.finditer(r"rm_solar_([a-z0-9_]+?)(?:_f32)?_(?:u|propagate)\(", text):
        names.add(m.group(1))
    return names


def ada_names():
    names = set()
    for p in sorted((ROOT / "ada/src").glob("*.ads")):
        text = p.read_text()
        for m in re.finditer(r"function\s+([A-Za-z0-9_]+)\s*(\(.*?\))?\s*return", text, re.S):
            if m.group(2) and "Measured" in m.group(2):
                names.add(m.group(1).lower())
    return names


def missing():
    return sorted(c_names() - ada_names())


def main(argv):
    miss = missing()
    if "--half" in argv:
        k = (len(miss) + 1) // 2
        miss = miss[:k]
    for n in miss:
        print(f"{n}: no Ada Measured form")
    print(f"{len(miss)} missing")
    return 1 if miss else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
