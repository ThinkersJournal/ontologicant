# Upgrading

Pre-1.0: a breaking change moves the second number (0.5.x to 0.6.0). 0.1.1 is the first published version of every crate here (crates.io read 2026-12-25), so there is nothing to upgrade from yet. Each breaking change is recorded here when it ships; until then see `CHANGELOG.md`.

Known API shapes that will change before the next release:
- `GraphName` in `ontologicant-alignment` is a validated string until SageAnt fixes cross-graph addressing.
- Shared types: board 690 = B put them in `ant-trace` (see below and `docs/ANT-TRACE-DESIGN-NOTE.md`).

## ant-trace gains `Reason`, `Verdict` and `ByteRange` (unreleased)
Migration for the three consumers (board 690 = B):
- **semanticant**: `semanticant-core` re-exports `ant_trace::{Reason, Verdict}`; `Reason.span` becomes `Option<ByteRange>` (breaking for readers of `reason.span`: use `.start()` / `.end()`), and `Span` converts into `ByteRange`. semanticant 0.1.x to 0.2.0. Depend on the crates.io `ant-trace`, never a path or git source.
- **ontologicant**: no change while `ontologicant-core` re-exports `semanticant_core::{Reason, Verdict}`.
- **epistemologicant**: no change while it imports them through `semanticant-core`; it may depend on `ant-trace` directly.
