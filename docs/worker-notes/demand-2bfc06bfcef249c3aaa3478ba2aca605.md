Implement the assigned C header generator, C99 smoke program, and additive gate steps.
Read the repository rules and C ABI before writing the generator; use no external sources.
Validate generated header freshness, C layouts and all exports, then run the project gate.
The launcher owns commits; record check counts, mutation trials, and timings here.
Started with smoke.c; compilation fails as expected because the generated header does not exist yet.
Generator and smoke implementation written; running focused generation, lint, release build and all-export C smoke checks.
Focused release smoke passes: 161 checks. Header generator lint passes; full gate and ABI drift trials next.
Full gate exposed clang-tidy complexity from the check macro; moved check reporting into a static helper and made call checks expressions.
Adjusted smoke macros for clang-tidy widening checks; byte comparison explicitly uses unsigned-char views, preserving the required memcmp check.
