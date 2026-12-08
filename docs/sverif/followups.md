KEY_TAIL: SVERIF-FIX-R4-1-SPA-UPSTREAM-INDEX-AND-PAPER-EXAMPLE
TITLE: Record the fluids SPA index and the paper example source
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F4 (B): D1.14, D2.17. No ignored tests to turn on. D1.14 needs the list of the public functions of `fluids.optional.spa` (read from the installed package index or its documentation, never its source) compared with the crate and the PLAN.md later list. D2.17 needs the paper text of the SPA example of Reda and Andreas (2004): site, local time, time zone and `delta_t`. With the owner-supplied paper or a permitted fluids install in the oracle environment, record the direct evidence in the report rows and PROVENANCE.md; write only locators that were read. Without it, the rows stay SKIPPED with the unavailable-source reason and the row asks the owner.
Files it may change: docs/sverif/report.md, docs/sverif/followups.md, PROVENANCE.md, tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given a permitted fluids install, when the public names of `fluids.optional.spa` are listed from its index, then each is in the crate or in the PLAN.md later list, and the D1.14 report row is yes or no with the command and its output.
2. Given the owner-supplied paper, when the D2.17 example is read, then the report row is yes or no with a read locator for the site, time and `delta_t`.
3. Given no owner-supplied source, when the row runs, then it stops with an owner question and writes no locator it did not read.
4. Given the change, when tools/gate.sh runs, then it ends GATE GREEN, each new test runs in under 5 seconds, with no whole-board read and no Petri change.
