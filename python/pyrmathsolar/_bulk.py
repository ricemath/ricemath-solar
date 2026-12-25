"""Bulk calls: one call into the library for a whole table of rows.

``call_batch`` takes anything with the buffer protocol and needs no other package. ``call_array``
takes lists, NumPy arrays and pandas columns; NumPy is an optional extra that only
``call_array`` imports. The function numbers and the row status codes are those of the Rust
table (``ricemath_solar::bulk``); this file holds no second table. A bulk call has no formula of
its own: each row is the plain function of the same name, so its sources are those of that
function (see the "Sources" line of the function in docs/pages/functions.md).
"""

import ctypes as ct
import importlib
from collections.abc import Callable, Sequence

STATUS_OK = 0
STATUS_INVALID_INPUT = 1
STATUS_NO_VALUE = 2
STATUS_OTHER = 3
_KINDS = {"d": (ct.c_double, "f64"), "f": (ct.c_float, "f32")}
_INT32 = ("i", "l")


def _view(obj: object, formats: tuple[str, ...], *, writable: bool) -> memoryview:
    """Return a flat contiguous memoryview of an array, or raise TypeError."""
    try:
        view = memoryview(obj)  # type: ignore[arg-type]
    except TypeError as error:
        message = f"{type(obj).__name__} does not have the buffer protocol"
        raise TypeError(message) from error
    if view.ndim != 1 or not view.c_contiguous:
        message = "an array needs one dimension and contiguous items"
        raise TypeError(message)
    if view.format not in formats or (view.format == "l" and view.itemsize != 4):
        message = f"item type {view.format!r} is not one of {formats}"
        raise TypeError(message)
    if writable and view.readonly:
        message = "a result buffer is read-only"
        raise TypeError(message)
    return view


def _library() -> ct.CDLL:
    """Return the C library; it loads at the first call."""
    return importlib.import_module(f"{__package__}._native").LIB


def _function_id(function: str | int) -> int:
    lib = _library()

    if isinstance(function, int):
        return function
    number = ct.c_uint32()
    lib.rm_solar_bulk_function_id.argtypes = [ct.c_char_p, ct.POINTER(ct.c_uint32), ct.c_void_p]
    lib.rm_solar_bulk_function_id.restype = ct.c_int32
    if lib.rm_solar_bulk_function_id(function.encode(), ct.byref(number), None):
        message = f"unknown function {function!r}"
        raise ValueError(message)
    return number.value


def bulk_function_id(name: str) -> int:
    """Return the number of a function of the table from its name (ValueError if unknown)."""
    return _function_id(name)


def _pointer(view: memoryview) -> tuple[ct.Array | None, int]:
    """Return a ctypes array over the items (a copy when the buffer is read-only)."""
    kind = _KINDS.get(view.format, (ct.c_int32, ""))[0]
    n = view.shape[0]
    if n == 0:
        return None, 0
    array_type = kind * n
    holder = array_type.from_buffer_copy(view) if view.readonly else array_type.from_buffer(view)
    return holder, n


def call_batch(
    function: str | int, inputs: Sequence[object], outputs: Sequence[object], row_status: object
) -> None:
    """Run a function of the table on many rows with one call into the library.

    ``inputs`` and ``outputs`` are buffers of float64 (format ``d``) or all of float32 (format
    ``f``); ``row_status`` is a writable int32 buffer with one code for each row. An input of
    length 1 is used for every row. A bad row has NaN and a code that is not 0.
    """
    lib = _library()
    status = _view(row_status, _INT32, writable=True)
    formats = {_view(a, ("d", "f"), writable=False).format for a in inputs}
    formats |= {_view(a, ("d", "f"), writable=True).format for a in outputs}
    if len(formats) != 1:
        message = "the arrays need one item type: all float64 or all float32"
        raise TypeError(message)
    kind = _KINDS[formats.pop()][0]
    suffix = "_f32" if kind is ct.c_float else ""
    holders = [_pointer(_view(a, ("d", "f"), writable=False)) for a in inputs]
    out_holders = [_pointer(_view(a, ("d", "f"), writable=True)) for a in outputs]
    rows = status.shape[0]
    lengths = (ct.c_uint64 * len(holders))(*(n for _, n in holders))
    in_pointers = (ct.c_void_p * len(holders))(
        *(ct.addressof(h) if h is not None else None for h, _ in holders)
    )
    out_pointers = (ct.c_void_p * len(out_holders))(
        *(ct.addressof(h) if h is not None else None for h, _ in out_holders)
    )
    codes = (ct.c_int32 * rows).from_buffer(status) if rows else None
    call = getattr(lib, f"rm_solar_bulk_call{suffix}")
    call.argtypes = [ct.c_uint32, ct.c_uint64] + [ct.c_void_p] * 5
    call.restype = ct.c_int32
    # ctypes releases the interpreter lock during this call.
    result = call(_function_id(function), rows, in_pointers, lengths, out_pointers, codes, None)
    if result:
        message = f"bulk call failed with status {result}"
        raise ValueError(message)


def make_call_array(
    batch: Callable[..., None],
) -> Callable[..., tuple[tuple[object, ...], object]]:
    """Make ``call_array`` over a ``call_batch`` of one form (ctypes or compiled)."""

    def call_array(name: str, inputs: Sequence[object]) -> tuple[tuple[object, ...], object]:
        """Run a function on columns (lists, NumPy arrays, pandas columns); return (results, status).

        Needs NumPy (``pip install pyrmathsolar[numpy]``). An input of length 1 is used for every
        row. A bad row has NaN and a status code that is not 0 (1 invalid input, 2 no value).
        """
        try:
            np = importlib.import_module("numpy")
        except ImportError as error:
            message = "call_array needs NumPy: install the extra pip install 'pyrmathsolar[numpy]'"
            raise ImportError(message) from error
        columns = [
            np.ascontiguousarray(np.asarray(c, dtype=np.float64)).reshape(-1) for c in inputs
        ]
        rows = max((len(c) for c in columns), default=0)
        out = np.empty(rows, dtype=np.float64)
        status = np.zeros(rows, dtype=np.int32)
        batch(name, columns, [out], status)
        return (out,), status

    return call_array


call_array = make_call_array(call_batch)
__all__ = ["bulk_function_id", "call_array", "call_batch", "make_call_array"]
