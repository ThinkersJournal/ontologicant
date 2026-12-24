# Step 2 design note: alignment (a note, not a spec)

Status: draft by the ontologicant lane, 2026-11-19, against branch `day3-identity` (identity, constraints, json and petgraph features built).
Nothing here is implemented. Items marked **[unverified]** are guesses to confirm; the SageAnt "X4 and X5" text named in
`SPEC-STEP1.md` section 4 does not exist yet (see 3a), so cross-graph addressing stays the biggest unknown.

## 1. What alignment means here

Identity (`ontologicant-identity`) answers "are these two entities in one graph the same?". Alignment answers the same question
**across two graphs or vocabularies**, plus a second one identity never asks: "does relation type R in graph A correspond to relation
type S in graph B, and kind K to kind L?" (Shvaiko and Euzenat's survey, see the source note in section 6, call the result an alignment: a set of
correspondences, each with a relation and, often, a confidence.)

## 2. Proposed shape (built on what exists)

- `Correspondence { left: Ref, right: Ref, relation: Equivalent | Narrower | Broader | Disjoint, score: f64, reasons: Vec<Reason> }`.
  Same discipline as `MergeProposal`: **a correspondence is a proposal with reasons; accepting one is a separate, logged step.**
- `Ref` names a thing in a named graph: `(GraphName, EntityId)` for entities, `(GraphName, RelationType)` for relation types.
  Entity ids are only unique within one graph, so a cross-graph reference needs the graph name. **[unverified]** whether SageAnt's
  X4/X5 already fixes such a scheme; if so, adopt it rather than invent one.
- Matching reuses the `Matcher` trait from the identity crate unchanged (exact, normalised; fuzzy or model matchers stay optional
  escalations). Alignment adds *structural* matchers on top, which need only the graph and taxonomy we already have:
  shared neighbours, shared ancestors in the taxonomy, equal relation-type usage.
- An accepted alignment is data (a text form and the `json` feature, like the other crates), with an append-only log and undo, as in
  `IdentityIndex`. **[unverified]** whether it should reuse that log type or stay separate; reuse is attractive but couples two crates.
- Consistency: an alignment can be checked against both graphs' constraints (`ConstraintSet::check`), e.g. `Equivalent` between
  two kinds that one graph declares `Disjoint` with an ancestor of the other is a violation with a reason trace.

## 3. Open questions

1. Does anything downstream need `Narrower`/`Broader`/`Disjoint`, or only `Equivalent`? (AnalysAnt's lens text names "how they relate"
   within one graph; it does not mention cross-graph alignment.) If only `Equivalent` is needed, alignment is mostly identity with a
   graph name on each side, and Step 2 should be that small.
2. Where does the graph-name scheme live? Core (all tools share it), or a new `-alignment` crate that owns it?
3. Does the result of accepting a correspondence feed back into identity (merge across graphs) or stay a separate overlay? Overlay is
   safer: it never mutates either graph, and it can be undone by deleting the overlay.

## 3a. Answer received: SageAnt X4/X5 (2026-11-20)

Source: the pm-ants lane relaying SageAnt, 2026-11-20 (SageAnt ROADMAP rows X4/X5; `docs/PROPOSAL-expansion-2026-11-18.md` item 3).

- **No X4/X5 design text exists.** Both rows are Phase 2, planned and not started; a design note follows only after X1-X3.
- X4: a link target is another graph plus a chunk, addressed by (graph id, chunk id, version, content hash); an untrusted stub.
- X5: a chunk version referenced from a shared collection under existing grants.
- SageAnt specifies **no alignment**. Its reading, stated as not a decision: only "same chunk in two graphs" (equal content hash at a version) means `Equivalent`, at most.

Consequence: question 1 below is answered for now as **`Equivalent` only**, with the graph-name scheme swappable until X4 fixes an address.

## 4. Not proposed

No model or learned component in core, no SPARQL, no OWL reasoner (as in `SPEC-STEP1.md` section 2 non-goals). `oxrdf` and `fastobo`
are named there as adapter candidates for importing existing ontologies; they are not needed to design alignment itself.

## 5. Recommendation (superseded 2026-11-20: built)

`ontologicant-alignment` implements the Equivalent-only first step below (0.0.4); Narrower, Broader and Disjoint were added after (section 6). The text that follows is the original recommendation.

Wait for answers to question 1 and for the X4/X5 text before writing code. The smallest useful first step, if a consumer asks, is
`Equivalent`-only alignment over `(GraphName, EntityId)` pairs reusing `Matcher`, `MergeProposal`-style proposals and the text/json forms.

## 6. Row 5: Narrower, Broader and Disjoint (designed 2026-12-22, before the code)

Why now: ROADMAP row 5 used to wait for a consumer to ask; demand orders the work, not whether it is done (portfolio rule 6.31).

**Meaning, for a `Correspondence { left, right, relation }` accepted into an `Alignment`:**
- `Equivalent`: left and right are the same thing. Symmetric and transitive (unchanged).
- `Narrower`: left is strictly narrower than right: everything that is left is also right, and not the reverse (left is a kind of right).
- `Broader`: left is strictly broader than right. `Broader(a, b)` and `Narrower(b, a)` say the same thing; the alignment stores what was accepted and reads both ways, so **`Narrower(a, b)` implies `Broader(b, a)`**, and the query `narrower(a, b)` / `broader(b, a)` agree.
- `Disjoint`: nothing is both left and right. Symmetric: `Disjoint(a, b)` is `Disjoint(b, a)`.

**Queries, over live (accepted, not retracted) entries only:** `Alignment::narrower(&a, &b)`, `broader(&a, &b)`, `disjoint(&a, &b)`; `equivalents` and `equivalent` read **only** `Equivalent` entries, so a `Narrower` never makes two things equivalent.
- `narrower` is strict and transitive, and it moves through equivalence: if a is narrower than b and b is equivalent to c, then a is narrower than c. No thing is narrower than itself or than something equivalent to it.
- `disjoint(a, b)` holds when some live `Disjoint(x, y)` (either way round) has a at or below x and b at or below y, where "at or below" is the same thing, equivalent, or narrower. Disjointness is inherited downwards, never upwards: the broader class of a disjoint class is not disjoint from the other.
- One live entry per pair (either direction), whatever its relation: accepting a second relation for a pair is `AlreadyAccepted`, as now. Retract the first to change it.
- A `Narrower` or `Broader` that would make a thing narrower than itself (the pair already goes the other way, directly or through equivalence) is refused with `AlignError::NarrowerCycle`.
- Not checked here: a `Disjoint` that contradicts an `Equivalent` or `Narrower` elsewhere in the same alignment (for example `Disjoint(a, b)` and `Narrower(a, b)` via a third graph). Checking an alignment against the constraints of both graphs is the later step this note already names.

**Proposals stay `Equivalent` only.** Names say "same" or "not the same"; nothing in a name says narrower, broader or disjoint, so `propose` and `propose_structural` are unchanged, and the other three relations come from a person or a tool that builds a `Correspondence` and calls `accept` (the score is the caller's confidence).

**Forms.** The text line gains a relation field after the right entity (`equivalent`, `narrower`, `broader`, `disjoint`); a line without it (the form 0.0.13 wrote) reads as `Equivalent`. The JSON entry gains `"relation"`, absent meaning `equivalent`; `version` stays 1.

**Compatibility.** `Relation` is already `#[non_exhaustive]`, so its new variants do not break callers. Two things **are** breaking for downstream code on 0.0.x (the gate treats that as the 0.n minor): `Entry` (all fields public) gains `relation`, and `AlignError` (not `non_exhaustive`) gains `NarrowerCycle`.

**Source for the vocabulary (read 2026-12-23).** P. Shvaiko and J. Euzenat, "Ontology matching: state of the art and future challenges", IEEE Transactions on Knowledge and Data Engineering. The copy read is a preprint whose running header says "VOL. X, NO. X, JANUARY 201X"; I did not verify the final volume, pages or year. Fetched from `http://www.dit.unitn.it/~p2p/RelatedWork/Matching/SurveyOMtkde_SE.pdf` (a University of Trento related-work page: that is not proof the authors posted it themselves, and the host's HTTPS certificate failed, so it was read over plain HTTP, as data). **No copyright or licence line is printed on it**; nothing is copied into this repository, only paraphrased with page references. This is the authors' survey, **not the book** *Ontology Matching* (Euzenat and Shvaiko), which has not been read.
What it supports (its own page numbers, section 2.2 "Problem statement"): an alignment is a set of correspondences between entities of the matched ontologies (p. 3); a correspondence is a 4-tuple of an identifier, two entities and a relation r that holds between them (p. 3); the relations it names are equivalence, "more general", and disjointness, and its example reads Person as "less general" than Human in the other ontology (pp. 2 to 3); correspondences carry metadata, and a confidence in the correspondence, typically in the range [0, 1], is the one it calls frequently used, a higher confidence meaning a higher likelihood that the relation holds (p. 3).
What this note defines itself and the survey does not say: the read-both-ways rule (`Narrower(a, b)` is `Broader(b, a)`), that `Disjoint` is inherited by narrower things and not broader ones, that `narrower` is transitive and passes through equivalence, the refusal of a narrower cycle, one live relation per pair, and a score in the half-open interval (0, 1], which differs from the survey's closed [0, 1] (0 is not a correspondence here). These are own definitions.
