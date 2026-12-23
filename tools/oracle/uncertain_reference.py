"""Writes tests/data/uncertain_reference.tsv: derivatives and std_dev at 50 digits.

The formulas are the models of spec/cell_temperature.yaml, written here from the spec. The
derivatives come from mpmath numerical differentiation at 50 digits, not from the Rust code.
Columns: function, point, then 7 values v0..v6, 7 std_devs u0..u6, 7 derivatives d0..d6 and
the std_dev sqrt(sum (d_i u_i)^2) for independent inputs. A column that the function does not
use holds "-". Run from the repository root:  python3 -I tools/oracle/uncertain_reference.py
"""

from pathlib import Path

from mpmath import cos, diff, exp, mp, mpf, radians, sqrt

mp.dps = 50


def kt_of(ghi: mpf, zen: mpf, ex: mpf) -> mpf:
    """Return the clearness index (spec/decomposition.yaml): cos floor 0.065, cap 1."""
    return min(ghi / (ex * max(cos(radians(zen)), mpf("0.065"))), mpf(1))


def erbs_df(kt: mpf) -> mpf:
    """Return the Erbs diffuse fraction."""
    if kt <= mpf("0.22"):
        return 1 - mpf("0.09") * kt
    if kt <= mpf("0.8"):
        c = [mpf(x) for x in ("12.336", "-16.638", "4.388", "-0.1604", "0.9511")]
        t = mpf(0)
        for k in c:
            t = t * kt + k
        return t
    return mpf("0.165")


def oh_df(kt: mpf) -> mpf:
    """Return the Orgill and Hollands diffuse fraction."""
    if kt < mpf("0.35"):
        return 1 - mpf("0.249") * kt
    if kt <= mpf("0.75"):
        return mpf("1.557") - mpf("1.84") * kt
    return mpf("0.177")


def boland_df(kt: mpf, a: mpf, b: mpf) -> mpf:
    """Return the Boland diffuse fraction."""
    return 1 / (1 + exp(a * (kt - b)))


def split(ghi: mpf, zen: mpf, df: mpf, which: int) -> mpf:
    """Return dni (0) or dhi (1) from ghi, zenith and diffuse fraction."""
    if zen >= 87:
        return (mpf(0), ghi)[which]
    return (ghi * (1 - df) / cos(radians(zen)), ghi * df)[which]


def ineichen(*p: mpf, which: int) -> mpf:
    """Ineichen and Perez (spec/clearsky.yaml); `which` 0 ghi, 1 dni, 2 dhi."""
    zen, am, lt, alt, ex = p
    cz = cos(radians(zen))
    fh1, fh2 = exp(-alt / 8000), exp(-alt / 1250)
    cg1, cg2 = mpf("5.09e-5") * alt + mpf("0.868"), mpf("3.92e-5") * alt + mpf("0.0387")
    tl1 = lt - 1
    ghi = cg1 * ex * cz * exp(-(cg2 * am * (fh1 + fh2 * tl1)))
    dni1 = (mpf("0.664") + mpf("0.163") / fh1) * ex * exp(-(mpf("0.09") * am * tl1))
    q = (mpf("0.1") - mpf("0.2") * exp(-lt)) / (mpf("0.1") + mpf("0.882") / fh1)
    dni2 = ghi * (1 - q) / cz
    dni, dhi = (dni2, ghi * q) if dni2 <= dni1 else (dni1, ghi - dni1 * cz)
    return (ghi, dni, dhi)[which]


MODELS = {
    "sandia_module_temperature": lambda p, t, w, a, b: p * exp(a + b * w) + t,
    "sandia_cell_temperature": lambda p, t, w, a, b, d: p * exp(a + b * w) + t + p / 1000 * d,
    "faiman_temperature": lambda p, t, w, u0, u1: t + p / (u0 + u1 * w),
    "pvsyst_temperature": lambda p, t, w, uc, uv, e, al: t + p * al * (1 - e) / (uc + uv * w),
    "ross_temperature": lambda p, t, n: t + (n - 20) / 800 * p,
    "noct_simple_temperature": lambda p, t, n, e, ta: t + p / 800 * (n - 20) * (1 - e / ta),
    "generic_linear_temperature": lambda p, t, w, uc, du, e, ab: t + p * (ab - e) / (uc + du * w),
    "haurwitz_ghi": lambda z: 1098 * cos(radians(z)) * exp(-mpf("0.059") / cos(radians(z))),
    "boland_diffuse_fraction": boland_df,
    "erbs_diffuse_fraction": erbs_df,
    "orgill_hollands_diffuse_fraction": oh_df,
    "clearness_index": kt_of,
    "closure_dni": lambda g, d, z: (g - d) / cos(radians(z)),
    "closure_ghi": lambda n, d, z: d + n * max(cos(radians(z)), mpf(0)),
    "erbs.dni": lambda g, z, e: split(g, z, erbs_df(kt_of(g, z, e)), 0),
    "erbs.dhi": lambda g, z, e: split(g, z, erbs_df(kt_of(g, z, e)), 1),
    "orgill_hollands.dni": lambda g, z, e: split(g, z, oh_df(kt_of(g, z, e)), 0),
    "orgill_hollands.dhi": lambda g, z, e: split(g, z, oh_df(kt_of(g, z, e)), 1),
    "boland.dni": lambda g, z, e, a, b: split(g, z, boland_df(kt_of(g, z, e), a, b), 0),
    "boland.dhi": lambda g, z, e, a, b: split(g, z, boland_df(kt_of(g, z, e), a, b), 1),
    "ineichen_perez.ghi": lambda *x: ineichen(*x, which=0),
    "ineichen_perez.dni": lambda *x: ineichen(*x, which=1),
    "ineichen_perez.dhi": lambda *x: ineichen(*x, which=2),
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
    "noct_simple_temperature": [
        ["800", "25", "45", "0.1", "0.9"],
        ["500", "20", "47", "0.2", "0.8"],
    ],
    "generic_linear_temperature": [
        ["800", "25", "2", "25", "6.84", "0.1", "0.9"],
        ["200", "5", "6", "30", "3", "0.2", "0.95"],
    ],
    "haurwitz_ghi": [["30"], ["60"]],
    "boland_diffuse_fraction": [["0.5", "6.63", "0.5"], ["0.3", "7", "0.8"]],
    "erbs_diffuse_fraction": [["0.5"], ["0.05"], ["0.95"]],
    "orgill_hollands_diffuse_fraction": [["0.5"], ["0.05"], ["0.95"]],
    "clearness_index": [["500", "30", "1361"], ["200", "60", "1361"]],
    "closure_dni": [["800", "100", "30"], ["500", "50", "60"]],
    "closure_ghi": [["700", "100", "30"], ["300", "40", "50"]],
}
for _name in ("erbs.dni", "erbs.dhi", "orgill_hollands.dni", "orgill_hollands.dhi"):
    POINTS[_name] = [["500", "30", "1361"], ["400", "50", "1361"]]
for _name in ("boland.dni", "boland.dhi"):
    POINTS[_name] = [["500", "30", "1361", "6.63", "0.8115"]]
for _name in ("ineichen_perez.ghi", "ineichen_perez.dni", "ineichen_perez.dhi"):
    POINTS[_name] = [["30", "1.15", "3", "100", "1361"], ["50", "1.6", "2", "500", "1361"]]


def sd_of(value: mpf, index: int) -> mpf:
    """Return a std_dev for input `index`: a fixed fraction of the value, with a floor."""
    return abs(value) * mpf(index + 1) / 100 + mpf("0.05")


def main() -> None:
    """Write tests/data/uncertain_reference.tsv."""
    heads = "\t".join(f"{k}{i}" for k in "vud" for i in range(7))
    rows = ["function\tpoint\t" + heads + "\tstd_dev"]
    for name, model in MODELS.items():
        for number, text in enumerate(POINTS[name]):
            v = [mpf(x) for x in text]
            u = [sd_of(x, i) for i, x in enumerate(v)]
            d = []
            for i in range(len(v)):
                order = [1 if j == i else 0 for j in range(len(v))]
                d.append(diff(model, v, tuple(order)))
            sd = sqrt(sum((g * s) ** 2 for g, s in zip(d, u, strict=True)))
            pad = ["-"] * (7 - len(v))
            cells = [mp.nstr(x, 40) for x in v] + pad
            cells += [mp.nstr(x, 40) for x in u] + pad
            cells += [mp.nstr(x, 40) for x in d] + pad
            rows.append("\t".join([name, str(number), *cells, mp.nstr(sd, 40)]))
    Path("tests/data/uncertain_reference.tsv").write_text("\n".join(rows) + "\n")


main()
