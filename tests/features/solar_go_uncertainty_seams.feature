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
