Plan: read AGENTS.md, write tools/gen_swift.py, swift/ package, gate.sh, page. Check swift availability.
read gen_kotlin.py as template
t10: design: gen_swift.py parses C headers directly; swift passes arrays/&vars to C. next: read ReferenceTest, check_pages
t14: started cargo build in bg; writing gen_swift.py
t16: wrote tools/gen_swift.py; next Package.swift, modulemap, Bulk.swift, build
t19: wrote Bulk.swift; building
t24: tests written, running swift test
t29: gate.sh+page written; running ruff, gate
