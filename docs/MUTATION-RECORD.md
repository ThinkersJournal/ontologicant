# Mutation record, 2026-12-20

Tool: `cargo-mutants` 27.1.0, `cargo mutants --workspace --all-features --no-shuffle -j 2 --timeout-multiplier 3`. The `ant-trace` stub had no code, so it
had no mutants. 443 mutants per run.

| Run | Code | Flags | Caught | Missed | Unviable | Timeout |
|---|---|---|---|---|---|---|
| 1 | main 02613f6 plus the docs PR (6465fef) | no `--all-features` | 277 | 70 | 96 | 0 |
| 2 | same source | `--all-features` | 309 | 37 | 97 | 0 |
| 3 | main 09d2d02 plus the seven `tests/mutation_kills.rs` files | `--all-features` | 343 | 3 | 97 | 0 |

Run 1 left out `--all-features`, so the `json` and `petgraph` code compiled out and its mutants were reported missed although CI tests it with all
features. Run 2 is the honest baseline: 37 misses. Run 3 is the evidence the new tests kill 34 of them; none of the 34 had a red state first (they
were written against code that already behaved), so run 3 is the evidence, not a failing test.

## What was added
`crates/<crate>/tests/mutation_kills.rs` in `-core`, `-graph`, `-kinds`, `-identity`, `-constraints`, `-pack` and `-alignment`: exact `Display` text of every
error and id type, `RelationType::as_str`, the matcher names, `Order::parents` / `children` / `path` on a diamond, `Vocabulary::decls`, `Graph::relations`
and `relations_of_type`, the line numbers reported by each `from_text`, the score bounds of `Alignment::accept` and `from_text`, and the tie rule of
`propose` and `propose_merges`.

## The 3 remaining misses (equivalent: no input can change any output)
- `ontologicant-identity` 417:34, `i + 1` to `i * 1` in `propose_merges`: the only change is that `holders[i..]` includes `a` itself, and `self.same(a, a)`
  is always true, so that pair is skipped either way.
- `ontologicant-kinds` `mereology.rs` 24:9, `Axioms::none` to `Default::default()`: the original body is already `Self::default()`.
- `ontologicant-kinds` `vocab.rs` 79:23, `<` to `<=` in `Vocabulary::closure`: a tie needs equal steps for the same (from, to) slot, which is an identical
  edge, so overwriting it changes nothing.

These three are reasoned from the source, not proved.


## ant-trace (tested after the three runs above)
`cargo mutants -p ant-trace --all-features --no-shuffle -j 2 --timeout-multiplier 3` on the branch head 1d60df3: 16 mutants listed by `cargo mutants --list` beforehand and 16 tested; **5 caught, 0 missed, 11 unviable, 0 timeouts**. (A first attempt with `-f src/range.rs` listed 0 mutants because the path is workspace-relative; it counted as nothing.) "Unviable" means the mutant did not compile, so no test ran against it: it is not "tested and caught". Here the mutants replace a body with `Default::default()` (`Reason` and `Verdict` have no `Default`, and neither does `ByteRange`) or with constructors such as `Verdict::new()`, `Verdict::from_iter(..)` and `Verdict::from(..)` that do not exist or take other arguments. So only 5 of the 16 were run against the tests; all 5 were caught.
Per-crate mutant counts at this head, from `--list`: ant-trace 16, core 5, graph 70, kinds 91, identity 97, constraints 58, pack 30, alignment 92 (sum 459).

— lane: ontologicant

## More crates at e6ac15f (2026-12-21)
- `ontologicant-core`: 5 listed, 5 tested: 3 caught, 0 missed, 2 unviable (`AssertionSource::asserted` and `::derived` replaced by `Default::default()`; no `Default`). Caught: `ParseIdError` Display, `RelationType::as_str` to "" and to "xyzzy".
- `ontologicant-pack`: 30 listed, 30 tested: 4 caught, 0 missed, 26 unviable, 0 timeouts. The 26 are whole-function replacements of `source_of`, the `From<PackError>`, `constraints`, `graph`, `identity` and the three `open_*` loaders by `Loaded::new()`, `Loaded::from(..)` or `Default::default()`, which do not compile, so **the load logic was not mutation-tested by this tool**.
- Hand sabotage of those functions (7 compilable edits, `ontologicant-pack` tests, each with the tree restored after): `source_of` drops the version; `constraints`, `graph` and `identity` ignore the file text; `open_graph`, `open_identity` and `open_constraints` read a file named "nope". First run: 5 failed a test, **2 survived** (`open_identity`, `open_constraints`: only `open_graph` had a disk test). A new test (`open_constraints_and_open_identity_read_the_named_file_from_disk`) was added; second run with an unchanged baseline: baseline exit 0, all 7 edits fail at least one test.
- Three enum-variant tests (core `Origin`, identity `OpKind` log, kinds declared-only `Property`) pass on the real code and each fails under a one-line edit (`derived` sets Asserted; `split` logs Merge; `declare` stores Reflexive for Irreflexive).
- Per-crate runs at main e6ac15f (detached worktree, `cargo mutants -p <crate> --all-features --no-shuffle -j 2 --timeout-multiplier 3`; each tested count equals its `--list` count, 0 timeouts):
  - `ontologicant-graph`: 70 listed, 70 tested: 59 caught, 0 missed, 11 unviable.
  - `ontologicant-kinds`: 91 listed, 91 tested: 58 caught, 2 missed, 31 unviable. The 2 missed are two of the three named equivalents above (`mereology.rs` 24:9 `Axioms::none`, `vocab.rs` 79:23 `<` to `<=`).
  - `ontologicant-identity`: 97 listed, 97 tested: 81 caught, 1 missed, 15 unviable. The missed one is the named equivalent 417:34.
  - `ontologicant-constraints`: 58 listed, 58 tested: 56 caught, 0 missed, 2 unviable.
  - `ontologicant-alignment`: 92 listed, 92 tested: 82 caught, 0 missed, 10 unviable.
  No new survivor: the three misses are the same three reasoned-equivalent mutants as before, not proved equivalent. Unviable mutants did not compile, so no test ran against them.

## `ontologicant-alignment` after Narrower, Broader and Disjoint (2026-12-23)
`cargo mutants -p ontologicant-alignment --all-features --no-shuffle -j 2 --timeout-multiplier 3` on branch `relations-row5` at its code commit (ca6a9db minus later docs-only commits; the library source is unchanged since): 124 listed by `--list`, 124 tested; **112 caught, 0 missed, 12 unviable, 0 timeouts**. The 12 unviable did not compile, so no test ran against them: `Relation::from_word`, `propose`, `propose_structural` (and its `adjacency`), `Alignment::log`, `live`, `accept`, `push`, `equivalents` and `class` replaced by `Default::default()`-style bodies, plus one `&&` to `||` in `propose` that does not compile. Before the code, eight one-line hand breaks of the new logic (inverse dropped, `Broader` read as `Narrower`, `Disjoint` not symmetric, `equivalents` reading every relation, no cycle check, disjointness inherited upwards, the text form losing the relation) each failed at least one named test in `tests/relations.rs`, with an unchanged baseline passing.
