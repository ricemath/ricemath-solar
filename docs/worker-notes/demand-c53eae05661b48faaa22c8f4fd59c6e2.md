I will fix the author post-check findings while preserving subprocess behavior and generated output.
I will reuse the existing command helper rather than retaining duplicate implementations.
I will run focused type, lint, and behavior checks; the full gate is excluded by the session budget.
Moved the four duplicate command helpers into tools/command.py; corrected optional-value narrowing and removed unsupported keywords. Initial lint found import spacing and string grouping, now corrected; focused lint/type and subprocess behavior checks are next.
Pyright reports zero errors. Refurb passes; formatting exposed one 101-character string, now split without changing bytes. Subprocess edge cases and in-memory Fortran output comparison are being checked before the remaining focused gate steps.
The initial timeout probe expected output retention that the existing cancellation behavior does not promise; the corrected probe checks the exception contract. The task-base generator has a Python syntax error, so generated output is compared in memory with the checked-in Fortran files instead; no generated file is written.
