Feature: Ada uncertainty overloads
  Proved by AUnit tests in ada/tests/src (this project has no pytest).
  Status: the Measured core and the cell_temperature group exist; the other
  function groups are a continuation task.

  Scenario: Plain Ada calls remain compatible
    Given the existing Ada examples and the plain signatures
    When they compile and run
    Then the plain signatures, diagnostics and result bits do not change
    # ada/tests/src/fixture_tests.adb, ada/tests/src/error_tests.adb

  Scenario: Ada matches the uncertainty reference
    Given tests/data/uncertain_reference.tsv and measured arguments in plain input order
    When each Ada overload of the cell_temperature group runs
    Then value, standard deviation and gradient agree with the reference
    # ada/tests/src/uncertain_tests.adb Test_Reference

  Scenario: Ada propagates correlated and exact inputs
    Given independent, correlated, partially exact and entirely exact inputs
    When Ada propagates uncertainty
    Then variance is the full gradient covariance sum and exact inputs add zero
    # ada/tests/src/uncertain_tests.adb Test_Rules

  Scenario: Ada documents both calling styles
    Given docs/ada.md
    When the section order is read
    Then the plain examples come first and the section "Numbers with an uncertainty" follows
    # docs/ada.md
