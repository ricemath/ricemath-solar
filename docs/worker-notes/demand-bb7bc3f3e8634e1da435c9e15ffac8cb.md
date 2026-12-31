I will inspect the gate and its called scripts for missing prerequisites.
I will keep existing checks and make missing prerequisites fail early with all names.
I will add focused regression coverage and run relevant checks, not the whole gate.
The full gate remains assigned to the factory by the session instructions.
The new aggregate-missing-tools regression fails on the base as expected: it only reports gcc. I found remaining Ada and language-script skips and will replace them with failures.
Focused prerequisite tests pass for each listed executable and aggregate failures; one assertion counted a diagnostic string as a command. The real Ada probe exposed missing build directories, so I am changing it to resolve AUnit directly.
The AUnit probe now resolves its installed project directly, without build directories. I added checks for standalone language failures, the gnatcheck wrapper folder, conditional SPARK tooling, and optional maturin/build Python modules; full focused Node coverage is running.
The complete Node regression script passed. Lint checks and the scoped-gate self-test passed too; I am adding direct missing-ruff coverage and checking the final tool inventory against called packaging scripts.
