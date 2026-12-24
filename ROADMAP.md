# ontologicant ROADMAP

Order is priority. A row is done when its PR merges. Updated 2026-12-24.

| # | Row | State / named blocker |
|---|-----|-----------------------|
| 1 | SPEC-STEP1 literature reading | partly done: read and worded in SPEC-STEP1 section 1 with page references: W3C titles, the SEP mereology entry, the Shvaiko-Euzenat matching survey, the OntoClean CACM article, the Fellegi-Sunter scan and chapter 2 of the DL Handbook draft. Not read: Casati-Varzi, Simons, the Euzenat-Shvaiko book and the printed Handbook (no open copy or no licence line yet; opening them needs CireSnave to supply a source) |
| 2 | Pre-publish metadata, README, UPGRADING, then a fresh-eyes trial | done (#10, #12, #13, #14): metadata, UPGRADING, README programs compiled by `readme-check`, cold readers (trials 1-8, `docs/FRESH-EYES-TRIAL.md`). Publishing is the PM's, after CireSnave's word; none of the eight names exists on crates.io (read 2026-12-20) |
| 3 | Mutation record | done (#12, #14): per-crate runs for all eight crates in `docs/MUTATION-RECORD.md`, each tested = listed; the only misses are three reasoned equivalents (named there). Alignment re-run after the new relations is in #15 |
| 4 | coderipper portfolio repin plus MSRV CI job | done (#7, #8) |
| 5 | Narrower / Broader / Disjoint relations | built; PR #15 open (design in STEP2-ALIGNMENT-NOTE section 6, tests first, known-bad checks, 124 of 124 mutants run, cold readers 9-14). Breaking on 0.0.x: `Entry` gains a field, `AlignError` a variant |

## Blocked, with names
- Graph name scheme on sageant X4/X5: deferred, sageant lane.
- Decided 2026-12-17 (CireSnave via the PM): a shared `ant-trace` crate plus seven ontologicant crates, published together. At 0.0.11 no ontologicant crate depends on `ant-trace` yet (semanticant 0.2.0 brings it in). Publish order, set by the PM: `ant-trace`, semanticant 0.2.0, then the seven.
