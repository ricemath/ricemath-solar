I will inspect the retained C number-form implementation and reproduce the reported Go C-export coverage failure.
I will update only the binding coverage accounting needed for the new C forms, preserving the existing API and fixtures.
I will run focused tests and relevant lint/generator checks; the factory will run the full gate as required by this session.
The retained Go coverage test strips only _f32, so 14 new ratio/integer exports are mistaken for new plain families. I will account for these deferred forms explicitly only when their plain C export exists, and test orphan names remain visible.
The C checks passed: 76 generated example calls, four number-form edge/coverage tests, and four fixture replay tests. The C/header/index generators are current; the focused Go run is still compiling. mw-test does not handle this Go file (it tried cargo --collect-only), so focused language commands are used.
