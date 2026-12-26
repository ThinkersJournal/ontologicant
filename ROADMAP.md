# ontologicant ROADMAP

Order is priority. A row is done when its PR merges. Updated 2026-12-26 (row 6 done, rows 7 and 8 added).

| # | Row | State / named blocker |
|---|-----|-----------------------|
| 1 | SPEC-STEP1 literature reading | done for the sources we can open, read and worded in SPEC-STEP1 section 1 with page references: W3C titles, the SEP mereology entry, the Shvaiko-Euzenat matching survey (the book itself is not read), the OntoClean CACM article, the Fellegi-Sunter scan and chapter 2 of the DL Handbook draft (the printed Handbook is not read). Casati-Varzi chapter 3 (parthood) consulted and worded in SPEC-STEP1 section 1, the rest of that book not read. Unread and worded as unread: Simons (no public copy) |
| 2 | Pre-publish metadata, README, UPGRADING, then a fresh-eyes trial | done (#10, #12, #13, #14): metadata, UPGRADING, README programs compiled by `readme-check`, cold readers (trials 1-8, `docs/FRESH-EYES-TRIAL.md`). Publishing is the PM's, after CireSnave's word; none of the eight names exists on crates.io (read 2026-12-20) |
| 3 | Mutation record | done (#12, #14): per-crate runs for all eight crates in `docs/MUTATION-RECORD.md`, each tested = listed; the only misses are three reasoned equivalents (named there). Alignment re-run after the new relations is in #15 |
| 4 | coderipper portfolio repin plus MSRV CI job | done (#7, #8) |
| 5 | Narrower / Broader / Disjoint relations | done (#15, version 0.1.0): design in STEP2-ALIGNMENT-NOTE section 6, tests first, known-bad checks, 124 of 124 alignment mutants run, cold readers 9-14. Breaking on the 0.0.x line: `Entry` gained a field, `AlignError` a variant |
| 6 | Claims audit, examples, docs.rs check, flow test | done (#16, #17): every README behaviour sentence tested or named untested, eight examples (seven with `.expected` files, checked by `scripts/check-examples.sh`), `scripts/check-docs.sh`, an end-to-end flow test, cold readers 15-21 |
| 7 | Census of the README claims, mutation and hand breaks for all eight crates | tests, scripts and raw results built on `census-breaks-tests` (PR in the 2026-12-27 window); records, README fixes and the lock update on a second branch (PR after the first merges). Eight reader rounds 22-29, stopped by rule (`docs/FRESH-EYES-TRIAL.md`). Blocker: the PR windows |
| 8 | README kind-names claim test and the make-and-load output check | test `crates/ontologicant-pack/tests/readme_kinds.rs` (red by name on a README break and on a constant break); the program's printed `entities: 2` read by running it in a scratch crate. Goes in with row 7's second PR |

## Blocked, with names
- Graph name scheme on sageant X4/X5: deferred, sageant lane.
- Decided 2026-12-17 (CireSnave via the PM): a shared `ant-trace` crate plus seven ontologicant crates, published together. At 0.0.11 no ontologicant crate depends on `ant-trace` yet (semanticant 0.2.0 brings it in). Publish order, set by the PM: `ant-trace`, semanticant 0.2.0, then the seven.
