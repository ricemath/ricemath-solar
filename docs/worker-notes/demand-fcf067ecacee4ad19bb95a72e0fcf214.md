This attempt addresses the generator post-check findings without changing model behavior.
I will reuse existing oracle helpers, reduce duplicate functions, and preserve generated data.
I will run the focused Rust tests, generator checks, and the declared project gate.
Inspection found eight generator functions, including a duplicate derivative closure; existing formulas already supplies mpmath at 70 digits.
Removed the derivative closure using functools.partial and mpmath multivariate differentiation; consolidated test helpers while adding explicit horizontal identities.
