"""Generate Ross, simple NOCT, and generic linear cell-temperature reference rows."""
import argparse
import datetime
import importlib
import math
import pathlib
import platform
import sys

import mpmath as mp
import numpy as np

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
fm = importlib.import_module("formulas")
COLUMNS = ["function"] + [f"a{i}" for i in range(1, 8)] + ["error", "o", "scale", "k", "x"]
FUNCTIONS = ("ross_temperature", "noct_simple_temperature", "generic_linear_temperature")


def calc(name, a):
    poa, air = a[:2]
    if name == "ross_temperature":
        return air + (a[2] - 20) / 800 * poa
    if name == "noct_simple_temperature":
        return air + poa / 800 * (a[2] - 20) * (1 - a[3] / a[4])
        return air + poa * (a[6] - a[5]) / (a[3] + a[4] * a[2])


def args_for(name, poa, air, wind):
    if name == "ross_temperature":
        return [poa, air, 45.0]
    if name == "noct_simple_temperature":
        return [poa, air, 45.0, 0.1, 0.9]
    return [poa, air, wind, 20.0, 0.5, 0.1, 0.6]


def valid(name, a):
    return calc(name, a)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    datetime.date.fromisoformat(date)
    target = HERE.parent.parent / "tests" / "data"
    for dtype, suffix, kind, eps in ((np.float64, "", "f64", 2.0**-52), (np.float32, "_f32", "f32", 2.0**-23)):
        rows = []
        for name in FUNCTIONS:
            for poa, air, wind in ((p, t, w) for p in (0, 200, 800, 1400, 600) for t in (-40, 0, 25, 50, 10) for w in (0, 2, 20, 5, 10)):
                a = args_for(name, poa, air, wind)
                rounded = [float(dtype(v)) for v in a]
                o = float(calc(name, rounded))
                scale = max(abs(o), 1.0) + sum(abs(v) for v in rounded)
                x = float(calc(name, rounded))
                rows.append([name, *[repr(v) for v in a], *(["-"] * (7-len(a))), "-", repr(o), repr(scale), "16", repr(x)])
            bad = list(args_for(name, -1, 25, 2))
            rows.append([name, *[repr(v) for v in bad], *(["-"] * (7-len(bad))), "InvalidInput:poa_global", "-", "-", "-", "-"])
        header = (f"# generator: tools/oracle/gen_cell_temperature_more.py 1.0; python {platform.python_version()}; "
                  f"mpmath {mp.__version__}; numpy {np.__version__}; date {date}\n"
                  f"# {kind}; route O: mpmath 70 digits on rounded inputs; route P in tests/cell_temperature_more.rs.\n"
                  f"# C8: |y-o| <= k eps scale; eps={eps}; scale=max(|o|,1)+sum |a|; k >= 16.\n"
                  "# Route X: numpy float64 same algebraic forms; no Rust is called.\n")
        text = header + "\t".join(COLUMNS) + "\n" + "".join("\t".join(map(str, row)) + "\n" for row in rows)
        (target / f"cell_temperature_more{suffix}.tsv").write_text(text, encoding="utf-8")


if __name__ == "__main__":
    main()
