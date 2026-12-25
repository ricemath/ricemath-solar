"""Import pyrmathsolar and fail when the import turns the GIL on."""

import importlib
import sys

check = getattr(sys, "_is_gil_enabled", None)
before = check() if check else True
importlib.import_module("pyrmathsolar")
after = check() if check else True
assert before or not after, "the import turned the GIL on"
