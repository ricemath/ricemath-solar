"""Shared code of the generated ratio and integer forms: conversion and the C call."""

import ctypes as ct
from fractions import Fraction

from ._errors import check
from ._native import ErrorDetail

_INT64 = 1 << 63
_EXACT_FLOAT = 1 << 53


class _Ratio(ct.Structure):
    _fields_ = [("num", ct.c_int64), ("den", ct.c_int64)]


def _refuse_bool(values: tuple) -> None:
    for value in values:
        if isinstance(value, bool):
            raise TypeError("bool is not a number for this function")


def _as_float(value: object) -> float:
    """Return a float; an int that a float cannot hold exactly is an error."""
    if isinstance(value, int):
        if abs(value) > _EXACT_FLOAT:
            raise ValueError(f"{value} cannot be held by a float")
        return float(value)
    if isinstance(value, Fraction):
        return float(value)
    return value  # type: ignore[return-value]


def _ratio_arg(value: object) -> _Ratio:
    if isinstance(value, int):
        value = Fraction(value)
    if not isinstance(value, Fraction):
        raise TypeError(f"expected int or Fraction, got {type(value).__name__}")
    if not (-_INT64 <= value.numerator < _INT64 and value.denominator < _INT64):
        raise ValueError(f"{value} does not fit a ratio of 64-bit integers")
    return _Ratio(value.numerator, value.denominator)


def _export(name: str, form: str, count: int) -> object:
    """Return the C export with its argument types (the table of prototypes has no ratios)."""
    from ._native import LIB  # the library loads on the first call

    function = getattr(LIB, f"rm_solar_{name}_{form}")
    kind = _Ratio if form == "ratio" else ct.c_int64
    function.argtypes = [kind] * count + [ct.POINTER(_Ratio), ct.POINTER(ErrorDetail)]
    function.restype = ct.c_int32
    return function


def _run(function: object, arguments: list) -> Fraction:
    out, detail = _Ratio(), ErrorDetail()
    check(function(*arguments, ct.byref(out), ct.byref(detail)), detail)  # type: ignore[operator]
    return Fraction(out.num, out.den)


def call_ratio(name: str, values: tuple) -> Fraction | float:
    """Call `NAME_ratio`; with a float among the arguments call the plain form instead."""
    _refuse_bool(values)
    if any(isinstance(v, float) for v in values):
        from . import _functions  # the plain form keeps its bits

        return getattr(_functions, name)(*(_as_float(v) for v in values))
    return _run(_export(name, "ratio", len(values)), [_ratio_arg(v) for v in values])


def call_i64(name: str, values: tuple) -> Fraction:
    """Call `NAME_i64` with integers of 64 bits."""
    _refuse_bool(values)
    for value in values:
        if not isinstance(value, int):
            raise TypeError(f"expected int, got {type(value).__name__}")
        if not -_INT64 <= value < _INT64:
            raise ValueError(f"{value} does not fit 64 bits")
    return _run(_export(name, "i64", len(values)), list(values))
