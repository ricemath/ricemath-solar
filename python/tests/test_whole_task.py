"""Worked examples, bad inputs and absent fields of the whole-task call panel_energy_day."""

import dataclasses
from typing import cast

import pyrmathsolar as solar
import pytest

SITE = solar.Site(48.0, 11.0, 500.0, 954.6, 12.0, 0.5667)


def day(
    m: int, tilt: float, turbidity: float, steps: int = 1440, **change: object
) -> solar.PanelEnergyDay:
    """Call the function for 2026, day 21, with the worked inputs."""
    return solar.panel_energy_day(
        year=int(str(change.get("year", 2026))),
        month=int(str(change.get("month", m))),
        day=int(str(change.get("day", 21))),
        utc_offset_hours=float(str(change.get("utc_offset_hours", 1.0))),
        site=cast("solar.Site", change.get("site", SITE)),
        panel=cast("solar.Panel", change.get("panel", solar.Panel(tilt, 180.0, 10.0, 0.2))),
        sky=cast("solar.ClearSky", change.get("sky", solar.ClearSky(turbidity, 0.2, 1361.0, 69.2))),
        steps=int(str(change.get("steps", steps))),
    )


def close(got: float | None, want: float, rel: float) -> None:
    """Check a worked value; half of its last digit is also allowed, as it has 3 to 4 decimals."""
    assert got is not None
    assert abs(got - want) <= rel * abs(want) or abs(got - want) <= 6e-4, (got, want)


def test_worked_examples() -> None:
    """Given the worked examples, when called, each field agrees within the tolerance."""
    r = day(6, 30.0, 3.0)
    for field, want in (
        ("beam", 7152.971),
        ("sky_diffuse", 996.253),
        ("ground_reflected", 112.939),
        ("plane_energy", 8262.164),
        ("horizontal_energy", 8429.909),
        ("peak_irradiance", 1028.0986),
        ("output_kwh", 16.52433),
    ):
        close(getattr(r, field), want, 1e-6)
    close(r.peak_hour, 12.2917, 1e-4)
    close(day(6, 30.0, 3.0, 288).plane_energy, 8262.233, 1e-6)
    w = day(12, 60.0, 2.5)
    close(w.beam, 4224.028, 1e-6)
    close(w.plane_energy, 4691.478, 1e-6)
    close(w.peak_hour, 12.2417, 1e-4)
    close(w.output_kwh, 9.382956, 1e-6)


def test_record_is_frozen_and_peak_hour_can_be_none() -> None:
    """Given a polar night, the record has zero energy, peak_hour None, and cannot change."""
    polar = dataclasses.replace(SITE, latitude=85.0)
    r = day(12, 30.0, 3.0, site=polar)
    assert r.peak_hour is None
    assert r.plane_energy == 0.0
    field = "beam"
    with pytest.raises(dataclasses.FrozenInstanceError):
        setattr(r, field, 1.0)


@pytest.mark.parametrize(
    ("change", "name"),
    [
        ({"steps": 10}, "steps"),
        ({"month": 13}, "month"),
        ({"day": 40}, "day"),
        ({"utc_offset_hours": float("nan")}, "utc_offset_hours"),
        ({"sky": solar.ClearSky(float("inf"), 0.2, 1361.0, 69.2)}, "linke_turbidity"),
        ({"panel": solar.Panel(30.0, 180.0, -1.0, 0.2)}, "area_m2"),
        ({"site": dataclasses.replace(SITE, latitude=95.0)}, "latitude"),
    ],
)
def test_invalid_input_names_the_argument(change: dict, name: str) -> None:
    """Given an input outside its range, the error of the package names the argument."""
    with pytest.raises(solar.InvalidInputError) as caught:
        day(6, 30.0, 3.0, **change)
    assert caught.value.name == name
