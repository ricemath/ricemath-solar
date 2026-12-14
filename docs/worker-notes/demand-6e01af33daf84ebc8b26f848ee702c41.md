# Worker notes SOLAR-PAGES-2-RUST
- Plan: rebuild README.md in the required section order. Function sections come from docs/pages/functions.md (plain words copied exactly) plus real signatures from src/.
- Examples: each one is a `println!("{:?}", expr)` block; the output block comes from a real run (dump by test), never typed. tests/doc_examples.rs holds the same expressions and compares them with README.
- Float trait methods: listed with `Not in this language:` (allowed by tools/check_pages.py for non-catalog pages) and described under Number types.
- Citation table moves to PROVENANCE.md; README Sources section links to it.
- 2026-12-14T00:47:31Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: docs/worker-notes/demand-6e01af33daf84ebc8b26f848ee702c41.md, tests/zz_dump.rs.
