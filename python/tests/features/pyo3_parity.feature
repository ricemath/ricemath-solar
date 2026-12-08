Feature: the pyo3 module has the public functions of the ctypes layer

  Scenario: public names and signatures match
    Given the ctypes layer and the pyo3 module
    When their public names are compared
    Then each name exists in both with the same signature and the same error classes

  Scenario: f64 and f32 forms match
    Given each function that has f64 and f32 forms in the ctypes layer
    When the pyo3 module is inspected
    Then it has the same f64 and f32 forms with the same names

  Scenario: buffer protocol inputs
    Given slice inputs as bytes-like objects, array.array and memoryview
    When a function is called through the pyo3 module
    Then the result is equal to the ctypes layer result

  Scenario: bad buffer inputs raise the same errors
    Given an empty, non-contiguous, wrong-dtype or wrong-length buffer
    When a function is called through each layer
    Then both layers raise the same exception class with the same fields

  Scenario: GIL is released around pure math
    Given a long pure-math call through the pyo3 module
    When a second Python thread runs during the call
    Then the second thread makes progress before the call returns

  Scenario: import switch
    Given the pyo3 module is importable or blocked
    When import pyrmathsolar runs
    Then the public functions come from the pyo3 module or from the ctypes layer

  Scenario: stubs match
    Given the .pyi stubs
    When they are compared with the pyo3 module signatures
    Then each public name has a stub with the same signature
