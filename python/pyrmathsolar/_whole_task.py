"""Whole-task call: the clear-sky energy of a panel in one day, in one record."""

import ctypes as ct
import math
from dataclasses import dataclass
from typing import Any, cast

from . import _errors
from ._native import LIB, ErrorDetail

_SITE_FIELDS = (
    "latitude",
    "longitude",
    "elevation",
    "pressure",
    "temperature",
    "atmospheric_refraction",
)


class _CSite(ct.Structure):
    _fields_ = [(n, ct.c_double) for n in _SITE_FIELDS]


class _CPanel(ct.Structure):
    _fields_ = [(n, ct.c_double) for n in ("tilt", "azimuth", "area_m2", "efficiency")]


class _CSky(ct.Structure):
    _fields_ = [
        (n, ct.c_double) for n in ("linke_turbidity", "albedo", "solar_constant", "delta_t")
    ]


class _COut(ct.Structure):
    _fields_ = [
        ("beam", ct.c_double),
        ("sky_diffuse", ct.c_double),
        ("ground_reflected", ct.c_double),
        ("plane_energy", ct.c_double),
        ("horizontal_energy", ct.c_double),
        ("peak_irradiance", ct.c_double),
        ("peak_hour", ct.c_double),
        ("sun_hours", ct.c_double),
        ("output_kwh", ct.c_double),
        ("has_peak_hour", ct.c_int32),
    ]


_PROTOTYPE = ct.CFUNCTYPE(
    ct.c_int32, ct.c_int32, ct.c_uint32, ct.c_uint32, ct.c_double, ct.POINTER(_CSite),
    ct.POINTER(_CPanel), ct.POINTER(_CSky), ct.c_uint32, ct.POINTER(_COut),
    ct.POINTER(ErrorDetail),
)  # fmt: skip
_FUNCTION = _PROTOTYPE(("rm_solar_panel_energy_day", LIB))


@dataclass(frozen=True)
class Panel:
    """A flat or tilted panel.

    Attributes:
        tilt: Tilt from the horizontal in degrees, in [0, 180] (0 is flat).
        azimuth: Azimuth of the panel face in degrees, in [0, 360] (180 is south).
        area_m2: Area in m^2, greater than 0.
        efficiency: Efficiency as a fraction, greater than 0 and at most 1.

    """

    tilt: float
    azimuth: float
    area_m2: float
    efficiency: float


@dataclass(frozen=True)
class ClearSky:
    """The clear sky of a day. The caller gives every value; the package has no default.

    Attributes:
        linke_turbidity: Linke turbidity (no unit), at least 1.
        albedo: Ground albedo as a fraction, in [0, 1].
        solar_constant: Solar constant in W/m^2, greater than 0.
        delta_t: TT minus UT1 in seconds.

    """

    linke_turbidity: float
    albedo: float
    solar_constant: float
    delta_t: float


@dataclass(frozen=True)
class PanelEnergyDay:
    """The energy of a panel in one day.

    Attributes:
        beam: Direct energy on the plane, Wh/m^2.
        sky_diffuse: Sky diffuse energy on the plane, Wh/m^2.
        ground_reflected: Ground-reflected energy on the plane, Wh/m^2.
        plane_energy: Total energy on the plane, Wh/m^2.
        horizontal_energy: Global horizontal energy, Wh/m^2.
        peak_irradiance: The largest irradiance on the plane of a step, W/m^2.
        peak_hour: Local hour (0 to 24) of the middle of the step of the peak, or None when no
            step has sun.
        sun_hours: Hours of the steps with the sun up.
        output_kwh: ``plane_energy * area_m2 * efficiency / 1000``, kWh.

    """

    beam: float
    sky_diffuse: float
    ground_reflected: float
    plane_energy: float
    horizontal_energy: float
    peak_irradiance: float
    peak_hour: float | None
    sun_hours: float
    output_kwh: float


def _integer(name: str, value: float) -> int:
    """Return an integer argument, or raise the package error that names it."""
    if isinstance(value, bool) or not isinstance(value, int):
        if isinstance(value, float) and math.isfinite(value) and value == int(value):
            return int(value)
        message = f"{name} must be an integer"
        raise TypeError(message)
    return value


_INPUTS = ("year", "month", "day", "utc_offset_hours", "site", "panel", "sky", "steps")


def panel_energy_day(**inputs: object) -> PanelEnergyDay:
    """Give the clear-sky energy that a tilted panel receives in one local day, in one record.

    Keyword arguments only: ``year``, ``month``, ``day``, ``utc_offset_hours``, ``site``,
    ``panel``, ``sky`` and ``steps`` (the stub file gives the typed signature).

    Inputs: ``year``, ``month`` and ``day`` of a real calendar date; ``utc_offset_hours`` (hours,
    local minus UTC, in [-14, 14]); ``site`` (a ``Site``); ``panel`` (tilt and azimuth in degrees,
    ``area_m2`` in m^2, ``efficiency`` as a fraction); ``sky`` (``linke_turbidity`` at least 1,
    ``albedo`` in [0, 1], ``solar_constant`` in W/m^2, ``delta_t`` in seconds); ``steps`` in
    [24, 86400]. Energies are in Wh/m^2, ``peak_irradiance`` in W/m^2, ``output_kwh`` in kWh.
    Clear sky only. There is no measured form: to see the effect of ``linke_turbidity``, call two
    times, with the value plus and minus its standard deviation.

    Raises InvalidInputError (its ``name`` names the argument) for a value outside its range.

    Example:
        >>> site = Site(48.0, 11.0, 500.0, 954.6, 12.0, 0.5667)
        >>> day = panel_energy_day(year=2026, month=6, day=21, utc_offset_hours=1.0, site=site,
        ...     panel=Panel(30.0, 180.0, 10.0, 0.2),
        ...     sky=ClearSky(3.0, 0.2, 1361.0, 69.2), steps=1440)
        >>> round(day.plane_energy, 1), round(day.output_kwh, 2)
        (8262.2, 16.52)

    """
    unknown = sorted(set(inputs) - set(_INPUTS))
    missing = [n for n in _INPUTS if n not in inputs]
    if unknown or missing:
        message = f"unexpected arguments {unknown}, missing arguments {missing}"
        raise TypeError(message)
    year, month, day, steps = (cast("Any", inputs[n]) for n in ("year", "month", "day", "steps"))
    utc_offset_hours = cast("Any", inputs["utc_offset_hours"])
    site = cast("Any", inputs["site"])
    panel = cast("Panel", inputs["panel"])
    sky = cast("ClearSky", inputs["sky"])
    c_site = _CSite(*(getattr(site, n) for n in _SITE_FIELDS))
    c_panel = _CPanel(panel.tilt, panel.azimuth, panel.area_m2, panel.efficiency)
    c_sky = _CSky(sky.linke_turbidity, sky.albedo, sky.solar_constant, sky.delta_t)
    out, detail = _COut(), ErrorDetail()
    code = _FUNCTION(
        _integer("year", year),
        month,
        day,
        utc_offset_hours,
        ct.byref(c_site),
        ct.byref(c_panel),
        ct.byref(c_sky),
        steps,
        ct.byref(out),
        ct.byref(detail),
    )
    _errors.check(code, detail)
    return PanelEnergyDay(
        out.beam,
        out.sky_diffuse,
        out.ground_reflected,
        out.plane_energy,
        out.horizontal_energy,
        out.peak_irradiance,
        out.peak_hour if out.has_peak_hour else None,
        out.sun_hours,
        out.output_kwh,
    )
