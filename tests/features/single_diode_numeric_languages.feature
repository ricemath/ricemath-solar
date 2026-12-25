Feature: Single-diode model in MATLAB, Octave, R, Fortran, COBOL and the Excel XLL
  Proved by matlab/tests/test_single_diode.m, r/tests/testthat/test-single-diode.R,
  fortran/test/single_diode.f90, cobol/tests/single_diode.cob, excel-xll/tests/diode.h,
  tests/docs_functions.rs, tests/doc_examples.rs, tools/check_pages.py and tools/gate.sh
  (this project has no pytest).

  Scenario: Each language has every function
    Given the six functions of docs/expansion/single-diode-pv-model.md
    When the MATLAB and Octave, R, Fortran, COBOL and Excel XLL bindings are built
    Then each binding has every function

  Scenario: MATLAB, Octave and R replay the reference files
    Given tests/data/single_diode.tsv read in place
    When the MATLAB and Octave tests and the R tests run
    Then each function agrees with the reference within the tolerance of tests/single_diode.rs

  Scenario: Fortran, COBOL and the XLL replay the reference files
    Given tests/data/single_diode.tsv read in place
    When the Fortran, COBOL and Excel XLL tests run
    Then each function agrees with the reference within the tolerance of tests/single_diode.rs

  Scenario: Invalid input gives a language error
    Given one invalid input in each of these languages
    When a new function is called
    Then the caller gets the documented error of that language and no exception crosses the C call

  Scenario: Language pages are complete
    Given docs/pages/functions.md and the pages of these languages
    When tools/check_pages.py, tests/docs_functions.rs and tests/doc_examples.rs run
    Then each function has its purpose, inputs, units, result, errors and an example

  Scenario: The note matches all bindings
    Given C and all languages of the three parts
    When docs/expansion/single-diode-pv-model.md is compared with the bindings
    Then the note names each language that has the functions

  Scenario: The gate is green
    Given the finished branch
    When tools/gate.sh runs
    Then it exits 0 and its last line is GATE GREEN
