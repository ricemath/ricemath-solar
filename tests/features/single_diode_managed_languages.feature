Feature: Single-diode model in C#, Java, Python and Perl
  Proved by csharp/tests/Program.cs, java/src/test/java/com/ricemath/solar/SingleDiodeTest.java,
  python/tests/test_single_diode.py, perl/t/40-single-diode.t, tests/docs_functions.rs,
  tests/doc_examples.rs and tools/gate.sh (this project has no pytest).

  Scenario: Each language has every function
    Given the six functions of docs/expansion/single-diode-pv-model.md
    When the C#, Java, Python (ctypes and pyo3) and Perl packages are built
    Then each package has every function

  Scenario: C# and Java replay the reference files
    Given tests/data/single_diode.tsv and tests/data/single_diode_f32.tsv read in place
    When the C# and Java tests run
    Then each function agrees with the reference within the tolerance of tests/single_diode.rs

  Scenario: Python and Perl replay the reference files
    Given tests/data/single_diode.tsv and tests/data/single_diode_f32.tsv read in place
    When the Python tests for ctypes and pyo3 and the Perl tests run
    Then each function agrees with the reference within the tolerance of tests/single_diode.rs

  Scenario: Invalid input gives a language error
    Given one invalid input in each of the four languages
    When a new function is called
    Then the caller gets the documented error of that language and no exception crosses the C call

  Scenario: Language pages are complete
    Given docs/pages/functions.md and the pages of the four languages
    When tests/docs_functions.rs and tests/doc_examples.rs run
    Then each function has its purpose, inputs, units, result, errors and a checked example

  Scenario: The gate is green
    Given the finished branch
    When tools/gate.sh runs
    Then it exits 0 and its last line is GATE GREEN
