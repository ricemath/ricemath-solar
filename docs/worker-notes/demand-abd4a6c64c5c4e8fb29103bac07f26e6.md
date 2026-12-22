The Java binding is present; this attempt addresses the reported 3,000-line change budget.
I will reduce repetition while preserving the API, documentation, and validation coverage.
I will run the Java checks and the declared project gate before handing back the change.
Consolidated 82 repeated scalar call bodies into one internal helper; public signatures and Javadoc remain intact. Java compilation and focused checks are running.
Focused checks passed: javac and javadoc warnings are errors; 105 C exports covered; 11,107 rows agree bit for bit; errors, four threads, loader routes and user-page example passed. Net source reduction is 479 lines.
The Java tree now totals 2,939 physical lines (2,502 nonblank). The full gate has passed page checks, prerequisite tests, fixture integrity, specs, formatting, Clippy and lint standard v1; it is still running.
- 2026-12-22T17:57:54Z launcher: no commit for 60 s; 246 s elapsed. Files changed so far: AGENTS.md, README.md, docs/ada.md, docs/c-api.md, docs/excel.md, docs/matlab.md, docs/pages/functions.md, docs/pages/under-construction.md, docs/perl.md, docs/worker-notes/demand-abd4a6c64c5c4e8fb29103bac07f26e6.md, fortran/README.md, go/README.md.
Full gate passed Java, then Go staticcheck failed because its default cache is read-only. Retrying with XDG_CACHE_HOME and the Go lint cache under target/; no source or gate changes are needed.
The full gate retry is running with writable caches; no source changes since the passing Java tests.
The full gate retry is running with writable caches; no source changes since the passing Java tests.
The full gate retry is running with writable caches; no source changes since the passing Java tests.
The full gate retry is running with writable caches; no source changes since the passing Java tests.
The full gate retry is running with writable caches; no source changes since the passing Java tests.
The full gate retry is running with writable caches; no source changes since the passing Java tests.
The full gate retry is running with writable caches; no source changes since the passing Java tests.
The full gate retry is running with writable caches; no source changes since the passing Java tests.
The full gate retry is running with writable caches; no source changes since the passing Java tests.
The full gate retry is running with writable caches; no source changes since the passing Java tests.
Finished: the full gate retry exited 0 and ended GATE GREEN. All five acceptance criteria passed; 82 scalar wrappers share one helper, reducing Java source by 479 lines with unchanged public signatures and documentation.
