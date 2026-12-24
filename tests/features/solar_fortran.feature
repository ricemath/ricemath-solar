Feature: Fortran uncertainty generics
  Proved by the Fortran program fortran/test/uncertain.f90 (run by fpm test in tools/gate.sh)
  and by the Rust test tests/fortran_uncertainty.rs (this project has no pytest).

  Scenario: Plain Fortran calls remain compatible
    Given the existing Fortran programs and the plain procedures
    When they compile and run with the generic interfaces
    Then the plain procedures are specifics of the generics and their results do not change
    # fortran/test/replay.f90, fortran/test/errors.f90, fortran/test/uncertain.f90 (nominal bits)

  Scenario: Fortran matches the uncertainty reference
    Given tests/data/uncertain_reference.tsv
    When every in-scope generic gets measured inputs in plain order
    Then value, standard deviation and gradient agree with the reference
    # fortran/test/uncertain.f90 check_reference

  Scenario: Fortran propagates correlated and exact inputs
    Given omitted and supplied correlation matrices and zero standard deviations
    When the measured procedures run
    Then the variance is the full covariance sum and exact inputs add zero
    # fortran/test/uncertain.f90 check_correlation_and_exact

  Scenario: Fortran distinguishes errors from warnings
    Given bad standard deviations, an out-of-range nominal value and a near-limit value
    When Fortran evaluates them
    Then the first two are errors and the last is a success with a note
    # fortran/test/uncertain.f90 check_errors, check_seams

  Scenario: Fortran reports jumps per output
    Given a seam with a jump near the nominal value
    When Fortran propagates uncertainty
    Then the affected outputs are unavailable and the others are normal
    # fortran/test/uncertain.f90 check_seams

  Scenario: Fortran documents both calling styles
    Given fortran/README.md
    When the section order is read
    Then the plain examples come first and the section "Numbers with an uncertainty" follows
    # tests/fortran_uncertainty.rs

  Scenario: Fortran passes repository checks
    Given the Fortran changes
    When tools/gate.sh runs offline
    Then it ends with GATE GREEN
    # tools/gate.sh
