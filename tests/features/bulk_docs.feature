Feature: the guide, the benchmarks and the facts of the bulk call

  Scenario: The gate runs every guide example
    Given docs/guide/bulk-data.md
    When the gate runs its examples
    Then the examples for one column, one constant input, failed rows, chunks of a large file and threads are all present and all pass

  Scenario: A failed guide example stops the gate
    Given a copy of the guide with one example that gives a wrong result
    When the example check runs
    Then it fails and names that example

  Scenario: The benchmark table is complete
    Given docs/benchmarks.md
    When the document check reads the bulk table
    Then it finds a measured number for the Python loop, the bulk call and the Rust loop at 1000 rows and at 100000 rows, and the command that measures them

  Scenario: The benchmark command runs
    Given the benchmark command from docs/benchmarks.md with a small number of rows
    When it runs
    Then it exits 0 and prints the ns for each row of the Python loop, the bulk call and the Rust loop

  Scenario: The bulk facts agree with the code
    Given docs/bulk-facts.json
    When the gate check compares it with the code
    Then the number of functions and the languages agree, and the file has the measured ns, the function name and the number of rows, and no machine name

  Scenario: The check finds a wrong count
    Given a copy of docs/bulk-facts.json with a wrong number of functions or a missing language
    When the gate check runs on it
    Then the check fails and names the value that is wrong

  Scenario: The user pages link to the guide
    Given docs/pages/functions.md, README.md and the user pages of Rust, C and Python
    When the document check reads them
    Then each one names the bulk call and has a link to docs/guide/bulk-data.md that opens a present file
