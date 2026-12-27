<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Fresh-eyes README trials

A cold agent gets a README and nothing else, and tries to use the crate. What it trips on is fixed in the README.

## Trial 1: `ant-trace` README (2026-12-20)

**Who.** A fresh Sonnet 5.5 subagent with no prior context. Limit: README only; it was told not to open the crate source, the docs or this repository, and to say if it had to.

**Given.** `crates/ant-trace/README.md` at commit 17bb065, copied to a scratch project with a path dependency on the crate (pre-publish; nothing is on crates.io). Builds went through the build slot (cargo 1.100.1; ant-trace resolved as 0.0.10).

**Tasks.** (1) Run the README example as a program. (2) Write a function returning `Verdict<usize>`: the length of a `&str`, with an "empty" reason, or a reason spanning the whole input. (3) Use `.map` and `.and_then` once each and print the reasons in order. (4) Try `ByteRange::new(5, 2)`.

**Substitutions.** The path dependency stands in for a crates.io version. The agent waited for a build slot (about 30 min, 30 min and 2 h); that is not a README issue.

**After the trial.** Tasks 1, 3 and 4 worked on the first attempt; task 2 on the second. The README now: lists the public fields of `Verdict`; gives the closure signatures of `map` and `and_then` and says neither adds reasons; states that `Reason::at` takes a `ByteRange` (not a std `Range` or a tuple) and the field types of `Reason`; gives the `Result` and error traits of `ByteRange::new`. Not changed: the pointers to the semanticant copy and the design note stay, since they are provenance, not usage. The README example is also a doctest.

**The report, as returned** (paths shortened):

- Task 1: worked first time; printed `[demo.rule] no span` and `[demo.span] the first five bytes`.
- Task 2: two attempts. Attempt 1 guessed `Reason::at` accepts `0..s.len()`; the compiler said `ByteRange: From<Range<usize>>` is not satisfied. Attempt 2, `ByteRange::new(0, s.len()).unwrap()`, ran: `5 ["len.whole"]` and `0 ["len.empty"]`. Gap: "takes anything that converts into a `ByteRange`" never says what converts. The types of `rule` (`&'static str`) and `note` (`String`) were learned from a compiler error.
- Task 3: worked first time; reasons printed in order and the closures added none. Gap: the README does not give the closure signatures of `map` and `and_then`, or say that `map` cannot add or remove reasons; the agent guessed both correctly.
- Task 4: worked first time; `Err(InvalidRange { start: 5, end: 2 })`, and `invalid byte range 5..2: start is after end`. Gap: the README does not state the `Result` type or that the error implements `Debug` and `Display`; whether `ByteRange` has accessors is undocumented.
- Other gaps: no `[dependencies]` line (not applicable before publishing; add the version line when the crate is published). References to semanticant-core, the design note and `Span` point at material it was not allowed to read.
- Files opened besides the README: none. One compiler error printed a source path and the signature of `Reason::at`; that is rustc output, not a file read.

## Trial 2: OntologicAnt README (2026-12-20)

**Who.** A fresh Sonnet 5.5 subagent, README only (at commit 980d609, before the "A first program" section existed).

**After the trial.** The agent got a graph-plus-taxonomy program working on the first attempt, but only by copying the kinds crate-level doctest. Gaps it named, all since fixed on this branch: no usage section; `ant-trace` not mentioned; SPEC-STEP1 sketches wrong (`holds` and `Trace` names, missing `GraphStore` import, `add_relation` returns a `Result`); reasons used raw ids where labels would read better (open; not a README change); the build-slot wait gave no hint.

## Trial 3: OntologicAnt README, identity and alignment (2026-12-20, incomplete)

**Who.** A fresh Sonnet 5.5 subagent, README only (commit 293f4be). Task: write a program with the identity crate (propose which entities are the same, print reasons) and one with the alignment crate.

**Result: incomplete.** No build ran: the build slot queue did not reach the job in about 50 minutes (a higher-priority project held it), so no compile evidence exists. The reading alone found that neither task was possible from the README: it named no entry type, no construction call and no import for identity or alignment, and the only pointer to a runnable example was for the kinds crate. The agent guessed one name (`IdentityLog::new()`, wrong; the type is `IdentityIndex`) and never compiled it. Other gaps it named: the example imports `AssertionSource` and `RelationType` from `ontologicant_graph` without saying they are re-exports; nothing said whether identity or alignment need the graph crate.

**After the trial.** The README now has a "where to start" list naming `IdentityIndex` and `propose` / `Alignment` with their calls, the dependencies alignment needs, where each crate's runnable example lives, and the re-export note. The new text has not had a cold build trial; it needs a rerun when a build slot is free.

## Cold install from the packaged archives (2026-12-20)

Not a cold reader: a check that the packaged crates, not the repository, build and run the README programs. The `.crate` archives from `cargo package --workspace --locked` for `ant-trace`, `ontologicant-core`, `ontologicant-graph` and `ontologicant-kinds` (0.0.10) were extracted into a scratch directory. A new `cargo` app depends on them by version with `[patch.crates-io]` paths to the extracted copies (not the repository), compiles the `ant-trace` README example and the "A first program" example, and runs them. Result: exit 0; output `[demo.rule] no span`, `[demo.span] the first five bytes`, `[kinds.taxonomy.is-a-chain] e0 is below e2 via e0 -> e1 -> e2`. Other dependencies (such as `semanticant-core 0.1.2`) came from crates.io.
Not covered: the identity and alignment examples (trial 3 is still to rerun) and the pack, constraints crates.

### Extension: the other four crates (2026-12-20)
The remaining archives (identity, alignment, constraints, pack, 0.0.10) were extracted the same way and a second app depending on all eight by version (patched to the extracted copies) compiled and ran the crate-level examples of those four: `identity ok`, `alignment ok`, `constraints ok`, `pack ok`, exit 0. The pack example needs `semanticant-core` and `semanticant-pack` as direct dependencies; the README now says so.
Finding: the seven ontologicant crates do not depend on `ant-trace` at 0.0.10 (cargo reported the `ant-trace` patch unused). `Verdict` and `Reason` come from `semanticant-core` through `ontologicant-core`. The README said `ant-trace` "comes in with them" and that the types live there; both corrected. Not yet done: a cold-reader trial of identity and alignment on the extracted archives.

## Trial 3, completed on the extracted archives (2026-12-21)

**Who.** The same kind of cold Sonnet 5.5 subagent, README only (the 2026-12-20 text with the "where to start" list), with the 0.0.10 archives extracted to a scratch directory. It opened `Cargo.toml` of the identity crate (printed with `cat`) and no source file; rustc error output quoted source paths and signatures, which it used.

**Result.** Both programs compiled and ran after 3 build attempts for identity and 4 more for alignment (each build waited 9 to 60 minutes for a slot): identity proposed one merge (score 0.9, "equal after normalising to acme corp") and `same` was true after `apply`; alignment returned one `Equivalent` correspondence and `equivalent` was true. `undo` and `split` were not tried.

**Gaps it named.** (1) Path dependencies on the extracted archives fail ("no matching package named `ontologicant-core`") without `[patch.crates-io]`, because the crates pin each other by exact version. (2) No way to get an `EntityId` was given for identity, and the README said identity "does not need the graph crate". (3) No signatures or return types for `add_alias`, `apply`, `propose_merges`. (4) `NormalisedMatcher` is a unit struct (it guessed `::new()`). (5) Alignment: `Side`, fallible `GraphName::new`, `Ref`, the `Option<&IdentityIndex>` field, `Alignment::new()` and `propose` returning a `Result` were not mentioned, and the README said the crate "works on two `Graph`s". (6) `accept` signature. (7) The only runnable example named was the kinds crate's.

**After the trial.** The README names the signatures, says how to get an `EntityId`, shows an identity and an alignment program (the crate-level doctests with lines removed), and says archives need `[patch.crates-io]`. Not re-trialled on a cold reader; the programs were compiled and run from the packaged archives in the cold install above (doctest form).

## Cold install on the 0.0.11 archives (2026-12-21)
`cargo package --workspace --locked` on main 309ac5f (0.0.11) packaged and verified all eight crates (exit 0). The eight `.crate` archives were extracted to a scratch directory and one new app depending on them by version (patched to the extracted copies, not the repository) compiled and ran the ant-trace and kinds README programs and the identity, alignment, constraints and pack crate-level examples: exit 0, output `[demo.rule] no span`, `[demo.span] the first five bytes`, `[kinds.taxonomy.is-a-chain] e0 is below e2 via e0 -> e1 -> e2`, `identity ok`, `alignment ok`, `constraints ok`, `pack ok`.

## README code blocks compiled as written (2026-12-21)
The new `readme-check` crate (not published) includes `README.md` as its crate documentation, so every Rust block of the README is a doctest: `cargo test --locked -p readme-check --doc` on branch head 1b16873 ran 3 tests (the kinds, identity and alignment programs, exactly as a reader copies them; the README has three Rust code blocks) and all 3 passed, exit 0.

## Trial 4: second cold reader of the OntologicAnt README (2026-12-21)

**Who.** A fresh Sonnet 5.5 subagent, README only (branch head 38f3775), who had not seen the first reader's report. One project, all tasks, built once through the slot (wait about 36 min; build 5.3 s). It opened no file other than the README.

**Result.** All three tasks compiled and ran on the first attempt: a four-entity is-a taxonomy (`tabby is-a animal: true`, with the chain as the reason; the reverse false), identity propose / apply / undo (`same` false, true, false), alignment of two graphs (`Cat~cat` true, `Cat~fish` false).

**Gaps it named, and what changed.** Where the crates live and the shape of a `Cargo.toml` (now shown); the return types of `apply` and `undo` and what `undo` takes (now written out); how to turn an id in a reason into a label (`graph.label(id)`, now said); when `Taxonomy::from_graph` fails (on a cycle, now said). Not changed, as outside a first program: the order of proposals, constraints, pack, mereology, the `json` feature, structural alignment and `split` (no entry point in the README beyond the lines already there). The README blocks were compiled again after these edits (see the next entry).

## README blocks compiled again after the trial-4 edits (2026-12-21)
`cargo test --locked -p readme-check --doc` on branch head 860f7a8 (README with the layout, `Cargo.toml` and signature edits; `readme-check` with path-only dependencies): 3 tests (lines 29, 52 and 67 of the README) passed, exit 0.

## README blocks and packaging with `readme-check` outside the workspace (2026-12-21)
Branch head 51066b0. `cargo package --workspace --locked` packaged and verified exactly the eight crates (`ant-trace` and the seven `ontologicant-*`; `readme-check` is not a workspace member), exit 0. `cargo test --locked --manifest-path readme-check/Cargo.toml --doc`: 3 tests (README lines 29, 52 and 67) passed, exit 0. `cargo deny check bans`: ok with `deny.toml` as on main.

## Trials 5 to 8: the umbrella README, cold readers (2026-12-21)
Four fresh Sonnet 5.5 readers, README only (each from a `git archive` of the branch head), one project each doing: an ontology with is-a and part-of and asserted sources, is-a questions with reasons, a disjoint constraint check, a part-of check, alignment, and a listing of the graph. None opened another file.
- **Trial 5** (e6ac15f): all six tasks ran, 2 builds, none failed to compile. Eight gaps: listing entities and relations (guessed `entities()` and `relations()`), constraint types and report fields, the meaning of the `check` relation argument, no mereology usage, reasons carry ids, identity works on ids only, no combined `Cargo.toml`. README gained a program for constraints, part-of and read-back.
- **Trial 6**: 2 builds, no compile error. Gaps: return types, `Axioms`, violation order, relation source, equivalents listing, a stale "0.0.10". All added; one more block (an id-to-name helper).
- **Trial 7**: first attempt, no compile error, and it **found a bug in the README helper**: ids followed by punctuation ("kind e2, which") stayed unmapped. Helper rewritten and its doctest asserts a comma case. Also stated: `parts` is direct and indirect, `equivalents` excludes its own `Ref`, the mereology `Violation` fields.
- **Trial 8**: all seven tasks on the first attempt, no compile error. Gaps: that every reason uses `e<n>` ids, that a disjoint reason names only the offender and the two classes, that one part-of edge already violates WeakSupplementation. Added. Not stated, unverified: whether `add_entity` of one name twice yields one id, and any lookup by name.
`readme-check` (`cargo test --manifest-path readme-check/Cargo.toml --doc`): 5 tests passed, exit 0, at the head before the last prose edit (trial 8 additions are prose only).

## Trial 9: the relations paragraph of the README (2026-12-23)

**Who.** A fresh Sonnet 5.5 subagent, README only (git archive of ca6a9db). Only the README was opened; path dependencies on the core, graph, identity and alignment crates stood in for crates.io. Build-slot waits were 17, 30 and 78 minutes; the builds took seconds.

**Tasks.** (a) Accept a narrower chain across three graphs and read `narrower` / `broader`. (b) Disjointness and its inheritance. (c) Narrower through an equivalence. (d) Provoke a contradiction. (e) Retract one. (f) Save and reload.

**Result.** (a), (c) and (f) ran first time; (b) on the second attempt (same-graph correspondence panicked with `SameGraph`); (e) on the second (it passed a `&Correspondence` to `retract`). (d) only partly: `NarrowerCycle` and `AlreadyAccepted` were provoked, but no transitive contradiction was tried (it was not checked, and the README now says so). Guesses that compiled: `Relation::Equivalent`, `to_text`, `from_text`.

**Gaps named, and the README now says:** both sides must be in different graphs (`SameGraph`); `accept` returns a `CorrespondenceId` and `retract(id)` takes it; `to_text` / `from_text` save and load every relation; `AlignError` implements `Display`; only a direct cycle or a second relation for one pair is refused, and a `Disjoint` that contradicts an equivalence stated elsewhere is not checked. Not changed: the score range, which the README already gives.

## Trial 10: the relations paragraph again, new tasks (2026-12-23, on f40eeb6)

**Who.** A fresh Sonnet 5.5 subagent, README only; it listed the `crates/` directory to confirm folder names and opened no file in it. Build-slot wait 61 min.

**Tasks.** A three-graph zoo with a narrower chain; disjointness inherited down and not up; narrower through an equivalence; three refusals printed with `Display`; a retract; save, reload and compare every answer.

**Result.** All six tasks ran first time, 0 compile errors, and every answer matched the README, including 8 answers identical on the reloaded copy before and after the retract.

**Gaps named, and the README now says:** the sentence "only a direct cycle is refused" was wrong (an indirect narrower cycle was refused too; now "of any length"); the `Equivalent` variant name; the `retract` return type and its two errors (`AlreadyRetracted`, `Unknown`); the `to_text` / `from_text` signatures and the relation word in each line. Not changed: whether an `Equivalent` that conflicts with a stated `Disjoint` is refused (the README already says contradictions with those are not checked).

## Trial 11: the relations paragraph, third reader (2026-12-23, on d46a61a)

**Who.** A fresh Sonnet 5.5 subagent, README only; it opened nothing else and did not list `crates/`. Build-slot waits 39 and 28 min.

**Tasks.** A disjoint inherited by a narrower thing; a Broader read back as Narrower; four refusals (second relation, three-graph cycle, double retract, unknown id); an Equivalent followed by a conflicting Disjoint; text and json round trips compared on 8 ordered pairs; which text field is the relation word.

**Result.** Two attempts: the first had 2 compile errors (`CorrespondenceId` not imported; `to_json` returns `String`, not a `Result`). Every behavioural claim held, no sentence was wrong, and both round trips gave identical answers. The conflicting `Disjoint` was accepted silently, as the README says.

**Gaps named, and the README now says:** `CorrespondenceId(pub u64)` and its export; the `to_json` / `from_json` signatures and the Cargo `features = ["json"]` line; the text form's 12 tab-separated fields in order (relation word is field 7); that the unchecked conflict leaves `narrower` and `disjoint` both true; that a same-graph `Disjoint` cannot be stated. A trial 12 on the final README follows.

## Trial 12: the relations paragraph, fourth reader (2026-12-23, on 32fd333)

**Who.** A fresh Sonnet 5.5 subagent, README only; nothing else opened, `crates/` not listed.

**Tasks.** A five-entity family over three graphs with every ordered pair printed; inheritance checks; retract and a repeat retract; text form with each field named from the README alone; json round trip; two refusals.

**Result.** Two attempts; the one compile error was the reader's own closure (E0521), not the README. All answers matched the README, retract changed exactly the four expected lines, text and json reloads answered identically and re-saved text was identical. No sentence was wrong. It put the "wolf narrower than mammal" relation (both in one graph) through a fourth graph, as the README implies.

**Gaps named, and the README now says:** a thing against itself is `SameGraph`, and `narrower(a, a)` is false; two things of one graph are related only through entities of other graphs; a `Narrower` and the `Broader` of the same pair count as one pair; the import path for `Relation`, `Correspondence`, `Ref`, `GraphName`, `CorrespondenceId`; the text form's origin, source and reason fields, no header, and that a retracted line keeps its relation word; the json shape. Not tested by the reader: `disjoint(a, a)` (the README does not claim it). A trial 13 follows on the final README; the gaps are now cosmetic.

## Trial 13: the relations paragraph, fifth reader (2026-12-23, on 107d808)

**Who.** A fresh Sonnet 5.5 subagent, README only; nothing else opened, `crates/` not listed.

**Tasks.** A four-entity tool catalogue over three graphs with every ordered pair printed; a disjoint that is and is not inherited, explained from the README; a same-graph statement and how to relate the two anyway; a retract, the text form, every field named from the README alone; one unchecked contradiction proved in code.

**Result.** One build, 0 compile errors; every answer matched the README; no sentence was wrong.

**Gaps named, and the README now says:** the relations paragraph was one 400-word run-on (now a list in four groups: what you can ask, what `accept` refuses, undo, save and load); an unrelated pair is `false`; origin is the kind of source and source is its name; a same-graph pair needs a stand-in entity in a second graph, with `Equivalent`; a retract changes an answer only if nothing else supports it; `disjoint` follows equivalents; `ant-trace` is now one of the listed crates (the status line counts it). Not changed: advice that is about the packaging section, and whether `accept` checks that an entity exists in a graph (it does not; the README example already uses bare ids). Trial 14 is the check that the rewritten list leaves none.

## Trial 14: the rewritten relations list, sixth reader (2026-12-23, on 51f7cd2)

**Who.** A fresh Sonnet 5.5 subagent, README only; nothing else opened, `crates/` not listed. Its first report said the program never ran because the build slot did not come; the build ran later (a wait of 6818 s) and it reported again.

**Tasks.** A five-entity music shop over three graphs with an equivalence; a disjoint that reaches a narrower thing and not a broader one; retract of a statement another chain still supports, then the chain; text round trip over 25 ordered pairs; four refusals.

**Result.** One program, first build, 0 compile errors and 0 warnings. All 7 predicted narrower pairs, the disjoint answers, the keep-true-then-flip retract sequence, 0 mismatches over 25 pairs and identical re-saved text. No sentence was wrong; the 12-field list matched exactly.

**Gaps named, and the README now says:** a reversed `Narrower` of a pair is `AlreadyAccepted`; a retracted pair can be accepted again with a new id; ids print as `c0`; the entity number in the text form is the `EntityId` and counts per graph. Not exercised by this reader: the json feature and disjoint through equivalents (both exercised by trials 11 and 12, and by the tests). The remaining gaps are one-line facts, none of which stopped a task.

## Trial 15: `ant-trace` README, reader 1 (2026-12-24, on 9d8239c)

A fresh Sonnet reader given only the `ant-trace` README, with a path dependency on a checkout of the crate. All five tasks (build a `Reason` with a range, a `Verdict` with two ordered reasons, an empty range, `map` and `and_then` keeping order, publication status) worked on the first compile, with 0 compile errors. It named the sentence "No ontologicant crate depends on `ant-trace` at 0.0.10" as stale and some small gaps (publication status, the `Reason` fields and derives, whether an empty range is valid, a design-note pointer that went nowhere). The README was edited for each (commit 9d8239c).

## Reader of the edited `ant-trace` README, first attempt (2026-12-24): did not build, not a trial

The reader read the README and wrote its program, but the build never ran in its time (about 3 hours waiting for a build slot), and when the slot came the build failed because my archive of the crate had no workspace root. So no task was run: this is not a trial and counts for nothing. Its reading of the text named wording gaps (no `[dependencies]` line, no crate directory, no version or minimum Rust version, a re-export sentence that read as a claim, whether `map` consumes the verdict, how `InvalidRange` is made); the README was edited for each at 1908e51. Those edits are untrialled until the next reader builds (reader 1b, with the workspace root in the archive).

## Trial 16: `ant-trace` README, reader 1b (2026-12-24, on 1908e51)

A fresh Sonnet reader, README only, path dependency on an archive of the crate with its workspace root. It waited 6892 s for a build slot, then every task compiled and ran on the first try with 0 compile errors: a `Reason` with a range, a `Verdict` with two reasons printed in the order added, `ByteRange::new(3, 3)` valid and `new(5, 2)` an error (Display `invalid byte range 5..2: start is after end`; `TryFrom<(usize, usize)>` the same), `map` and `and_then` keeping reason order, and the publication status and path dependency read correctly from the README. This is the first reader to build the README as edited after reader 1 (the edits at 1908e51 are trialled by it).

**Guesses the reader logged (4, none changed an outcome):** that `ByteRange` prints with `{:?}` (the README says it is `Debug` but not `Display`); that `InvalidRange` can be printed with `{}` and `{:?}` (the README lists both traits but not the message); that `TryFrom` is in the prelude (true from edition 2021; the README does not name an edition); and it did not check the Rust 1.88 claim.  

**Gaps named:** the `InvalidRange` Display text is not in the README (now added: the message for `new(5, 2)`); no `and_then` or error-handling example (prose only); the path placeholder is not a real path; whether `Verdict`/`Reason` implement `Display` is not stated. It could not check the Rust 1.88 claim, `semanticant` 0.2.0 or the cited commit from the README alone. Nothing in the README was wrong.

## Trial 17: reader on the root README and examples/README.md (2026-12-24, tree a0fc529, unpublished, path dependencies)

A fresh Sonnet reader was given only `README.md` and `examples/README.md` of a `git archive` of the tree, and wrote one new program using five crates (core, graph, kinds, identity, alignment): a taxonomy question in one graph, then `propose` and `accept` across two graphs, then `to_text`. Report as returned by the reader, not re-run by me:

- Compile errors: 0, warnings: 0, built and ran first try. Slot wait 1267 s.
- Output ended with the 12-field `accept` line and `Feline == feline: true`.
- Files opened: the two READMEs only.
- Guesses, one line each, none changed the outcome: import path of `AssertionSource` (README allows either); import path of `Graph`/`RelationType`; `CorrespondenceId` implements `Display` (README shows `c0` but not the trait); `.unwrap()` on `from_graph`, `propose`, `accept`; the `side` closure copied from the README; `Ref.entity` taken from `add_entity`; expected one proposal; expected a score such as 0.9 (README does not say how a name match scores); whether kinds and alignment share core types.
- Gap seen: cargo fetched `semanticant-core` 0.1.2 from crates.io while building; neither README says a build needs the registry index. Not yet fixed.

## Trial 18: the README's crates.io dependency lines (2026-12-25, crates.io 0.1.1, README of 9f36558)

A fresh Sonnet (model pinned) given only a copy of `README.md`, in an empty scratch dir, `cargo new trial`, the two dependency lines copied verbatim, the README's first program as `main.rs`, one `cargo run` through build-slot with its own target dir. Report is the agent's own; I read its `Cargo.toml`, `Cargo.lock` and `main.rs` afterwards (not re-run).

- Resolved from crates.io: `ontologicant-core` 0.1.1, `ontologicant-graph` 0.1.1, `ontologicant-kinds` 0.1.1, plus `semanticant-core` 0.1.2 (my read of its `Cargo.lock`). `ant-trace` did not appear; the first program does not use it.
- Compile errors: 0. Built and ran first try (slot wait 95 s, build 6.78 s). Output `[kinds.taxonomy.is-a-chain] e0 is below e2 via e0 -> e1 -> e2`, equal to the README's line (agent's comparison).
- Files opened: `README-given.md` only (its report; not independently checked).
- Gap named: the README never said the program belongs inside `fn main`. The reader wrapped it and changed nothing else. Fixed in the same PR by one sentence after the dependency block; no reader has re-read the fixed text.
- Not covered: only the graph and kinds crates were added; core, identity, constraints, alignment, pack and `ant-trace` were not resolved by a reader.

## Trial 19: core and alignment from crates.io, on the README with the fn main sentence (2026-12-25, README of 69b0165)

A fresh Sonnet (model pinned) given only a copy of `README.md` at 69b0165, empty scratch dir, `cargo new trial`, task: use `ontologicant-core` and `ontologicant-alignment` to propose, accept, check and retract one correspondence. One `cargo run` through build-slot, own target dir. Report is the agent's own; I read its `Cargo.toml`, `Cargo.lock` and `main.rs` afterwards (not re-run).

- Dependencies it used: `ontologicant-core`, `-graph`, `-identity`, `-alignment`, each `"0.1.1"`; it added graph and identity because the README's alignment bullet names them. `Cargo.lock` (my read): those four at 0.1.1 plus `semanticant-core` 0.1.2; no `ant-trace`.
- Compile errors: 0; built and ran first try. Output (agent's report): `propose: 1 correspondence(s)`, `accept: id c0`, `equivalent after accept: true`, `retract: ok`, `equivalent after retract: false`.
- The `fn main` sentence: the reader wrapped the block in `fn main` as the sentence says (agent's report).
- Gap named, not fixed: the dependency block under "A first program" lists graph and kinds only, so a reader who wants alignment has to find the alignment bullet further down for the other crates (mild snag, no error). Also `accept` returning `Result<CorrespondenceId, _>` is stated in prose but the alignment code block ignores the return value.
- Covers: core, graph, identity, alignment (with trial 18: graph, kinds). Not covered by any reader: constraints, pack, `ant-trace`.

## Trial 20: constraints, pack and `ant-trace` from crates.io (2026-12-25, README of eab5bd0 plus the `ant-trace` README): FAIL on the pack part

A fresh Sonnet (model pinned) given only the root README and `crates/ant-trace/README.md`, one program meant to use `ontologicant-constraints`, `ontologicant-pack` and `ant-trace`. Report is the agent's own (not re-run).

- Resolved from crates.io at 0.1.1: `ant-trace`, core, graph, kinds, identity, constraints, pack; `semanticant-core` and `semanticant-pack` 0.1.2 (agent's report of cargo's lines).
- Constraints: done from the README alone, one violation reported. `ant-trace`: done from its README alone (`Reason`, `ByteRange`, `Verdict` printed).
- **Pack: not done.** The README named `Pack::from_parts` and `graph(&pack, "file")` with no signature, no `Manifest` or `FileEntry` or provenance, and no versions for `semanticant-core` or `semanticant-pack` (the reader wrote `"*"`; cargo took 0.1.2). Four compile errors, all in the pack attempt (`from_parts` takes two arguments and returns a `Result`; `Manifest` has fields `files`, `kind`, `lang`, `schema`, `provenance` and others). The reader fell back to a line that only type-checks `graph` and said so.
- Fix: the pack bullet now holds the `load_graph` example (compiled as a `readme-check` doctest) and the 0.1.2 versions. Verified by trial 21, below.

## Trial 21: pack only, README with the pack example (2026-12-25, README of d5bd638)

A fresh Sonnet (model pinned), root README only, task: build a pack in memory holding a graph with "dog" and "animal", load it back, print the entity count and the assertion source; expected output written before running. I read its `Cargo.toml`, `Cargo.lock` and `main.rs` afterwards (not re-run).

- Dependency lines as the README gives them: `ontologicant-pack`, `-core`, `-graph` at `"0.1.1"`; `semanticant-core` and `semanticant-pack` at `"0.1.2"`. Everything from crates.io; no `ant-trace`.
- 0 compile errors, 0 warnings, first run. Output `entities: 2`, `source: pack:demo@1.2.3`, the same as predicted and as the README's.
- Limit of the check: the program prints no labels, so renaming "cat" to "dog" changes neither line; the output does not show that the loaded data is the data written.
- Gap named: line 26 said every program goes inside `fn main`, while the pack program carries its own. Fixed after the trial (one parenthesis); no reader has re-read it.

## Trials 22 to 30: nine rounds on the root README and `examples/README.md` (2026-12-26), stopped by rule

Nine rounds, each a fresh Sonnet (model pinned) given only a copy of `README.md` and `examples/README.md` in an empty folder, read-only: it ran nothing and compiled nothing, so every count is a lead from reading, not a measurement. Each reported gap was then checked by me against the code or the text before it was counted. Rounds 1 to 4 used four goals, rounds 5 and 6 five (the fifth: check a constraint and read the report), round 7 a different five (merge and undo, make and load a pack directory, a constraint report, run an example and compare it, the first program), rounds 8 and 9 the same prompt as round 6.

| Round | Tree | Reader's count | Verified | What was fixed |
|---|---|---|---|---|
| 1 | `census-breaks-records` before `517aa26` (commit ids in this column are that branch's) | 4 | 3 | `undo` example, loading a pack from a directory, the clone command |
| 2 | after `517aa26` | 2 | 2 | `merge` named, a pack directory and its `pack.toml` shown |
| 3 | after `ed6dcdf` | 3 | 3 | `merge` program, how to make a pack directory, examples need no feature flag |
| 4 | after `c8ea492` | 1 | 1 | the examples README counts (seven `.expected` of eight examples) |
| 5 | after `00f656c` | 2 | 2 | the wrap-in-`fn main` rule, a whole make-and-load program |
| 6 | `3be4913` | 0 | 0 | nothing |
| 7 | `census-stack` `69f17b9b` | 0, three leads | 0 gaps, 1 lead real | the make-and-load program now says it prints `entities: 2` |
| 8 | `census-stack-r2` `940c836f` | 3 | 0 | nothing |
| 9 | `census-rows-ab` `9b7d6241` | 5 | 0 | nothing |

Round 8's three reported gaps, each checked: (1) "examples need a checkout": the root README only says CI runs the quickstart, and `examples/README.md` gives the clone URL, which the reader found for its goal 4; not a gap. (2) "`semanticant` 0.1.2 against 0.1.1": the published `ontologicant-core` 0.1.1 requires `semanticant-core` 0.1.2 in its `Cargo.toml`, so one version and one set of types; not a gap. (3) "the dependencies are the in-memory program's": the pack dependencies are listed at `README.md` lines 26 and 148 and the reader said copying them works; not a gap.

Round 9's five reported gaps (three marked unsure by the reader), each checked: (1) "exact version" against `"0.1.1"`: the caret version resolves today and trial 18 built from crates.io first try; (2) whether `ontologicant-core` must be added for the first program: trial 18 resolved core with no explicit dependency and built; (3) "each has a crate-level example" without core: the section lists identity, alignment, constraints and pack only, and core's `lib.rs` has no code fence, so nothing sends a reader to one; (4) an example needs a checkout: `examples/README.md` lines 3 and 4 give the clone URL, and the reader called it covered; (5) the constraints bullet shows no imports: the program further down has the `use` lines. None would make a reader fail.

Each reported gap was checked by the lane, not by a second reader. Stopped by rule: verified 0 on a like-for-like repeat (rounds 6, 8 and 9, same prompt), with round 7's leads closed. Verified gaps by round: 3, 2, 3, 1, 2, 0, 0, 0, 0. This is one kind of reader on one kind of task; it says nothing about code that no goal exercised, and nothing was compiled by the readers. The compiled check is `readme-check` (9 doctests at `69f17b9b`). The raw reader reports are kept outside the repository.

## Trials 31 to 34: the seven crate front pages (the `//!` text docs.rs shows), four rounds (2026-12-27), stopped at round 4, not converged

Method: one `general-purpose` reader (Sonnet) per page, shown only that page's text, nothing run, told to list every gap with a kind and a quoted sentence. The seven pages are `ontologicant-core`, `-graph`, `-kinds`, `-identity`, `-constraints`, `-alignment` and `-pack` (`ant-trace` has its own README, trialled in trials 15 to 17). The reader's count is a lead, not a measurement.

| Round | Tree | core | graph | kinds | identity | constraints | pack | alignment | total |
|---|---|---|---|---|---|---|---|---|---|
| 1 | `census-bc2` `4615553` | 8 | 8 | 8 | 9 | 8 | 7 | 7 (suspect, see below) | 55 |
| 2 | `census-docs` `e3588c5` | 7 | 7 | 5 | 6 | 7 | 6 | 5 (rerun) | 43 |
| 3 | `census-docs-r2` `3927426` | 6 | 7 | 6 | 6 | 6 | 5 | 5 | 41 |
| 4 | `census-docs-r2` `1813a6f` | 4 | 6 | 6 | 6 | 5 | 6 | 6 | 39 |

Round 3 by the readers' own kinds: undefined-term 13, unclear-signature 12, no-example 8, other 5, missing-import 3. Alignment rerun of the round-1 page with its whole text: 6.

A fault of mine, owned: the first alignment reader in round 2 was given a page cut at a blank line, so it never saw the example (its count of 6 is void, rerun above), and the round-1 alignment page was cut the same way, so its 7 is suspect. The other six pages were checked to be whole in round 2 (every `//!` line extracted) and in round 3.

Round 1, checked against the page text and code: seven real findings, fixed in `census-docs` (a dependency line on every page and the sibling crates its example imports, an example for core, the alignment note as a link, the constraints crate named on the kinds page, the pack loaders named, `merge` and `split` shown, the `check` wording). Round 2, checked the same way: three real findings, fixed in `census-docs-r2` (the core page cited an internal ruling and date, which the published 0.1.1 `ontologicant-core` page also carries; the graph text-format letters `N` and `A` or `D` were undefined; the alignment page used "Step 2 of the plan" and "SageAnt" without saying what they are). None of those three came back in round 3.

Round 3's 41 leads were read by kind, not one by one against code. They are: a dependency line with no version number (by design: versions are stamped at release and the page says to use one version for every crate); signatures, return types, error types and method lists, which the rustdoc item pages carry and a front page does not repeat; and examples for types the page only lists (`Mereology`, `Vocabulary` and `Closure`, a non-`Equivalent` `Correspondence`, retract and undo, `open_*` loaders). The last group is real depth that the front pages do not give; it is not a failure of the examples that exist, and nothing was added for it.

Round 4 (`census-docs-r2` `1813a6f`, after the round-3 depth edits: examples for the types a page only listed, signature and error-type paragraphs): core 4, graph 6, kinds 6, identity 6, constraints 5, pack 6, alignment 6, total 39 (round 3 was 41). By the readers' own kinds: unclear-signature 16, undefined-term 9, missing-import 6, no-example 4, other 4 (round 3: 12, 13, 3, 8, 5). No-example leads halved (8 to 4) and undefined-term fell (13 to 9), but unclear-signature ROSE (12 to 16) and missing-import doubled (3 to 6): the new examples brought gaps of their own, because they use calls the page does not spell out, and the missing-import count is largely the same version-less dependency line, which one reader files under each kind.

Checked against the page text and code, real and fixed in `census-docs-r3`: the pack page said `Pack::open` belongs to `semanticant-pack` while its example imports `Pack` from `ontologicant_pack` (it is a re-export; now said), the pack page did not name the `LoadError` variants or the `KIND_*` constants for the other two kinds, the constraints page's second example uses `ontologicant-kinds` and its dependency line did not list it, the `Cardinality` field types, the kinds page listed axioms and properties without naming them, the alignment page did not say what a `Side` holds or what `accept` returns, the identity page did not say `EntityId` is a tuple struct over `u64` or what `add_alias` returns, and the graph page did not give the types of `add_relation`'s arguments. Those edits are not re-read by a reader.

The rest are the same classes as round 3 and stay recorded, not fixed: no version number in a dependency line (by design); parameter and return types of methods that the item pages carry; and depth (every `Constraint` variant in an example, every `Property`).

Result: stopped at round 4, not converged; `census-docs-r3` edits not re-read (counts 55, 43, 41, 39; no 0; the stop is by the agreed limit of four rounds). Each reported gap was checked by the lane, not by a second reader. One kind of reader on one kind of page; nothing was compiled by the readers. The compiled checks are the crate doctests (all examples above are doctests), `readme-check` and `scripts/check-docs.sh`.
