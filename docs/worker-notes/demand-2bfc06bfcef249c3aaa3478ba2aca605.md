This attempt addresses the author post-check finding: 402 lines exceed the 400-line budget.
I will inspect the existing header generator, C smoke test, and gate changes, then make a minimal reduction.
I will preserve generated-header consistency and run the declared project gate.
The first reduction hit E501 and TRY301; preserved the parsing helper and reduced comment wording and C whitespace instead.
Finished: reduced the 402-line work to 394 lines (399 including these notes); stale-header rejection passed, all 161 C checks passed, and the final gate exited 0.
