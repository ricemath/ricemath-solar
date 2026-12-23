"""Writes tests/data/uncertain_reference.tsv: derivatives and std_dev at 50 digits.

The formulas are the models of spec/cell_temperature.yaml, written here from the spec. The
derivatives come from mpmath numerical differentiation at 50 digits, not from the Rust code.
Columns: function, point, then 7 values v0..v6, 7 std_devs u0..u6, 7 derivatives d0..d6 and
the std_dev sqrt(sum (d_i u_i)^2) for independent inputs. A column that the function does not
use holds "-". Run from the repository root:  python3 -I tools/oracle/uncertain_reference.py
"""

from pathlib import Path

from mpmath import diff, exp, mp, mpf, sqrt

mp.dps = 50

MODELS = {
    "sandia_module_temperature": lambda p, t, w, a, b: p * exp(a + b * w) + t,
    "sandia_cell_temperature": lambda p, t, w, a, b, d: p * exp(a + b * w) + t + p / 1000 * d,
    "faiman_temperature": lambda p, t, w, u0, u1: t + p / (u0 + u1 * w),
    "pvsyst_temperature": lambda p, t, w, uc, uv, e, al: t + p * al * (1 - e) / (uc + uv * w),
    "ross_temperature": lambda p, t, n: t + (n - 20) / 800 * p,
    "noct_simple_temperature": lambda p, t, n, e, ta: t + p / 800 * (n - 20) * (1 - e / ta),
    "generic_linear_temperature": lambda p, t, w, uc, du, e, ab: t + p * (ab - e) / (uc + du * w),
}
POINTS = {
    "sandia_module_temperature": [
        ["800", "25", "2", "-3.56", "-0.075"],
        ["1000", "-5", "0", "-3.47", "-0.0594"],
        ["50", "40", "10", "-2.98", "-0.0471"],
    ],
    "sandia_cell_temperature": [
        ["800", "25", "2", "-3.56", "-0.075", "3"],
        ["400", "10", "5", "-3.47", "-0.0594", "2"],
    ],
    "faiman_temperature": [["800", "25", "2", "25", "6.84"], ["1000", "5", "8", "29", "0"]],
    "pvsyst_temperature": [
        ["800", "25", "2", "29", "0", "0.1", "0.9"],
        ["600", "15", "4", "25", "1.2", "0.18", "0.85"],
    ],
    "ross_temperature": [["800", "25", "45"], ["300", "0", "47.5"]],
    "noct_simple_temperature": [["800", "25", "45", "0.1", "0.9"], ["500", "20", "47", "0.2", "0.8"]],
    "generic_linear_temperature": [
        ["800", "25", "2", "25", "6.84", "0.1", "0.9"],
        ["200", "5", "6", "30", "3", "0.2", "0.95"],
    ],
}


def sd_of(value: mpf, index: int) -> mpf:
    """A std_dev for input `index`: a fixed fraction of the value, with a floor."""
    return abs(value) * mpf(index + 1) / 100 + mpf("0.05")


def main() -> None:
    rows = ["function\tpoint\t" + "\t".join(f"{k}{i}" for k in "vud" for i in range(7)) + "\tstd_dev"]
    for name, model in MODELS.items():
        for number, text in enumerate(POINTS[name]):
            v = [mpf(x) for x in text]
            u = [sd_of(x, i) for i, x in enumerate(v)]
            d = []
            for i in range(len(v)):
                order = [1 if j == i else 0 for j in range(len(v))]
                d.append(diff(model, v, tuple(order)))
            sd = sqrt(sum((g * s) ** 2 for g, s in zip(d, u)))
            pad = ["-"] * (7 - len(v))
            cells = [mp.nstr(x, 40) for x in v] + pad
            cells += [mp.nstr(x, 40) for x in u] + pad
            cells += [mp.nstr(x, 40) for x in d] + pad
            rows.append("\t".join([name, str(number)] + cells + [mp.nstr(sd, 40)]))
    Path("tests/data/uncertain_reference.tsv").write_text("\n".join(rows) + "\n")


main()
