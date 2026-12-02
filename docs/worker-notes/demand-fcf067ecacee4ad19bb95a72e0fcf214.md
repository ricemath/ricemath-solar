This attempt addresses the generator post-check findings without changing model behavior.
I will reuse existing oracle helpers, reduce duplicate functions, and preserve generated data.
I will run the focused Rust tests, generator checks, and the declared project gate.
Inspection found eight generator functions, including a duplicate derivative closure; existing formulas already supplies mpmath at 70 digits.
Removed the derivative closure using functools.partial and mpmath multivariate differentiation; consolidated test helpers while adding explicit horizontal identities.
Regeneration completed with byte-identical data for both types; focused replay plus explicit horizontal and overcast properties passed. All four named Python analyzers now pass; full gate is running.
Completed: Ruff, Pyright, Vulture and Refurb pass; generator output is byte-identical; focused Rust test passes; tools/gate.sh completed with GATE GREEN, including no_std tests and microcontroller build. Protected source, fixtures and existing tools were not edited.
