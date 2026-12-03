"""Public calls generated from the C prototype table, without solar formulas."""

import ctypes as ct
from collections.abc import Callable
from dataclasses import make_dataclass
from inspect import Parameter, Signature

from ._errors import check
from ._native import LIB, PROTOTYPES, ErrorDetail

Components = make_dataclass("Components", [(n, float) for n in ("ghi", "dni", "dhi")], frozen=True)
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
]
FUNCTIONS = tuple(row for row in PROTOTYPES if row[0][9:].removesuffix("_f32") in _NAMES)


def _factory(row: tuple) -> Callable:
    name, parameters, kinds, _ = row
    public = name[9:]
    output = kinds[-2]._type_
    result_type = (
        TrackerSurface
        if "tracker_surface" in name
        else Components
        if issubclass(output, ct.Structure)
        else float
    )
    signature = Signature(
        [
            Parameter(
                n, Parameter.POSITIONAL_OR_KEYWORD, annotation=bool if n == "backtrack" else float
            )
            for n in parameters[:-2]
        ],
        return_annotation=result_type,
    )

    def call(*args: float, **kwargs: float) -> object:
        bound = signature.bind(*args, **kwargs)
        result, detail = output(), ErrorDetail()
        check(
            getattr(LIB, name)(*bound.arguments.values(), ct.byref(result), ct.byref(detail)),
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


for _row in FUNCTIONS:
    globals()[_row[0][9:]] = _factory(_row)
