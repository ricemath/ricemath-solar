Feature: the Python bindings accept caller-owned uncertain scalars

  Scenario: Plain Python compatibility
    Given scoped Python functions and plain numeric arguments
    When they run
    Then results are bit-equal to the plain function, signatures are kept and pyrmathuncertain is not imported

  Scenario: Scalar uncertainty
    Given mixed numeric and duck-typed uncertain scalar arguments
    When each scoped function runs
    Then nominal bits equal the plain result and std_dev matches tests/data/uncertain_reference.tsv

  Scenario: Correlation across calls
    Given linked inputs and one uncertain input reused across two calls
    When results are combined or subtracted
    Then the std_dev follows the combined derivative and covariance reaches _propagate

  Scenario: Propagation diagnostics
    Given range limits, corners, seams and jumps from _propagate
    When Python binds the result
    Then NearLimitWarning names inputs, unavailable fields are None with printed reasons, and errors keep their class

  Scenario: Batch and typing contracts
    Given uncertain values in batch arrays and generated type stubs
    When batch calls execute and stub checks run
    Then batch calls raise TypeError and stubs show the plain signature before the uncertain overload

  Scenario: Fixed guardrails
    Given the child changes
    When validation runs
    Then new tests finish under one minute and no whole-board read or Petri change exists

  Scenario: Python gate
    Given the completed child head
    When the stub generator runs in check mode
    Then generated outputs are current
