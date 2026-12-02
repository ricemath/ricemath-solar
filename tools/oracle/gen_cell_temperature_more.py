"""Generate independent reference rows for added cell-temperature models."""

import argparse
import datetime as dt
import pathlib
import platform
import sys

import mpmath as mp
import numpy as np

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

COLUMNS = ["function"] + [f"a{i}" for i in range(1, 8)] + ["error", "o", "scale", "k", "x"]
FUNCTIONS = ("ross_temperature", "noct_simple_temperature", "generic_linear_temperature")


def calc(name: str, a: list[float]) -> float:
    """Evaluate one model in specified operation order."""
    poa, air = a[:2]
    if name == "ross_temperature":
        return air + (a[2] - 20) / 800 * poa
    if name == "noct_simple_temperature":
        return air + poa / 800 * (a[2] - 20) * (1 - a[3] / a[4])
    return air + poa * (a[6] - a[5]) / (a[3] + a[4] * a[2])


def args_for(name: str, poa: float, air: float, wind: float) -> list[float]:
    """Return valid arguments for one named model."""
    if name == "ross_temperature":
        return [poa, air, 45.0]
    if name == "noct_simple_temperature":
        return [poa, air, 45.0, 0.1, 0.9]
    return [poa, air, wind, 20.0, 0.5, 0.1, 0.6]


def main() -> None:
    """Write f64 and f32 TSV fixtures for a caller-supplied date."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    dt.date.fromisoformat(date)
    target = HERE.parent.parent / "tests" / "data"
    cases = ((np.float64, "", "f64", 2.0**-52), (np.float32, "_f32", "f32", 2.0**-23))
    for dtype, suffix, kind, eps in cases:
        rows: list[list[str]] = []
        for name in FUNCTIONS:
            grid = ((p, t, w) for p in (0, 200, 800, 1400, 600)
                    for t in (-40, 0, 25, 50, 10) for w in (0, 2, 20, 5, 10))
            for poa, air, wind in grid:
                args = args_for(name, poa, air, wind)
                rounded = [float(dtype(v)) for v in args]
                oracle = calc(name, rounded)
                scale = max(abs(oracle), 1.0) + sum(abs(v) for v in rounded)
                fields = [name, *map(repr, args), *("-" for _ in range(7 - len(args)))]
                rows.append([*fields, "-", repr(oracle), repr(scale), "16", repr(oracle)])
            args = args_for(name, -1, 25, 2)
            fields = [name, *map(repr, args), *("-" for _ in range(7 - len(args)))]
            rows.append([*fields, "InvalidInput:poa_global", "-", "-", "-", "-"])
        header = (
            "# generator: tools/oracle/gen_cell_temperature_more.py 1.0; "
            f"python {platform.python_version()}; mpmath {mp.__version__}; "
            f"numpy {np.__version__}; date {date}\n"
            f"# {kind}; route O: mpmath 70 digits; route P in tests/cell_temperature_more.rs.\n"
            f"# C8: |y-o| <= k eps scale; eps={eps}; scale=max(|o|,1)+sum |a|; k >= 16.\n"
            "# Route X: numpy float64 same algebraic forms; no Rust is called.\n"
        )
        content = header + "\t".join(COLUMNS) + "\n"
        content += "".join("\t".join(row) + "\n" for row in rows)
        (target / f"cell_temperature_more{suffix}.tsv").write_text(content, encoding="utf-8")


if __name__ == "__main__":
    main()
