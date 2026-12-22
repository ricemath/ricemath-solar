The Java binding is present; this attempt addresses the reported 3,000-line change budget.
I will reduce repetition while preserving the API, documentation, and validation coverage.
I will run the Java checks and the declared project gate before handing back the change.
Consolidated 82 repeated scalar call bodies into one internal helper; public signatures and Javadoc remain intact. Java compilation and focused checks are running.
Focused checks passed: javac and javadoc warnings are errors; 105 C exports covered; 11,107 rows agree bit for bit; errors, four threads, loader routes and user-page example passed. Net source reduction is 479 lines.
The Java tree now totals 2,939 physical lines (2,502 nonblank). The full gate has passed page checks, prerequisite tests, fixture integrity, specs, formatting, Clippy and lint standard v1; it is still running.
