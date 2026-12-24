Feature: the R package accepts S3 uncertain scalars
  Proved by r/tests/testthat/test-uncertain.R, run from tests/test_bdd_solar_r_uncertainty.py (this project has no pytest-bdd).

  Scenario: Plain R compatibility
    Given scoped R functions with plain inputs
    When they run
    Then signatures, errors, return types and results are unchanged and Imports gains no dependency

  Scenario: R scalar propagation
    Given mixed exact and S3 uncertain inputs
    When each scoped R function runs through an offline harness
    Then nominal bits equal the plain result, std_dev matches tests/data/uncertain_reference.tsv and a bad std_dev names std_dev

  Scenario: R correlation across calls
    Given correlated inputs and one uncertain input used in two calls
    When the results are combined or subtracted
    Then the combined derivative sets the std_dev

  Scenario: R diagnostics
    Given limits, jumps and uncertain batch-array elements
    When the R binding runs
    Then near_limit warnings name the input, unavailable fields are NA with reasons, errors keep their class and a batch array gives a type error
