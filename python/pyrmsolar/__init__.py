"""Solar calculations through the compiled pyo3 module, else the stateless ricemath C library."""

# The public names are those of the ctypes layer; the pyo3 module gives each of them.
from ._names import FUNCTION_NAMES

try:
    from . import _native_pyo3 as _backend
except ImportError:
    _backend = None

if _backend is not None:
    _functions = _errors = _backend
    LibraryNotFoundError = _backend.LibraryNotFoundError
    __version__ = _backend.__version__
else:
    from . import _errors, _functions
    from ._native import LIB, LibraryNotFoundError

    __version__ = LIB.rm_solar_version().decode()

__all__ = [
    "AnalyticPosition",
    "Components",
    "ErrorKind",
    "Geocentric",
    "InvalidInputError",
    "LibraryNotFoundError",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "Site",
    "SolarError",
    "SunTimes",
    "Topocentric",
    "TrackerSurface",
    "UnknownError",
]
for _name in __all__:
    if _name != "LibraryNotFoundError":
        globals()[_name] = getattr(_functions, _name, None) or getattr(_errors, _name)
for _name in FUNCTION_NAMES:
    globals()[_name] = getattr(_functions, _name)
__all__ += list(FUNCTION_NAMES)
