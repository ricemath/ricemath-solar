Implement the assigned C header generator, C99 smoke program, and additive gate steps.
Read the repository rules and C ABI before writing the generator; use no external sources.
Validate generated header freshness, C layouts and all exports, then run the project gate.
The launcher owns commits; record check counts, mutation trials, and timings here.
Started with smoke.c; compilation fails as expected because the generated header does not exist yet.
Generator and smoke implementation written; running focused generation, lint, release build and all-export C smoke checks.
Focused release smoke passes: 161 checks. Header generator lint passes; full gate and ABI drift trials next.
Full gate exposed clang-tidy complexity from the check macro; moved check reporting into a static helper and made call checks expressions.
Adjusted smoke macros for clang-tidy widening checks; byte comparison explicitly uses unsigned-char views, preserving the required memcmp check.
Mutation trials pass: hand-edited header rejected (exit 1, stale path); generator pressure=float makes smoke fail (exit 1, position tolerance). Both restored. All 48 linked exports have one declaration; missing detail and unsupported types reject with line context.
C lint fixes pass clang-tidy without suppressions. Re-running the complete gate with restored files; added gate steps remain append-only.
Repeated pressure mutation isolated strictly to rm_solar_site.pressure (all function arguments unchanged): smoke fails the zenith tolerance, exit 1; generator and header restored.
The complete gate passed C lint (gcc, C11/C++11 header parsing, ASan/UBSan, clang-tidy and cppcheck) and Python lint; Rust workspace tests are running.
Commit-message evidence: 161 C checks; four appended gate steps add 15.97 seconds with a warm release build, excluding the newly activated existing C-lint checks. Core ABI needed no changes.
Line-budget explanation for commit message: 403 lines across the four task files (187 generator, 99 header, 96 smoke, 21 gate additions); the extra 3 lines support fail-closed ABI parsing and optional detail documentation. Required worker notes are additional.
Full project gate passed in 140.14 seconds and ended GATE GREEN; thumbv7em-none-eabihf is installed and the no_std C static library built successfully with -D warnings. Smoke runtime 0.003 seconds.
Final scope check: only the four assigned task files plus the explicitly required worker notes differ from the initial head. Existing gate text has no deletions or replacements; exactly 20 lines added. Earlier whole-string comparison failed only because of an extra expected trailing newline in the verification script.
Corrected line-budget evidence: 402 implementation lines, exceeding 400 by 2 for strict ABI parser validation and detail documentation; required worker notes are additional. Added C steps took 15.97 seconds with a warm host build and first thumb release build (12.46 seconds); no original gate step changed.
COMPLETE: generated header fresh, all 48 exports declared once, 161 smoke checks pass, both mutation trials restored, full gate green; launcher handles committing.
