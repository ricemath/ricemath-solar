Feature: the pyrmathsolar wheel holds and uses the compiled pyo3 module

  Scenario: wheel uses the pyo3 module
    Given the wheel built from the head and installed in a fresh virtual environment
    When import pyrmathsolar runs
    Then pyrmathsolar._native_pyo3 is the compiled module in use

  Scenario: replay through pyo3 has equal bits
    Given the installed wheel
    When the fixture replay runs through the pyo3 module
    Then every line passes with equal bits (f64 and f32)

  Scenario: wheel holds both layers
    Given the installed wheel
    When its file list is read
    Then it holds the pyo3 module and the ctypes layer

  Scenario: installed layers have the same public names
    Given the ctypes layer and the pyo3 module of the installed wheel
    When their public names are compared
    Then each name exists in both with the same signature and the same error classes

  Scenario: pyproject uses maturin
    Given python/pyproject.toml
    When it is read
    Then the build backend is maturin with bindings pyo3, module-name pyrmathsolar._native_pyo3 and abi3

  Scenario: workflow builds and publishes only on a py-v tag
    Given .github/workflows/wheels.yml
    When it is read
    Then it builds with the maturin module for the same platforms as before, publishes only from the py-v tag job with trusted publishing, and has no secret reference

  Scenario: docs describe the compiled module
    Given docs/python.md
    When it is read
    Then it states that the wheel uses the compiled module and has a ctypes vs pyo3 call-overhead note
