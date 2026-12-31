I will inspect the repository rules and the retained implementation for the seven language gaps.
I will preserve the task scope and fix missing behavior, replay tests, or coverage documentation.
I will run focused language and coverage checks; the full gate is reserved for the factory.
The retained changes cover Fortran and R and document Go; Perl still has four gaps. The retained panel tests contain rounded expected numbers rather than replay data, so I will strengthen their transport checks while adding Perl bindings.
The new Perl binding-presence test fails for all four missing functions as expected. mw-test does not recognize Perl tests and invokes cargo with an invalid --collect-only flag; I will use the repository's direct prove/fpm/R test commands for focused checks.
Perl now installs panel_energy_day through the existing special-record binding machinery and provides native bulk function lookup, summary calls, and merges. Next I will exercise native calls, invalid inputs, and replay grids before polishing docs.
Native smoke testing caught a pointer-context error in the Perl buffer transport; scalar_to_buffer returns the length in scalar context. The wrapper now explicitly selects the pointer. I also added range/integer checks before R's new integer casts to reject NaN, infinity and fractions safely.
