# ontologicant ROADMAP

Order is priority. A row is done when its PR merges. Updated 2026-12-21.

| # | Row | State / named blocker |
|---|-----|-----------------------|
| 1 | SPEC-STEP1 literature reading | partly done: W3C titles and the SEP mereology entry read and checked against the code (2026-12-21); the books and paywalled papers named in SPEC-STEP1 section 1 stay unopened (no open copy; opening them needs CireSnave to supply or approve a source) |
| 2 | Pre-publish metadata, README, UPGRADING, then a fresh-eyes trial | metadata, UPGRADING and ant-trace README merged (#10, #12); README first program, trials 1-4, cold installs from the packaged archives and the README doctest check are on branch `lit-reading` (PR waits for a window). Publishing is the PM's, after CireSnave's word |
| 3 | Mutation record | done in #12: 343 caught, 3 missed (named), 97 unviable on the seven crates; ant-trace 5 caught, 0 missed, 11 unviable. Per-crate re-runs for core and pack are queued, counts only |
| 4 | coderipper portfolio repin plus MSRV CI job | done (#7, #8) |
| 5 | Narrower / Broader / Disjoint relations | built on branch `relations-row5` (design in STEP2-ALIGNMENT-NOTE section 4, tests first, known-bad checks, alignment mutation run); PR waits for the gate; breaking for downstream code on 0.0.x (`Entry` gains a field, `AlignError` a variant) |

## Blocked, with names
- Graph name scheme on sageant X4/X5: deferred, sageant lane.
- Decided 2026-12-17 (CireSnave via the PM): a shared `ant-trace` crate plus seven ontologicant crates, published together. At 0.0.11 no ontologicant crate depends on `ant-trace` yet (semanticant 0.2.0 brings it in). Publish order, set by the PM: `ant-trace`, semanticant 0.2.0, then the seven.
