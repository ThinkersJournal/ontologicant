# Changelog

## Unreleased

- Docs and tests only, no change to behaviour: the crate front pages (docs.rs) gain dependency lines, examples and signatures, the `ontologicant-core` page no longer cites an internal ruling, and the records for the README claims, the reader trials and the mutation runs are brought up to date.

## 0.1.3 - 2026-12-27 (allocated by pm-assist; tests, scripts, one example and docs, not breaking)

- In 0.1.1 the docs for `Axiom::Extensionality` (in `ontologicant-kinds`) said two different wholes never have exactly the same proper parts; that was incorrect, because things with no parts are not compared. The docs now say so.

## 0.1.2 - 2026-12-26 (allocated by pm-assist; examples, docs and tests, not breaking)

- Examples, README claim checks and tests; no behaviour change. See the pull request for the list.

## 0.1.1 - 2026-12-25 (allocated by pm-assist; tests, doc examples and CI steps, not breaking)

- Tests and doc examples for README claims, two CI steps that check the README's feature, dependency and quickstart facts, and the mutation and trial records. No change to behaviour.

## 0.1.0 - 2026-12-24 (allocated by pm-assist; BREAKING)

- **Breaking:** `Entry` gains a public `relation`; `AlignError` gains `NarrowerCycle`; `Relation` is `non_exhaustive`.

## 0.0.13 - 2026-12-23 (allocated by pm-assist; tests and docs only, not breaking)

- Tests, README and docs only: enum-variant tests; per-crate mutation runs (8 of 8, no new survivors).

## 0.0.12 - 2026-12-21 (allocated by pm-assist)

- Docs, CI and tests only: README with compiled examples (checked by an excluded `readme-check` crate and one extra step in the existing build job), SPEC and trial records; no library code.

## 0.0.11 - 2026-12-21 (allocated by pm-assist)

- Docs and metadata only: README "A first program" section; `ant-trace` description and README (runs as a doctest); crates.io status corrected (none of the eight names is published yet); SPEC-STEP1 sketch fixes; `docs/FRESH-EYES-TRIAL.md`.
- Tests and docs: `tests/mutation_kills.rs` in each ontologicant crate (kills 34 of 37 mutants missed by the `--all-features` run) and `docs/MUTATION-RECORD.md` (343 caught, 3 missed, 97 unviable; no code change).

## 0.0.10 - 2026-12-20 (allocated by pm-assist; additive, not breaking)

- `ant-trace`: `Reason`, `Verdict<T>` (copied from semanticant-core `reason.rs`, semanticant main 4bcb9c9d680c; MIT OR Apache-2.0, credit semanticant contributors) and `ByteRange`, which replaces `Span` in `Reason.span`. `Reason::at` takes `impl Into<ByteRange>`.

## 0.0.9 - 2026-12-20 (allocated by pm-assist; docs and manifest metadata, not breaking)

- Docs and manifest metadata only: UPGRADING.md, SPEC-STEP1 notes and crate manifest fields. No code change.

## 0.0.8 - 2026-12-19 (allocated by pm-assist; CI MSRV job, docs, repo hygiene)

- CI: an MSRV 1.88 job. Docs: ROADMAP and the ant-trace design note. HANDOFF.md is no longer tracked; coderipper repinned.

## 0.0.7 - 2026-12-19 (allocated by pm-assist; adds the ant-trace placeholder member)

- Added the `ant-trace` member crate: an empty placeholder (no API) that claims the crates.io name; board 690 = B.

## 0.0.6 (not published; allocated by pm-assist 2026-12-17)

- CI: the `deny` job runs cargo-deny from the checksummed release binary of CodeRipper's composite action (no Docker Hub pull).

## 0.0.5 (not published; allocated by pm-assist 2026-11-26)

- `ontologicant-pack`: a crate-level example that builds a graph pack in memory and loads it; it runs as a doc test.
- `ontologicant-alignment`: a fixed **synthetic** corpus (`tests/structural_corpus.rs`: 5 seeds, 200 entities, 5 hubs; not real-world data) measures `propose_structural` and holds a floor on it. At main 8792a29 the current scorer gets precision@1 0.55 and recall@1 0.39 on that corpus, which says nothing about real graphs. A hub-damped alternative scored slightly worse (0.53 / 0.38) and was not adopted; the scorer is unchanged.
- CI: portfolio workflow pin moved to coderipper 0.48.1 (467fd259); advisory job, no rule configured out.

## 0.0.4 (not published)

- Added `ontologicant-pack`: reads a `ConstraintSet`, `Graph` or `IdentityIndex` from a data pack already opened and verified by
  `semanticant-pack` 0.1.2 (crates.io), checking the manifest `kind` first and returning each value with a `pack:<name>@<version>`
  `AssertionSource`. Typed `LoadError`; `open_*` helpers open from a directory. Consumes the pack loader, does not copy it.
- `ontologicant-core` now depends on `semanticant-core` 0.1.2 (was 0.1.0).
- Added `ontologicant-alignment` (Step 2, `Equivalent` only): `propose` compares two named graphs (labels plus identity aliases) with a `Matcher`
  and returns `Correspondence` proposals with reasons; `Alignment` is an append-only, retractable overlay (transitive, symmetric `equivalent`;
  text form that replays) and never mutates either graph. `Relation` is `non_exhaustive`; `GraphName` is a validated string until SageAnt fixes
  cross-graph addressing.
- `ontologicant-alignment`: `propose_structural` (shared anchored neighbours only; documented as shape-only, no names, types or semantics, and
  nothing without anchors) and an optional `json` feature (`Alignment::to_json` / `from_json`, validated through the text form; serde and
  serde_json, both already in the tree, off by default).

## 0.0.3 (not published)

- Added `ontologicant-identity`: `IdentityIndex` (aliases, canonical ids, equivalence classes, merge / split / undo over an append-only
  operation log), the `Matcher` trait with `ExactMatcher` and `NormalisedMatcher`, `MergeProposal` (proposing changes nothing; `apply` is a
  separate logged step), and a line-oriented text form that replays the log.
- Added `ontologicant-constraints`: `ConstraintSet` (disjoint, cardinality, domain, range, functional, inverse-functional, irreflexive) as
  data with a text form, `from_vocabulary`, and `check` returning a `Report` whose every `Violation` has entities and reasons.
  `ontologicant-kinds`: `Vocabulary::decls()` (additive).
- Feature `json` (off by default) on core, graph, identity and constraints: serde derives on the shared types and `to_json` / `from_json` on
  `Graph`, `IdentityIndex` and `ConstraintSet`, validated like the text forms (`from_json` replays the identity log). `GraphError::Json` and
  `IdentityError::Json` added. CI now also runs clippy and the tests with `--all-features`.
- Feature `petgraph` on `ontologicant-graph` (off by default): `Graph::to_petgraph` (a `StableGraph` whose weights keep our ids, labels and relations;
  parallel relations stay separate edges) and `Graph::from_petgraph`. The own store stays the core; this is interop only.

## 0.0.2 (not published)

- Added `ontologicant-kinds`: `Order`, `Taxonomy`, `Mereology` (axioms only when selected), `Vocabulary` and `Closure`.
- **Breaking:** `ontologicant_core::Provenance` is renamed `AssertionSource`, and `Relation.provenance` is now `Relation.assertion`.
  `semanticant_core::Provenance` is a data-licence record; ours is an assertion's origin, so the two never share a name.
- `Reason` and `Verdict<T>` now come from `semanticant-core` 0.1.0 (replacing the private shim). Minimum Rust version is 1.88.

## 0.0.1 (not published)

- `ontologicant-core` and `ontologicant-graph`: stable ids, relation types, a labelled directed multigraph and its text format.
