"""Caller-owned uncertain scalars for the scoped functions, through the C ``_propagate`` exports.

A caller type is any object with ``nominal`` and ``std_dev`` attributes that supports ``+``, ``-``
and ``*`` with floats. No uncertainty package is imported here. The plain path (all arguments
are int or float) calls the plain function directly and reads no uncertainty attribute.

An uncertain result is ``value + sum(g[i] * (x[i] - x[i].nominal))`` built with the caller's
operators, so correlations that the caller type tracks survive the call. When the caller type has
a ``covariance(other)`` method, the correlation matrix given to ``_propagate`` is built from it;
without it, an input that is the same object as another input has correlation 1 and every other
pair has correlation 0.
"""

import ctypes as ct
import functools
import importlib
import inspect
import sys
import warnings
from collections.abc import Callable
from dataclasses import fields, is_dataclass, make_dataclass
from typing import Any, cast

_package = sys.modules[__name__.rpartition(".")[0]]
# the backend chosen by the package (pyo3 module or ctypes layer)
_functions = vars(_package)["_functions"]

_PLAIN = (int, float, bool)
_NOTE_NEAR_LIMIT, _NOTE_UNAVAILABLE = 1, 2
_BACKTRACK = {"tracker_rotation": 1}  # one non-real parameter that follows corr


class NearLimitWarning(UserWarning):
    """An uncertain result is near a range limit, a corner or a seam of the formula."""


# name -> (count of real inputs, output field names or None for one number)
_OUTPUTS = {
    "ineichen_perez": ("ghi", "dni", "dhi"),
    "erbs": ("ghi", "dni", "dhi"),
    "boland": ("ghi", "dni", "dhi"),
    "orgill_hollands": ("ghi", "dni", "dhi"),
    "tracker_surface": ("surface_tilt", "surface_azimuth"),
    "spa_geocentric": tuple(f.name for f in fields(_functions.Geocentric)),
    "solar_position": tuple(f.name for f in fields(_functions.Topocentric)),
    "sun_rise_transit_set": ("transit", "sunrise", "sunset"),
    "analytic_sun_position": ("zenith", "azimuth"),
}
_RECORDS = {
    **dict.fromkeys(("ineichen_perez", "erbs", "boland", "orgill_hollands"), _functions.Components),
    "tracker_surface": _functions.TrackerSurface,
    "spa_geocentric": _functions.Geocentric,
    "solar_position": _functions.Topocentric,
    "sun_rise_transit_set": _functions.SunTimes,
    "analytic_sun_position": _functions.AnalyticPosition,
}
_UNCERTAIN_RESULTS: dict[str, type] = {}


def _lib() -> ct.CDLL:
    """Load the C library on the first uncertain call, so the plain path never needs it."""
    return importlib.import_module("._native", __package__).LIB


def _result_class(plain_class: type) -> type:
    """Make the frozen record of uncertain fields, with a reason mapping, once per plain record."""
    name = "Uncertain" + plain_class.__name__
    if name not in _UNCERTAIN_RESULTS:

        def to_text(self: object) -> str:
            record = cast("Any", self)
            parts = [f"{f.name}={getattr(record, f.name)!r}" for f in fields(record)[:-1]]
            parts += [f"{k} unavailable: {v}" for k, v in record.unavailable.items()]
            return f"{plain_class.__name__}({', '.join(parts)})"

        _UNCERTAIN_RESULTS[name] = make_dataclass(
            name,
            [(f.name, object) for f in fields(plain_class)] + [("unavailable", dict)],
            frozen=True,
            namespace={"__str__": to_text},
        )
    return _UNCERTAIN_RESULTS[name]


def is_uncertain(value: object) -> bool:
    """Look at the two attributes; call this only after a non-number was found."""
    return hasattr(value, "nominal") and hasattr(value, "std_dev")


def _flat(signature: inspect.Signature, bound: dict) -> list[tuple[str, Any]]:
    """Real inputs in plain order; a Site is spread into its fields."""
    out = []
    for name in signature.parameters:
        value = bound[name]
        if is_dataclass(value) and not isinstance(value, type):
            out += [(f.name, getattr(value, f.name)) for f in fields(value)]
        elif isinstance(value, bool) and name == "backtrack":
            continue
        else:
            out.append((name, value))
    return out


def _reject_arrays(name: str, bound: dict) -> None:
    for key, value in bound.items():
        if isinstance(value, (list, tuple)) and any(
            not isinstance(v, _PLAIN) and is_uncertain(v) for v in value
        ):
            message = f"{name}: argument {key!r} is an array; uncertain elements are not accepted"
            raise TypeError(message)


def _covariance(items: list) -> list[float] | None:
    count = len(items)
    unc = [not isinstance(v, _PLAIN) for v in items]
    sigma = [float(v.std_dev) if u else 0.0 for v, u in zip(items, unc, strict=True)]
    matrix = [0.0] * (count * count)
    has_cov = any(u and hasattr(v, "covariance") for v, u in zip(items, unc, strict=True))
    for i in range(count):
        matrix[i * count + i] = 1.0
        for j in range(i):
            if not (unc[i] and unc[j]):
                continue
            if items[i] is items[j]:
                r = 1.0
            elif has_cov and hasattr(items[i], "covariance") and sigma[i] > 0 and sigma[j] > 0:
                r = float(items[i].covariance(items[j])) / (sigma[i] * sigma[j])
            else:
                continue
            matrix[i * count + j] = matrix[j * count + i] = r
    return matrix if any(m != 0.0 for k, m in enumerate(matrix) if k % (count + 1)) else None


def _note_names(note: int, names: list[str]) -> str:
    position = (note >> 8) - 1
    text = ct.CFUNCTYPE(ct.c_char_p, ct.c_int32)(("rm_solar_note_text", _lib()))(note)
    text = text.decode() if text else "near a limit"
    return f"{text} (input {names[position]})" if 0 <= position < len(names) else text


def _call(name: str, signature: inspect.Signature, args: tuple, kwargs: dict) -> object:
    LIB = _lib()
    native = importlib.import_module("._native", __package__)
    errors = importlib.import_module("._errors", __package__)
    bound = dict(signature.bind(*args, **kwargs).arguments)
    _reject_arrays(name, bound)
    flat = _flat(signature, bound)
    items = [v for n, v in flat if n != "backtrack"]
    names = [n for n, _ in flat if n != "backtrack"]
    count = len(items)
    value = (ct.c_double * count)(
        *(float(v.nominal) if not isinstance(v, _PLAIN) else float(v) for v in items)
    )
    sigma = (ct.c_double * count)(
        *(0.0 if isinstance(v, _PLAIN) else float(v.std_dev) for v in items)
    )
    matrix = _covariance(items)
    corr = (ct.c_double * (count * count))(*matrix) if matrix else None
    fields_out = _OUTPUTS.get(name)
    n_out = len(fields_out) if fields_out else 1
    out_v, out_s = (ct.c_double * n_out)(), (ct.c_double * n_out)()
    out_n, grad = (ct.c_int32 * n_out)(), (ct.c_double * (n_out * count))()
    detail = native.ErrorDetail()
    extra = [int(bool(bound["backtrack"]))] if name in _BACKTRACK else []
    status = getattr(LIB, f"rm_solar_{name}_propagate")(
        value, sigma, corr, *extra, out_v, out_s, out_n, grad, ct.byref(detail)
    )
    try:
        errors.check(status, detail)
    except errors.SolarError as error:
        position = error.position
        if not error.name and position is not None and 0 <= position < count:
            error.name = names[position]  # a fatal seam error names the input it came from
            error.args = (f"{error.kind_name}: {error.name}: {error.reason}",)
        raise
    labels = fields_out or (name,)
    results, reasons = [], {}
    for k, label in enumerate(labels):
        note = out_n[k]
        kind = note & 255
        if kind == _NOTE_UNAVAILABLE:
            reasons[label] = _note_names(note, names)
            results.append(None)
            continue
        if kind == _NOTE_NEAR_LIMIT:
            warnings.warn(
                f"{name}: {label}: {_note_names(note, names)}", NearLimitWarning, stacklevel=3
            )
        total = out_v[k]
        for i, item in enumerate(items):
            if isinstance(item, _PLAIN):
                continue
            total = total + grad[k * count + i] * (item - item.nominal)
        results.append(total)
    if fields_out is None:
        if reasons:
            detail.field, detail.reason = name.encode()[:31], reasons[name].encode()[:127]
            raise errors.NoValueError(2, detail)
        return results[0]
    return _result_class(_RECORDS[name])(*results, reasons)


def wrap(name: str, plain: Callable[..., Any]) -> Callable[..., Any]:
    """Return plain with an uncertain path; the plain path adds one type check per argument."""
    signature = inspect.signature(plain)

    @functools.wraps(plain)
    def call(*args: object, **kwargs: object) -> object:
        for v in args:
            if type(v) not in _PLAIN:
                break
        else:
            for v in kwargs.values():
                if type(v) not in _PLAIN:
                    break
            else:
                return plain(*args, **kwargs)
        bound = signature.bind(*args, **kwargs).arguments
        _reject_arrays(name, dict(bound))
        flat = [x for _, x in _flat(signature, dict(bound))]
        if not any(not isinstance(x, _PLAIN) and is_uncertain(x) for x in flat):
            return plain(*args, **kwargs)
        if not hasattr(_lib(), f"rm_solar_{name}_propagate"):
            message = f"{name} has no uncertain form"
            raise TypeError(message)
        return _call(name, signature, args, kwargs)

    call.__annotations__ = dict(getattr(plain, "__annotations__", {}))  # keep the plain annotations
    return call  # functools.wraps keeps the signature and __wrapped__


__all__ = ["NearLimitWarning", "is_uncertain", "wrap"]

UNCERTAIN_RECORDS = {
    "Uncertain" + r.__name__: _result_class(r) for r in dict.fromkeys(_RECORDS.values())
}
