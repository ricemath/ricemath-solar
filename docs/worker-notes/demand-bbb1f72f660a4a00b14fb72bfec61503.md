This row implements the four cell temperature models using the existing module specification.
I will first add replay and property tests and confirm they fail before implementation.
I will preserve fixture data and shared code, then run the focused tests and declared gate.
Only the assigned module, its tests, its spec status, and this required work record will change.
The new replay and property tests fail on the base with unresolved imports for all four functions; implementation now follows the stub formulas and input order.
All six focused tests passed, including both replay types and exact counts. The gate found a missing documentation backtick; it is fixed, with additional overflow and validation-order tests added.
Completed: all four models, public examples, spec status, and eight tests are written. The full gate exits 0 with GATE GREEN, including default/no_std tests, doctests, fixture integrity, lint checks, and the microcontroller build. No fixture or shared-code changes were needed.
