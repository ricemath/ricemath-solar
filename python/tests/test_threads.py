"""Compare concurrent calls with serial calls over every Rust fixture record."""

import struct
from concurrent.futures import ThreadPoolExecutor
from dataclasses import astuple, is_dataclass
from time import monotonic

import ricemath_solar as solar
from test_replay import FUNCTIONS, Record, arguments, read_records


def outcome(record: Record) -> tuple:
    """Capture exact result bits or the exception class, status and field name."""
    function, args = arguments(record)
    try:
        result = function(*args)
    except solar.SolarError as error:
        return type(error), error.status, error.name
    values = astuple(result) if is_dataclass(result) and not isinstance(result, type) else (result,)
    return type(result), tuple(struct.pack(">d", value) for value in values)


def test_threads_equal_serial_bits() -> None:
    """Given eight threads, when all rows run four times, then serial bits agree in 20 s."""
    start = monotonic()
    records, end = read_records()
    assert len(records) == end
    assert {record.name for record in records} == set(FUNCTIONS)
    serial = [outcome(record) for record in records]
    assert any(record.status for record in records)
    assert {record.kind for record in records} == {"f32", "f64"}
    # The C library has no state; each call owns its detail struct.
    # ctypes.CDLL releases the Python lock during each native call.
    with ThreadPoolExecutor(max_workers=8) as executor:
        for index, actual in enumerate(executor.map(outcome, records * 4)):
            assert actual == serial[index % len(records)], records[index % len(records)]
    assert monotonic() - start < 20
