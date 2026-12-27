"""Exceptions with the status and caller-owned C error details."""

from enum import IntEnum
from typing import Protocol

from ._native import LIB, ErrorDetail


class _ErrorDetail(Protocol):
    """C error detail fields consumed by the Python exception layer."""

    set: int
    field: bytes
    reason: bytes
    expected: int
    found: int
    index: int
    expected_value: float
    found_value: float


class ErrorKind(IntEnum):
    """The stable C error kinds."""

    OK = 0
    INVALID_INPUT = 1
    NO_VALUE = 2
    NULL_POINTER = 3
    PANIC = 4
    UNKNOWN_ERROR = 5


class SolarError(Exception):
    """A failed C call, with absent numeric details represented by None."""

    status: int
    kind: ErrorKind
    kind_name: str
    name: str
    reason: str
    position: int | None
    expected: int | None
    found: int | None
    index: int | None
    expected_value: float | None
    found_value: float | None

    def __init__(self, status: int, detail: _ErrorDetail) -> None:
        """Copy details so no native storage is shared between calls."""
        self.status = status
        self.__dict__.update(kind=ErrorKind(status & 255))
        self.kind_name = LIB.rm_solar_error_kind_name(status).decode()
        self.name, self.reason = detail.field.decode(), detail.reason.decode()
        self.__dict__.update(position=(status >> 8) - 1 if status >= 256 else None)
        self.expected = detail.expected if detail.set & 1 else None
        self.found = detail.found if detail.set & 2 else None
        self.index = detail.index if detail.set & 4 else None
        self.expected_value = detail.expected_value if detail.set & 8 else None
        self.found_value = detail.found_value if detail.set & 16 else None
        super().__init__(f"{self.kind_name}: {self.name}: {self.reason}")


class InvalidInputError(SolarError, ValueError):
    """A C argument is invalid."""


class NoValueError(SolarError, ArithmeticError):
    """No finite numeric value exists."""


class NullPointerError(SolarError):
    """A required C pointer was null."""


class PanicError(SolarError):
    """The C boundary caught a panic."""


class UnknownError(SolarError):
    """The core returned an unrecognized error."""


def check(code: int, detail: ErrorDetail) -> None:
    """Raise the exception corresponding to a nonzero status."""
    if code:
        raise {
            1: InvalidInputError,
            2: NoValueError,
            3: NullPointerError,
            4: PanicError,
            5: UnknownError,
        }[code & 255](code, detail)
