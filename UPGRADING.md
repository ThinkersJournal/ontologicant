# Upgrading

Pre-1.0: a breaking change moves the second number (0.5.x to 0.6.0). No version has been published except the `ontologicant` 0.0.0 placeholder, so there is nothing to upgrade from yet. Each breaking change is recorded here when it ships; until then see `CHANGELOG.md`.

Known API shapes that will change before a first release:
- `GraphName` in `ontologicant-alignment` is a validated string until SageAnt fixes cross-graph addressing.
- Where the shared types (ids, provenance, reason trace) live is undecided; see `ROADMAP.md`.
