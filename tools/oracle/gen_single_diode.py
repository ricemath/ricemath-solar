"""Generate independent reference rows for the single-diode module (mpmath, 60 digits).

Shares no code with the crate. Each row has one output. Route X is the closed form of the open-circuit
voltage (numpy) where Rs = 0 and Rsh is infinite; "-" elsewhere.
"""

import argparse
import datetime as dt
import pathlib
import platform

import mpmath as mp
import numpy as np

mp.mp.dps = 60
HERE = pathlib.Path(__file__).resolve().parent
COLUMNS = ["function"] + [f"a{i}" for i in range(1, 11)] + ["error", "o", "tol", "x", "field"]
K_EV = mp.mpf("1.380649e-23") / mp.mpf("1.602176634e-19")
DESOTO = (0.003, 1.8, 6.0, 1e-10, 300.0, 0.3, 1.121, -0.0002677)
CIRCUITS = [(6.0, 1e-10, 1.8, 0.3, 300.0), (6.0, 1e-10, 1.8, 0.0, float("inf")),
            (6.0, 1e-10, 1.8, 0.0, 300.0), (6.0, 1e-10, 1.8, 0.3, float("inf")),
            (1.2, 3e-9, 2.1, 0.8, 90.0), (0.05, 1e-7, 1.0, 5.0, 1e4),
            (9.5, 2e-12, 2.5, 0.05, 1e3)]


def desoto(s, t, alpha, a_ref, il_ref, i0_ref, rsh_ref, rs, eg_ref, deg):
    """Return (il, i0, a, rs, rsh) of the De Soto model in mpmath."""
    s, t = mp.mpf(s), mp.mpf(t)
    tk, tr = t + mp.mpf("273.15"), mp.mpf(25) + mp.mpf("273.15")
    eg = mp.mpf(eg_ref) * (1 + mp.mpf(deg) * (t - 25))
    il = s / 1000 * (mp.mpf(il_ref) + mp.mpf(alpha) * (t - 25))
    i0 = mp.mpf(i0_ref) * (tk / tr) ** 3 * mp.exp((mp.mpf(eg_ref) / tr - eg / tk) / K_EV)
    rsh = mp.inf if s == 0 else mp.mpf(rsh_ref) * 1000 / s
    return il, i0, mp.mpf(a_ref) * tk / tr, mp.mpf(rs), rsh


def bisect(f, lo, hi):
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

    def __init__(self, il, i0, a, rs, rsh):
        self.il, self.i0, self.a, self.rs = (mp.mpf(x) for x in (il, i0, a, rs))
        self.g = 0 if rsh == float("inf") or rsh == mp.inf else 1 / mp.mpf(rsh)

    def i(self, w):
        return self.il - self.i0 * mp.expm1(w / self.a) - w * self.g

    def v(self, w):
        return w - self.i(w) * self.rs

    def w_oc(self):
        return bisect(lambda w: -self.i(w), mp.mpf(0), self.a * mp.log1p(self.il / self.i0) + 1)

    def w_sc(self):
        return bisect(self.v, mp.mpf(0), self.il * self.rs + 1)

    def i_at_v(self, v):
        w = bisect(lambda w: self.v(w) - v, mp.mpf(0), v + self.il * self.rs + 1)
        return self.i(w)

    def v_at_i(self, cur):
        w = bisect(lambda w: cur - self.i(w), mp.mpf(0), self.w_oc() + 1)
        return w - cur * self.rs

    def mpp(self):
        lo, hi = self.w_sc(), self.w_oc()
        if hi <= lo:
            return [mp.mpf(0)] * 6
        w = bisect(lambda w: -mp.diff(lambda x: self.i(x) * self.v(x), w), lo, hi)
        i_mp, v_mp, i_sc, v_oc = self.i(w), self.v(w), self.i(lo), self.v(hi)
        return [v_mp, i_mp, i_mp * v_mp, i_sc, v_oc, i_mp * v_mp / (i_sc * v_oc)]


def fmt(x):
    return "-" if x is None else repr(float(x)) if not isinstance(x, str) else x


def rows_for(dtype, eps):
    """Return the rows for one precision."""
    r = lambda x: float(dtype(x))  # noqa: E731
    rows = []

    def add(name, args, out, x="-"):
        tol = 256 * eps * max(abs(float(out)), 1.0)
        pad = ["-"] * (10 - len(args))
        fn, _, field = name.partition(".")
        rows.append([fn, *(repr(a) for a in args), *pad, "-", repr(float(out)), repr(tol), x,
                     field or "-"])

    def bad(name, args, which):
        pad = ["-"] * (10 - len(args))
        fn, _, field = name.partition(".")
        rows.append([fn, *(repr(a) for a in args), *pad, f"InvalidInput:{which}", "-", "-", "-",
                     field or "-"])

    names = ["il", "i0", "a", "rs", "rsh"]
    for s in (0, 150, 1000, 1100):
        for t in (-10, 25, 50, 75):
            ins = [r(s), r(t)] + [r(v) for v in DESOTO]
            out = desoto(*ins)
            for n, o in zip(names, out):
                if o == mp.inf:
                    continue
                add(f"desoto_parameters.{n}", ins, o)
    base = [r(1000), r(25)] + [r(v) for v in DESOTO]
    bad("desoto_parameters.il", [-1.0, *base[1:]], "s")
    bad("desoto_parameters.il", [base[0], -300.0, *base[2:]], "t_cell")
    bad("desoto_parameters.il", [*base[:2], float("nan"), *base[3:]], "alpha_sc")
    for pos, n in ((3, "a_ref"), (4, "il_ref"), (5, "i0_ref"), (6, "rsh_ref"), (7, "rs"),
                   (8, "eg_ref"), (9, "deg_dt")):
        args = list(base)
        args[pos] = -1.0 if n != "deg_dt" else float("nan")
        if n in ("a_ref", "i0_ref", "rsh_ref", "eg_ref"):
            args[pos] = 0.0
        bad("desoto_parameters.il", args, n)
    for c in CIRCUITS:
        cr = [r(x) for x in c]
        k = Circuit(*cr)
        voc, isc = k.v(k.w_oc()), k.i(k.w_sc())
        x = "-"
        if cr[3] == 0.0 and cr[4] == float("inf"):
            x = repr(float(cr[2] * np.log1p(np.float64(cr[0]) / np.float64(cr[1]))))
        add("open_circuit_voltage", cr, voc, x)
        add("short_circuit_current", cr, isc)
        for f, o in zip(("v_mp", "i_mp", "p_mp", "i_sc", "v_oc", "fill_factor"), k.mpp()):
            add(f"max_power_point.{f}", cr, o)
        for frac in (0.0, 0.3, 0.8, 1.0):
            v = r(float(voc) * frac)
            add("current_at_voltage", [v, *cr], k.i_at_v(mp.mpf(v)))
            i = r(float(isc) * frac)
            add("voltage_at_current", [i, *cr], k.v_at_i(mp.mpf(i)))
    c = [r(x) for x in CIRCUITS[0]]
    bad("current_at_voltage", [-1.0, *c], "v")
    bad("voltage_at_current", [-1.0, *c], "i")
    bad("voltage_at_current", [c[0] * 2, *c], "i")
    for fn, lead in (("current_at_voltage", [1.0]), ("voltage_at_current", [1.0]),
                     ("open_circuit_voltage", []), ("short_circuit_current", []),
                     ("max_power_point.p_mp", [])):
        for pos, n in enumerate(names):
            args = list(c)
            args[pos] = float("nan") if n in ("il", "rs") else 0.0
            bad(fn, [*lead, *args], n)
    return rows


def main():
    """Write the f64 and f32 TSV files for a caller-supplied date."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    dt.date.fromisoformat(date)
    target = HERE.parent.parent / "tests" / "data"
    for dtype, suffix, kind, eps in ((np.float64, "", "f64", 2.0**-52),
                                     (np.float32, "_f32", "f32", 2.0**-23)):
        header = (
            "# generator: tools/oracle/gen_single_diode.py 1.0; "
            f"python {platform.python_version()}; mpmath {mp.__version__}; "
            f"numpy {np.__version__}; date {date}\n"
            f"# {kind}; route O: mpmath 60 digits, bisection; route P in tests/single_diode.rs.\n"
            f"# tol = 256 eps max(|o|, 1); eps={eps}; inputs are rounded to {kind} first.\n"
            "# Route X (column x): numpy closed form a ln(1+IL/I0) where Rs = 0 and Rsh is infinite.\n"
        )
        rows = rows_for(dtype, eps)
        content = header + "\t".join(COLUMNS) + "\n" + "".join("\t".join(r) + "\n" for r in rows)
        (target / f"single_diode{suffix}.tsv").write_text(content, encoding="utf-8")


if __name__ == "__main__":
    main()
