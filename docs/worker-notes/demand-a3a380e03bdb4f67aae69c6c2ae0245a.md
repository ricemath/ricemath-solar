This attempt continues the retained C API mutation tests and resolves the reported gate failure.
I will inspect the project rules, existing mutation coverage, and Perl replay argument comparison.
I will keep production code unchanged and use the narrowly authorized Perl test-helper correction if needed.
I will run focused tests and the declared gate, and record the results here.
Inspected retained coverage: all four conversion tests already exist; investigating Perl replay code positions. CodeGraph index contains no symbols, so source reads use the named files.
