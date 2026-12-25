"""Public calls generated from the C prototype table, without solar formulas."""

import ctypes as ct
from collections.abc import Callable
from dataclasses import astuple, make_dataclass
from inspect import Parameter, Signature

from ._errors import check
from ._native import KINDS, LIB, PROTOTYPES, ErrorDetail, _prototype

Components = make_dataclass("Components", [(n, float) for n in ("ghi", "dni", "dhi")], frozen=True)
<<<<<<< HEAD
DesotoParameters = make_dataclass(
    "DesotoParameters", [(n, float) for n in ("il", "i0", "a", "rs", "rsh")], frozen=True
)
MaxPowerPoint = make_dataclass(
    "MaxPowerPoint",
    [(n, float) for n in ("v_mp", "i_mp", "p_mp", "i_sc", "v_oc", "fill_factor")],
    frozen=True,
=======
PerezComponents = make_dataclass(
    "PerezComponents", [(n, float) for n in ("isotropic", "circumsolar", "horizon")], frozen=True
>>>>>>> origin/dev-001
)
TrackerSurface = make_dataclass(
    "TrackerSurface", [(n, float) for n in ("surface_tilt", "surface_azimuth")], frozen=True
)
_NAMES = [
    "sandia_module_temperature",
    "sandia_cell_temperature",
    "faiman_temperature",
    "pvsyst_temperature",
    "ross_temperature",
    "noct_simple_temperature",
    "generic_linear_temperature",
    "haurwitz_ghi",
    "ineichen_perez",
    "clearness_index",
    "erbs_diffuse_fraction",
    "erbs",
    "boland_diffuse_fraction",
    "boland",
    "orgill_hollands_diffuse_fraction",
    "orgill_hollands",
    "closure_dni",
    "closure_ghi",
    "closure_dhi",
    "clearsky_index",
    "cos_angle_of_incidence",
    "relative_air_mass",
    "absolute_air_mass",
    "extraterrestrial_irradiance",
    "tracker_ideal_rotation",
    "tracker_rotation",
    "tracker_surface",
    "profile_angle",
    "masking_angle",
    "row_shaded_fraction",
    "masked_sky_view_factor",
    "desoto_parameters",
    "current_at_voltage",
    "voltage_at_current",
    "open_circuit_voltage",
    "short_circuit_current",
    "max_power_point",
]
FUNCTIONS = tuple(row for row in PROTOTYPES if row[0][9:].removesuffix("_f32") in _NAMES)


Site = make_dataclass("Site", [(n, float) for n, _ in KINDS["rm_solar_site"]._fields_], frozen=True)
Geocentric = make_dataclass(
    "Geocentric", [(n, float) for n, _ in KINDS["rm_solar_geocentric"]._fields_], frozen=True
)
Topocentric = make_dataclass(
    "Topocentric", [(n, float) for n, _ in KINDS["rm_solar_topocentric"]._fields_], frozen=True
)
SunTimes = make_dataclass(
    "SunTimes", [(n, float) for n in ("transit", "sunrise", "sunset")], frozen=True
)
AnalyticPosition = make_dataclass(
    "AnalyticPosition", [(n, float) for n in ("zenith", "azimuth")], frozen=True
)
for _kind, _fields in (
    ("rm_solar_sun_times", "transit sunrise sunset"),
    ("rm_solar_analytic_position", "zenith azimuth"),
    ("rm_solar_analytic_position_f32", "zenith azimuth"),
):
    KINDS[_kind] = type(
        _kind,
        (ct.Structure,),
        {
            "_fields_": [
                (n, ct.c_float if _kind.endswith("_f32") else ct.c_double) for n in _fields.split()
            ]
        },
    )
_PART2 = {
    "ashrae_iam",
    "martin_ruiz_iam",
    "physical_iam",
    "schlick_iam",
    "sapm_iam",
    "table_iam",
    "spa_geocentric",
    "spa_topocentric",
    "solar_position",
    "sun_rise_transit_set",
    "hour_angle",
    "analytic_sun_position",
    "sunset_hour_angle",
    "daily_extraterrestrial_horizontal",
    "julian_day",
    "unix_to_julian_day",
    "isotropic_sky_diffuse",
    "ground_diffuse",
    "beam_component",
    "hay_davies_sky_diffuse",
    "reindl_sky_diffuse",
    "klucher_sky_diffuse",
    "king_sky_diffuse",
    "perez_sky_diffuse",
    "perez_components",
}
_EXTRA = """
schlick_iam i aoi:d out:*d detail:*rm_solar_error_detail
hour_angle i hours_ut:d longitude:d equation_of_time:d out:*d detail:*rm_solar_error_detail
sunset_hour_angle i latitude:d declination:d out:*d detail:*rm_solar_error_detail
daily_extraterrestrial_horizontal i latitude:d declination:d dni_extra:d out:*d
    detail:*rm_solar_error_detail
reindl_sky_diffuse i surface_tilt:d surface_azimuth:d solar_zenith:d solar_azimuth:d dni:d ghi:d
    dhi:d dni_extra:d out:*d detail:*rm_solar_error_detail
klucher_sky_diffuse i surface_tilt:d surface_azimuth:d solar_zenith:d solar_azimuth:d ghi:d dhi:d
    out:*d detail:*rm_solar_error_detail
king_sky_diffuse i surface_tilt:d solar_zenith:d ghi:d dhi:d out:*d detail:*rm_solar_error_detail
analytic_sun_position i latitude:d declination:d hour_angle:d out:*rm_solar_analytic_position
    detail:*rm_solar_error_detail
perez_sky_diffuse i surface_tilt:d surface_azimuth:d solar_zenith:d solar_azimuth:d dni:d dhi:d
    dni_extra:d airmass_absolute:d out:*d detail:*rm_solar_error_detail
perez_sky_diffuse_f32 i surface_tilt:f surface_azimuth:f solar_zenith:f solar_azimuth:f dni:f
    dhi:f dni_extra:f airmass_absolute:f out:*f detail:*rm_solar_error_detail
perez_components i surface_tilt:d surface_azimuth:d solar_zenith:d solar_azimuth:d dni:d dhi:d
    dni_extra:d airmass_absolute:d out:*rm_solar_perez_parts detail:*rm_solar_error_detail
perez_components_f32 i surface_tilt:f surface_azimuth:f solar_zenith:f solar_azimuth:f dni:f
    dhi:f dni_extra:f airmass_absolute:f out:*rm_solar_perez_parts_f32
    detail:*rm_solar_error_detail
sapm_iam i aoi:d b:*d out:*d detail:*rm_solar_error_detail
table_iam i aoi:d angles:*d angles_len:u values:*d values_len:u out:*d detail:*rm_solar_error_detail
schlick_iam_f32 i aoi:f out:*f detail:*rm_solar_error_detail
hour_angle_f32 i hours_ut:f longitude:f equation_of_time:f out:*f detail:*rm_solar_error_detail
sunset_hour_angle_f32 i latitude:f declination:f out:*f detail:*rm_solar_error_detail
daily_extraterrestrial_horizontal_f32 i latitude:f declination:f dni_extra:f out:*f
    detail:*rm_solar_error_detail
reindl_sky_diffuse_f32 i surface_tilt:f surface_azimuth:f solar_zenith:f solar_azimuth:f dni:f
    ghi:f dhi:f dni_extra:f out:*f detail:*rm_solar_error_detail
klucher_sky_diffuse_f32 i surface_tilt:f surface_azimuth:f solar_zenith:f solar_azimuth:f ghi:f
    dhi:f out:*f detail:*rm_solar_error_detail
king_sky_diffuse_f32 i surface_tilt:f solar_zenith:f ghi:f dhi:f out:*f
    detail:*rm_solar_error_detail
analytic_sun_position_f32 i latitude:f declination:f hour_angle:f
    out:*rm_solar_analytic_position_f32 detail:*rm_solar_error_detail
sapm_iam_f32 i aoi:f b:*f out:*f detail:*rm_solar_error_detail
table_iam_f32 i aoi:f angles:*f angles_len:u values:*f values_len:u out:*f
    detail:*rm_solar_error_detail
sun_rise_transit_set i jd_0h_ut:d delta_t:d site:*rm_solar_site out:*rm_solar_sun_times
    detail:*rm_solar_error_detail
"""
_ALL2 = tuple(r for r in PROTOTYPES if r[0][9:].removesuffix("_f32") in _PART2) + tuple(
    _prototype(line) for line in _EXTRA.replace("\n    ", " ").splitlines() if line
)
# The WebAssembly replay of test_part2 does not hold the Perez functions; test_perez replays them.


def _is_perez(row: tuple) -> bool:
    """Tell whether a prototype row is a Perez function."""
    return row[0][9:].startswith("perez_")


PART2_FUNCTIONS = tuple(r for r in _ALL2 if not _is_perez(r))
PEREZ_FUNCTIONS = tuple(r for r in _ALL2 if _is_perez(r))
for _name, _, _kinds, _result in PART2_FUNCTIONS + PEREZ_FUNCTIONS:
    getattr(LIB, _name).argtypes = _kinds
    getattr(LIB, _name).restype = _result
_RESULT_TYPES = {
    "rm_solar_components": Components,
    "rm_solar_components_f32": Components,
<<<<<<< HEAD
    "rm_solar_desoto": DesotoParameters,
    "rm_solar_desoto_f32": DesotoParameters,
    "rm_solar_max_power": MaxPowerPoint,
    "rm_solar_max_power_f32": MaxPowerPoint,
=======
    "rm_solar_perez_parts": PerezComponents,
    "rm_solar_perez_parts_f32": PerezComponents,
>>>>>>> origin/dev-001
    "rm_solar_surface_orientation": TrackerSurface,
    "rm_solar_surface_orientation_f32": TrackerSurface,
    "rm_solar_geocentric": Geocentric,
    "rm_solar_topocentric": Topocentric,
    "rm_solar_sun_times": SunTimes,
    "rm_solar_analytic_position": AnalyticPosition,
    "rm_solar_analytic_position_f32": AnalyticPosition,
}


def _arguments(row: tuple, arguments: dict) -> list:
    """Keep converted arrays and structs alive until the native call returns."""
    converted = []
    for name, kind in zip(row[1][:-2], row[2][:-2], strict=True):
        if name.endswith("_len"):
            converted.append(len(arguments[name.removesuffix("_len")]))
            continue
        value = arguments[name]
        if name in {"site", "geocentric"}:
            value = kind._type_(*astuple(value))
        elif name in {"angles", "values"} or (name == "b" and "sapm_iam" in row[0]):
            if name == "b" and len(value) != 6:
                message = "b must contain exactly six coefficients"
                raise ValueError(message)
            value = (kind._type_ * len(value))(*value)
        converted.append(value)
    return converted


def _factory(row: tuple) -> Callable:
    name, parameters, kinds, _ = row
    public = name[9:]
    output = kinds[-2]._type_
    result_type = _RESULT_TYPES.get(output.__name__, float)
    signature = Signature(
        [
            Parameter(
                n,
                Parameter.POSITIONAL_OR_KEYWORD,
                annotation={
                    "site": Site,
                    "geocentric": Geocentric,
                    "year": int,
                    "month": int,
                    "backtrack": bool,
                    "b": list[float] if "sapm_iam" in name else float,
                    "angles": list[float],
                    "values": list[float],
                }.get(n, float),
            )
            for n in parameters[:-2]
            if not n.endswith("_len")
        ],
        return_annotation=result_type,
    )

    def call(*args: float, **kwargs: float) -> object:
        bound = signature.bind(*args, **kwargs)
        result, detail = output(), ErrorDetail()
        check(
            getattr(LIB, name)(
                *_arguments(row, bound.arguments), ct.byref(result), ct.byref(detail)
            ),
            detail,
        )
        if isinstance(result, ct.Structure):
            return result_type(*(getattr(result, field) for field, _ in output._fields_))
        return result.value

    call.__name__, call.__doc__, call.__signature__ = (
        public,
        f"Call {name} in C argument order.",
        signature,
    )
    call.__annotations__ = {
        **{n: p.annotation for n, p in signature.parameters.items()},
        "return": result_type,
    }
    return call


DELTA_T_FUNCTIONS = tuple(row for row in PROTOTYPES if row[0][9:].removesuffix("_f32") == "delta_t")

for _row in FUNCTIONS + PART2_FUNCTIONS + PEREZ_FUNCTIONS + DELTA_T_FUNCTIONS:
    globals()[_row[0][9:]] = _factory(_row)
