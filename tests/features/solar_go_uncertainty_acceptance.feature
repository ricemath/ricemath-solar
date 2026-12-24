Feature: Go uncertainty acceptance
  Proved by Go tests in go/ (this project has no pytest).

  Scenario: Complete reference replay
    Given the canonical uncertainty reference table
    When native Go replay runs for every function that has a Go form
    Then values, standard deviations and gradients agree with the reference rows
    # go/uncertain_reference_full_test.go TestUncertainReferenceFullReplay

  Scenario: Standalone reference fixture
    Given go/testdata/uncertain_reference.tsv
    When the Go module tests run
    Then replay reads only the copy and the copy equals tests/data/uncertain_reference.tsv
    # TestUncertainReferenceFixtureCopyIsCanonical

  Scenario: Complete Rust diagnostic parity
    Given the error, warning and unavailable cases of the Rust tests
    When the matching Go calls run
    Then typed errors, warnings and NaN outputs match
    # TestUncertainTypedErrors, TestUncertainRangeWarnings, TestUncertainRustEdgeParity, TestSeamPartialJumpAvailability

  Scenario: Final plain compatibility
    Given the plain Go functions and their tests
    When go test runs
    Then no signature or result changed
    # go test ./... in go/

  Scenario: Optional uncertainty documentation
    Given docs/go.md
    When the section order is checked
    Then plain calls come first and the later section shows both calls and says plain calls do not change
    # TestDocsGoUncertaintyIsOptionalAndLast

  Scenario: Published-page source validation
    Given docs/go.md is not a generated page
    When tools/check_pages.py runs
    Then it passes

  Scenario: Final gate acceptance
    Given the final head
    When tools/gate.sh runs offline
    Then it exits zero and ends with GATE GREEN

  Scenario: Final owner guardrails
    Given the change
    When it is compared with the base
    Then it stays within the allowed paths and limits
