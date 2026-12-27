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
  - `ontologicant-kinds`: 91 listed, 91 tested: 58 caught, 2 missed, 31 unviable. The 2 missed are two of the three named equivalents above (equivalent by reasoning, not proven) (`mereology.rs` 24:9 `Axioms::none`, `vocab.rs` 79:23 `<` to `<=`).
  - `ontologicant-identity`: 97 listed, 97 tested: 81 caught, 1 missed, 15 unviable. The missed one is the named equivalent 417:34 (equivalent by reasoning, not proven).
  - `ontologicant-constraints`: 58 listed, 58 tested: 56 caught, 0 missed, 2 unviable.
  - `ontologicant-alignment`: 92 listed, 92 tested: 82 caught, 0 missed, 10 unviable.
  No new survivor: the three misses are the same three reasoned-equivalent mutants as before, not proved equivalent. Unviable mutants did not compile, so no test ran against them.

## `ontologicant-alignment` after Narrower, Broader and Disjoint (2026-12-23)
`cargo mutants -p ontologicant-alignment --all-features --no-shuffle -j 2 --timeout-multiplier 3` on branch `relations-row5` at its code commit (ca6a9db minus later docs-only commits; the library source is unchanged since): 124 listed by `--list`, 124 tested; **112 caught, 0 missed, 12 unviable, 0 timeouts**. The 12 unviable did not compile, so no test ran against them: `Relation::from_word`, `propose`, `propose_structural` (and its `adjacency`), `Alignment::log`, `live`, `accept`, `push`, `equivalents` and `class` replaced by `Default::default()`-style bodies, plus one `&&` to `||` in `propose` that does not compile. After the code, seven one-line hand breaks of the new logic (inverse dropped, `Broader` read as `Narrower`, `Disjoint` not symmetric, `equivalents` reading every relation, no cycle check, disjointness inherited upwards, the text form losing the relation) each failed at least one named test in `tests/relations.rs`, with an unchanged baseline passing.

## Claim tests: README sentences that had no failing test (2026-12-24)
An audit of the README (outside the relations section) found 12 behaviour sentences with no test that fails when they are false. Thirteen tests were added in `tests/claims.rs` of six crates (core 2, kinds 2, constraints 1, identity 1, alignment 3, ant-trace 4). All pass on the real code. Each was then run against one hand-made source break in a scratch copy of the tree (the repository tree is not touched), and the named test failed while the others in that crate's file passed:
- core `lib.rs`: the id parser adds one: `an_entity_id_parses_back_from_its_printed_form`.
- kinds `taxonomy.rs`: the is-a reason reads "under" instead of "is below": `the_is_a_reason_note_names_the_chain_with_ids_not_labels`.
- kinds `mereology.rs`: weak supplementation reads direct parts only: `weak_supplementation_reports_an_indirect_proper_part_too`.
- constraints `lib.rs`: the two classes swap places in the disjointness reason: `a_disjointness_reason_names_the_offender_and_the_two_classes_by_id`.
- identity `lib.rs`: `apply` merges the wrong pair: `apply_returns_the_op_id_that_undo_then_takes_back`.
- alignment `lib.rs`: structural proposals say `Narrower`: `structural_proposals_are_equivalent`.
- ant-trace `reason.rs`: `and_then` puts the new reasons first: `map_and_and_then_keep_reasons_in_the_order_they_were_added`; `range.rs`: `start >= end` is refused: `an_empty_range_is_valid_and_is_not_bound_to_any_text`.
Not broken by an edit: `proposing_and_accepting_changes_neither_graph` and `merging_in_an_identity_index_never_changes_a_graph`, because `propose`, `accept` and `merge` take no mutable graph, so the type system already forbids the change; the tests record the sentence, they are not evidence against a mutant. Also not tested: that the identity crate needs no graph crate (a dependency fact; the identity test crate cannot import the graph crate, which the first compile of a draft test showed).

## Quickstart example: hand breaks (2026-12-24, on da7bada)

`scripts/check-example.sh` run on a scratch copy of the committed tree, with the example edited by hand (hand breaks, not a mutation tool). The control (unedited) exits 0 with "example output matches README". Each break exits non-zero:

| Break of the example | Exit | What failed |
|---|---|---|
| drop the second relation (cat is-a animal) | 101 | `assert!(verdict.value)` panics |
| reverse the first relation | 101 | the same assert |
| ask `is_a(animal, tabby)` | 101 | the same assert |
| bind the entities in the other order | 1 | printed `e2 is below e0 via e2 -> e1 -> e0`, README says `e0 ... e2` |
| change the print format to `({}) {}` | 1 | the printed line differs from the README block |

Also, changing one character of the README block (`e2` to `e3`) with the example untouched exits 1 and prints both outputs (run on 096aa72). An earlier run of this table had its control fail, because the script called the WSL `bash` launcher; the table above is the rerun with Git's bash and a passing control.

## Claim tests, second batch: hand breaks (2026-12-24, on da7bada plus the new test files)

Ten hand breaks (an edit of one source line in a scratch copy, own `CARGO_TARGET_DIR`; not a mutation tool), each run against the test file that should catch it. The controls (nothing edited) passed: `claims_accept` 9 of 9. Every break failed its named test and nothing else:

| Break | Failed test |
|---|---|
| alignment `accept`: SameGraph check off | `a_thing_against_itself_is_a_same_graph_error`, `two_things_of_one_graph_relate_through_a_stand_in_in_another` |
| duplicate check in one direction only | `narrower_then_the_reverse_narrower_is_already_accepted_not_a_cycle` |
| new id counts live entries only | `a_pair_accepted_again_after_retraction_gets_a_new_id` |
| `retracted` written as `gone` in the text form | `the_text_form_has_no_header_one_line_per_entry_and_keeps_retracted_lines` |
| reason joined as `rule=note` | the same text-form test |
| `disjoint`: right side not inherited | `disjoint_is_inherited_by_anything_narrower_than_the_right_side_too` |
| `equivalents` reversed | `equivalents_are_sorted_whatever_order_they_were_accepted_in` |
| ant-trace `Verdict::new` starts with a reason | `a_new_verdict_starts_with_no_reasons` (and `map_and_and_then_keep_reasons_in_the_order_they_were_added`) |
| ant-trace `TryFrom` swaps its arguments | `try_from_a_reversed_pair_gives_the_same_error_as_new` |
| graph stores every relation as asserted | `relations_yield_id_from_rtype_to_and_the_source_they_were_asserted_with` |

Two runs of this table were not valid and are not counted: one had two anchors that matched twice and so applied nothing, and one had a control that failed because cargo reused a stale build (a copy with old file times). Both are the reason the final run touches every source after copying and prints each control. Not covered by a test (named, not hidden): a `compile_fail` for passing a std `Range` or tuple to `Reason::at`; `e<n>` reason text for the cardinality, functional, inverse-functional, irreflexive, domain/range, extensionality and no-chain reasons; the README's `GraphStore`-must-be-imported sentence.

## Doctests and the last claim tests: hand breaks (2026-12-24)

Which tree: 0fc18ce (the head before this commit) plus the source and test changes committed in the commit that holds this record; the copies were taken from that working tree, and the only change after the runs is this record and the trial 16 guess count. Hand breaks of one source line in a scratch copy with its own `CARGO_TARGET_DIR`, every source file touched after copying so cargo rebuilds. Controls passed first.

Doctests (`cargo test --doc`), control 18 ok:

| Break | Failed doctest |
|---|---|
| graph `to_text` header `ontologicant-graph 1` to `9` | `Graph::to_text` (and the crate example) |
| `Taxonomy::is_a`: no chain answers true | `Taxonomy::is_a` |
| `IdentityIndex::undo` does not record the undo | `IdentityIndex::undo` (and the crate example) |
| `Alignment::retract` does not retract | `Alignment::retract` |
| `ConstraintSet::to_text` appends a tab | `ConstraintSet::to_text` |
| `ByteRange` given `From<Range<usize>>` and `From<(i32, i32)>` | both `compile_fail` blocks on `Reason::at` (the compiling control above them passes unbroken) |
| `Graph` given an inherent `add_entity` | the `compile_fail` block on `Graph` (GraphStore must be imported) |

`every_kind_of_violation_writes_its_reason_with_ids_never_labels` (constraints; all six constraint kinds, offender id present, no entity label): control 2 of 2 tests ok; writing the id with `{e:?}` in the irreflexive, cardinality, functional/inverse-functional or domain/range reason each failed this test and no other.

Last three (same method, on 0fc18ce plus e948ebd's content plus the three new tests committed in the commit holding this paragraph; controls: constraints 3 of 3 ok, kinds claims 4 of 4 ok):

- `the_no_chain_reason_names_both_ends_by_id_not_label`: writing `{a:?}` in the no-chain reason fails it, and only it.
- `the_extensionality_reason_names_both_wholes_by_id_not_label`: writing `{a:?}` in the Extensionality reason fails it, and only it.
- `a_violation_and_a_reason_have_exactly_the_fields_the_readme_names` (an exhaustive struct pattern, for the README's "reason text is free text, the only structured thing is a violation's `entities`"): adding a `pub structured: bool` field to `Violation` (and its one construction site, so the library itself still compiles) makes the test binary fail to compile. Observed on a rerun of that break (control 3 of 3 ok first): `error[E0027]: pattern does not mention field `structured`` at `crates/ontologicant-constraints/tests/claims.rs:109`, then `could not compile `ontologicant-constraints` (test "claims") due to 1 previous error`; the library itself built.

Every one of the six constraint reason sites (cardinality, irreflexive, functional, inverse-functional, domain, range) went through one test; the break table above broke four source sites. The functional and inverse-functional reasons share one site (`{what}`), as do domain and range, so no reason kind's text is unbroken, but the sites inside the shared formatters were broken once each, not once per kind.

## ontologicant-alignment, rerun after the relations and claim tests (2026-12-24)

`cargo mutants -p ontologicant-alignment --all-features --no-shuffle -j 2 --timeout-multiplier 3` (own `CARGO_TARGET_DIR`, via the build slot), started 2026-12-24T12:47Z on the `claim-tests` worktree, whose head at that time was 20654ab (clean tree; the commit time of 20654ab is 12:14Z). `cargo mutants --list` beforehand: 124; the run printed `Found 124 mutants to test` and `124 mutants tested in 7m: 112 caught, 12 unviable`: **124 listed, 124 tested, 112 caught, 0 missed, 12 unviable, 0 timeouts** (`outcomes.json`: missed 0, timeout 0). The unmutated baseline passed first (18 s build, 4 s test). The library source of this crate differs from 1908e51 only in `///` doc comments (checked: no non-doc line differs in `git diff 1908e51 20654ab`), and from the run recorded for #15 (92 then 124 listed, 0 missed) by those doc comments and by tests only. The 12 unviable mutants (`unviable.txt`): 11 whole-function replacements that do not compile (no `Default` for the return type), and one operator mutant that does not compile either, `lib.rs:194:25` replace `&&` with `||` in `propose` (a type error). That one is unviable, not caught; no test was run against it.

## README facts script (scripts/check-readme-facts.sh) at the claim-tests tree

Baseline exit 0 on a scratch copy of the tracked files. Each break below was applied once (file compared against its backup, so it did apply), then the script run: all six exit 1 with the named message; restored tree exits 0.

| Break | Result |
|---|---|
| `json` feature added to kinds | exit 1, "kinds has a json feature" |
| `json` feature added to pack | exit 1, "pack has a json feature" |
| `pub fn to_json` added to core | exit 1, "core has to_json/from_json" |
| core `json` widened to include serde_json | exit 1, "core json feature is exactly dep:serde" missing |
| graph names `ant-trace` | exit 1, "names ant-trace" |
| graph's core pin made a plain "0.1.0" | exit 1, "not an exact pin" |

## Examples, docs.rs check and the end-to-end flow test: hand breaks (2026-12-24, branch `examples-docs`)

Hand breaks of one line in a scratch copy of the committed tree (`git archive`, own `CARGO_TARGET_DIR`, sources touched after copying). Controls passed first: `scripts/check-examples.sh` "all 6 examples match their expected output"; `scripts/check-docs.sh` "docs of 8 crates build with no warnings"; `readme_flow` ok. A first run of the four flow breaks had a failing control (the test related two entities of one graph, which `accept` refuses with `SameGraph`: a mistake in the test, the README rule being right) and is not counted; the table below is the rerun on the fixed test.

| Break | Result |
|---|---|
| core `ids`: parse `e4` instead of `e3` | exit 1, `ids` output differs |
| graph `text_form`: label `cat` to `kat` | exit 1, `text_form` differs |
| identity `merge_undo`: alias `Cat` to `Dog` | exit 101 (no proposal, the example panics) |
| constraints `disjoint`: tom no longer a dog | exit 1, `disjoint` differs |
| alignment `equivalent`: the retract line removed | exit 1, `equivalent` differs |
| pack `load_graph`: version `1.2.3` to `1.2.4` | exit 1, `load_graph` differs |
| a broken intra-doc link ``[`NoSuchThing`]`` in the core crate docs | `check-docs.sh` exit 1, `error: unresolved link to NoSuchThing` for both feature sets |
| flow: the alignment accept dropped | panic at `assert!(alignment.equivalent(..))` |
| flow: the identity `apply` dropped | panic at `assert!(ix.same(..))` |
| flow: the Disjoint accept dropped | panic at the `disjoint` assert |
| flow: the retract dropped | panic at `assert!(!alignment.equivalent(..))` |

The docs check found one real fault before any break: the graph crate docs linked ``[`Graph::to_json`]`` and ``[`Graph::from_json`]``, which exist only with the `json` feature, so the links were broken with default features (fixed: plain code spans).

### README facts about features and dependencies (2026-12-24, `scripts/check-readme-facts.sh`)

Control: exits 0 on the committed tree, and its positive controls find `json`, `to_json` and a sibling dependency in the graph crate. Hand breaks, each restored with `git checkout`: a `json` feature added to kinds (exit 1), to pack (exit 1); `pub fn to_json` added to core (exit 1); core's `json` feature widened to also pull `serde_json` (exit 1); graph depending on `ant-trace` (exit 1). Not run in CI yet.

### cargo-mutants on alignment and identity (2026-12-25, `census-breaks` at `8c57220`)

Tool: cargo-mutants 27.1.0, rustc 1.100.1. Run in the `ontologicant-wt-census` worktree, clean tree (`git status --porcelain` empty), own `CARGO_TARGET_DIR`, one ordinary build-slot ticket (submitted 20:13:31Z, slot 20:23:39Z, finished 20:40:21Z). Command per crate: `cargo mutants -p <crate> --all-features --no-shuffle -j 2 --timeout-multiplier 3`. Control first: `cargo mutants -p <crate> --list` found a non-zero count (124 and 97), exit 0. The unmutated baseline passed first in both (alignment 21 s build + 4 s test, identity 15 s build + 2 s test), so it never hung and a timeout would count as caught; there were none.

| Crate | Listed | Tested | Caught | Missed | Unviable | Timeouts |
|---|---|---|---|---|---|---|
| `ontologicant-alignment` | 124 | 124 | 112 | 0 | 12 | 0 |
| `ontologicant-identity` | 97 | 97 | 81 | 1 | 15 | 0 |

Totals add up: 112 + 0 + 12 + 0 = 124 and 81 + 1 + 15 + 0 = 97, and `outcomes.json` for each crate agrees (alignment: 112 CaughtMutant, 12 Unviable, 1 Success for the baseline; identity: 81, 15, 1 MissedMutant, 1 Success). The unviable ones did not compile, so no test ran against them. The numbers equal the earlier runs (alignment 124/112/12 at `20654ab`, identity 97/81/1/15), although the tests grew since.

The one missed mutant: `crates/ontologicant-identity/src/lib.rs:431:34`, replace `+` with `*` in `IdentityIndex::propose_merges` (`holders[i + 1..]` becomes `holders[i * 1..]`, the same line as the earlier 417:34 after unrelated edits above it). **Reasoned equivalent, not proven by a test:** the only change is that the inner loop also visits `a` itself, and the first statement inside it is `if self.same(a, b) { continue; }`, where `same(a, a)` is true for every `a`, so the extra pair is skipped before the matcher is called; no result, order or matcher call changes. A test that kills it would have to count matcher calls, and none happen for that pair. Not a gap in a README claim.

### cargo-mutants on constraints (2026-12-25, `census-breaks` at `4be1b3a`)

Same tool, flags and rules as the alignment and identity run above (cargo-mutants 27.1.0, rustc 1.100.1, clean tree: `git status --porcelain` empty, own `CARGO_TARGET_DIR`, one ordinary build-slot ticket submitted 20:41:21Z, slot 21:24:09Z, finished 21:29:14Z; `cargo mutants -p ontologicant-constraints --all-features --no-shuffle -j 2 --timeout-multiplier 3`). Control: `--list` found 58 (exit 0). The unmutated baseline passed first (23 s build + 3 s test), so it never hung.

| Crate | Listed | Tested | Caught | Missed | Unviable | Timeouts |
|---|---|---|---|---|---|---|
| `ontologicant-constraints` | 58 | 58 | 56 | 0 | 2 | 0 |

56 + 0 + 2 + 0 = 58; `outcomes.json` agrees (56 CaughtMutant, 2 Unviable, 1 Success for the baseline). Nothing was missed, so there is no test to add and nothing to reason about. The two unviable did not compile, so no test ran against them: `lib.rs:150:9` `ConstraintSet::constraints` replaced by `Vec::leak(vec![Default::default()])` (no `Default` for `Constraint`) and `lib.rs:511:5` `end_reason` replaced by `Default::default()` (no `Default` for `Reason`). The tests added today for this crate (`json_names_every_kind_in_kebab_case_and_round_trips_all_seven`, `from_text_rejects_a_wrong_field_count_for_every_kind_and_names_the_one_based_line`, the cardinality test) were in the tree for this run.

### cargo-mutants on kinds (2026-12-25, `census-breaks` at `3d64378`)

Same tool, flags and rules as the runs above (cargo-mutants 27.1.0, rustc 1.100.1, clean tree: `git status --porcelain` empty, own `CARGO_TARGET_DIR`, one ordinary build-slot ticket submitted 21:30:06Z, slot 21:55:15Z, finished 22:00:09Z; `cargo mutants -p ontologicant-kinds --all-features --no-shuffle -j 2 --timeout-multiplier 3`). Control: `--list` found 91 (exit 0). The unmutated baseline passed first (4 s build + 3 s test), so it never hung.

| Crate | Listed | Tested | Caught | Missed | Unviable | Timeouts |
|---|---|---|---|---|---|---|
| `ontologicant-kinds` | 91 | 91 | 58 | 2 | 31 | 0 |

58 + 2 + 31 + 0 = 91; `outcomes.json` agrees (58 CaughtMutant, 2 MissedMutant, 31 Unviable, 1 Success for the baseline). The 31 unviable are whole-function replacements by `Default::default()`-style values that do not compile (no `Default` for the return types), so no test ran against them: `Mereology::{from_graph, parts, wholes, violations}`, `Order::{find_cycle, nodes, parents, children, ancestors, descendants, roots, path}`, `reach`, `Taxonomy::{from_graph, ancestors, descendants, lowest_common_ancestors}` and five replacements each of `Taxonomy::is_a` and `Closure::explain` (the `Verdict` constructors), `Vocabulary::{decls, closure}` and `Closure::{pairs, derivation}`. The full list is in the run's `unviable.txt`; nothing in them was tested by this tool, which is the same limit as for the other crates.

The two missed, both **reasoned equivalent, not proven by a test**:
- `mereology.rs:25:9`, `Axioms::none` replaced by `Default::default()`. The function body already is `Self::default()`, and `Axioms` derives `Default`, so the mutant is the same code with another spelling.
- `vocab.rs:79:23`, `<` to `<=` in `Vocabulary::closure` (`if e.step < slot.step { *slot = e; }`). The slot is the edge already stored for the same `(from, to)` pair, and `Step` derives `Eq` and `Ord`, so `e.step == slot.step` means the two edges are equal (same `from`, `to`, `step`); with `<=` the slot is overwritten by an equal value. No result changes. Killing it would need two different edges with equal steps for one pair, which cannot occur.

### cargo-mutants on core and graph (2026-12-25, `census-breaks` at `3d64378`)

Same tool, flags and rules (cargo-mutants 27.1.0, rustc 1.100.1, clean tree: `git status --porcelain` empty, own `CARGO_TARGET_DIR`, one ordinary build-slot ticket for both crates in turn, submitted 22:00:33Z, slot 22:07:06Z, finished 22:12:25Z; `cargo mutants -p <crate> --all-features --no-shuffle -j 2 --timeout-multiplier 3`). Control: `--list` found 5 and 70 (exit 0). Unmutated baselines passed first (core 17 s build + 1 s test, graph 15 s build + 3 s test), so neither hung.

| Crate | Listed | Tested | Caught | Missed | Unviable | Timeouts |
|---|---|---|---|---|---|---|
| `ontologicant-core` | 5 | 5 | 3 | 0 | 2 | 0 |
| `ontologicant-graph` | 70 | 70 | 59 | 0 | 11 | 0 |

3 + 0 + 2 + 0 = 5 and 59 + 0 + 11 + 0 = 70; `outcomes.json` agrees for both. Nothing missed, so there is no test to add. Core lists only 5, at `lib.rs` lines 62, 79, 106 and 113: none lies inside the `id_type!` macro that defines the id types, so this run says nothing about the `e<n>` printing and parsing (hand break 5 above covers that); the unviable two are `AssertionSource::asserted` and `derived` replaced by `Default::default()` (no `Default`). Graph's 11 unviable are whole-function replacements that do not compile, so no test ran against them: `Graph::{relation, entities (twice), relations, relations_of_type, remove_relation, remove_entity, to_petgraph}` and `GraphStore for Graph` `{add_entity, add_relation, neighbours}` (full list in each run's `unviable.txt`). The same limit as for the other crates: those whole-function bodies were not mutation-tested by this tool.

## Hand breaks for the unviable mutants (kinds, core, graph), 2026-12-25

cargo-mutants lists whole-function replacements it cannot compile as "unviable" (kinds 31, core 2, graph 11 = 44) and never runs a test against them. `scripts/hand-breaks.py` tries each by hand with a compiling wrong value of my choosing: one edit at an anchor that occurs exactly once, the crate's own tests, then the file is restored. It runs in a scratch copy of the commit with its own target directory, and the clean control must be green first.

- Run 1 at `416c08a`: control green (kinds 35, core 5, graph 31 tests passed); 45 of 45 anchors exactly once; the known-bad (the is-a reason text loses the word `is`) red by name; 42 of the 44 red by name, 2 survived, 0 failed to build, 0 not applied.
- Red: all 31 kinds breaks (K01 to K31: constructors that drop the order, getters that read the other direction, `Verdict` constructors with the other variant or no reasons, a changed rule id, a closure that returns nothing); core C01 and C02 (`constructors_set_the_origin`); graph G02 to G05 and G07 to G11.
- Survived: G01 (`Graph::relation` falls back to some other relation for an unknown id) and G06 (`remove_relation` returns the relation with `from` and `to` swapped). Each got a test, `relation_of_an_unknown_id_is_an_error_even_when_other_relations_exist` and `remove_relation_returns_the_relation_as_it_was_stored`.
- Run 2 at `d3e9c59` (only the known-bad, G01 and G06, graph control first): control green (kinds 35, core 5, graph 33); the known-bad, G01 and G06 each red, G01 and G06 by exactly the new test and no other.
- Mistake of mine: run 1 printed `restored_clean=NO` on every line because the script ran `git status --porcelain` after `git add -A`, which lists staged files. The script now uses `git diff --quiet`. The restore was read after both runs: `git diff --quiet` in the scratch tree exited 0, and exited 1 after touching a file.
- Limits: each break is one wrong value I chose, not every possible one; a red by name shows the tests can see that wrong value, nothing more. The 2 kinds mutants cargo-mutants missed (`Axioms::none`, `Vocabulary::closure` `<` to `<=`) are still only reasoned equivalent.

## ant-trace (cargo-mutants, 2026-12-25)

Run at `bc9286c`, clean tree, cargo-mutants 27.1.0, rustc 1.100.1, `-p ant-trace --all-features --no-shuffle -j 2 --timeout-multiplier 3`, own target directory, 23:38:53Z to 23:39:19Z. `--list` found 16 mutants (the control: more than zero); the unmutated baseline passed in 2 s build + 2 s test and never hung. Result: 16 tested, 5 caught, 0 missed, 11 unviable, 0 timeouts (5 + 0 + 11 + 0 = 16; `outcomes.json` agrees).

- Caught: `ByteRange::start` and `ByteRange::end` replaced by 0 and by 1, and `InvalidRange`'s `Display::fmt` replaced by an empty `Ok`.
- Unviable (not tested by this tool): `ByteRange::try_from`, `Reason::at`, `Verdict::because`, and `Verdict::map` and `Verdict::and_then` with four replacements each. They go in the hand-break list with the other unviable mutants.
- Nothing was missed, so no test was added.

## ontologicant-pack (cargo-mutants, 2026-12-25)

Run at `09cd7f7`, clean tree, same tool and flags as the others, 23:43:12Z to 23:44:08Z. `--list` found 30 mutants; the unmutated baseline passed in 13 s build + 2 s test and never hung. Result: 30 tested, 4 caught, 0 missed, 26 unviable, 0 timeouts (4 + 0 + 26 + 0 = 30; `outcomes.json` agrees). It matches the earlier run of the same crate (30, 4, 26); this one has a sha and a clean tree beside it.

- The 26 unviable are whole-function replacements by `Loaded::new()`-style values and `Default::default()`: `From<PackError> for LoadError`, `source_of`, and the three loaders and three `open_*` wrappers (four replacements each). They are in the hand-break list with the `ant-trace` ones.

## Hand breaks for the ant-trace and pack unviable mutants, 2026-12-25 and 2026-12-26

Same script and method as above, `scripts/hand-breaks.py` with `HB_ONLY` choosing the breaks: 7 for the 11 unviable `ant-trace` mutants (A01 to A07) and 14 for the 26 unviable `ontologicant-pack` mutants (P01 to P14). Where one function has four unviable replacements (`Verdict::map`, `Verdict::and_then`, each loader), I chose two or three wrong values that cover what the four vary, so this is not one break per mutant.

- Run at `a5963c6` (read 2026-12-26 00:12Z): control green for five crates (kinds 35, core 5, graph 33, ant-trace 19, pack 12 passed); known-bad red by name; 66 of 66 anchors exactly once; 20 of 21 red by name (A01 to A04, A06, A07, P01 to P14), 1 survived, 0 failed to build, 0 not applied.
- Survived: A05 (`Verdict::map` returns its reasons reversed). The only `map` test used one reason, so no order could show. Added `map_keeps_three_reasons_in_the_order_they_were_added`.
- Run at `0e62122` (only the known-bad and A05, control first, read 2026-12-26 00:27Z): control green (ant-trace 20, pack 12); A05 red by exactly the new test.
- Restore read after both runs: `git diff --quiet` in the scratch tree exit 0.
- Limits: each break is one wrong value I chose; red by name shows only that the tests can see that wrong value. The 2 kinds mutants cargo-mutants missed stay reasoned equivalent.

## README facts script: registry dependencies and the crate lists (2026-12-27, branch `census-bc-claims`)
`scripts/check-readme-facts.sh` now also checks three README sentences that no check covered: the `semanticant-core` and `semanticant-pack` dependencies are plain registry versions (no `path`, no `git`); the first program's toml block names exactly the ontologicant crates its code imports (core comes in with them); the pack line lists every other crate the pack program imports, with the `semanticant-core` and `semanticant-pack` versions that `crates/ontologicant-pack/Cargo.toml` pins. Run on a scratch copy of the tree (the checkout is untouched; the control is the unbroken copy, exit 0, "readme feature and dependency facts hold"):

| Break | Result |
|---|---|
| toml block lists `ontologicant-xx` in place of `ontologicant-kinds` | exit 1, "first program imports [...] but its toml block lists [...]" |
| pack line drops `semanticant-pack = "0.1.2"` | exit 1, "the pack program imports semanticant-pack but the pack line does not list it" |
| `semanticant-core` in core's manifest made a `path` dependency | exit 1, "not a registry dependency" |
| pack line says `semanticant-core = "0.1.3"` | exit 1, "does not give semanticant-core = "0.1.2" as in Cargo.toml" |
| first program imports `ontologicant_identity` that the toml block does not list | exit 1, "first program imports [...] but its toml block lists [...]" |

Each anchor occurred once in its file. The script is wired into CI already.

### cargo-mutants on core and pack (2026-12-27, `census-mut` at `4615553`), and five hand mutants for the pack loaders

Tool: cargo-mutants 27.1.0, rustc 1.100.1, clean tree (`git status --porcelain` empty before and after), own `CARGO_TARGET_DIR`, one ordinary build-slot ticket (ran 10:05:25Z to 10:07:51Z). Command per crate: `cargo mutants -p <crate> --all-features --no-shuffle -j 2 --timeout-multiplier 3`. Control first: `--list` found 5 (core) and 30 (pack), exit 0. The unmutated baseline passed first in both (core 29 s build + 1 s test, pack 22 s build + 3 s test); no timeouts.

| Crate | Listed | Caught | Missed | Unviable | Timeout |
|---|---|---|---|---|---|
| ontologicant-core | 5 | 3 | 0 | 2 | 0 |
| ontologicant-pack | 30 | 4 | 0 | 26 | 0 |

These match the 2026-12-26 run. **For pack, 26 of 30 unviable is not a result for those 26:** an unviable mutant did not compile, so no test ran against it. The four that did run are `LoadError`'s `Display::fmt` replaced with `Ok(Default::default())`, and `text` replaced with `Ok("")`, with `Ok("xyzzy")` and with `==` for `!=` (all caught). The other 26 replace a loader's return value with `Ok(Loaded::new())`, `Ok(Loaded::new(Default::default()))`, `Ok(Loaded::from(Default::default()))` or `Ok(Loaded::from_iter(..))` (the six loaders, four mutants each), or return `Default::default()` for `LoadError` and for `AssertionSource`. None compile because `Loaded` is a plain struct with no `new`, `from` or `from_iter`, and neither `LoadError` nor `AssertionSource` implements `Default`.

So the loaders were hand-mutated: five mutants written by me, each with its anchor count 1, a baseline first (16 tests, 0 failed, exit 0), a scratch copy of the tree at `4615553`, and a restored copy run last (16 tests, exit 0). Each was red, by name:

| Hand mutant | Result |
|---|---|
| `graph` returns an empty `Graph` after parsing the text | exit 101: `graph_round_trip`, `the_readme_pack_toml_opens_as_a_graph_pack_and_a_changed_file_is_refused` |
| `constraints` returns an empty `ConstraintSet` | exit 101: `constraints_round_trip_with_pack_source`, `open_constraints_and_open_identity_read_the_named_file_from_disk` |
| `identity` returns an empty `IdentityIndex` | exit 101: `identity_round_trip`, `open_constraints_and_open_identity_read_the_named_file_from_disk` |
| `source_of` returns a fixed source `pack` | exit 101: `constraints_round_trip_with_pack_source`, `open_constraints_and_open_identity_read_the_named_file_from_disk`, `open_from_disk_verifies_then_loads`, `the_readme_pack_toml_opens_as_a_graph_pack_and_a_changed_file_is_refused` |
| `From<PackError> for LoadError` drops the cause (`NotListed("")`) | exit 101: `a_file_the_manifest_lists_but_the_directory_lacks_is_refused`, `open_from_disk_verifies_then_loads`, `tampered_bytes_never_reach_us` |

Not covered: the `open_*` wrappers and the `Display` text of every variant by a hand mutant (the tool did run `Display`).
