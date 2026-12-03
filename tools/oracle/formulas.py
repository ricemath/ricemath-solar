"""The oracle of ricemath-solar: each method once, for three number types.

A `Num` backend is mpmath at 70 digits (route O), or numpy float64 or float32 (the float mirror
of the method of the crate: it sets the tolerance factor k of each fixture row). Each function
below follows the method that the module doc of its Rust module states, step by step, in the
order of the operations. The route S functions (an independent calculation, mpmath only) and the
route X functions (numpy float64 textbook forms, and the values of the Python package fluids for
the solar position algorithm) are at the end. No function here calls the crate.
"""

from __future__ import annotations

import datetime as dt
import importlib
import math
from typing import TYPE_CHECKING

import mpmath as mp
import numpy as np
import spa_terms as terms

if TYPE_CHECKING:
    from collections.abc import Callable, Sequence

mp.mp.dps = 70

Num = object


class NoValueError(Exception):
    """The inputs are valid, but the function has no value (Error::NoValue of the crate)."""


class Backend:
    """A number type: mpmath at 70 digits ('mp'), numpy float64 ('f64') or float32 ('f32')."""

    def __init__(self, kind: str) -> None:
        """Make the backend of one number type."""
        self.kind = kind
        self.mp = kind == "mp"
        self.dtype = {"f64": np.float64, "f32": np.float32}.get(kind)
        if self.mp:
            self.deg_to_rad = mp.pi / 180
            self.rad_to_deg = 180 / mp.pi
            self.pi = +mp.pi
        else:
            pi = self.dtype(np.pi)
            self.deg_to_rad = pi / self.dtype(180)
            self.rad_to_deg = self.dtype(180) / pi
            self.pi = pi

    def c(self, v: str | float) -> Num:
        """Return a constant or an input: exact decimal text in mpmath, else the nearest float."""
        if self.mp:
            return mp.mpf(v) if isinstance(v, str) else mp.mpf(float(v))
        return self.dtype(v)

    def rad(self, x: Num) -> Num:
        """Degrees to radians: x * (pi / 180) (the constant rounded once in a float type)."""
        return x * self.deg_to_rad

    def deg(self, x: Num) -> Num:
        """Radians to degrees: x * (180 / pi)."""
        return x * self.rad_to_deg

    def fn(self, name: str) -> Callable[..., Num]:
        """Return the elementary function `name` of the type."""
        if self.mp:
            table = {"atan2": mp.atan2, "pow": mp.power, "expm1": mp.expm1, "log1p": mp.log1p,
                     "log": mp.log, "fabs": mp.fabs}
            return table.get(name) or getattr(mp, name)
        table = {"asin": np.arcsin, "acos": np.arccos, "atan": np.arctan, "atan2": np.arctan2,
                 "pow": np.power, "fabs": np.abs}
        return table.get(name) or getattr(np, name)

    def __getattr__(self, name: str) -> Callable[..., Num]:
        """`m.sin(x)` and so on."""
        return self.fn(name)

    def limit360(self, x: Num) -> Num:
        """X - 360 floor(x / 360): the angle in [0, 360]."""
        d360 = self.c(360)
        return x - d360 * self.floor(x / d360)

    def max(self, a: Num, b: Num) -> Num:
        """Return the larger value."""
        return max(b, a)

    def min(self, a: Num, b: Num) -> Num:
        """Return the smaller value."""
        return min(b, a)


MP = Backend("mp")
F64 = Backend("f64")
F32 = Backend("f32")

# ---- time ------------------------------------------------------------------------------------


def julian_day_parts(year: int, month: int, day: float) -> int:
    """Return the integer n0 of the method of src/time.rs (exact integer arithmetic)."""
    y, mo = (year - 1, month + 12) if month < 3 else (year, month)
    n = (36525 * (y + 4716)) // 100 + (306001 * (mo + 1)) // 10000 - 1524
    if (year, month, day) >= (1582, 10, 15):
        a = y // 100
        n += 2 - a + a // 4
    return n


def julian_day(m: Backend, year: int, month: int, day: Num) -> Num:
    """JD = (n0 + day) - 0.5 (Julian calendar before 1582-10-15)."""
    n = julian_day_parts(year, month, float(day))
    return (m.c(n) + day) - m.c("0.5")


def julian_day_s(year: int, month: int, day: float) -> Num:
    """Route S: day count from the proleptic Gregorian ordinal, or the Julian calendar count."""
    whole = math.floor(day)
    frac = mp.mpf(day) - whole
    if (year, month, whole) >= (1582, 10, 15):
        n = dt.date(year, month, 1).toordinal() + whole - 1 + 1721424
        return n + frac + mp.mpf("0.5")
    # Julian calendar: days from 4713 BC January 1 (JDN 0), month by month.
    a = (14 - month) // 12
    y = year + 4800 - a
    mm = month + 12 * a - 3
    jdn = whole + (153 * mm + 2) // 5 + 365 * y + y // 4 - 32083
    return jdn + frac - mp.mpf("0.5")


def unix_to_julian_day(m: Backend, seconds: Num) -> Num:
    """JD of a count of seconds from 1970-01-01T00:00:00 UTC."""
    return seconds / m.c(86400) + m.c("2440587.5")


# ---- geometry --------------------------------------------------------------------------------


def cos_angle_of_incidence(m: Backend, tilt: Num, surface_azimuth: Num, zenith: Num,
                           azimuth: Num) -> Num:
    """cos(tilt) cos(zenith) + sin(tilt) sin(zenith) cos(azimuth - surface_azimuth), in [-1, 1]."""
    b = m.rad(tilt)
    z = m.rad(zenith)
    d = m.rad(azimuth - surface_azimuth)
    v = m.cos(b) * m.cos(z) + m.sin(b) * m.sin(z) * m.cos(d)
    return m.max(m.min(v, m.c(1)), m.c(-1))


def cos_aoi_s(tilt: Num, surface_azimuth: Num, zenith: Num, azimuth: Num) -> Num:
    """Route S: the dot product of the unit vectors (east, north, up) of the sun and the normal."""

    def unit(zen: Num, az: Num) -> list:
        z, a = zen * mp.pi / 180, az * mp.pi / 180
        return [mp.sin(z) * mp.sin(a), mp.sin(z) * mp.cos(a), mp.cos(z)]

    v = sum(p * q for p, q in zip(unit(zenith, azimuth), unit(tilt, surface_azimuth), strict=True))
    return max(min(v, mp.mpf(1)), mp.mpf(-1))


def relative_air_mass(m: Backend, zenith: Num) -> Num:
    """Kasten and Young: 1 / (cos z + 0.50572 (96.07995 - z)^-1.6364), z in degrees, z <= 90."""
    if zenith > 90:
        raise NoValueError
    return m.c(1) / (m.cos(m.rad(zenith))
                     + m.c("0.50572") * m.pow(m.c("96.07995") - zenith, m.c("-1.6364")))


def absolute_air_mass(m: Backend, relative: Num, pressure: Num) -> Num:
    """Relative * (pressure / 101325), pressure in Pa."""
    return relative * (pressure / m.c(101325))


def extraterrestrial_irradiance(m: Backend, day_of_year: Num, solar_constant: Num) -> Num:
    """Spencer's Fourier series of the Earth-Sun distance factor times the solar constant."""
    g = (day_of_year - m.c(1)) * (m.c(2) * m.pi / m.c(365))
    g2 = m.c(2) * g
    f = (m.c("1.00011") + m.c("0.034221") * m.cos(g) + m.c("0.00128") * m.sin(g)
         + m.c("0.000719") * m.cos(g2) + m.c("0.000077") * m.sin(g2))
    return solar_constant * f


# ---- solar position algorithm (SPA) -------------------------------------------------------------


def _series(m: Backend, tables: Sequence, jme: Num, *, reverse: bool = False) -> Num:
    """(T0 + T1 jme + T2 jme^2 + ...) / 1e8 with Ti = sum A cos(B + C jme), Horner over i."""
    total = m.c(0)
    for table in reversed(tables):
        rows = reversed(table) if reverse else table
        s = m.c(0)
        for a, b, c in rows:
            s = s + m.c(repr(float(a))) * m.cos(m.c(repr(b)) + m.c(repr(c)) * jme)
        total = total * jme + s
    return total / m.c("1e8")


def _poly(m: Backend, x: Num, coefs: Sequence) -> Num:
    """c0 + x (c1 + x (c2 + ...)) (Horner); a coefficient is a decimal text or a Num."""
    total = m.c(0)
    for c in reversed(coefs):
        total = total * x + (m.c(c) if isinstance(c, str) else c)
    return total


def nutation_arguments(m: Backend, jce: Num) -> list:
    """X0 .. X4 in degrees (mean elongation of the Moon, mean anomalies, F, node)."""
    one = m.c(1)
    return [
        _poly(m, jce, ["297.85036", "445267.111480", "-0.0019142", one / m.c(189474)]),
        _poly(m, jce, ["357.52772", "35999.050340", "-0.0001603", -one / m.c(300000)]),
        _poly(m, jce, ["134.96298", "477198.867398", "0.0086972", one / m.c(56250)]),
        _poly(m, jce, ["93.27191", "483202.017538", "-0.0036825", one / m.c(327270)]),
        _poly(m, jce, ["125.04452", "-1934.136261", "0.0020708", one / m.c(450000)]),
    ]


def nutation(m: Backend, jce: Num) -> tuple:
    """(delta psi, delta epsilon) in degrees."""
    xs = nutation_arguments(m, jce)
    dpsi, deps = m.c(0), m.c(0)
    for row in terms.NUTATION:
        arg = m.c(0)
        for y, x in zip(row[:5], xs, strict=True):
            arg = arg + m.c(y) * x
        a, b, c, d = (m.c(repr(float(v))) for v in row[5:])
        r = m.rad(arg)
        dpsi = dpsi + (a + b * jce) * m.sin(r)
        deps = deps + (c + d * jce) * m.cos(r)
    k = m.c(36000000)
    return dpsi / k, deps / k


EPS0 = ["84381.448", "-4680.93", "-1.55", "1999.25", "-51.38", "-249.67", "-39.05", "7.12",
        "27.87", "5.79", "2.45"]
GEO_FIELDS = ["heliocentric_longitude", "heliocentric_latitude", "radius_vector",
              "nutation_longitude", "nutation_obliquity", "true_obliquity", "apparent_longitude",
              "apparent_sidereal_time", "right_ascension", "declination", "equation_of_time"]


def spa_geocentric(m: Backend, jd: Num, delta_t: Num, *, reverse: bool = False) -> dict:
    """Return the geocentric part of the SPA; the fields of the Rust struct Geocentric."""
    j2000 = m.c(2451545)
    jde = jd + delta_t / m.c(86400)
    jc = (jd - j2000) / m.c(36525)
    jce = (jde - j2000) / m.c(36525)
    jme = jce / m.c(10)
    lon = m.limit360(m.deg(_series(m, terms.L_TERMS, jme, reverse=reverse)))
    lat = m.deg(_series(m, terms.B_TERMS, jme, reverse=reverse))
    r = _series(m, terms.R_TERMS, jme, reverse=reverse)
    theta = m.limit360(lon + m.c(180))
    beta = -lat
    dpsi, deps = nutation(m, jce)
    eps = _poly(m, jme / m.c(10), EPS0) / m.c(3600) + deps
    dtau = m.c("-20.4898") / (m.c(3600) * r)
    lam = theta + dpsi + dtau
    nu0 = m.limit360(m.c("280.46061837") + m.c("360.98564736629") * (jd - j2000)
                     + jc * jc * (m.c("0.000387933") - jc / m.c(38710000)))
    e_r = m.rad(eps)
    nu = nu0 + dpsi * m.cos(e_r)
    out = {"heliocentric_longitude": lon, "heliocentric_latitude": lat, "radius_vector": r,
           "nutation_longitude": dpsi, "nutation_obliquity": deps, "true_obliquity": eps,
           "apparent_longitude": lam, "apparent_sidereal_time": nu}
    l_r, b_r = m.rad(lam), m.rad(beta)
    if reverse:
        alpha, delta = _equatorial_s(l_r, b_r, e_r)
    else:
        alpha = m.limit360(m.deg(m.atan2(m.sin(l_r) * m.cos(e_r) - m.tan(b_r) * m.sin(e_r),
                                         m.cos(l_r))))
        delta = m.deg(m.asin(m.sin(b_r) * m.cos(e_r) + m.cos(b_r) * m.sin(e_r) * m.sin(l_r)))
    sun_mean = m.limit360(_poly(m, jme, ["280.4664567", "360007.6982779", "0.03032028",
                                         m.c(1) / m.c(49931), m.c(-1) / m.c(15300),
                                         m.c(-1) / m.c(2000000)]))
    e = m.c(4) * (sun_mean - m.c("0.0057183") - alpha + dpsi * m.cos(e_r))
    if e > 20:
        e = e - m.c(1440)
    elif e < -20:
        e = e + m.c(1440)
    out.update({"right_ascension": alpha, "declination": delta, "equation_of_time": e})
    return out


def _equatorial_s(l_r: Num, b_r: Num, e_r: Num) -> tuple:
    """Route S: the ecliptic unit vector turned about the x axis by the obliquity."""
    x = mp.cos(b_r) * mp.cos(l_r)
    y = mp.cos(b_r) * mp.sin(l_r)
    z = mp.sin(b_r)
    ye = y * mp.cos(e_r) - z * mp.sin(e_r)
    ze = y * mp.sin(e_r) + z * mp.cos(e_r)
    alpha = mp.atan2(ye, x) * 180 / mp.pi
    alpha = alpha - 360 * mp.floor(alpha / 360)
    return alpha, mp.atan2(ze, mp.sqrt(x * x + ye * ye)) * 180 / mp.pi


TOPO_FIELDS = ["hour_angle", "right_ascension", "declination", "elevation_uncorrected",
               "elevation", "zenith", "azimuth"]
SUN_RADIUS = "0.26667"


def refraction(m: Backend, e0: Num, pressure: Num, temperature: Num, refract: Num) -> Num:
    """Return the SPA refraction correction in degrees (0 below -(0.26667 + refract))."""
    if e0 < -(m.c(SUN_RADIUS) + refract):
        return m.c(0)
    arg = m.rad(e0 + m.c("10.3") / (e0 + m.c("5.11")))
    return ((pressure / m.c(1010)) * (m.c(283) / (m.c(273) + temperature))
            * (m.c("1.02") / (m.c(60) * m.tan(arg))))


def spa_topocentric(m: Backend, geo: Sequence, site: Sequence) -> dict:
    """Return the topocentric part of the SPA; geo = (ra, dec, radius, sidereal time)."""
    alpha, delta, r, nu = geo
    lat, lon, elev, pressure, temperature, refract = site
    h = m.limit360(nu + lon - alpha)
    xi = m.rad(m.c("8.794") / (m.c(3600) * r))
    phi = m.rad(lat)
    flat = m.c("0.99664719")
    u = m.atan(flat * m.tan(phi))
    he = elev / m.c(6378140)
    x = m.cos(u) + he * m.cos(phi)
    y = flat * m.sin(u) + he * m.sin(phi)
    h_r, d_r = m.rad(h), m.rad(delta)
    sx = x * m.sin(xi)
    den = m.cos(d_r) - sx * m.cos(h_r)
    dalpha = m.atan2(-sx * m.sin(h_r), den)
    d_t = m.atan2((m.sin(d_r) - y * m.sin(xi)) * m.cos(dalpha), den)
    da_deg = m.deg(dalpha)
    h_t = h - da_deg
    ht_r = m.rad(h_t)
    e0 = m.deg(m.asin(m.sin(phi) * m.sin(d_t) + m.cos(phi) * m.cos(d_t) * m.cos(ht_r)))
    e = e0 + refraction(m, e0, pressure, temperature, refract)
    gamma = m.deg(m.atan2(m.sin(ht_r), m.cos(ht_r) * m.sin(phi) - m.tan(d_t) * m.cos(phi)))
    azimuth = m.limit360(gamma + m.c(180))
    return {"hour_angle": h_t, "right_ascension": alpha + da_deg, "declination": m.deg(d_t),
            "elevation_uncorrected": e0, "elevation": e, "zenith": m.c(90) - e,
            "azimuth": azimuth}


def spa_topocentric_s(geo: Sequence, site: Sequence) -> dict:
    """Route S: the parallax as a vector difference and the horizon frame by a rotation."""
    alpha, delta, r, nu = geo
    lat, lon, elev, pressure, temperature, refract = site
    rad = mp.pi / 180
    h = (nu + lon - alpha) * rad
    sin_xi = mp.sin(mp.mpf("8.794") / (3600 * r) * rad)
    phi = lat * rad
    flat = mp.mpf("0.99664719")
    u = mp.atan(flat * mp.tan(phi))
    he = elev / 6378140
    rho_c = mp.cos(u) + he * mp.cos(phi)
    rho_s = flat * mp.sin(u) + he * mp.sin(phi)
    # Sun at distance 1 / sin(xi) (Earth radii) in the frame of the meridian of the observer.
    dist = 1 / sin_xi
    d = delta * rad
    sun = [dist * mp.cos(d) * mp.cos(h), -dist * mp.cos(d) * mp.sin(h), dist * mp.sin(d)]
    t = [sun[0] - rho_c, sun[1], sun[2] - rho_s]
    norm = mp.sqrt(t[0] ** 2 + t[1] ** 2 + t[2] ** 2)
    h_t = mp.atan2(-t[1], t[0]) / rad
    d_t = mp.asin(t[2] / norm)
    # Horizon frame: up, north, east components of the unit vector.
    c = [t[0] / norm, t[1] / norm, t[2] / norm]
    up = mp.cos(phi) * c[0] + mp.sin(phi) * c[2]
    north = -mp.sin(phi) * c[0] + mp.cos(phi) * c[2]
    east = c[1]
    e0 = mp.asin(up) / rad
    e = e0 + refraction(MP, e0, pressure, temperature, refract)
    az = mp.atan2(east, north) / rad
    az = az - 360 * mp.floor(az / 360)
    hh = nu + lon - alpha
    hh = hh - 360 * mp.floor(hh / 360)
    dh = h_t - hh
    dh = dh - 360 * mp.nint(dh / 360)
    return {"hour_angle": hh + dh, "right_ascension": alpha - dh, "declination": d_t / rad,
            "elevation_uncorrected": e0, "elevation": e, "zenith": 90 - e, "azimuth": az}


# ---- clear sky -----------------------------------------------------------------------------


def haurwitz_ghi(m: Backend, zenith: Num) -> Num:
    """1098 cos z exp(-0.059 / cos z) for z < 90, else 0."""
    if zenith >= 90:
        return m.c(0)
    cz = m.cos(m.rad(zenith))
    return m.c(1098) * cz * m.exp(m.c("-0.059") / cz)


def ineichen_perez(m: Backend, zenith: Num, am: Num, tl: Num, *rest: Num) -> dict:
    """Return the Ineichen and Perez clear-sky model: GHI, DNI and DHI.

    The rest are the altitude and the extraterrestrial DNI.
    """
    altitude, dni_extra = rest
    zero = m.c(0)
    if zenith >= 90:
        return {"ghi": zero, "dni": zero, "dhi": zero}
    one = m.c(1)
    cz = m.cos(m.rad(zenith))
    fh1 = m.exp(-altitude / m.c(8000))
    fh2 = m.exp(-altitude / m.c(1250))
    cg1 = m.c("5.09e-5") * altitude + m.c("0.868")
    cg2 = m.c("3.92e-5") * altitude + m.c("0.0387")
    tl1 = tl - one
    ghi = cg1 * dni_extra * cz * m.exp(-(cg2 * am * (fh1 + fh2 * tl1)))
    b = m.c("0.664") + m.c("0.163") / fh1
    dni1 = b * dni_extra * m.exp(-(m.c("0.09") * am * tl1))
    q = (m.c("0.1") - m.c("0.2") * m.exp(-tl)) / (m.c("0.1") + m.c("0.882") / fh1)
    dni2 = ghi * (one - q) / cz
    if dni2 <= dni1:
        return {"ghi": ghi, "dni": dni2, "dhi": ghi * q}
    return {"ghi": ghi, "dni": dni1, "dhi": ghi - dni1 * cz}


# ---- decomposition -------------------------------------------------------------------------


def clearness_index(m: Backend, ghi: Num, zenith: Num, dni_extra: Num) -> Num:
    """Kt = ghi / (dni_extra max(cos z, 0.065)), at most 1."""
    cz = m.max(m.cos(m.rad(zenith)), m.c("0.065"))
    return m.min(ghi / (dni_extra * cz), m.c(1))


def erbs_diffuse_fraction(m: Backend, kt: Num) -> Num:
    """Return the Erbs diffuse fraction of the clearness index."""
    if kt <= m.c("0.22"):
        return m.c(1) - m.c("0.09") * kt
    if kt <= m.c("0.8"):
        return _poly(m, kt, ["0.9511", "-0.1604", "4.388", "-16.638", "12.336"])
    return m.c("0.165")


def erbs(m: Backend, ghi: Num, zenith: Num, dni_extra: Num) -> dict:
    """GHI to DNI and DHI by the Erbs fraction; DNI = 0 at or beyond zenith 87 degrees."""
    kt = clearness_index(m, ghi, zenith, dni_extra)
    df = erbs_diffuse_fraction(m, kt)
    if zenith >= 87:
        return {"ghi": ghi, "dni": m.c(0), "dhi": ghi}
    return {"ghi": ghi, "dni": ghi * (m.c(1) - df) / m.cos(m.rad(zenith)), "dhi": ghi * df}


# ---- transposition -------------------------------------------------------------------------


def isotropic_sky_diffuse(m: Backend, tilt: Num, dhi: Num) -> Num:
    """Dhi (1 + cos b) / 2 = dhi cos^2(b / 2)."""
    c = m.cos(m.rad(tilt) / m.c(2))
    return dhi * (c * c)


def ground_diffuse(m: Backend, tilt: Num, ghi: Num, albedo: Num) -> Num:
    """Ghi albedo (1 - cos b) / 2 = ghi albedo sin^2(b / 2)."""
    s = m.sin(m.rad(tilt) / m.c(2))
    return ghi * albedo * (s * s)


def beam_component(m: Backend, tilt: Num, surface_azimuth: Num, zenith: Num, *rest: Num) -> Num:
    """Dni max(cos aoi, 0); the rest are the azimuth and the dni."""
    azimuth, dni = rest
    return dni * m.max(cos_angle_of_incidence(m, tilt, surface_azimuth, zenith, azimuth), m.c(0))


def hay_davies_sky_diffuse(m: Backend, tilt: Num, surface_azimuth: Num, zenith: Num,
                           *rest: Num) -> Num:
    """Hay and Davies: dhi (Ai Rb + (1 - Ai) cos^2(b / 2)), Ai = dni / dni_extra.

    The rest are the azimuth, dni, dhi and dni_extra.
    """
    azimuth, dni, dhi, dni_extra = rest
    ai = dni / dni_extra
    cz = m.max(m.cos(m.rad(zenith)), m.c("0.01745"))
    ca = m.max(cos_angle_of_incidence(m, tilt, surface_azimuth, zenith, azimuth), m.c(0))
    rb = ca / cz
    c = m.cos(m.rad(tilt) / m.c(2))
    return dhi * (ai * rb + (m.c(1) - ai) * (c * c))


# ---- incidence angle modifiers ---------------------------------------------------------------


def ashrae_iam(m: Backend, aoi: Num, b0: Num) -> Num:
    """1 - b0 (1 / cos t - 1) = 1 - b0 2 sin^2(t / 2) / cos t, at least 0; 0 at t >= 90."""
    if aoi >= 90:
        return m.c(0)
    t = m.rad(aoi)
    s = m.sin(t / m.c(2))
    v = m.c(1) - b0 * (m.c(2) * (s * s)) / m.cos(t)
    return m.max(v, m.c(0))


def martin_ruiz_iam(m: Backend, aoi: Num, a_r: Num) -> Num:
    """(1 - exp(-cos t / a_r)) / (1 - exp(-1 / a_r)); 0 at t >= 90."""
    if aoi >= 90:
        return m.c(0)
    ct = m.cos(m.rad(aoi))
    return m.expm1(-(ct / a_r)) / m.expm1(-(m.c(1) / a_r))


def physical_iam(m: Backend, aoi: Num, n: Num, k: Num, thickness: Num) -> Num:
    """Return the Fresnel transmission with absorption, relative to normal incidence."""
    one, two = m.c(1), m.c(2)
    if aoi >= 90:
        return m.c(0)
    if aoi == 0:
        return one
    t = m.rad(aoi)
    tr = m.asin(m.sin(t) / n)
    s_m = m.sin(tr - t)
    s_p = m.sin(tr + t)
    t_m = m.tan(tr - t)
    t_p = m.tan(tr + t)
    rs = (s_m * s_m) / (s_p * s_p)
    rp = (t_m * t_m) / (t_p * t_p)
    sh = m.sin(tr / two)
    absorb = m.exp(-(k * thickness) * (two * (sh * sh)) / m.cos(tr))
    n1 = n + one
    return absorb * (one - (rs + rp) / two) * ((n1 * n1) / (m.c(4) * n))


def physical_iam_s(aoi: Num, n: Num, k: Num, thickness: Num) -> Num:
    """Route S: the transmission at the angle over the transmission at 0, by the textbook form."""
    if aoi >= 90:
        return mp.mpf(0)
    if aoi == 0:
        return mp.mpf(1)
    t = aoi * mp.pi / 180
    tr = mp.asin(mp.sin(t) / n)
    tau = mp.exp(-k * thickness / mp.cos(tr)) * (1 - (
        mp.sin(tr - t) ** 2 / mp.sin(tr + t) ** 2 + mp.tan(tr - t) ** 2 / mp.tan(tr + t) ** 2) / 2)
    tau0 = mp.exp(-k * thickness) * (1 - ((n - 1) / (n + 1)) ** 2)
    return tau / tau0


# ---- cell temperature ----------------------------------------------------------------------


def sandia_module_temperature(m: Backend, poa: Num, temp_air: Num, wind: Num, *ab: Num) -> Num:
    """Poa exp(a + b wind) + temp_air; the rest are a and b."""
    a, b = ab
    return poa * m.exp(a + b * wind) + temp_air


def sandia_cell_temperature(m: Backend, poa: Num, temp_air: Num, wind: Num, *rest: Num) -> Num:
    """Return the module temperature plus poa / 1000 delta_t; the rest are a, b and delta_t."""
    a, b, delta_t = rest
    return sandia_module_temperature(m, poa, temp_air, wind, a, b) + poa / m.c(1000) * delta_t


def faiman_temperature(m: Backend, poa: Num, temp_air: Num, wind: Num, *u: Num) -> Num:
    """temp_air + poa / (u0 + u1 wind); the rest are u0 and u1."""
    u0, u1 = u
    del m
    return temp_air + poa / (u0 + u1 * wind)


def pvsyst_temperature(m: Backend, poa: Num, temp_air: Num, wind: Num, *rest: Num) -> Num:
    """temp_air + poa absorption (1 - efficiency) / (u_c + u_v wind).

    The rest are u_c, u_v, efficiency and absorption.
    """
    u_c, u_v, efficiency, absorption = rest
    return temp_air + poa * absorption * (m.c(1) - efficiency) / (u_c + u_v * wind)


# ---- route X: numpy float64 textbook forms, fluids for the SPA --------------------------------


def np_cos_aoi(tilt: float, saz: float, zen: float, az: float) -> float:
    """Return the textbook form with numpy degrees conversion."""
    b, z = np.radians(tilt), np.radians(zen)
    return float(np.clip(np.cos(b) * np.cos(z) + np.sin(b) * np.sin(z)
                         * np.cos(np.radians(az - saz)), -1, 1))


def _np_air_mass(a: Sequence[float]) -> float:
    return float(1 / (np.cos(np.radians(a[0])) + 0.50572 * (96.07995 - a[0]) ** -1.6364))


def _np_isotropic(a: Sequence[float]) -> float:
    return float(a[1] * (1 + np.cos(np.radians(a[0]))) / 2)


def _np_ground(a: Sequence[float]) -> float:
    return float(a[1] * a[2] * (1 - np.cos(np.radians(a[0]))) / 2)


def _np_ashrae(a: Sequence[float]) -> float:
    return float(max(1 - a[1] * (1 / np.cos(np.radians(a[0])) - 1), 0)) if a[0] < 90 else 0.0


def _np_martin_ruiz(a: Sequence[float]) -> float:
    if a[0] >= 90:
        return 0.0
    return float((1 - np.exp(-np.cos(np.radians(a[0])) / a[1])) / (1 - np.exp(-1 / a[1])))


def _np_faiman(a: Sequence[float]) -> float:
    return a[1] + a[0] / (a[3] + a[4] * a[2])


def _np_erbs(a: Sequence[float]) -> float:
    kt = a[0]
    if kt <= 0.22:
        return 1 - 0.09 * kt
    if kt <= 0.8:
        return 0.9511 - 0.1604 * kt + 4.388 * kt**2 - 16.638 * kt**3 + 12.336 * kt**4
    return 0.165


def _np_haurwitz(a: Sequence[float]) -> float:
    if a[0] >= 90:
        return 0.0
    cz = np.cos(np.radians(a[0]))
    return float(1098 * cz * np.exp(-0.059 / cz))


_NP_TEXTBOOK = {
    "cos_angle_of_incidence": lambda a: np_cos_aoi(*a),
    "relative_air_mass": _np_air_mass,
    "isotropic_sky_diffuse": _np_isotropic,
    "ground_diffuse": _np_ground,
    "ashrae_iam": _np_ashrae,
    "martin_ruiz_iam": _np_martin_ruiz,
    "faiman_temperature": _np_faiman,
    "erbs_diffuse_fraction": _np_erbs,
    "haurwitz_ghi": _np_haurwitz,
}


def np_textbook(name: str, *a: float) -> float | None:
    """Route X value of a generic function by its textbook form (numpy float64)."""
    fn = _NP_TEXTBOOK.get(name)
    return None if fn is None else fn(a)


def fluids_geocentric(jd: float, delta_t: float) -> dict:
    """Route X: the geocentric SPA quantities from the functions of fluids.optional.spa."""
    spa = importlib.import_module("fluids.optional.spa")

    jde = spa.julian_ephemeris_day(jd, delta_t)
    jc = spa.julian_century(jd)
    jce = spa.julian_ephemeris_century(jde)
    jme = spa.julian_ephemeris_millennium(jce)
    lon = spa.heliocentric_longitude(jme)
    lat = spa.heliocentric_latitude(jme)
    r = spa.heliocentric_radius_vector(jme)
    xs = [spa.mean_elongation(jce), spa.mean_anomaly_sun(jce), spa.mean_anomaly_moon(jce),
          spa.moon_argument_latitude(jce), spa.moon_ascending_longitude(jce)]
    dpsi = spa.longitude_nutation(jce, *xs)
    deps = spa.obliquity_nutation(jce, *xs)
    eps = spa.true_ecliptic_obliquity(spa.mean_ecliptic_obliquity(jme), deps)
    lam = spa.apparent_sun_longitude(spa.geocentric_longitude(lon), dpsi,
                                     spa.aberration_correction(r))
    nu = spa.apparent_sidereal_time(spa.mean_sidereal_time(jd, jc), dpsi, eps)
    beta = spa.geocentric_latitude(lat)
    alpha = spa.geocentric_sun_right_ascension(lam, eps, beta)
    delta = spa.geocentric_sun_declination(lam, eps, beta)
    eot = spa.equation_of_time(spa.sun_mean_longitude(jme), alpha, dpsi, eps)
    return {"heliocentric_longitude": lon, "heliocentric_latitude": lat, "radius_vector": r,
            "nutation_longitude": dpsi, "nutation_obliquity": deps, "true_obliquity": eps,
            "apparent_longitude": lam, "apparent_sidereal_time": nu, "right_ascension": alpha,
            "declination": delta, "equation_of_time": eot}


def fluids_topocentric(geo: Sequence, site: Sequence) -> dict:
    """Route X: the topocentric SPA quantities from the functions of fluids.optional.spa."""
    spa = importlib.import_module("fluids.optional.spa")

    alpha, delta, r, nu = geo
    lat, lon, elev, pressure, temperature, refract = site
    h = spa.local_hour_angle(nu, lon, alpha)
    xi = spa.equatorial_horizontal_parallax(r)
    u = spa.uterm(lat)
    x = spa.xterm(u, lat, elev)
    y = spa.yterm(u, lat, elev)
    dalpha = spa.parallax_sun_right_ascension(x, xi, h, delta)
    d_t = spa.topocentric_sun_declination(delta, x, y, xi, dalpha, h)
    h_t = spa.topocentric_local_hour_angle(h, dalpha)
    e0 = spa.topocentric_elevation_angle_without_atmosphere(lat, d_t, h_t)
    de = spa.atmospheric_refraction_correction(pressure, temperature, e0, refract)
    e = spa.topocentric_elevation_angle(e0, de)
    az = spa.topocentric_azimuth_angle(spa.topocentric_astronomers_azimuth(h_t, d_t, lat))
    return {"hour_angle": h_t, "right_ascension": alpha + dalpha, "declination": d_t,
            "elevation_uncorrected": e0, "elevation": e, "zenith": spa.topocentric_zenith_angle(e),
            "azimuth": az}
