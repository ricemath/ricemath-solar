I will resolve the retained fixture-registration and out-of-scope-file review findings.
I will inspect the existing implementation and repository rules before changing permitted files.
I will run the focused API tests and the declared gate, preserving the library API and task scope.
The fixture checker already passes. I restored the unrelated Python test and removed the extra Cargo target; the plain benchmark now uses the existing test harness. The first focused test command named a nonexistent target; I will use uncertainty_scope_doc.
