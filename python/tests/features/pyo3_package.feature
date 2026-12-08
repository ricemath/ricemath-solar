Feature: pyo3 package
  The compiled module pyrmathsolar._native_pyo3 and its exception classes.
  Each scenario is proved by the test of the same name in python/tests/test_bdd_pyo3_package.py.

  Scenario: native module imports
    Given python/pyo3 is built into the test environment
    When import pyrmathsolar._native_pyo3 runs
    Then the import succeeds and the module is a compiled extension

  Scenario: workspace excludes python/pyo3
    Given the root Cargo.toml at the head
    When it is compared with the base
    Then the only change is exclude = ["python/pyo3"] in [workspace]
    And cargo metadata at the root lists no member under python/pyo3

  Scenario: crate manifest is correct
    Given python/pyo3/Cargo.toml
    When it is read
    Then it has crate-type cdylib, an exact pyo3 version with the features abi3-py311 and extension-module
    And a path dependency on the crate, its own Cargo.lock, and no numpy dependency

  Scenario: error classes match the ctypes layer
    Given python/pyrmathsolar/_errors.py
    When each of its exception classes is compared with the class of the same name in pyrmathsolar._native_pyo3
    Then the name, the base classes, the fields and the status number are equal

  Scenario: status maps to the same class
    Given each C status that the ctypes layer maps to an exception
    When the pyo3 module raises the Rust error for that status
    Then the raised class is the class that the ctypes layer raises for that status

  Scenario: no unsafe code
    Given the source of python/pyo3/src
    When it is searched for the unsafe keyword
    Then no match is found
