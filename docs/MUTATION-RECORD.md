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

— lane: ontologicant
