# Open follow-ups after independent recheck 5

Base `a3a96592ade14800cf9dde514976ed71d30dc753`, checked 2027-01-01. Grade B.
F1, F2, F3 and F5 are closed by rerun evidence in report.md. F4 is a source limit;
F6 retains binding verification and documentation gaps. No finding test is ignored.
No implementation repair was made by this recheck.

KEY_TAIL: SVERIF-FIX-R5-SOURCE-LIMITS
TITLE: Verify the permitted SPA public index and source paper example
SIZE: m
DEPENDS_ON: none
TEXT:
F4 (B), D1.14 and D2.17, cannot be closed with the supplied offline sources.
The fluids public index is absent (`find_spec('fluids')` returns None), and the source paper example has no supplied copy.
Request permitted documentation/index and the Reda and Andreas paper through the owner input process.
Use a permitted package only for its public index or values, never its source. Do not read pvlib or the NREL C code.
Keep a missing locator missing until the paper itself has been read. A generated value column cannot prove a paper locator or upstream coverage.
Files it may change: docs/sverif/report.md, docs/sverif/followups.md, PROVENANCE.d/sverif-source.md, docs/bibliography/works.d/sverif-source.toml, tests/sverif.rs.
CRITERIA:
1. Given permitted upstream documentation, when its public function index is compared with the declared scope, then D1.14 records the comparison and any omissions; tests/sverif.rs::report_covers_checklist_and_followups checks the verdict/evidence row.
2. Given the permitted paper, when its example is read, then D2.17 records a read locator for site, local time and delta_t and the numerical comparison; tests/sverif.rs::report_covers_checklist_and_followups checks the verdict/evidence row.
3. Given missing input, when the comparison cannot be performed, then the report retains the source limit and grade; tests/sverif.rs::report_covers_checklist_and_followups checks the retained verdict.

KEY_TAIL: SVERIF-FIX-R5-BINDING-COVERAGE
TITLE: Finish uncertainty binding replay coverage
SIZE: m
DEPENDS_ON: none
TEXT:
F6 (B), D5.15, cannot be closed as an all-binding claim by the passing native replay.
Perl could not load FFI::Platypus and ran zero subtests. COBOL passed 89 rows but skipped 24.
Fortran passed 113 rows, but its generated test dispatcher has SPA arms indexing up to 17 into size-8 arrays; these arms are outside that replay.
C, Python, R and MATLAB focused checks passed. Preserve that evidence while filling the missing runtime and export coverage.
Repair generated dispatch through its generator, never by editing the generated file. Environment provisioning belongs to the factory; do not add dependencies or weaken checks here.
Files it may change: perl/t/30-measured.t, cobol/tests/uncertain_reference.cob, fortran/test/uncertain.f90, fortran/tools/gen_fortran.py, docs/sverif/report.md, docs/sverif/followups.md.
CRITERIA:
1. Given a provisioned Perl runtime, when perl/t/30-measured.t runs, then it executes assertions and verifies nominal value and propagated spread against independent reference data.
2. Given each exported COBOL uncertainty function and a supported independent reference row, when cobol/tests/uncertain_reference.cob runs, then no supported row is silently skipped and values/spreads meet the reference bounds.
3. Given the Fortran SPA dispatcher arms, when fortran/test/uncertain.f90 exercises their complete argument shapes with bounds checking, then no out-of-bounds access occurs and independent reference values/spreads agree.
4. Given these focused suites, when they run, then each new test stays under one minute, with no whole-board read or Petri change.

KEY_TAIL: SVERIF-FIX-R5-DOCUMENTATION-CONTRACTS
TITLE: Align wrapper specification coverage and public function counts
SIZE: m
DEPENDS_ON: none
TEXT:
F6 (B), D6.10 and D6.11, remain no. `spec/clearsky.yaml` does not list public `haurwitz_ghi_u`.
README.md says both 33 and 35 functions require module paths and says 60 public functions, while the scalar spec checker reports 73 before uncertainty/generated forms.
The existing validation report coverage test passes for its narrower declared catalog. That does not establish the broader checklist statement.
Resolve the contract and counts with the owner rules and actual public API; do not silently redefine the checklist to hide an omitted wrapper.
Files it may change: README.md, spec/clearsky.yaml, docs/sverif/report.md, docs/sverif/followups.md, tests/sverif.rs, tests/validation_report_coverage.rs.
CRITERIA:
1. Given public uncertain wrappers, when their documented specification coverage is checked, then the required range/error/spec entry exists or the owner-approved scope limitation is explicit; tests/sverif.rs supplies the coverage assertion.
2. Given README.md and the public API inventory, when the counts and module-path claims are checked, then they agree and the report states its precise coverage; tests/validation_report_coverage.rs and tests/sverif.rs verify those claims.
3. Given the documentation change, when focused tests run, then every new test finishes under one minute, with no whole-board read or Petri change.

## Disposition of every formerly skipped F6 statement

These are verification results, not a claim that every remaining finding was repaired.

| Statement | Recheck disposition |
|---|---|
| D1.28 | repaired verification gap: sverif_propagate conversion tests pass and retain all payload fields/reasons. |
| D2.24 | repaired verification gap: independent De Soto field replay and sampled maximum-power bounds pass. |
| D2.25 | repaired verification gap: scalar/batch and forced-scalar SIMD tests pass. |
| D2.26 | repaired verification gap: bulk row values and second-pass statistics agree. |
| D2.27 | repaired verification gap: direct component sums and polar-night checks pass. |
| D2.28 | repaired verification gap: independent mpmath gradients/spreads pass for two fresh families plus existing uncertainty replay. |
| D2.29 | repaired verification gap: no-correlation equality and independent correlated cross terms pass. |
| D3.17 | repaired verification gap: Perez bin-boundary replay and zero/invalid/property tests pass. |
| D3.19 | repaired verification gap: empty, length mismatch, bad rows and unknown lookup tests pass. |
| D3.21 | repaired verification gap: existing uncertainty suites reject bad spreads and accept exact inputs; this remains sampled family coverage. |
| D3.22 | repaired verification gap: seam and corner warning/unavailable tests pass. |
| D4.24 | repaired verification gap: independent isotropic expression and component sum tests pass. |
| D4.25 | repaired verification gap: zero-spread and spread-scaling checks pass. |
| D4.27 | repaired verification gap: active-kernel and forced scalar parity pass on this host. |
| D5.14 | repaired verification gap: native C, wasm Node, Go and Python new-family checks pass; see report commands. |
| D5.15 | cannot be closed: missing Perl module, 24 COBOL skips and unexercised Fortran SPA dispatch bounds prevent all-binding closure. |
| D6.10 | cannot be closed: a public uncertain wrapper is absent from its spec functions list; passing scalar spec checks do not supply that entry. |
| D6.11 | cannot be closed: narrower validation coverage passes, but README public/module-path counts disagree with one another and the broader scalar inventory. |

The complete factory gate must still exit 0 with final line GATE GREEN. It was not run in this session.
