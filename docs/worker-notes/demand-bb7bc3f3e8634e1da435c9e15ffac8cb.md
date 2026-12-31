I will inspect the gate and its called scripts for missing prerequisites.
I will keep existing checks and make missing prerequisites fail early with all names.
I will add focused regression coverage and run relevant checks, not the whole gate.
The full gate remains assigned to the factory by the session instructions.
The new aggregate-missing-tools regression fails on the base as expected: it only reports gcc. I found remaining Ada and language-script skips and will replace them with failures.
Focused prerequisite tests pass for each listed executable and aggregate failures; one assertion counted a diagnostic string as a command. The real Ada probe exposed missing build directories, so I am changing it to resolve AUnit directly.
The AUnit probe now resolves its installed project directly, without build directories. I added checks for standalone language failures, the gnatcheck wrapper folder, conditional SPARK tooling, and optional maturin/build Python modules; full focused Node coverage is running.
The complete Node regression script passed. Lint checks and the scoped-gate self-test passed too; I am adding direct missing-ruff coverage and checking the final tool inventory against called packaging scripts.
Final validation: mw-test passed all 163 Node tests in 10 seconds; cargo passed the scoped-gate test and four lint-script tests. Parts, strict Python lint, lint standard and its self-test passed. All requested changes are written; the full gate is deferred to factory validation as instructed.
