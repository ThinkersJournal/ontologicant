# ant-trace: design note (draft for comment)

Status: draft 2026-12-17 by the ontologicant lane. Decision it implements: board 690 = "B" (CireSnave, via the PM, 2026-12-17): a tiny `ant-trace` crate that ontologicant, epistemologicant and semanticant depend on, and ontologicant ships as its seven crates. No code is written until this note is merged. Comments to pm-ants.

## What it is for
Three field projects need the same few things and must not each keep a copy: stable identifiers, a provenance record, and a reason trace. `ant-trace` is the one place they live, so a result from one project can be cited by another without conversion.

## The admission rule (the PM's stop condition, made checkable)
A type enters `ant-trace` only if **two different field libraries** use it, and the PR adding it names the second library's file and line. A type that only one library needs stays in that library. If the second user does not exist yet, the type waits.

## Candidates, tested against that rule
| Type (today) | Lives in | Second user | Verdict |
|---|---|---|---|
| `Reason`, `Verdict<T>` (reason trace) | `semanticant-core` (PM ruling 2026-11-18) | ontologicant re-exports it today; epistemologicant per its seed spec | Fits, but see open question 1 |
| `EntityId` / `RelationId` | `ontologicant-core` | epistemologicant needs stable ids for what a claim is about **[unverified: its spec is not read]** | Candidate for the id *contract* (u64, never reused, `e<n>` text form), not for graph meaning |
| `AssertionSource`, `Origin` (where one assertion came from, asserted or derived) | `ontologicant-core` | epistemologicant evidence records **[unverified]** | Candidate |
| `RelationType` | `ontologicant-core` | none | Stays in ontologicant |
| `Span` | `semanticant-core` | none (text offsets) | Stays in semanticant |
| `semanticant_core::Provenance` (licence and credit of a data pack) | `semanticant-core` | none | Stays in semanticant; **never** shares a name with `AssertionSource` |
| `Manifest`, `LangTag`, graph, matchers, text forms | various | none | Stay out |

## What it never holds
Graph structure, vocabularies, matching, text or pack formats, licences, anything with an opinion about one field's subject matter. It has no dependencies beyond `std` (serde only behind an optional `json` feature). It has no I/O.

## Versioning
`ant-trace` is its own project with its own number (the one-number rule applies inside it; it does not track any field project's number). Pre-1.0 a breaking change moves the second number, and because all three consumers depend on it, a breaking change forces all three to move together: so it changes rarely, and every breaking change is listed in its `UPGRADING.md` with the three consumers' migration. Consumers depend on the crates.io version, never a path or git source. The name is held by a 0.0.0 placeholder (through the PM).

## Open questions (each blocks the code it names)
1. **Reason trace already lives in `semanticant-core`.** Moving `Reason`/`Verdict` to `ant-trace` is a breaking change for semanticant and everything importing them; leaving them means `ant-trace` holds no reason trace and the board answer needs a note. Options: (a) `ant-trace` owns them and `semanticant-core` re-exports (semanticant lane breaks once); (b) they stay, `ant-trace` holds only ids and provenance. Recommend (a) if the semanticant lane agrees, since the PM said "ids, provenance, reason trace". Blocks: any `Reason` code.
2. **Does epistemologicant really use ids and `AssertionSource`?** Its spec must name the file and line. Blocks: moving those two.
3. **Is `Origin` (asserted/derived) enough provenance for evidence?** Epistemologicant may need more fields. Blocks: freezing `AssertionSource`.

## Order of work after comments
1. This note merged. 2. epistemologicant and semanticant answer 1 to 3. 3. `ant-trace` 0.0.1 with only the types that pass the rule. 4. ontologicant swaps its copies for the dependency (re-exporting nothing under a second name).

— lane: ontologicant
