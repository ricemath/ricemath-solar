"""Solar calculations through the stateless ricemath C library."""

from . import _errors, _functions
from ._native import LIB, LibraryNotFoundError

__version__ = LIB.rm_solar_version().decode()
__all__ = [
    "Components",
    "Site",
    "Geocentric",
    "Topocentric",
    "SunTimes",
    "AnalyticPosition",
    "ErrorKind",
    "InvalidInputError",
    "LibraryNotFoundError",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "SolarError",
    "TrackerSurface",
    "UnknownError",
]
for _name in __all__:
    if _name != "LibraryNotFoundError":
        globals()[_name] = getattr(_functions, _name, None) or getattr(_errors, _name)
for _row in _functions.FUNCTIONS + _functions.PART2_FUNCTIONS:
    _name = _row[0][9:]
    globals()[_name] = getattr(_functions, _name)
__all__ += [row[0][9:] for row in (_functions.FUNCTIONS + _functions.PART2_FUNCTIONS)]
