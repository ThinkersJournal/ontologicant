# README claims and the tests that check them

Counted 2026-12-24 by a read-only reader agent over the root `README.md` at `57c8673` (the README text has changed
only by one added sentence since, about the crates.io index). It read each test by name and body and **did not run
anything**, so "tested" means a test, doctest or example exists that asserts the sentence, not that it passed. The
tree's gate results are in `docs/MUTATION-RECORD.md` and the PR bodies. The count is a judgement count: **N = 83
claims, M = 78 tested, K = 5 untested** at that reading. After it, three of the five got a check
(`scripts/check-readme-facts.sh`, exit 0, five hand breaks each exit 1; not yet run in CI), and one was found to be
covered already, which the reader had missed (the `compile_fail` doctest on `Graph` for the `GraphStore` import).
One consequence stays untested. Prose, history and licence sentences are not counted.

| README area (line) | Checked by (crate `tests/` unless noted) |
|---|---|
| Crate list: ant-trace, core, graph, kinds, identity, constraints, pack, alignment (7-14) | `ant-trace/tests/{reason_verdict,claims}.rs`, `core/tests/{mutation_kills,claims}.rs`, `graph/tests/{graph,petgraph}.rs`, `kinds/tests/*`, `identity/tests/identity.rs`, `constraints/tests/constraints.rs`, `pack/tests/pack.rs`, `alignment/tests/{relations,claims}.rs` |
| First program and its printed output (27-50) | `readme-check` doctests, `kinds/examples/quickstart.rs`, `scripts/check-example.sh` |
| Reasons name ids, never labels (40, 171) | `kinds/tests/claims.rs`, `constraints/tests/claims.rs` |
| Cycle errors name the cycle (44, 152, 159) | `kinds.rs::cycle_is_refused_and_named`, `part_of_cycle_is_refused`, `constraints.rs::a_cyclic_taxonomy_is_an_error_not_a_report` |
| `Verdict` / `Reason` shapes and re-exports (44, 171) | `core/tests/claims.rs`, `ant-trace/tests/claims.rs`, `constraints/tests/claims.rs` (exhaustive field patterns) |
| Identity: propose, apply, undo, log (54-67) | `identity/tests/{identity,claims}.rs`, `identity/examples/merge_undo.rs` |
| Alignment API and relations (69-128) | `alignment/tests/{alignment,relations,claims,claims_accept,mutation_kills,json,readme_flow}.rs`, `alignment/examples/equivalent.rs`, `readme-check` doctests |
| Alignment refusals: `SameGraph`, `AlreadyAccepted`, `NarrowerCycle` (97-100) | `claims_accept.rs`, `alignment.rs`, `relations.rs` |
| Alignment text form, 12 fields, retracted lines kept (105) | `claims_accept.rs::the_text_form_has_no_header_one_line_per_entry_and_keeps_retracted_lines`, `alignment.rs`, `relations.rs` |
| Constraints and mereology (130-171) | `constraints/tests/{constraints,claims}.rs`, `kinds/tests/{kinds,claims}.rs`, `constraints/examples/disjoint.rs` |
| Pack loads a graph, rejects tampering (131) | `pack/tests/pack.rs`, `pack/examples/load_graph.rs` |
| `Side` cannot change its graph; identity never changes a graph (201) | `compile_fail` doctest on `Side`, `alignment/tests/claims.rs::merging_in_an_identity_index_never_changes_a_graph` |
| json features and their shapes (203) | `{graph,identity,constraints,alignment}/tests/json.rs`; kinds, pack and core: `scripts/check-readme-facts.sh` |
| `ant-trace` not used by the other crates yet (44) | `scripts/check-readme-facts.sh` |
| The crates pin each other by exact version (18) | `scripts/check-readme-facts.sh` (the `[patch]` consequence itself is cargo behaviour, untested) |

Untested at the reading, by sentence: (1) line 18, packaged archives need a `[patch.crates-io]` entry (removed from the README 2026-12-25, so no longer a claim); (2) line 44,
`GraphStore` must be imported (now: `compile_fail` doctest on `Graph`); (3) line 44, ant-trace types are not used by
the other crates; (4) line 203, core's `json` feature only adds serde derives; (5) line 203, kinds and pack have no
`json` feature. Line numbers are those of `57c8673` and drift as the README changes.

## Opened by hand: 78 tests (77 whole, 1 half: item 70)

All 78 of the 78 "tested" entries were opened by me (read the test body, not run for this purpose; the full-suite exit is in the PR gates), numbers and never/always sentences first:

1. `alignment/tests/claims_accept.rs::a_thing_against_itself_is_a_same_graph_error`: accepting Equivalent of `a1` with `a1` returns `Err(SameGraph("a"))` and leaves the log empty.
2. `::a_pair_accepted_again_after_retraction_gets_a_new_id`: accept, retract, accept again: the two ids differ and the second is exactly `CorrespondenceId(1)`; the pair is equivalent again.
3. `::a_disjoint_that_contradicts_other_relations_is_accepted_and_both_answer_true`: Narrower(x,y), Equivalent(y,z), then Disjoint(x,z) is `Ok`, and `narrower(x,z)` and `disjoint(x,z)` are both true.
4. `relations.rs::nothing_is_narrower_than_itself_or_its_equivalent`: with Equivalent(x,y), `narrower(x,x)`, `narrower(x,y)` and `broader(y,x)` are all false.
5. `relations.rs::disjoint_is_inherited_downwards_never_upwards`: with Disjoint(p,q), s narrower than p, t broader than p: `disjoint(s,q)` and `disjoint(q,s)` true; `disjoint(t,q)` and `disjoint(q,t)` false.
6. `claims_accept.rs::equivalents_are_sorted_whatever_order_they_were_accepted_in`: accepted c-b then a-b; `equivalents(b)` equals `[a, c]`.
7. `claims_accept.rs::the_text_form_has_no_header_one_line_per_entry_and_keeps_retracted_lines`: lines equal log length, first line starts `accept\t0\t`, 12 tab fields, field 6 `narrower`, field 10 `test.relation: given`, field 11 `retracted` on the retracted line and `live` on the next.
8. `kinds/tests/kinds.rs::no_axioms_selected_means_nothing_is_checked`: `violations(&Axioms::none())` is empty on a graph with a whole and one part.
9. `constraints/tests/claims.rs::every_kind_of_violation_writes_its_reason_with_ids_never_labels`: six constraint kinds on labelled entities; every reason note contains the offender's `e<n>` and none of the four labels; at least six distinct rules were seen.
10. `kinds/tests/claims.rs::the_is_a_reason_note_names_the_chain_with_ids_not_labels`: the verdict is true, the note is exactly `e0 is below e2 via e0 -> e1 -> e2`, and none of tabby, cat, animal appears in it.

The numbers are in the mapping table below (retraction by replacement): 78 tests opened (77 whole, 1 half) against 83 claim rows; of the 78 claims the agent called tested, 39 rows have every named test opened, 21 have some opened (half), 18 are agent only; the other 5 rows are the untested ones. All 78 tests I opened matched (item 70 only partly) the agent's description of each.

Second ten (same method: body read, not re-run):

11. `alignment/tests/relations.rs::narrower_is_transitive_across_three_graphs`: Narrower(x,y), Narrower(y,z) give `narrower(x,z)` and `broader(z,x)` true and `narrower(z,x)` false.
12. `::a_narrower_cycle_is_refused`: with x<y<z, accepting Narrower(z,x) and Broader(x,z) both return `Err(NarrowerCycle)` and the log stays at 2 entries. Its through-equivalence tail, now read to the end: after Equivalent(y,y2), Narrower(y2,x) is also `NarrowerCycle`, and `NarrowerCycle` displays as `that would make a thing narrower than itself`.
13. `::a_second_relation_for_the_same_pair_is_refused_either_way_round`: after Narrower(x,y), Equivalent, Disjoint and Broader on (y,x) each return `AlreadyAccepted(first)`.
14. `claims_accept.rs::narrower_then_the_reverse_narrower_is_already_accepted_not_a_cycle`: Narrower(y,x) after Narrower(x,y) is `AlreadyAccepted(first)`.
15. `::an_answer_still_supported_by_another_chain_stays_true_after_a_retraction`: after retracting x<y, `narrower(x,y)` is false while `narrower(x,z)` stays true (asserted directly).
16. `kinds/tests/kinds.rs::cycle_is_refused_and_named`: a 1-2-1 loop gives an error whose `path` is `[e1, e2, e1]` and whose text contains `e1 -> e2 -> e1`.
17. `pack/tests/pack.rs::tampered_bytes_never_reach_us`: changed file bytes give `PackError::ChecksumMismatch`, which converts to `LoadError::Pack`.
18. `core/tests/mutation_kills.rs::constructors_set_the_origin`: `asserted` gives `Origin::Asserted`, `derived` gives `Origin::Derived`, and the two differ.
19. `alignment/tests/claims.rs::merging_in_an_identity_index_never_changes_a_graph`: the graph's text form is identical before and after an identity merge, and `same(a,b)` is true.
20. `relations.rs::disjoint_is_symmetric`: Disjoint(x,y) gives `disjoint(x,y)` and `disjoint(y,x)` true, and `disjoint(x, other)` false.

Third ten:

21. `relations.rs::narrower_moves_through_equivalence`: Narrower(x,y), Equivalent(y,y2): `narrower(x,y2)` true; neither `narrower(y,y2)` nor `narrower(y2,y)`.
22. `::disjoint_follows_equivalence`: Disjoint(p,q), Equivalent(p,p2): `disjoint(p2,q)` true.
23. `::a_loaded_narrower_cycle_is_refused_like_accept`: a text with a<b and b<a2 (different graph name) loads; one with a1<b1 then b1<a1 is an error.
24. `::an_equivalent_that_closes_a_narrower_loop_is_refused`: with x<y and y==z, Equivalent(z,x) is `NarrowerCycle`, log stays 2, `equivalent(z,x)` false.
25. `kinds/tests/kinds.rs::weak_supplementation_fails_for_a_single_part_and_passes_for_two_disjoint_parts`: one part gives exactly one violation, axiom `WeakSupplementation`, entities `[part, whole]`, reason containing "no proper part that does not overlap"; a whole with two parts that share nothing (each linked only to the whole by part-of) gives an empty violation list. Read to its last assert (closed after being half-read). It asserts what the README says ("any proper part whose whole has no other part that stays clear of it, so a single part-of edge already violates it"): single part violates, two clear parts do not; the overlap case is item 38.
26. `::self_loop_is_a_cycle`: one entity with an is-a edge to itself gives an error with path `[e0, e0]`.
27. `alignment/tests/alignment.rs::graph_names_are_validated`: empty, tab and newline names are errors; `sage/1` is kept as is.
28. `::malformed_text_is_a_typed_error`: eight bad texts (garbage, wrong field counts, same graph, NaN score, unknown origin, unknown state, empty name, non-numeric id) each give `Err`.
29. `relations.rs::a_retracted_relation_is_gone`: after retracting a Narrower and a Disjoint, neither narrower, broader nor disjoint holds, and the log's first entry is still Narrower.
30. `::only_equivalent_makes_things_equivalent`: with Narrower, Broader and Disjoint only, `equivalent(x,y)` is false, both `equivalents` lists are empty, and `disjoint(x,y)` and `narrower(x,z)` are false.

Fourth ten:

31. `graph/tests/graph.rs::ids_display_and_parse`: `EntityId(12)` prints `e12`; `"r3"` parses as `RelationId(3)`; `"e3"` does not parse as a `RelationId`; `"e"` alone does not parse as an `EntityId`.
32. `::multigraph_keeps_parallel_edges`: two identical `a -x-> b` relations are both kept (`neighbours(a, Out)` has length 2).
33. `core/tests/claims.rs::an_entity_id_parses_back_from_its_printed_form`: `"e3"` parses to `EntityId(3)`, `EntityId(3)` prints `e3`, and `EntityId(41)` survives print then parse.
34. `identity/tests/identity.rs::proposals_skip_already_merged_pairs_and_applying_one_is_a_separate_logged_step`: two `cat` aliases give one proposal and the log is still empty; `apply` makes the log length 1; proposing again then gives none.
35. `identity/tests/claims.rs::apply_returns_the_op_id_that_undo_then_takes_back`: after apply, `same(1,2)`; `undo(op, ..)` returns a different id and `same(1,2)` is false again.
36. `alignment/tests/json.rs::json_has_a_documented_shape`: parsed JSON has `version` 1, `entries[0].left_graph` equals the escaped name `a\`, `entries[0].retracted` is true and `entries[1].retracted` is false.
37. `constraints/tests/claims.rs::a_disjointness_reason_names_the_offender_and_the_two_classes_by_id`: the note is exactly `e2 is of kind e0 and of kind e1, which are declared disjoint` and contains none of tabby, cat, dog.
38. `kinds/tests/kinds.rs::weak_supplementation_fails_when_the_other_part_overlaps`: whole with parts a and b that share part c: a violation with entities `[a, whole]` exists.
39. `::taxonomy_ancestors_and_descendants_are_transitive`: with e0<e1<e2 and e3<e2, `ancestors(e0)` is `{e1, e2}`, `descendants(e2)` is `{e0, e1, e3}`, and the only root is e2.
40. `::mereology_parts_wholes_overlap`: `parts(e2)` is `{e0, e1, e3}`, `wholes(e0)` is `{e1, e2}`, `overlap` holds for (e1,e2), (e0,e0), (e0,e1) and fails for (e0,e3).

Fifth ten:

41. `pack/tests/pack.rs::graph_round_trip`: a graph put into a pack and loaded with `graph(&pack, "g.txt")` has the same text form and 2 entities.
42. `pack/tests/pack.rs::identity_round_trip`: an alias `Felis catus` put into a pack and loaded gives `lookup("Felis catus") == [cat]`.
43. `kinds/tests/claims.rs::weak_supplementation_reports_an_indirect_proper_part_too`: leaf in mid in whole: the violations' first entities include leaf and mid, one has entities `[leaf, whole]`, and no reason text contains the labels whole, mid or leaf.
44. `ant-trace/tests/claims.rs::an_empty_range_is_valid_and_is_not_bound_to_any_text`: `ByteRange::new(3,3)` is Ok with start 3 and end 3, and `new(0, usize::MAX)` is Ok.
45. `::reason_fields_are_public_and_span_is_none_without_a_range`: `Reason::new` has `span` None and the given rule and note; `Reason::at` carries `Some(range)`.
46. `::reason_and_verdict_clone_and_compare`: a clone equals the original; a verdict with a reason differs from `Verdict::new(2)`; the reasons compare equal.
47. `::map_and_and_then_keep_reasons_in_the_order_they_were_added`: value ends 20 and the rules are `["t.1", "t.2"]` in that order.
48. `::a_new_verdict_starts_with_no_reasons`: `Verdict::new(1).reasons` is empty.
49. `::a_downstream_type_can_convert_into_a_byte_range_for_reason_at`: a local type with `From<Local> for ByteRange` is accepted by `Reason::at`, and the span equals `ByteRange::new(2, 5)`.
50. `::try_from_a_reversed_pair_gives_the_same_error_as_new`: `ByteRange::new(5,2)` and `try_from((5,2))` fail with the same message text.

Sixth ten:

51. `alignment/tests/relations.rs::broader_accepted_reads_as_narrower_reversed`: after Broader(x,y): `broader(x,y)` and `narrower(y,x)` true, `narrower(x,y)` false.
52. `core/tests/mutation_kills.rs::relation_type_as_str_is_the_given_name`: `RelationType::new("part-of").as_str()` is `part-of`, and likewise `is-a`.
53. `graph/tests/graph.rs::text_round_trip_is_exact_with_awkward_strings`: an entity label with tab, newline, backslash, CR and non-ASCII, an empty label, a relation type containing a tab, a source with backslash and newline, and a removed entity: `from_text(to_text())` equals the graph and prints the same text.
54. `::ids_stay_unused_across_a_round_trip`: after removing entity `a` and a text round trip, a newly added entity does not get `a`'s id.
55. `alignment/tests/mutation_kills.rs::display_impls_are_exact` (first read as a half, lines 45-62 only; now read whole, lines 35-70): `GraphName` prints its name; `CorrespondenceId(7)` prints `c7`; `BadGraphName("x")` prints `bad graph name "x"`; `SameGraph(g)` prints `both sides are graph g; use identity within a graph`; `AlreadyAccepted(c1)` prints `already accepted as c1`; `Unknown(c2)` prints `no such correspondence c2`; `AlreadyRetracted(c3)` prints `c3 was already retracted`; `BadScore` prints `score must be finite and in (0, 1]`; `Parse{line:4, problem:"oops"}` prints `line 4: oops`.
56. `graph/tests/claims.rs::relations_yield_id_from_rtype_to_and_the_source_they_were_asserted_with`: one relation yields its id, `(from, to)`, its relation type, and an assertion equal to `derived("rule-x")` and not equal to `asserted("rule-x")`.
57. `kinds/tests/claims.rs::the_extensionality_reason_names_both_wholes_by_id_not_label`: two wholes with the same single part give exactly one violation with reason exactly `e0 and e1 are different but have exactly the same proper parts`, containing none of the three labels.
58. `alignment/tests/relations.rs::narrower_implies_broader_the_other_way_round`: after Narrower(x,y): `narrower(x,y)` and `broader(y,x)` true, `narrower(y,x)` and `broader(x,y)` false.
59. `identity/tests/identity.rs::normalised_matcher_scores_identical_one_and_folded_lower`: `cat` vs `cat` scores exactly 1.0; `"Cat "` vs `cat` scores strictly between 0 and 1; `cat` vs `dog` is `None`.
60. `pack/tests/pack.rs::wrong_kind_is_refused_before_parsing`: a graph-kind pack read as constraints gives `LoadError::WrongKind` with expected `KIND_CONSTRAINTS` and found `KIND_GRAPH`.

Seventh ten:

61. `alignment/tests/alignment.rs::same_graph_is_refused`: `propose` of a graph against itself under the same name is `Err(SameGraph(name))`.
62. `::accept_is_transitive_and_symmetric_and_retractable`: a=b and c=b make a and c equivalent both ways; `equivalents(b)` is `[a, c]`; retracting the first ends a~c but keeps b~c; the log stays 2 long; a second retract is `AlreadyRetracted`; a thing is equivalent to itself.
63. `identity/tests/identity.rs::proposal_takes_best_score_over_alias_pairs_and_is_sorted`: two proposals; the first pairs e1,e2 with score exactly 1.0 (kitty equals kitty beats Cat~cat); the second pairs (e4,e5) with a < b inside the pair.
64. `::unmerged_entity_is_its_own_canonical_id_and_class`: for an unmerged e5, `canonical` is e5 and `class_of` is `[e5]`.
65. `::merge_makes_lowest_id_canonical_for_the_whole_class`: merging 7 with 3 then 9 with 7 makes 3 canonical for 3, 7 and 9, class of 9 is `[3,7,9]`, `same(3,9)` true, `same(3,4)` false.
66. `::merging_an_entity_with_itself_or_its_own_class_is_refused`: merge(e1,e1) and, after merge(e1,e2), merge(e2,e1) are both `AlreadySame`.
67. `::splitting_a_singleton_is_refused`: `split(e1)` on an unmerged entity is `NotMerged(e1)`.
68. `constraints/tests/constraints.rs::functional_flags_two_distinct_targets_but_not_a_repeated_one`: the same edge twice is consistent; a second distinct target gives one violation with entities `[thing, cat, dog]`.
69. `::irreflexive_flags_self_loops`: a non-loop is consistent; a self-loop gives one violation with entities `[cat]`.
70. HALF: `::cardinality_bounds_are_inclusive`: with min 2 and max 2 and exactly 2 `eats` edges the set is consistent. This asserts only that the boundary value passes; it does not assert that 1 or 3 fail (those are in `cardinality_min_and_max_count_relations_per_entity`, not opened by me).

Last eight:

71. `identity/tests/identity.rs::undo_errors`: undoing an op twice is `AlreadyUndone(m)`; undoing the undo op is `NotUndoable(u)`; undoing `OpId(99)` is `UnknownOp(OpId(99))`.
72. `::ops_carry_why_and_source`: the first log entry has the merge's id, its `why` is `same doi` and its source equals `asserted("pack-x")`.
73. `constraints/tests/constraints.rs::violations_are_ordered_by_constraint_then_entity`: with Functional then Irreflexive, the first entities of the violations are `[thing, cat, dog]` and the first violation carries the Functional constraint.
74. `::a_cyclic_taxonomy_is_an_error_not_a_report`: an is-a cycle makes `check` return `Err`.
75. `graph/tests/petgraph.rs::export_keeps_entities_relations_and_parallel_edges`: the export has 3 nodes (the removed entity is absent) and 3 edges (parallel relations stay separate).
76. `::node_weights_and_edge_weights_carry_ids_labels_and_assertions`: node `a` has weight `(a, "a")`, two out-edges both to `b`, edge relation type `is-a`, and the removed id has no node.
77. `::petgraph_algorithms_run_on_the_export_and_map_back_to_our_ids`: the export is acyclic and a topological order mapped back to our ids has a before b before c.
78. `graph/tests/json.rs::json_round_trips_the_whole_graph_including_id_counters`: text form equal after a JSON round trip, and the next new entity gets `EntityId(3)`, so removed ids are not reused.

## Claim to test mapping (83 rows, counted from this table)

One row per claim as the agent listed it (line numbers of `57c8673`). Status: `opened` = every test named for the claim was read whole by me; `half` = some named tests opened, the unread part named in the row; `agent only` = none opened; `checked by script` = the agent found no test, and `scripts/check-readme-facts.sh` now checks it; `no test found` = still none. Some rows (kinds, identity, constraints) name a whole test file for a crate-level sentence, so they are `half` at best. Counts: **83 rows = 63 opened + 16 half + 0 agent only + 3 checked by script + 1 no test found**. 78 individual tests were opened (items 1-78 above, 77 whole and item 70 half), plus four read in passing for the first mapping, and for this one the README blocks L27-42, L56-67, L71-87, L108-128, L137-169, L173-199 and the doctests on `Side`, `Graph`, kinds and pack. Read, not re-run in this sample; the readme-check run is in the gate results of the PR.

| # | README line | Claim | Tests | Status |
|---|---|---|---|---|
| 1 | 7 | ant-trace holds Reason, Verdict, ByteRange | ant-trace/tests/reason_verdict.rs (7 tests: range rejects start after end, message text, try_from matches new, Reason::new/at spans, verdict order, map, and_then); ant-trace/tests/claims.rs (all 8, incl. `the_listed_traits_are_implemented`: Debug, Copy, Eq, Hash, Ord, Display, Error, Clone, set membership, ordering) | opened |
| 2 | 8 | core ids, relation types, sources | core/tests/mutation_kills.rs::constructors_set_the_origin; ::relation_type_as_str_is_the_given_name; graph/tests/graph.rs::ids_display_and_parse | opened |
| 3 | 9 | graph: multigraph, text form, petgraph | graph.rs::multigraph_keeps_parallel_edges; ::text_round_trip_is_exact_with_awkward_strings; petgraph.rs read whole at `7064efc`: export keeps parallel edges and drops a removed entity, weights carry ids/labels/assertions, algorithms map back, import gives fresh ids in node order, skips holes, round-trips content | opened |
| 4 | 10 | kinds: taxonomy, mereology, closure | kinds/tests/kinds.rs read at `7064efc` (taxonomy transitive/cycle named/diamond/shortest chain/LCA; mereology parts/wholes/overlap/cycle/axioms; closure transitive, symmetric, inverse, reflexive, equivalence, deterministic) and kinds/tests/claims.rs (reason texts) | opened |
| 5 | 11 | identity: merge, split, undo, matchers | identity/tests/identity.rs read at `7064efc`: merge canonical/class, self-merge refused, split and its refusals, undo and its errors, ops carry why/source, aliases, lookup, normalise, matchers, proposals, text form round trip and rejects | opened |
| 6 | 12 | constraints | constraints/tests/constraints.rs: the name and every `assert` line of all 17 original tests read at `62ae090` (empty set; disjoint with and without a common instance and a kind as its own instance; functional; inverse-functional; irreflexive; cardinality min/max, of a kind and inclusive bounds; domain/range; ordering by constraint then entity; cyclic taxonomy is an error; from_vocabulary; text form for every kind; from_text garbage), setup lines not all read; new test `constraints/tests/constraints.rs::from_text_rejects_a_wrong_field_count_for_every_kind_and_names_the_one_based_line` (all seven kinds, line numbers), red under `line: n + 1` to `line: n` together with the existing `from_text_reports_one_based_line_numbers` | opened |
| 7 | 13 | pack loads graph, constraints, identity | pack.rs::graph_round_trip, ::identity_round_trip, ::tampered_bytes_never_reach_us, ::constraints_round_trip_with_pack_source (set equal, source `pack:demo@1.2.3`, origin Asserted) | opened |
| 8 | 14 | alignment relations, Equivalent proposals, retractable overlay | relations.rs read at `7064efc` (all four relations, transitivity, equivalence, retraction, cycle refusal, text and json forms); alignment.rs::accept_is_transitive_and_symmetric_and_retractable (opened); `structural_proposals_are_equivalent` only asserted non-empty, so new test `alignment/tests/claims.rs::a_structural_proposal_pairs_the_neighbours_of_an_anchor_and_scores_them` (exactly one proposal x-X, score 1.0, rule `alignment.structural`); red under `shared > 0` to `> 1` and under the score formula losing `- shared` | opened |
| 9 | 27-42 | first program and its output | README block L27-42 (opened); kinds/src/lib.rs doctest (opened: verdict, reasons, ancestors); kinds/examples/quickstart.rs (opened); `scripts/check-example.sh` read at `970cb2c`: it compared only the printed output, so a changed program with the same output passed; it now also compares the README's first program with `kinds/examples/quickstart.rs` (whitespace, comments and trailing commas ignored); red when the example's source name is changed and its output is not (exit 1), green on the committed tree | opened |
| 10 | 40 | reason uses ids, not labels | kinds/tests/claims.rs::the_is_a_reason_note_names_the_chain_with_ids_not_labels | opened |
| 11 | 44 | from_graph errors naming the cycle | kinds.rs::cycle_is_refused_and_named; ::self_loop_is_a_cycle | opened |
| 12 | 44 | graph.label(id) returns the name | README block L173-199 (with_names): its assert `with_names(...) == "tabby is below cat, ok"` uses `label`; run by readme-check | opened |
| 13 | 44 | Verdict has value and reasons | core/tests/claims.rs::reason_and_verdict_are_reachable_through_the_core_crate: `Verdict::new(7).because(Reason::new(..))` has `value == 7` and the rule and note, using only `ontologicant_core` imports | opened |
| 14 | 44 | Verdict and Reason re-exported from core | same test (its `use ontologicant_core::{EntityId, Reason, Verdict}` is the re-export) | opened |
| 15 | 44 | crate-level example run by cargo test --doc | kinds/src/lib.rs and pack/src/lib.rs doctests (opened); graph, identity, constraints and alignment crate-level doctest bodies read at `bd2157a`: graph (`from_text(to_text)` round trip, 2 entities), identity (propose, apply, undo, log length 2), constraints (offender first, reasons non-empty), alignment (propose, accept, `equivalent`); the gate log at `bdc683a` lists `lib.rs - (line 22)`, `(line 15)`, `(line 13)`, `(line 17)` of those four crates, each `ok`; graph's first fence is ```text and is not a test | opened |
| 16 | 44-50 | quickstart prints exactly the README output | scripts/check-example.sh: takes the first ```text block after the line `Output of the example:` in README.md, runs `cargo run --locked -q -p ontologicant-kinds --example quickstart`, strips CR, exits 1 on any difference and 2 if no block is found | opened |
| 17 | 52, 203 | each listed crate has a crate-level doctest | kinds and pack lib.rs doctests (opened); graph, identity, constraints and alignment each have one runnable crate-level doctest, bodies read at `bd2157a` (see row 15); core and ant-trace have none (0 fences) and the README does not list them | opened |
| 18 | 54 | identity API signatures | identity/tests/claims.rs::apply_returns_the_op_id_that_undo_then_takes_back (opened); examples/merge_undo.rs (opened); identity.rs signatures read against the source (the file's tests are row 5's); the prose signatures are now compiled by new test `identity/tests/claims.rs::the_readme_signatures_for_apply_undo_same_and_propose_merges_are_the_real_ones` (fn-pointer types for `apply`, `undo`, `same`, `propose_merges`, `&NormalisedMatcher`); known-bad: `undo`'s `why: &str` changed to `&String` makes that test target fail to COMPILE (E0308 at `claims.rs:33:9`, the new test, and `:19:30`), not a named FAILED test | opened |
| 19 | 54 | NormalisedMatcher is a unit struct | identity.rs::normalised_matcher_scores_identical_one_and_folded_lower | opened |
| 20 | 54 | proposing changes nothing, applying is a separate logged step | identity.rs::proposals_skip_already_merged_pairs_and_applying_one_is_a_separate_logged_step | opened |
| 21 | 54 | EntityId(0) constructible, identity needs no graph | README block L56-67: imports only the identity crate, builds `EntityId(0)`/`EntityId(1)`, asserts one proposal and `same` after apply | opened |
| 22 | 56-67 | identity program | README block L56-67 (same block): asserts `proposals.len() == 1` and `ix.same(a, b)` after apply | opened |
| 23 | 69 | alignment API (propose, new, accept, equivalent) | alignment.rs::accept_is_transitive_and_symmetric_and_retractable (opened); ::proposes_cross_graph_pairs_only_best_first read at `9b6615b`: `alignment.rs:42-55` asserts 2 proposals, best first (1.0 then below 1.0), all `Equivalent`, reason note says normalised | opened |
| 24 | 69 | Side, GraphName::new, Ref shapes | alignment.rs::graph_names_are_validated | opened |
| 25 | 71-87 | alignment program | README block L71-87 (opened: propose, accept, `equivalent` true; compiled by readme-check); `alignment/tests/readme_flow.rs` (this lane's own test) read whole at `bd2157a`: seven steps (graph and verdict, constraint violation, identity merge, propose/accept/equivalent, narrower and disjoint through equivalence, save/load/retract, both graphs unchanged) | opened |
| 26 | 89 | propose only says Equivalent | alignment.rs::proposes_cross_graph_pairs_only_best_first (all `Relation::Equivalent`); claims.rs::structural_proposals_are_equivalent (non-empty, every proposal Equivalent) | opened |
| 27 | 89 | Correspondence buildable with each of four relations | relations.rs `with` helper and its tests, read at `9b6615b`: `with` (lines 22-29) accepts whatever relation it is given, and the tests use all four | opened |
| 28 | 89 | Narrower/Broader/Disjoint semantics | relations.rs::broader_accepted_reads_as_narrower_reversed; ::narrower_implies_broader_the_other_way_round; ::disjoint_is_symmetric | opened |
| 29 | 89 | types importable from ontologicant_alignment | README block L108-128 (imports `Alignment, Correspondence, GraphName, Ref, Relation`); claims_accept.rs `use ontologicant_alignment::{AlignError, Alignment, Correspondence, CorrespondenceId, GraphName, Ref, Relation}` | opened |
| 30 | 89 | queries return bool, unrelated pair false | relations.rs::a_retracted_relation_is_gone; ::only_equivalent_makes_things_equivalent | opened |
| 31 | 91 | Narrower(a,b) gives broader(b,a) | relations.rs::narrower_implies_broader_the_other_way_round | opened |
| 32 | 91 | narrower is transitive | relations.rs::narrower_is_transitive_across_three_graphs | opened |
| 33 | 91 | narrower passes through equivalents | relations.rs::narrower_moves_through_equivalence | opened |
| 34 | 91 | narrower(a,a) is false | relations.rs::nothing_is_narrower_than_itself_or_its_equivalent | opened |
| 35 | 92 | disjoint is symmetric | relations.rs::disjoint_is_symmetric | opened |
| 36 | 92 | disjoint inherited down, not up | relations.rs::disjoint_is_inherited_downwards_never_upwards; claims_accept.rs::disjoint_is_inherited_by_anything_narrower_than_the_right_side_too (s narrower than q: `disjoint(s,p)` and `disjoint(p,s)`) | opened |
| 37 | 92 | disjoint follows equivalents | relations.rs::disjoint_follows_equivalence | opened |
| 38 | 93 | equivalent/equivalents read only Equivalent | relations.rs::only_equivalent_makes_things_equivalent; claims_accept.rs::equivalents_are_sorted_whatever_order_they_were_accepted_in | opened |
| 39 | 95 | AlignError Display | alignment/tests/mutation_kills.rs::display_impls_are_exact; relations.rs::a_narrower_cycle_is_refused | opened |
| 40 | 97 | SameGraph, including a thing against itself | claims_accept.rs::a_thing_against_itself_is_a_same_graph_error; alignment.rs::same_graph_is_refused | opened |
| 41 | 97 | stand-in entity in a second graph | claims_accept.rs::two_things_of_one_graph_relate_through_a_stand_in_in_another: two entities of graph a are refused directly, accepted equal to one entity of graph b each, and then `equivalent(x, y)` is true | opened |
| 42 | 98 | AlreadyAccepted, one live relation per pair | relations.rs::a_second_relation_for_the_same_pair_is_refused_either_way_round; alignment.rs::duplicates_and_bad_input_are_refused | opened |
| 43 | 98 | Narrower(a,b) then Narrower(b,a) is AlreadyAccepted | claims_accept.rs::narrower_then_the_reverse_narrower_is_already_accepted_not_a_cycle | opened |
| 44 | 98 | retracted pair accepted again with a new id | claims_accept.rs::a_pair_accepted_again_after_retraction_gets_a_new_id | opened |
| 45 | 99 | NarrowerCycle of any length | relations.rs::a_narrower_cycle_is_refused; ::a_loaded_narrower_cycle_is_refused_like_accept; ::an_equivalent_that_closes_a_narrower_loop_is_refused | opened |
| 46 | 100 | contradicting Disjoint accepted, both answers true | claims_accept.rs::a_disjoint_that_contradicts_other_relations_is_accepted_and_both_answer_true | opened |
| 47 | 104 | CorrespondenceId(pub u64); unknown id gives Unknown | alignment.rs::duplicates_and_bad_input_are_refused | opened |
| 48 | 104 | retract: AlreadyRetracted, Unknown | alignment.rs::accept_is_transitive_and_symmetric_and_retractable; ::duplicates_and_bad_input_are_refused | opened |
| 49 | 104 | ids print as c0, c1 | mutation_kills.rs::display_impls_are_exact | opened |
| 50 | 104 | an answer still supported by another chain stays true | claims_accept.rs::an_answer_still_supported_by_another_chain_stays_true_after_a_retraction | opened |
| 51 | 105 | to_text/from_text signatures, no header, one line per entry | claims_accept.rs (no header, one line per entry); alignment.rs::text_form_round_trips_including_retracted_and_reaccepted (retract then accept again plus a derived tab-containing source: log and text equal after a round trip, transitive equivalence kept) | opened |
| 52 | 105 | 12 fields, relation word, reason as rule: note | claims_accept.rs::the_text_form_has_no_header_one_line_per_entry_and_keeps_retracted_lines; alignment.rs::malformed_text_is_a_typed_error; relations.rs::the_text_form_keeps_each_relation (all four relation words survive a round trip); also read: `a_line_without_a_relation_field_reads_as_equivalent` (11-field old form), `an_unknown_relation_word_is_a_parse_error` | opened |
| 53 | 105 | retracted line kept with its relation word | claims_accept.rs::the_text_form_has_no_header_one_line_per_entry_and_keeps_retracted_lines | opened |
| 54 | 106 | alignment json feature, documented shape, retracted flag | alignment/tests/json.rs read whole at `bd2157a` (round trip and text agreement, shape with `retracted` true/false, validation edits); new test `alignment/tests/json.rs::json_signatures_and_one_entry_per_correspondence_retracted_ones_kept` pins `to_json`/`from_json` signatures and two entries with the retracted one kept; red when `to_json` filters retracted entries (4 failed incl. the new test) | opened |
| 55 | 108-128 | narrower/disjoint program, score in (0,1] | README block L108-128; alignment.rs::duplicates_and_bad_input_are_refused (1.5 and NaN); mutation_kills.rs::from_text_checks_scores_of_retracted_entries_too (0.5 and 1 ok; 0, 5, -1, NaN give BadScore, live and retracted) | opened |
| 56 | 130 | constraints add/check, violations with reasons | constraints.rs::disjoint_kinds_with_a_common_instance_are_reported_with_the_witness (one violation, entities [tabby, cat, dog], rule `constraints.disjoint`); constraints/examples/disjoint.rs | opened |
| 57 | 131 | pack from_parts and graph(&pack, file) | pack/src/lib.rs doctest (opened: 2 entities, source `pack:demo@1.2.3`, origin Asserted); examples/load_graph.rs (opened); pack.rs::graph_round_trip (opened) | opened |
| 58 | 133 | re-exports, either import path works | README blocks L27-42, L56-67, L71-87, L137-169 import `AssertionSource` from graph, identity and core respectively; all compile under readme-check | opened |
| 59 | 137-169 | constraints and mereology program | README block L137-169 (opened: Disjoint violation, `parts(tom).len() == 1`, empty violations with no axioms); readme_flow.rs read whole at `5bbdb22`: its step 2 asserts the same disjoint violation (offender `tom` first), but it has no mereology step, so the `parts(tom)` and no-axioms lines rest on the README block's own asserts, which readme-check compiles and runs (gate exit 0 at `bdc683a`), plus `kinds/tests/kinds.rs::mereology_parts_wholes_overlap` and `no_axioms_selected_means_nothing_is_checked` (red under break 4) | opened |
| 60 | 152, 159 | Result<Report, Cycle>; part-of cycle is an error | constraints.rs::a_cyclic_taxonomy_is_an_error_not_a_report; kinds.rs::part_of_cycle_is_refused | opened |
| 61 | 161 | no axiom is checked unless asked | kinds.rs::no_axioms_selected_means_nothing_is_checked | opened |
| 62 | 171 | ancestors/descendants return a set | kinds.rs::taxonomy_ancestors_and_descendants_are_transitive | opened |
| 63 | 171 | Mereology parts/wholes direct and indirect | kinds.rs::mereology_parts_wholes_overlap | opened |
| 64 | 171 | mereology Violation fields axiom, entities, one reason | kinds.rs::weak_supplementation_fails_for_a_single_part_and_passes_for_two_disjoint_parts; kinds/tests/claims.rs::weak_supplementation_reports_an_indirect_proper_part_too | opened |
| 65 | 171 | constraint violation has reasons: Vec<Reason> | constraints/tests/claims.rs::a_violation_and_a_reason_have_exactly_the_fields_the_readme_names: exhaustive struct patterns on `Violation` and `Reason`, rule `constraints.irreflexive`, span none, note contains `e0` | opened |
| 66 | 171 | Axioms::none().with(WeakSupplementation or Extensionality) | kinds/tests/claims.rs (indirect part test; extensionality reason test) | opened |
| 67 | 171 | constraint entities lists offender first | constraints.rs, read at `9b6615b`: asserts the exact entity vectors at lines 57, 79, 91, 102, 121 and 171-176 (offender first, then the constraint's entities) | opened |
| 68 | 171 | Graph::relations() yields id, from, rtype, to, assertion | graph/tests/claims.rs::relations_yield_id_from_rtype_to_and_the_source_they_were_asserted_with | opened |
| 69 | 171 | Alignment::equivalents sorted Vec, excludes the ref | alignment.rs::accept_is_transitive_and_symmetric_and_retractable; claims_accept.rs::equivalents_are_sorted_whatever_order_they_were_accepted_in | opened |
| 70 | 171 | EntityId(u64) prints e<n>, parses e3 | core/tests/claims.rs::an_entity_id_parses_back_from_its_printed_form; graph.rs::ids_display_and_parse | opened |
| 71 | 171 | every reason uses e<n>, never labels | kinds/tests/claims.rs: the is-a note, the no-chain note (`no chain of is-a edges leads from e1 up to e0`, labels absent), the extensionality reason; constraints/tests/claims.rs::every_kind_of_violation_writes_its_reason_with_ids_never_labels | opened |
| 72 | 171 | disjointness reason names offender and two classes | constraints/tests/claims.rs::a_disjointness_reason_names_the_offender_and_the_two_classes_by_id | opened |
| 73 | 171 | WeakSupplementation flags a single part-of edge | kinds.rs::weak_supplementation_fails_for_a_single_part_and_passes_for_two_disjoint_parts; ::weak_supplementation_fails_when_the_other_part_overlaps | opened |
| 74 | 173-199 | with_names program | README block L173-199 (same block as the graph.label row) | opened |
| 75 | 201 | identity works on ids; merging cannot change a graph | alignment/tests/claims.rs::merging_in_an_identity_index_never_changes_a_graph | opened |
| 76 | 201 | Side cannot change its graph | compile_fail pair on `Side` (alignment/src/lib.rs ~lines 130-156): a compiling control reads a label through `side.graph`; the compile_fail block calls `add_entity` through it. A compile_fail block passes on any compile error: the control block is what shows the error is the missing mutability | opened |
| 77 | 201 | readme-check compiles every block | readme-check/src/lib.rs (`#![doc = include_str!("../README.md")]`) and the two CI lines `cp README.md readme-check/README.md`, `cargo test --manifest-path readme-check/Cargo.toml --doc` (ci.yml lines 47-48) | opened |
| 78 | 203 | json feature round-trips and validates (graph, identity, constraints, alignment) | graph/tests/json.rs read whole at `62ae090` (5 tests: round trip including the id counters, documented shape, JSON and text forms agree, `from_json` rejects what `from_text` rejects with an `is_ok` control before each `is_err`, a duplicate entity id refused with no relations); identity and alignment json.rs read at `9b6615b` (validated by edits that must be refused); constraints: new test `constraints/tests/json.rs::json_names_every_kind_in_kebab_case_and_round_trips_all_seven` (all seven kinds; the old sample had five), red when the tag style is changed to snake_case (only this test) | opened |
| 79 | 18 | (sentence removed from the README at the 0.1.1 publish, 2026-12-25; it said packaged archives need a [patch.crates-io] entry) | the pins stay checked by scripts/check-readme-facts.sh | no test found, claim gone |
| 80 | 44 | GraphStore must be imported | compile_fail pair on `Graph` (graph/src/lib.rs lines 126-140): control with `GraphStore` imported compiles; without it, `compile_fail`. The agent found no test; mine, now read | opened |
| 81 | 44 | ant-trace types are not used by the other crates yet | scripts/check-readme-facts.sh (script exit 0, five hand breaks each exit 1; script exists; its CI step is on branch examples-docs (e2d0091), not yet on main) | checked by script |
| 82 | 203 | core json feature only adds serde derives, no to_json | scripts/check-readme-facts.sh (script exit 0, five hand breaks each exit 1; script exists; its CI step is on branch examples-docs (e2d0091), not yet on main) | checked by script |
| 83 | 203 | kinds and pack have no json feature | scripts/check-readme-facts.sh (script exit 0, five hand breaks each exit 1; script exists; its CI step is on branch examples-docs (e2d0091), not yet on main) | checked by script |

## Five claim breaks, cardinality and the compile_fail check: run 2026-12-25 at `bdc683a`

Run by `scripts/census-breaks.sh` (branch `census-breaks`) in a scratch copy of the committed tree, own target dir, under the build slot. Every break asserts its anchor occurs exactly once, applies one edit, runs the tests, and restores the file. A clean control ran first and was green: kinds 35 passed, constraints 28, alignment 56, core+graph 36, 0 failed. rustc 1.100.1. Three tickets ran; the first two had faults of mine (three breaks never applied because `git archive` gave CRLF sources; a stale reused build made a control red) and **nothing from those faulty parts is counted**. The counted results are the breaks 1, 2, cardinality and compile_fail of the first ticket, and breaks 3, 4, 5 and the example runs of the third (control green again at `adfccfa` of the script, which touches every extracted file).

| # | Claim | Edit | Red, by name |
|---|---|---|---|
| 1 | is-a reason text | drop `is` from `{a} is below {b} via` | `kinds` `the_is_a_reason_note_names_the_chain_with_ids_not_labels` (1 failed of 35). The kinds doctest did NOT go red, and `scripts/check-examples.sh` did not either until the example `kinds/examples/is_a_reason` was added (2026-12-25, `56a51f4`): with it, check-examples exits 1 under this break (`example is_a_reason: output differs`), control 0 with all 7 examples matching. |
| 2 | disjointness reason text | `which are declared disjoint` to `which are disjoint` | `constraints` `a_disjointness_reason_names_the_offender_and_the_two_classes_by_id` (1 failed of 28); `check-examples.sh` exit 1 (the `disjoint.expected` example goes red too) |
| 3 | nothing is narrower than itself | `reached.contains(b)` to `reached.contains(b) \|\| a == b` | `alignment` `nothing_is_narrower_than_itself_or_its_equivalent` among 41 failed tests; the edit is blunt (cycle checks call `narrower`), so it proves the named test is red, not that it is the only guard. **Narrow edit** at `56a51f4` (control 56 passed): `reached.contains(b)` to `reached.contains(b) \|\| self.equivalents(a).contains(b)` turns exactly two tests red: `nothing_is_narrower_than_itself_or_its_equivalent` and `narrower_moves_through_equivalence` (54 passed, 2 failed); both assert that nothing is narrower than its equivalent (`!al.narrower(&y, &y2)` in the second), so they guard the same claim. A second narrow try, `\|\| (a == b && reached.is_empty())`, was still blunt (32 failed) and is not used. Raw run: `docs/CENSUS-RESULT-NARROW-2026-12-25.txt` |
| 4 | no axiom is checked unless asked | `Axioms::none()` returns `WeakSupplementation` | `kinds` `no_axioms_selected_means_nothing_is_checked`, `default_axioms_check_nothing`, `extensionality_ignores_atoms`, `the_extensionality_reason_names_both_wholes_by_id_not_label` (4 failed) |
| 5 | ids print as `e<n>` | `"e"` to `"E"` in the `EntityId` macro call | `core` `an_entity_id_parses_back_from_its_printed_form`, `graph` `ids_display_and_parse`, and 6 more (8 failed) |

The two example-script runs under breaks 1 and 2 are in the table. The restored control exited 0.

**Cardinality (item 70, now opened):** `constraints/tests/claims.rs::cardinality_bounds_are_inclusive_on_both_sides_and_one_outside_fails` is green on the committed tree and red under `n < u64::from(min)` to `<=` and again under `n > u64::from(m)` to `>=` (1 failed each, anchors once each).

**compile_fail error codes:** on stable rustc 1.100.1 rustdoc does **not** enforce the error code. A scratch crate with four `compile_fail` doctests, two with the real code (E0596, E0599) and two with a wrong code (E0596 on an undefined name, E0599 on a type mismatch), passed all four. So no code tag would pin anything, and the repo carries none: the `compile_fail` blocks on `Side`, `Graph` and `Reason::at` claim only "this does not compile". What pins the cause is the compiling control block placed above each one; a `compile_fail` block passes on any compile error.


## Tests written for weak rows: run 2026-12-25 at `9b6615b`

Control (constraints crate, all features): 30 passed, 0 failed, both new tests `ok`. Known-bad K1 (`rename_all = "kebab-case"` to `"snake_case"`): red, exactly `json_names_every_kind_in_kebab_case_and_round_trips_all_seven` (29 passed, 1 failed; the existing json tests use single-word names and do not notice). Known-bad K2 (`line: n + 1` to `line: n`): red, `from_text_rejects_a_wrong_field_count_for_every_kind_and_names_the_one_based_line` and `from_text_reports_one_based_line_numbers` (28 passed, 2 failed). Restored control: 30 passed. Raw: `docs/CENSUS-RESULT-NEWTESTS-2026-12-25.txt`. Rows 23, 27 and 67 needed no new test: reading the existing tests whole showed they assert the claim (see the rows).


## Batch 2 (rows 3, 4, 5, 8, 9): run 2026-12-25 at `7064efc`

Control (alignment crate, all features): 57 passed, 0 failed, the new test `ok`; `scripts/check-example.sh` exit 0 ("example program and output match README"). Known-bad K4 (`if shared > 0` to `> 1`): red, 5 failed, including the new test and `structural_proposals_are_equivalent`. K5 (score formula without `- shared`): red, 2 failed: `structural_needs_anchors_and_counts_shared_neighbours` and the new test (the old `structural_proposals_are_equivalent` stays green, which is why the new test was needed). K3 (quickstart source name `"example"` to `"exampl"`, output unchanged): `check-example.sh` exit 1; restored control exit 0. Restored alignment control: 57 passed. Rows 3, 4 and 5 needed no new test (read whole). Raw: `docs/CENSUS-RESULT-BATCH2-2026-12-25.txt`.


## Batch 3 (rows 15, 17, 18, 25, 54): run 2026-12-25 at `bd2157a`

Control: identity 36 passed, alignment 58 passed, 0 failed, both new tests `ok`. K6 (`undo`'s `why: &str` to `&String`): the claims test target fails to compile, two E0308 errors, one at the new test's `IdentityIndex::undo;` line (`claims.rs:33:9`): red by build failure, not by a named failing test. K7 (`to_json` skips retracted entries): red, 4 failed (`json_signatures_and_one_entry_per_correspondence_retracted_ones_kept`, `json_has_a_documented_shape`, `json_is_validated_like_the_text_form`, `json_round_trips_and_agrees_with_the_text_form`). Restored controls: identity 36 passed, alignment 58 passed. Rows 15, 17 and 25 needed no new test. Raw: `docs/CENSUS-RESULT-BATCH3-2026-12-25.txt`.

## Rows added in the B+C tree: tests and facts checks (2026-12-27, branch `census-bc2` at `4615553`)

Three README sentences had no failing test and now have one, and three had only a prose check and now have a script check. Each was run with a control and known-bads on a scratch copy; the facts-script runs are recorded in `docs/MUTATION-RECORD.md`, and the whole gate at this head is in the PR body.

| README sentence (line) | Checked by | Known-bad, red by name |
|---|---|---|
| `Verdict` and `Reason` are `semanticant-core`'s, re-exported as `ontologicant_core::{Verdict, Reason}` (46) | `core/tests/reexports.rs` (same `TypeId` on both sides) | `Verdict<u8>` on the semanticant side: red |
| A file the pack lists but the directory lacks is refused (197) | `pack/tests/readme_pack_claims.rs`, first test, asserts `LoadError::Pack(PackError::Missing("g.txt"))` | keep the listed file: red |
| The manifest's `sha256` is 64 lowercase hex characters (212) | `pack/tests/readme_pack_claims.rs`, second test, length, case and the known vector for `abc` | vector changed to `ba7816bg...`: red |
| The `semanticant-*` dependencies are registry versions, not paths (148) | `scripts/check-readme-facts.sh`, registry-dependency check | a `path` dependency in core: exit 1 |
| The first program's `Cargo.toml` block lists the crates its code imports (18, and the first Rust block) | `scripts/check-readme-facts.sh`, first-program check | `ontologicant-kinds` swapped for `-xx`, and an extra import: exit 1 each |
| The pack line lists every crate its program imports, and the pinned `semanticant-*` versions (148) | `scripts/check-readme-facts.sh`, pack-line check | `semanticant-pack` dropped, and `semanticant-core = "0.1.3"`: exit 1 each |

Still untested: that deleting a crate's own doctest fails nothing (it is a statement about the test suite, not about the code). The count N, M, K above is the 2026-12-24 reading and is not recomputed here; a re-count needs a fresh reader on this tree.

## Nine more README claims, found by a second census (2026-12-27, branch `census-rows3` at `c780064`)

A read-only reader over the README of `census-d29` counted N = 98 claims, 89 on a row and 9 not; those counts are leads, and each of the nine was read against its README line before a check was written. (A tenth item, held back as private, is not recorded here.)

| README sentence (line) | Checked by | Known-bad, red by name |
|---|---|---|
| `ontologicant-core` comes in with the graph and kinds crates (18) | `scripts/check-readme-facts.sh`: both manifests depend on it | kinds drops `ontologicant-core`: exit 1, "comes in with kinds, but kinds does not depend on it" |
| The identity, alignment, constraints and pack programs need the crates the sentence lists (26) | `scripts/check-readme-facts.sh`: each program's `use` lines equal its group's list | identity group lists kinds, alignment group drops core, constraints group drops kinds: exit 1 each, "the <group> program imports [...] but the sentence lists [...]" |
| The alignment bullet says to add graph, identity and core (86) | `scripts/check-readme-facts.sh` | bullet drops identity: exit 1, "the alignment bullet does not list ontologicant-identity" |
| `UPGRADING.md` covers the `ant-trace` and `semanticant-core` types (46) | `scripts/check-readme-facts.sh`: the file is tracked and names both | file untracked, then the name `semanticant-core` removed: exit 1 each |
| The spec is `docs/SPEC-STEP1.md` (324) | `scripts/check-readme-facts.sh`: the file is tracked | file untracked: exit 1, "names docs/SPEC-STEP1.md but it is not a tracked file" |
| `lang`, `url` and `retrieved` are optional (197) | `pack/tests/readme_pack_claims.rs::lang_url_and_retrieved_are_optional_each_alone_and_together`; the README block (none of the three) is also opened by `readme_pack_toml.rs` | `retrieved` set to `27/12/2026`: red, "retrieved only" |
| `open_constraints` and `open_identity` read the other two kinds from a directory (197) | already tested: `pack/tests/pack.rs::open_constraints_and_open_identity_read_the_named_file_from_disk` (the row was missing, not the test) | covered by the pack hand mutants in `docs/MUTATION-RECORD.md` |
| The kind strings are `"graph"`, `"constraints"`, `"identity"` with constants (197) | already tested: `pack/tests/readme_kinds.rs` (the row was missing) | no break recorded for this row |
| The README's `pack.toml` block opens as a graph pack and a changed file is refused (199-213) | already tested: `pack/tests/readme_pack_toml.rs` (the row was missing) | `README_PATH` shows it going red |

The facts-script control exits 0 and each break was applied to a scratch copy of the tracked files with its anchor count 1. A limit on the `lang`, `url` and `retrieved` row: the manifest parser is `semanticant-pack`'s, which this repository cannot change, so the test shows that a manifest without them and a manifest with each of them loads, but it cannot go red when a field becomes required there.

## The `ant-trace` README: seven claims no test asserted (2026-12-27, branch `census-at`)

One read-only reader counted 31 claims in `crates/ant-trace/README.md`, 24 tested and 7 not; those are leads, and I read each of the seven against its README line. A red here means the build or test failed under a hand break (anchor count 1, scratch copy, control green before and after). For rows 20 and 21 the red is a compile error in the test target, by design: the claim is a type-level claim (`FnOnce`, `Into<String>`), so a test target that stops compiling when the signature tightens is the check. Four known-bads cover those two rows (two each).

| README line | Claim | Checked by | Known-bad |
|---|---|---|---|
| 20 | `map` and `and_then` take `FnOnce` | `claims.rs::map_and_and_then_accept_a_closure_that_can_only_be_called_once` | `map` tightened to `Fn`: E0507 at `tests/claims.rs:87`; `and_then` tightened to `Fn`: E0507 at `claims.rs:90` ("cannot move out of a captured variable in an `Fn` closure") |
| 21 | `note` is `impl Into<String>` for `Reason::new` and `Reason::at` | `claims.rs::a_reason_note_may_be_a_string_or_a_str` | `Reason::new` note narrowed to `&str`: E0308 at `claims.rs:98`; `Reason::at` note narrowed to `&str`: E0308 at `claims.rs:100` |
| 35 | the `ant-trace = "0.1.1"` line fits the workspace version | `scripts/check-readme-facts.sh` (same 0.minor, patch not above) | line `"0.2.0"`, line `"0.1.9"`, an unquoted line: exit 1 each, each with its own message |
| 22 | `InvalidRange` is only ever returned by `new` or the `TryFrom` | none | `InvalidRange` has public fields, so a `compile_fail` doctest would be wrong; stays untested |
| 29 | nothing re-exports `ant-trace` today | none | external state (the semanticant crates), dated read |
| 31 | published at 0.1.1 (read 2026-12-25) | none | external state (crates.io), dated read |
| 31 | its version is the workspace version | none | `version.workspace = true` in its manifest, not asserted by a test |

Spot-check of 6 of the 24 claims the reader called tested, in two groups of three; the other 18 are the reader's word, unchecked. Group one (hand break on a scratch copy, anchor count 1 each, control 22 passed 0 failed before, restored 22 passed 0 failed after), each red by test name:

| Claim (README line) | Break | Red |
|---|---|---|
| `ByteRange::new` fails when `start > end` (22) | `start > end` to `start >= end` | `byte_range_rejects_start_after_end` and `an_empty_range_is_valid_and_is_not_bound_to_any_text` |
| the message for a reversed range (22) | "start is after end" to "start is before end" | `invalid_range_message_names_both_ends` |
| `and_then` appends the returned verdict's reasons after the existing ones (20) | the next verdict's reasons spliced in first | `and_then_appends_next_reasons_after_existing` and `map_and_and_then_keep_reasons_in_the_order_they_were_added` |

Group two (a second ticket, same method: scratch copy, anchor count 1 each, control 22 passed 0 failed before and restored 22 passed 0 failed after):

| Claim (README line) | Break | Red |
|---|---|---|
| `Reason::at` keeps the range it is given; `Reason::new` has none (21, 23) | `at` stores `None` | `reason_new_has_no_span_and_at_has_one`, `reason_fields_are_public_and_span_is_none_without_a_range`, `a_downstream_type_can_convert_into_a_byte_range_for_reason_at` and the doctest `Reason::at (line 33)` |
| `ByteRange` is `Copy` (22) | `Copy` dropped from the derive | a compile error in the test targets by design (type-level claim): `E0277 ByteRange: Copy` at `claims.rs:63`/`:66`, `E0382` at `reason_verdict.rs:33` and `claims.rs:101` |
| `Reason::at` takes a `ByteRange`, not a std `Range<usize>` (21) | `impl From<Range<usize>> for ByteRange` added | the `compile_fail` doctest `Reason::at (line 41)`: "compiled successfully, but it's marked `compile_fail`" |
