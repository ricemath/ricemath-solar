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
from dataclasses import dataclass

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
    n = len(view)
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
    rows = len(status)
    lengths = (ct.c_uint64 * len(holders))(*(n for _, n in holders))
    in_pointers = (ct.c_void_p * len(holders))(
        *(ct.addressof(h) if h is not None else None for h, _ in holders)
    )
    out_pointers = (ct.c_void_p * len(out_holders))(
        *(ct.addressof(h) if h is not None else None for h, _ in out_holders)
    )
    codes = (ct.c_int32 * rows).from_buffer(status) if rows else None
    call = getattr(lib, f"rm_solar_bulk_call{suffix}")
    # ctypes releases the interpreter lock during this call.
    result = call(
        ct.c_uint32(_function_id(function)),
        ct.c_uint64(rows),
        in_pointers,
        lengths,
        out_pointers,
        codes,
        None,
    )
    if result:
        message = f"bulk call failed with status {result}"
        raise ValueError(message)


class _CSummary(ct.Structure):
    _fields_ = [
        ("count", ct.c_uint64), ("failed", ct.c_uint64), ("mean", ct.c_double),
        ("std_dev", ct.c_double), ("has_min", ct.c_uint32), ("has_max", ct.c_uint32),
        ("min_row", ct.c_uint64), ("min", ct.c_double), ("max_row", ct.c_uint64),
        ("max", ct.c_double), ("state_valid", ct.c_uint64), ("state", ct.c_uint64 * 12),
    ]  # fmt: skip


class _CLimit(ct.Structure):
    _fields_ = [("limit", ct.c_double), ("below", ct.c_uint64), ("at_or_above", ct.c_uint64)]


class _CHistogram(ct.Structure):
    _fields_ = [
        ("low", ct.c_double), ("high", ct.c_double), ("bins", ct.c_uint64),
        ("counts", ct.POINTER(ct.c_uint64)), ("below", ct.c_uint64), ("above", ct.c_uint64),
    ]  # fmt: skip


class _CStats(ct.Structure):
    _fields_ = [
        ("size", ct.c_uint64), ("first_row", ct.c_uint64), ("parts", ct.c_uint32),
        ("reserved", ct.c_uint32), ("summary", _CSummary), ("limit_count", ct.c_uint64),
        ("limits", ct.POINTER(_CLimit)), ("histogram", _CHistogram),
        ("group_count", ct.c_uint64), ("groups", ct.POINTER(_CSummary)),
        ("id_count", ct.c_uint64), ("group_ids", ct.POINTER(ct.c_uint32)),
    ]  # fmt: skip


class Summary:
    """The summary of the good rows.

    Fields: ``count``, ``failed``, ``mean``, ``std_dev``, ``min``, ``min_row``, ``max``,
    ``max_row``. A failed row is counted and left out. ``min`` and ``max`` are None for no good
    row; ``mean`` is NaN for none, ``std_dev`` is NaN for fewer than 2.
    """

    __slots__ = ("count", "failed", "max", "max_row", "mean", "min", "min_row", "std_dev")

    def __init__(self, c: _CSummary) -> None:
        self.count, self.failed = c.count, c.failed
        self.mean, self.std_dev = c.mean, c.std_dev
        self.min, self.min_row = (c.min, c.min_row) if c.has_min else (None, None)
        self.max, self.max_row = (c.max, c.max_row) if c.has_max else (None, None)

    def __repr__(self) -> str:
        return "Summary(" + ", ".join(f"{n}={getattr(self, n)!r}" for n in self.__slots__) + ")"


@dataclass
class Spec:
    """What statistics to calculate: the keywords of the Python calls."""

    summary: bool = False
    limits: Sequence[float] | None = None
    histogram: tuple[float, float, int] | None = None
    groups: Sequence[int] | None = None
    first_row: int = 0


_SPEC_KEYS = frozenset(Spec.__dataclass_fields__)


def _split(options: dict[str, object]) -> tuple[Spec, "Statistics | None"]:
    """Split the keywords into a ``Spec`` and the ``statistics`` object of an earlier chunk."""
    rest = dict(options)
    earlier = rest.pop("statistics", None)
    unknown = set(rest) - _SPEC_KEYS
    if unknown:
        message = f"unknown keyword: {min(unknown)}"
        raise TypeError(message)
    return Spec(**rest), earlier  # type: ignore[arg-type]


class Statistics:
    """The statistics of bulk calls, with named fields and ``merge``.

    ``summary`` (or None), ``limits`` (a list of (limit, below, at_or_above)), ``histogram`` (a
    dict with low, high, counts, below, above, or None) and ``groups`` (a list of Summary).
    They describe the results of the formula, not the uncertainty of the inputs. A failed row
    is counted and left out. A percentile from a histogram is a range between two bin edges.
    Pass the object as ``statistics=`` to the next call to continue over chunks.
    """

    def __init__(self, spec: Spec) -> None:
        summary, limits, histogram = spec.summary, spec.limits, spec.histogram
        groups, first_row = spec.groups, spec.first_row
        self._lims = (_CLimit * len(limits or ()))(*(_CLimit(float(v)) for v in limits or ()))
        bins = int(histogram[2]) if histogram else 0
        self.counts = (ct.c_uint64 * max(bins, 1))()
        self._ids = (ct.c_uint32 * len(groups or ()))(*(groups or ()))
        parts = (1 if summary else 0) | (2 if limits is not None else 0)
        parts |= (4 if histogram else 0) | (8 if groups is not None else 0)
        n_groups = (max(groups) + 1) if groups else 0
        self._gs = (_CSummary * n_groups)()
        c = _CStats(
            size=ct.sizeof(_CStats), first_row=first_row, parts=parts,
            limit_count=len(self._lims), limits=ct.cast(self._lims, ct.POINTER(_CLimit)),
            group_count=n_groups, groups=ct.cast(self._gs, ct.POINTER(_CSummary)),
            id_count=len(self._ids), group_ids=ct.cast(self._ids, ct.POINTER(ct.c_uint32)),
        )  # fmt: skip
        if histogram:
            c.histogram.low, c.histogram.high = float(histogram[0]), float(histogram[1])
            c.histogram.bins = bins
            c.histogram.counts = ct.cast(self.counts, ct.POINTER(ct.c_uint64))
        self.c = c

    @property
    def summary(self) -> Summary | None:
        return Summary(self.c.summary) if self.c.parts & 1 else None

    @property
    def limits(self) -> list[tuple[float, int, int]] | None:
        if not self.c.parts & 2:
            return None
        return [(v.limit, v.below, v.at_or_above) for v in self._lims]

    @property
    def histogram(self) -> dict[str, object] | None:
        h = self.c.histogram
        if not self.c.parts & 4:
            return None
        counts = [self.counts[i] for i in range(h.bins)]
        return {"low": h.low, "high": h.high, "counts": counts, "below": h.below, "above": h.above}

    @property
    def groups(self) -> list[Summary] | None:
        return [Summary(g) for g in self._gs] if self.c.parts & 8 else None

    def merge(self, other: "Statistics") -> "Statistics":
        """Add the statistics of ``other`` to this object (same parts, limits, bins, groups)."""
        result = _library().rm_solar_bulk_stats_merge(ct.byref(self.c), ct.byref(other.c), None)
        if result:
            message = "the statistics do not have the same parts, limits, bins or groups"
            raise ValueError(message)
        return self


def _wanted(spec: Spec, values: object, statistics: object) -> bool:
    return bool(
        spec.summary or spec.limits is not None or spec.histogram is not None
        or spec.groups is not None or not values or statistics is not None or spec.first_row
    )  # fmt: skip


def _call_stats(
    function: str | int, inputs: Sequence[object], outputs: Sequence[object],
    row_status: object, stats: Statistics,
) -> None:  # fmt: skip
    lib = _library()
    status = _view(row_status, _INT32, writable=True)
    views = [_view(a, ("d", "f"), writable=False) for a in inputs]
    outs = [_view(a, ("d", "f"), writable=True) for a in outputs]
    formats = {v.format for v in views} | {v.format for v in outs}
    if len(formats) > 1:
        message = "the arrays need one item type: all float64 or all float32"
        raise TypeError(message)
    kind = _KINDS[formats.pop() if formats else "d"][0]
    suffix = "_f32" if kind is ct.c_float else ""
    holders = [_pointer(v) for v in views]
    out_holders = [_pointer(v) for v in outs]
    rows = len(status)
    lengths = (ct.c_uint64 * len(holders))(*(n for _, n in holders))
    ins = (ct.c_void_p * len(holders))(*(ct.addressof(h) if h else None for h, _ in holders))
    outp = (ct.c_void_p * len(out_holders))(
        *(ct.addressof(h) if h else None for h, _ in out_holders)
    )
    codes = (ct.c_int32 * rows).from_buffer(status) if rows else None
    result = getattr(lib, f"rm_solar_bulk_call_stats{suffix}")(
        ct.c_uint32(_function_id(function)), ct.c_uint64(rows), ins, lengths,
        outp if out_holders else None, codes, ct.byref(stats.c), None,
    )  # fmt: skip
    if result:
        message = f"bulk call failed with status {result}"
        raise ValueError(message)


def call_batch_stats(
    function: str | int, inputs: Sequence[object], outputs: Sequence[object], row_status: object,
    **options: object,
) -> Statistics:  # fmt: skip
    """Run ``call_batch`` and calculate the statistics in the same pass in the library.

    Keywords: ``summary``, ``limits``, ``histogram``, ``groups``, ``first_row`` and
    ``statistics``. ``outputs`` may be empty: only the statistics are wanted. ``first_row`` is
    the number of the first row in the whole file; ``statistics`` is the object of the earlier
    chunk, which this call continues. ``groups`` has one group number for each row of the whole
    file.
    """
    spec, earlier = _split(options)
    stats = earlier or Statistics(spec)
    if earlier is not None:
        stats.c.first_row = spec.first_row
    _call_stats(function, inputs, outputs, row_status, stats)
    return stats


def make_call_array(
    batch: Callable[..., None],
) -> Callable[..., tuple[object, ...]]:
    """Make ``call_array`` over a ``call_batch`` of one form (ctypes or compiled)."""

    def call_array(name: str, inputs: Sequence[object], **options: object) -> tuple[object, ...]:
        """Run a function on columns (lists, NumPy arrays, pandas columns).

        Return (results, status). Needs NumPy (``pip install pyrmathsolar[numpy]``). An input of
        length 1 is used for every row. A bad row has NaN and a status code that is not 0
        (1 invalid input, 2 no value).

        Optional keywords (``values`` defaults to True) ask for statistics of the results in the
        same pass, in the library:
        ``summary=True``, ``limits=[...]``, ``histogram=(low, high, bins)``, ``groups=`` (a group
        number for each row), ``values=False`` (statistics only: ``results`` is ``()``),
        ``first_row`` (the number of the first row in the whole file) and ``statistics`` (the
        object of the earlier chunk, to continue). Then the return value is (results, status,
        statistics). The statistics describe the results of the formula, not the uncertainty of
        the inputs; a failed row is counted and left out.
        """
        try:
            np = importlib.import_module("numpy")
        except ImportError as error:
            message = "call_array needs NumPy: pip install 'pyrmathsolar[numpy]'"
            raise ImportError(message) from error
        columns = [
            np.ascontiguousarray(np.asarray(c, dtype=np.float64)).reshape(-1) for c in inputs
        ]
        rows = max((len(c) for c in columns), default=0)
        status = np.zeros(rows, dtype=np.int32)
        values = options.pop("values", True)
        spec, earlier = _split(options)
        if not _wanted(spec, values, earlier):
            out = np.empty(rows, dtype=np.float64)
            batch(name, columns, [out], status)
            return (out,), status
        out = np.empty(rows, dtype=np.float64) if values else None
        if spec.groups is not None:
            spec.groups = [int(g) for g in np.asarray(spec.groups).reshape(-1)]
        stats = call_batch_stats(
            name, columns, [out] if values else [], status, statistics=earlier,
            summary=spec.summary, limits=spec.limits, histogram=spec.histogram,
            groups=spec.groups, first_row=spec.first_row,
        )  # fmt: skip
        return ((out,) if values else ()), status, stats

    return call_array


call_array = make_call_array(call_batch)
__all__ = [
    "Statistics",
    "Summary",
    "bulk_function_id",
    "call_array",
    "call_batch",
    "call_batch_stats",
    "make_call_array",
]
