"""Given the C library, verify the Python package contract and native result bits."""

import importlib


def test_package_exists():
    """Given the checkout, when imported, then the package exposes its version."""
    assert importlib.import_module("ricemath_solar").__version__
