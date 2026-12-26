"""Writes tests/data/uncertain_reference.tsv: derivatives and std_dev at 50 digits.

The formulas are the models of spec/cell_temperature.yaml, written here from the spec. The
derivatives come from mpmath numerical differentiation at 50 digits, not from the Rust code.
Columns: function, point, then 7 values v0..v6, 7 std_devs u0..u6, 7 derivatives d0..d6 and
the std_dev sqrt(sum (d_i u_i)^2) for independent inputs. A column that the function does not
use holds "-". Run from the repository root:  python3 -I tools/oracle/uncertain_reference.py
"""

from pathlib import Path
from typing import Any

from mpmath import cos, diff, exp, mp, mpf, radians, sqrt

Num = Any  # mpmath numbers have no static type

mp.dps = 50


def kt_of(ghi: Num, zen: Num, ex: Num) -> Num:
    """Return the clearness index (spec/decomposition.yaml): cos floor 0.065, cap 1."""
    return min(ghi / (ex * max(cos(radians(zen)), mpf("0.065"))), mpf(1))


def erbs_df(kt: Num) -> Num:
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


def oh_df(kt: Num) -> Num:
    """Return the Orgill and Hollands diffuse fraction."""
    if kt < mpf("0.35"):
        return 1 - mpf("0.249") * kt
    if kt <= mpf("0.75"):
        return mpf("1.557") - mpf("1.84") * kt
    return mpf("0.177")


def boland_df(kt: Num, a: Num, b: Num) -> Num:
    """Return the Boland diffuse fraction."""
    return 1 / (1 + exp(a * (kt - b)))


def split(ghi: Num, zen: Num, df: Num, which: int) -> Num:
    """Return dni (0) or dhi (1) from ghi, zenith and diffuse fraction."""
    if zen >= 87:
        return (mpf(0), ghi)[which]
    return (ghi * (1 - df) / cos(radians(zen)), ghi * df)[which]


def ineichen(*p: Num, which: int) -> Num:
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


def horner(t: Num, c: list[str]) -> Num:
    """Return the polynomial with coefficients `c` (lowest order first) at `t`."""
    r = mpf(0)
    for k in reversed(c):
        r = r * t + mpf(k)
    return r


def delta_t_model(y: Num) -> Num:
    """Delta-T pieces (spec/delta_t.yaml) used by the points below."""
    if 1700 <= y < 1800:
        t = y - 1700
        return horner(t, ["8.83", "0.1603", "-0.0059285", "0.00013336"]) - t**4 / mpf("1174000")
    if 1920 <= y < 1941:
        return horner(y - 1920, ["21.20", "0.84493", "-0.076100", "0.0020936"])
    if 2005 <= y < 2050:
        return horner(y - 2000, ["62.92", "0.32217", "0.005589"])
    if y >= 2150:
        return 32 * ((y - 1820) / 100) ** 2 - 20
    msg = "year outside the pieces of this oracle"
    raise ValueError(msg)


def ideal_angle(z: Num, a: Num, t: Num, ax: Num) -> Num:
    """Return the ideal tracker rotation in degrees (spec/geometry.yaml)."""
    zr, dr, br = radians(z), radians(a - ax), radians(t)
    across = mp.sin(zr) * mp.sin(dr)
    normal = mp.cos(br) * mp.cos(zr) - mp.sin(br) * mp.sin(zr) * mp.cos(dr)
    return mp.degrees(mp.atan2(across, normal))


def rotation_model(*x: Num) -> Num:
    """Return the tracker rotation with backtracking and the clamp."""
    z, a, t, ax, mx, g = x
    th = ideal_angle(z, a, t, ax)
    ratio = abs(cos(radians(th))) / g
    if ratio < 1:
        turn = mp.degrees(mp.acos(ratio))
        th = th + turn if th < 0 else th - turn
    return min(max(th, -mx), mx)


def surface_model(r: Num, t: Num, ax: Num, which: int) -> Num:
    """Return the surface tilt (0) or azimuth (1) of a tracker."""
    sb, cb = mp.sin(radians(t)), cos(radians(t))
    sg, cg = mp.sin(radians(ax)), cos(radians(ax))
    st, ct = mp.sin(radians(r)), cos(radians(r))
    east = cg * st - sb * sg * ct
    north = -(sb * cg * ct) - sg * st
    up = cb * ct
    if which == 0:
        return mp.degrees(mp.atan2(sqrt(east**2 + north**2), up))
    az = mp.degrees(mp.atan2(east, north))
    return az + 360 if az < 0 else az


def physical(aoi: Num, n: Num, ext: Num, th: Num) -> Num:
    """Return the physical incidence angle modifier (Fresnel and absorption)."""
    t = radians(aoi)
    tr = mp.asin(mp.sin(t) / n)
    rs = (mp.sin(tr - t) / mp.sin(tr + t)) ** 2
    rp = (mp.tan(tr - t) / mp.tan(tr + t)) ** 2
    absorb = exp(-ext * th * 2 * mp.sin(tr / 2) ** 2 / cos(tr))
    return absorb * (1 - (rs + rp) / 2) * (n + 1) ** 2 / (4 * n)


def extra(day: Num, sc: Num) -> Num:
    """Return the extraterrestrial irradiance with the Fourier series of the Earth-Sun distance."""
    g = (day - 1) * 2 * mp.pi / 365
    f = (
        mpf("1.00011")
        + mpf("0.034221") * cos(g)
        + mpf("0.00128") * mp.sin(g)
        + mpf("0.000719") * cos(2 * g)
        + mpf("0.000077") * mp.sin(2 * g)
    )
    return sc * f


MODELS.update(
    {
        "closure_dhi": lambda g, n, z: g - n * max(cos(radians(z)), mpf(0)),
        "clearsky_index": lambda g, c, m: min(g / c, m),
        "delta_t": delta_t_model,
        "cos_angle_of_incidence": lambda b, ba, z, za: (
            cos(radians(b)) * cos(radians(z))
            + mp.sin(radians(b)) * mp.sin(radians(z)) * cos(radians(za - ba))
        ),
        "relative_air_mass": lambda z: (
            1 / (cos(radians(z)) + mpf("0.50572") * (mpf("96.07995") - z) ** mpf("-1.6364"))
        ),
        "absolute_air_mass": lambda r, p: r * p / 101325,
        "extraterrestrial_irradiance": extra,
        "tracker_ideal_rotation": ideal_angle,
        "tracker_rotation": rotation_model,
        "tracker_surface.tilt": lambda r, t, a: surface_model(r, t, a, 0),
        "tracker_surface.azimuth": lambda r, t, a: surface_model(r, t, a, 1),
        "profile_angle": lambda z, a, s: mp.degrees(
            mp.atan2(max(cos(radians(z)), mpf(0)), mp.sin(radians(z)) * cos(radians(a - s)))
        ),
        "masking_angle": lambda b, g, h: mp.degrees(
            mp.atan2(
                g * (1 - h) * mp.sin(radians(b)),
                1 - g * (1 - h) * cos(radians(b)),
            )
        ),
        "row_shaded_fraction": lambda p, b, g: min(
            max(1 - mp.sin(radians(p)) / (g * mp.sin(radians(p + b))), mpf(0)), mpf(1)
        ),
        "masked_sky_view_factor": lambda b, m: cos(radians(b + m) / 2) ** 2,
        "ashrae_iam": lambda a, b0: max(
            1 - b0 * 2 * mp.sin(radians(a) / 2) ** 2 / cos(radians(a)), mpf(0)
        ),
        "martin_ruiz_iam": lambda a, ar: mp.expm1(-cos(radians(a)) / ar) / mp.expm1(-1 / ar),
        "physical_iam": physical,
        "schlick_iam": lambda a: 1 - (2 * mp.sin(radians(a) / 2) ** 2) ** 5,
    }
)
POINTS.update(
    {
        "closure_dhi": [["700", "600", "30"], ["500", "300", "60"]],
        "clearsky_index": [["500", "800", "1.5"], ["1100", "800", "1.2"]],
        "delta_t": [["1750"], ["1930"], ["2024.5"], ["2200"]],
        "cos_angle_of_incidence": [["30", "180", "40", "150"], ["10", "90", "60", "120"]],
        "relative_air_mass": [["40"], ["75"]],
        "absolute_air_mass": [["1.5", "95000"], ["2.2", "80000"]],
        "extraterrestrial_irradiance": [["100", "1361"], ["300", "1366.1"]],
        "tracker_ideal_rotation": [["40", "100", "10", "180"], ["60", "250", "5", "170"]],
        "tracker_rotation": [
            ["40", "100", "0", "180", "60", "0.4"],
            ["30", "120", "2", "180", "20", "0.35"],
        ],
        "tracker_surface.tilt": [["30", "5", "170"], ["-40", "2", "180"]],
        "tracker_surface.azimuth": [["30", "5", "170"], ["-40", "2", "180"]],
        "profile_angle": [["40", "100", "180"], ["60", "150", "170"]],
        "masking_angle": [["30", "0.4", "0.5"], ["60", "0.6", "0.2"]],
        "row_shaded_fraction": [["20", "30", "0.8"], ["10", "30", "0.7"]],
        "masked_sky_view_factor": [["30", "20"], ["10", "45"]],
        "ashrae_iam": [["40", "0.05"], ["70", "0.1"]],
        "martin_ruiz_iam": [["40", "0.16"], ["75", "0.2"]],
        "physical_iam": [["40", "1.526", "4", "0.002"], ["70", "1.4", "10", "0.003"]],
        "schlick_iam": [["40"], ["70"]],
    }
)


def aoi_cos(b: Num, ba: Num, z: Num, za: Num) -> Num:
    """Return the cosine of the angle of incidence (the point is away from the clamps)."""
    return cos(radians(b)) * cos(radians(z)) + mp.sin(radians(b)) * mp.sin(radians(z)) * cos(
        radians(za - ba)
    )


def hay_model(*p: Num) -> Num:
    """Return the Hay and Davies sky diffuse (spec/transposition.yaml)."""
    b, ba, z, za, dni, dhi, ex = p
    ai = dni / ex
    rb = max(aoi_cos(b, ba, z, za), mpf(0)) / max(cos(radians(z)), mpf("0.01745"))
    return dhi * (ai * rb + (1 - ai) * cos(radians(b) / 2) ** 2)


def klucher_model(*p: Num) -> Num:
    """Return the Klucher sky diffuse (spec/transposition.yaml)."""
    b, ba, z, za, ghi, dhi = p
    f = 1 - (dhi / ghi) ** 2
    ca = aoi_cos(b, ba, z, za)
    return (
        dhi
        * cos(radians(b) / 2) ** 2
        * (1 + f * mp.sin(radians(b) / 2) ** 3)
        * (1 + f * ca**2 * mp.sin(radians(z)) ** 3)
    )


# Part 3. The Reindl function has 8 inputs: the file has 7 columns, so its derivatives are
# checked by the Monte Carlo test in tests/uncertain_part3.rs.
MODELS.update(
    {
        "isotropic_sky_diffuse": lambda b, d: d * cos(radians(b) / 2) ** 2,
        "ground_diffuse": lambda b, g, a: g * a * mp.sin(radians(b) / 2) ** 2,
        "beam_component": lambda b, ba, z, za, dni: dni * max(aoi_cos(b, ba, z, za), mpf(0)),
        "hay_davies_sky_diffuse": hay_model,
        "klucher_sky_diffuse": klucher_model,
        "king_sky_diffuse": lambda b, z, g, d: (
            d * cos(radians(b) / 2) ** 2
            + g * (mpf("0.012") * z - mpf("0.04")) * mp.sin(radians(b) / 2) ** 2
        ),
        "unix_to_julian_day": lambda s: s / 86400 + mpf("2440587.5"),
        # Kasten 1966 air mass (spec/decomposition.yaml): 1 / (cos z + 0.15 (93.885 - z)^-1.253).
        "airmass_kasten1966": lambda z: (
            1 / (cos(radians(z)) + mpf("0.15") * (mpf("93.885") - z) ** mpf("-1.253"))
        ),
    }
)
POINTS.update(
    {
        "isotropic_sky_diffuse": [["40", "120"], ["120", "300"]],
        "ground_diffuse": [["40", "600", "0.25"], ["90", "900", "0.4"]],
        "beam_component": [["30", "180", "40", "150", "800"], ["60", "200", "50", "100", "500"]],
        "hay_davies_sky_diffuse": [
            ["30", "180", "40", "150", "800", "100", "1361"],
            ["60", "200", "50", "100", "500", "200", "1366"],
        ],
        "klucher_sky_diffuse": [
            ["30", "180", "40", "150", "600", "100"],
            ["60", "200", "50", "100", "900", "300"],
        ],
        "king_sky_diffuse": [["30", "40", "600", "100"], ["60", "70", "300", "150"]],
        "unix_to_julian_day": [["1700000000"], ["0"]],
        "airmass_kasten1966": [["40"], ["75"]],
    }
)


def hour_angle_model(h: Num, lon: Num, eot: Num) -> Num:
    """Solar hour angle in degrees, wrapped to [-180, 180)."""
    a = 15 * (h - 12) + lon + eot / 4
    return a - 360 * mp.floor((a + 180) / 360)


def sunset_model(lat: Num, dec: Num) -> Num:
    """Sunset hour angle in degrees away from polar day and night."""
    return mp.degrees(mp.acos(-mp.tan(radians(lat)) * mp.tan(radians(dec))))


def daily_model(lat: Num, dec: Num, ex: Num) -> Num:
    """Daily extraterrestrial horizontal irradiation in Wh/m2."""
    ws = radians(sunset_model(lat, dec))
    p, d = radians(lat), radians(dec)
    return ex * 24 / mp.pi * (cos(p) * cos(d) * mp.sin(ws) + ws * mp.sin(p) * mp.sin(d))


def analytic_model(lat: Num, dec: Num, ha: Num, which: int) -> Num:
    """Zenith (0) or azimuth (1) of the analytic Sun position in degrees."""
    p, d, h = radians(lat), radians(dec), radians(ha)
    if which == 0:
        return mp.degrees(mp.acos(mp.sin(p) * mp.sin(d) + cos(p) * cos(d) * cos(h)))
    south = cos(h) * mp.sin(p) - mp.tan(d) * cos(p)
    a = mp.degrees(mp.atan2(mp.sin(h), south)) + 180
    return a - 360 * mp.floor(a / 360)


# Part 3, position group: the points are away from the seams (wrap, clamp, polar day and night).
MODELS.update(
    {
        "hour_angle": hour_angle_model,
        "sunset_hour_angle": sunset_model,
        "daily_extraterrestrial_horizontal": daily_model,
        "analytic_sun_position.zenith": lambda a, b, c: analytic_model(a, b, c, 0),
        "analytic_sun_position.azimuth": lambda a, b, c: analytic_model(a, b, c, 1),
    }
)
POINTS.update(
    {
        "hour_angle": [["10", "20", "1"], ["15", "-70", "-5"]],
        "sunset_hour_angle": [["40", "10"], ["-30", "20"]],
        "daily_extraterrestrial_horizontal": [["40", "10", "1361"], ["-30", "20", "1300"]],
        "analytic_sun_position.zenith": [["40", "10", "30"], ["-20", "15", "-60"]],
        "analytic_sun_position.azimuth": [["40", "10", "30"], ["-20", "15", "-60"]],
    }
)


def sd_of(value: Num, index: int) -> Num:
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
            if name == "delta_t":
                u = [mpf("0.2")]  # a year with std_dev 0.2 years: away from the piece edges
            d = []
            for i in range(len(v)):
                order = [1 if j == i else 0 for j in range(len(v))]
                d.append(diff(model, v, tuple(order)))
            sd = sqrt(sum((g * s) ** 2 for g, s in zip(d, u, strict=True)))
            pad = ["-"] * (7 - len(v))
            cells: list[str] = [str(mp.nstr(x, 40)) for x in v] + pad
            cells += [str(mp.nstr(x, 40)) for x in u] + pad
            cells += [str(mp.nstr(x, 40)) for x in d] + pad
            rows.append("\t".join([name, str(number), *cells, str(mp.nstr(sd, 40))]))
    Path("tests/data/uncertain_reference.tsv").write_text("\n".join(rows) + "\n")


main()
