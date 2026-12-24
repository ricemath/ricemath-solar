Feature: user documentation and integrated coverage of uncertain numbers
  Proved by tests/test_bdd_solar_uncertainty_docs.py (this project has no pytest-bdd).

  Scenario: User documentation
    Given the Python and R user pages
    When the examples and page checks run
    Then plain examples come first, a later section shows both calls, each page says that plain calls do not change and tools/check_pages.py passes

  Scenario: Complete scoped coverage
    Given docs/uncertainty-scope.md and the language directories that exist
    When coverage is checked
    Then every R function with a _propagate export has an uncertain path and no absent language directory is added

  Scenario: Fixed guardrails
    Given the combined changes
    When validation runs
    Then the new tests are fast and the change stays within its size limits

  Scenario: Final acceptance
    Given the final head
    When tools/gate.sh runs offline
    Then it exits 0 and the last line is GATE GREEN
