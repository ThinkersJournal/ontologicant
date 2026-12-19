# ant-trace: design note (draft for comment)

Status: draft 2026-12-17 by the ontologicant lane. Decision it implements: board 690 = "B" (CireSnave, via the PM, 2026-12-17): a tiny `ant-trace` crate that ontologicant, epistemologicant and semanticant depend on, and ontologicant ships as its seven crates. No code is written until this note is merged. Comments to pm-ants.

## What it is for
Three field projects need the same few things and must not each keep a copy: stable identifiers, a provenance record, and a reason trace. `ant-trace` is the one place they live, so a result from one project can be cited by another without conversion.

## The admission rule (the PM's stop condition, made checkable)
A type enters `ant-trace` only if **two different field libraries** use it, and the PR adding it names the second library's file and line. A type that only one library needs stays in that library. If the second user does not exist yet, the type waits.

## Candidates, tested against that rule (updated after the sibling answers, 2026-12-17)
Evidence is the sibling lanes' own reads, relayed by pm-ants and not re-read by me: semanticant (STATUS tq6x3c-151k-9) and epistemologicant at origin/main fda7ca6 (STATUS tq6n0f-10do-9).
| Type | Lives in | Users | Verdict |
|---|---|---|---|
| `Reason`, `Verdict<T>` | `semanticant-core` (`reason.rs:6`, `:36`) | semanticant (6 crates), ontologicant (`ontologicant-core/src/lib.rs:18` re-exports), epistemologicant (`Reason::new` 37 hits, all 7 crates) | **Admitted**: three libraries |
| `EntityId` / `RelationId` (id contract) | `ontologicant-core` | ontologicant only; epistemologicant's ids are caller-chosen generics (0 hits) | **Not admitted**: waits for a second user |
| `AssertionSource`, `Origin` | `ontologicant-core` | ontologicant only (0 hits in epistemologicant) | **Not admitted** |
| `RelationType` | `ontologicant-core` | ontologicant only | Stays |
| `Span` (text offsets) | `semanticant-core` | semanticant only | Stays; see the span catch |
| `semanticant_core::Provenance` (a data pack's licence and credit) | `semanticant-core` | semanticant | Stays out; never shares a name with `AssertionSource` |

So at first `ant-trace` holds `Reason` and `Verdict<T>` only. This narrows board 690's "ids, provenance and reason trace" to what the two-library rule admits today; if CireSnave or the PM wants ids in anyway, that is a decision that overrides the stop condition, not something this note assumes.

### The span catch (semanticant, `reason.rs:10-11`)
`Reason` has a field `span: Option<Span>`, and `Span` is a semanticant-only text-offset type, so moving `Reason` as it is would drag `Span` into `ant-trace` and fail the rule. Option A (my choice, and semanticant's and epistemologicant's recommendation): `ant-trace` owns `Reason`/`Verdict` with a plain byte range `(start, end)` in place of `Span`; `Reason::at` takes `impl Into<ByteRange>` so `Span` converts; `semanticant-core` re-exports the identical types. Breaking only for readers of `reason.span` (semanticant 0.1.x to 0.2.0, one PR, mutation-checked). Option B: keep everything where it is and `ant-trace` stays empty. I choose A: it is the only candidate that passes the rule, and B leaves board 690's answer with nothing in the crate. `ByteRange` then enters `ant-trace` as part of `Reason`; its second user is semanticant's `Span` conversion.

## What it never holds
Graph structure, vocabularies, matching, text or pack formats, licences, anything with an opinion about one field's subject matter. It has no dependencies beyond `std` (serde only behind an optional `json` feature). It has no I/O.

## Versioning
`ant-trace` is a member crate of the OntologicAnt workspace and carries the workspace version (PM, 2026-12-17; no separate repo or lane). Pre-1.0 a breaking change moves the second number, and because all three consumers depend on it, a breaking change forces all three to move together: so it changes rarely, and every breaking change is listed in its `UPGRADING.md` with the three consumers' migration. Consumers depend on the crates.io version, never a path or git source. The name is held by a 0.0.0 placeholder (through the PM).

## Open questions
1. Is a plain `ByteRange` acceptable to semanticant as the span replacement, with `Span` converting into it? (Its STATUS says yes; confirm in its PR.) Blocks: the `Reason` move.
2. When ids or `AssertionSource` gain a second user (a consumer that is not ontologicant), they are proposed by a PR naming that user's file and line.

## Order of work after comments
1. This note merged. 2. epistemologicant and semanticant answer 1 to 3. 3. The `ant-trace` member crate is added as an empty stub first (PM, 2026-12-17; versioned with the OntologicAnt workspace, not a separate repo or lane). 4. `Reason`/`Verdict<T>`/`ByteRange` move in; semanticant-core re-exports them; ontologicant-core and epistemologicant keep importing them through semanticant-core or directly.

— lane: ontologicant
