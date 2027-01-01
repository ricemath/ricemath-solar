"""Solar calculations through the compiled pyo3 module, else the stateless ricemath C library."""

# The public names are those of the ctypes layer; the pyo3 module gives each of them.
import importlib
from collections.abc import Sequence

from . import _bulk
from ._names import FUNCTION_NAMES
from ._whole_task import ClearSky, Panel, PanelEnergyDay, panel_energy_day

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
    "DesotoParameters",
    "ErrorKind",
    "Geocentric",
    "InvalidInputError",
    "LibraryNotFoundError",
    "MaxPowerPoint",
    "NearLimitWarning",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "PerezComponents",
    "Site",
    "SolarError",
    "SunTimes",
    "Topocentric",
    "TrackerSurface",
    "UncertainAnalyticPosition",
    "UncertainComponents",
    "UncertainGeocentric",
    "UncertainSunTimes",
    "UncertainTopocentric",
    "UncertainTrackerSurface",
    "UnknownError",
]
for _name in __all__:
    if _name != "LibraryNotFoundError" and not _name.startswith(("Uncertain", "NearLimit")):
        globals()[_name] = getattr(_functions, _name, None) or getattr(_errors, _name)
for _name in FUNCTION_NAMES:
    globals()[_name] = getattr(_functions, _name)
__all__ += list(FUNCTION_NAMES)

# Whole-task call: one record for a whole task (always the ctypes layer over the C export).
__all__ += ["ClearSky", "Panel", "PanelEnergyDay", "panel_energy_day"]

# Bulk calls: the compiled form when the pyo3 module is present, else the ctypes form.
_plain_batch = getattr(_backend, "call_batch", _bulk.call_batch)
Statistics = _bulk.Statistics
Summary = _bulk.Summary


def call_batch(
    function: str | int,
    inputs: Sequence[object],
    outputs: Sequence[object],
    row_status: object,
    **statistics: object,
) -> object:
    """Run a function of the table on many rows with one call into the library.

    With no keyword the call returns None. The keywords ``summary``, ``limits``, ``histogram``,
    ``groups``, ``first_row`` and ``statistics`` ask for statistics in the same pass (the library
    calculates them); the call then returns a ``Statistics`` object. ``outputs`` may be empty.
    """
    if not statistics:
        return _plain_batch(function, inputs, outputs, row_status)
    return _bulk.call_batch_stats(function, inputs, outputs, row_status, **statistics)


bulk_function_id = getattr(_backend, "bulk_function_id", _bulk.bulk_function_id)
call_array = _bulk.make_call_array(_plain_batch)
__all__ += ["Statistics", "Summary", "bulk_function_id", "call_array", "call_batch"]
DesotoParameters = _functions.DesotoParameters
MaxPowerPoint = _functions.MaxPowerPoint
PerezComponents = _functions.PerezComponents

# Uncertain scalars: each f64 function takes caller-owned uncertain numbers; plain calls pass on.
# The module reads the backend chosen above and loads the C library only on an uncertain call.
_uncertain = importlib.import_module("._uncertain", __package__)
NearLimitWarning = _uncertain.NearLimitWarning
_wrap = _uncertain.wrap
_RECORDS = _uncertain.UNCERTAIN_RECORDS
for _name in FUNCTION_NAMES:
    if not _name.endswith("_f32"):
        globals()[_name] = _wrap(_name, getattr(_functions, _name))
UncertainAnalyticPosition = _RECORDS["UncertainAnalyticPosition"]
UncertainComponents = _RECORDS["UncertainComponents"]
UncertainGeocentric = _RECORDS["UncertainGeocentric"]
UncertainSunTimes = _RECORDS["UncertainSunTimes"]
UncertainTopocentric = _RECORDS["UncertainTopocentric"]
UncertainTrackerSurface = _RECORDS["UncertainTrackerSurface"]

# Ratio and integer forms (generated): exact results as fractions.Fraction.
from . import _forms  # noqa: E402

for _name in _forms.__all__:
    globals()[_name] = getattr(_forms, _name)
__all__ += _forms.__all__
