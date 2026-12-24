Feature: Go uncertainty variants of seam-bearing functions
  Proved by Go tests in go/uncertain_seams_test.go (this project has no pytest).

  Scenario: Corner gradient and warning parity
    Given kt 0.22 with a large std_dev
    When ErbsDiffuseFractionPropagate runs
    Then the value has the plain bits, near_limit is set and the winning side gradient is scaled
    # TestSeamCornerScalesWinningSide

  Scenario: Partial jump availability
    Given IneichenPerez at zenith 90 with std_dev 0.5
    When IneichenPerezU runs
    Then dni is NaN with an UnavailableError and ghi stays available
    # TestSeamPartialJumpAvailability

  Scenario: No available outputs
    Given a single-output function whose seam is a jump
    When the U form runs
    Then it returns an UnavailableError
    # TestSeamCornerScalesWinningSide

  Scenario: Complete scoped API coverage
    Given the seam-bearing functions of docs/uncertainty-scope.md that have one output
    When the U and Propagate forms are called with plain argument order
    Then each has the plain bits, no warning away from a seam and a gradient equal to a central difference
    # TestSeam2FunctionsMatchPlainAndFiniteDifference, TestSeam3PositionAndTrackerForms

  Scenario: Seam proximity boundaries
    Given a branch-deciding quantity with a standard deviation
    When the seam lies within two standard deviations
    Then the near_limit warning is set and the standard deviation of that quantity decides
    # TestSeam2ClearskyIndexCap, TestSeamCornerScalesWinningSide

  Scenario: Correlated multi-seam corners
    Given correlated inputs near two seams
    When the Propagate form runs
    Then one complete side gradient is used
    # TestSeam2CorrelatedSeamsUseCompleteSide

  Scenario: Seam reference and compatibility parity
    Given plain calls and the error cases of the plain functions
    When the U forms run
    Then values keep the plain bits and the plain errors pass through
    # TestSeam2ClosureAndDeclinedErrors, TestSeamErrorsMatchPlain

  Scenario: Seam gate and owner guardrails
    Given the Go tests of this group
    When go test runs
    Then every test runs in well under one minute and no file, log or database is read
    # go test ./... in go/
