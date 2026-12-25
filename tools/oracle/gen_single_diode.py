"""Generate independent reference rows for the single-diode module (mpmath, 60 digits).

Shares no code with the crate. Each row has one output in the column `field`. Route X is the
closed form of the open-circuit voltage (numpy) where Rs = 0 and Rsh is infinite.
"""

import argparse
import datetime as dt
import pathlib
import platform
from collections.abc import Callable
from typing import Any

import mpmath as mp
import numpy as np

mp.mp.dps = 60
HERE = pathlib.Path(__file__).resolve().parent
COLUMNS = ["function", *[f"a{i}" for i in range(1, 11)], "error", "o", "tol", "x", "field"]
K_EV = mp.mpf("1.380649e-23") / mp.mpf("1.602176634e-19")
INF = float("inf")
DESOTO = (0.003, 1.8, 6.0, 1e-10, 300.0, 0.3, 1.121, -0.0002677)
CIRCUITS = [
    (6.0, 1e-10, 1.8, 0.3, 300.0),
    (6.0, 1e-10, 1.8, 0.0, INF),
    (6.0, 1e-10, 1.8, 0.0, 300.0),
    (6.0, 1e-10, 1.8, 0.3, INF),
    (1.2, 3e-9, 2.1, 0.8, 90.0),
    (0.05, 1e-7, 1.0, 5.0, 1e4),
    (9.5, 2e-12, 2.5, 0.05, 1e3),
]
NAMES = ["il", "i0", "a", "rs", "rsh"]
FIELDS = ("v_mp", "i_mp", "p_mp", "i_sc", "v_oc", "fill_factor")


def desoto(args: list[float]) -> list[Any]:
    """Return [il, i0, a, rs, rsh] of the De Soto model in mpmath; args as the Rust function."""
    s, t, alpha, a_ref, il_ref, i0_ref, rsh_ref, rs, eg_ref, deg = (mp.mpf(x) for x in args)
    tk, tr = t + mp.mpf("273.15"), mp.mpf(25) + mp.mpf("273.15")
    eg = eg_ref * (1 + deg * (t - 25))
    il = s / 1000 * (il_ref + alpha * (t - 25))
    i0 = i0_ref * (tk / tr) ** 3 * mp.exp((eg_ref / tr - eg / tk) / K_EV)
    rsh = mp.inf if s == 0 else rsh_ref * 1000 / s
    return [il, i0, a_ref * tk / tr, rs, rsh]


def bisect(f: Callable[[Any], Any], lo: Any, hi: Any) -> Any:  # noqa: ANN401
    """Root of an increasing f on [lo, hi] by bisection to 60 digits."""
    for _ in range(400):
        mid = (lo + hi) / 2
        if f(mid) > 0:
            hi = mid
        else:
            lo = mid
    return (lo + hi) / 2


class Circuit:
    """Single-diode circuit in mpmath."""

    def __init__(self, params: list[float]) -> None:
        """Take [il, i0, a, rs, rsh]."""
        self.il, self.i0, self.a, self.rs = (mp.mpf(x) for x in params[:4])
        self.g = 0 if params[4] in (INF, mp.inf) else 1 / mp.mpf(params[4])

    def i(self, w: Any) -> Any:  # noqa: ANN401
        """Return the current at diode voltage w."""
        return self.il - self.i0 * mp.expm1(w / self.a) - w * self.g

    def v(self, w: Any) -> Any:  # noqa: ANN401
        """Return the voltage at diode voltage w."""
        return w - self.i(w) * self.rs

    def w_oc(self) -> Any:  # noqa: ANN401
        """Return the diode voltage at open circuit."""
        return bisect(lambda w: -self.i(w), mp.mpf(0), self.a * mp.log1p(self.il / self.i0) + 1)

    def w_sc(self) -> Any:  # noqa: ANN401
        """Return the diode voltage at short circuit."""
        return bisect(self.v, mp.mpf(0), self.il * self.rs + 1)

    def i_at_v(self, v: Any) -> Any:  # noqa: ANN401
        """Return the current at voltage v."""
        return self.i(bisect(lambda w: self.v(w) - v, mp.mpf(0), v + self.il * self.rs + 1))

    def v_at_i(self, cur: Any) -> Any:  # noqa: ANN401
        """Return the voltage at current cur."""
        w = bisect(lambda w: cur - self.i(w), mp.mpf(0), self.w_oc() + 1)
        return w - cur * self.rs

    def mpp(self) -> list[Any]:
        """Return the six maximum power point outputs."""
        lo, hi = self.w_sc(), self.w_oc()
        if hi <= lo:
            return [mp.mpf(0)] * 6
        w = bisect(lambda x: -mp.diff(lambda y: self.i(y) * self.v(y), x), lo, hi)
        i_mp, v_mp, i_sc, v_oc = self.i(w), self.v(w), self.i(lo), self.v(hi)
        return [v_mp, i_mp, i_mp * v_mp, i_sc, v_oc, i_mp * v_mp / (i_sc * v_oc)]


class Rows:
    """Rows of one precision."""

    def __init__(self, dtype: type, eps: float) -> None:
        """Set the precision."""
        self.dtype, self.eps, self.rows = dtype, eps, []

    def r(self, x: float) -> float:
        """Round x to the precision."""
        return float(self.dtype(x))

    def add(self, name: str, args: list[float], out: Any, x: str = "-") -> None:  # noqa: ANN401
        """Add a value row; name may be function.field."""
        fn, _, field = name.partition(".")
        tol = 256 * self.eps * max(abs(float(out)), 1.0)
        pad = ["-"] * (10 - len(args))
        self.rows.append(
            [fn, *map(repr, args), *pad, "-", repr(float(out)), repr(tol), x, field or "-"]
        )

    def bad(self, name: str, args: list[float], which: str) -> None:
        """Add an invalid-input row."""
        fn, _, field = name.partition(".")
        pad = ["-"] * (10 - len(args))
        self.rows.append(
            [fn, *map(repr, args), *pad, f"InvalidInput:{which}", "-", "-", "-", field or "-"]
        )

    def desoto_rows(self) -> None:
        """Rows of desoto_parameters."""
        for s in (0, 150, 1000, 1100):
            for t in (-10, 25, 50, 75):
                ins = [self.r(s), self.r(t), *map(self.r, DESOTO)]
                for n, o in zip(NAMES, desoto(ins), strict=True):
                    if o != mp.inf:
                        self.add(f"desoto_parameters.{n}", ins, o)
        base = [self.r(1000), self.r(25), *map(self.r, DESOTO)]
        self.bad("desoto_parameters.il", [-1.0, *base[1:]], "s")
        self.bad("desoto_parameters.il", [base[0], -300.0, *base[2:]], "t_cell")
        self.bad("desoto_parameters.il", [*base[:2], float("nan"), *base[3:]], "alpha_sc")
        for pos, n in (
            (3, "a_ref"),
            (4, "il_ref"),
            (5, "i0_ref"),
            (6, "rsh_ref"),
            (7, "rs"),
            (8, "eg_ref"),
            (9, "deg_dt"),
        ):
            args = list(base)
            args[pos] = float("nan") if n == "deg_dt" else -1.0
            if n in ("a_ref", "i0_ref", "rsh_ref", "eg_ref"):
                args[pos] = 0.0
            self.bad("desoto_parameters.il", args, n)

    def circuit_rows(self) -> None:
        """Rows of the five circuit functions."""
        for params in CIRCUITS:
            cr = [self.r(x) for x in params]
            k = Circuit(cr)
            voc, isc = k.v(k.w_oc()), k.i(k.w_sc())
            x = "-"
            if cr[3] == 0.0 and cr[4] == INF:
                x = repr(float(cr[2] * np.log1p(np.float64(cr[0]) / np.float64(cr[1]))))
            self.add("open_circuit_voltage", cr, voc, x)
            self.add("short_circuit_current", cr, isc)
            for f, o in zip(FIELDS, k.mpp(), strict=True):
                self.add(f"max_power_point.{f}", cr, o)
            for frac in (0.0, 0.3, 0.8, 1.0):
                v = self.r(float(voc) * frac)
                self.add("current_at_voltage", [v, *cr], k.i_at_v(mp.mpf(v)))
                i = self.r(float(isc) * frac)
                self.add("voltage_at_current", [i, *cr], k.v_at_i(mp.mpf(i)))

    def invalid_rows(self) -> None:
        """Invalid-input rows of the circuit functions."""
        c = [self.r(x) for x in CIRCUITS[0]]
        self.bad("current_at_voltage", [-1.0, *c], "v")
        self.bad("voltage_at_current", [-1.0, *c], "i")
        self.bad("voltage_at_current", [c[0] * 2, *c], "i")
        for fn, lead in (
            ("current_at_voltage", [1.0]),
            ("voltage_at_current", [1.0]),
            ("open_circuit_voltage", []),
            ("short_circuit_current", []),
            ("max_power_point.p_mp", []),
        ):
            for pos, n in enumerate(NAMES):
                args = list(c)
                args[pos] = float("nan") if n in ("il", "rs") else 0.0
                self.bad(fn, [*lead, *args], n)


def main() -> None:
    """Write the f64 and f32 TSV files for a caller-supplied date."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    dt.date.fromisoformat(date)
    target = HERE.parent.parent / "tests" / "data"
    for dtype, suffix, kind, eps in (
        (np.float64, "", "f64", 2.0**-52),
        (np.float32, "_f32", "f32", 2.0**-23),
    ):
        header = (
            "# generator: tools/oracle/gen_single_diode.py 1.0; "
            f"python {platform.python_version()}; mpmath {mp.__version__}; "
            f"numpy {np.__version__}; date {date}\n"
            f"# {kind}; route O: mpmath 60 digits, bisection; route P in tests/single_diode.rs.\n"
            f"# tol = 256 eps max(|o|, 1); eps={eps}; inputs are rounded to {kind} first.\n"
            "# Route X (column x): numpy a ln(1+IL/I0) where Rs = 0 and Rsh is infinite.\n"
        )
        rows = Rows(dtype, eps)
        rows.desoto_rows()
        rows.circuit_rows()
        rows.invalid_rows()
        content = header + "\t".join(COLUMNS) + "\n"
        content += "".join("\t".join(row) + "\n" for row in rows.rows)
        (target / f"single_diode{suffix}.tsv").write_text(content, encoding="utf-8")


if __name__ == "__main__":
    main()
