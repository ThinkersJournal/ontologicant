<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ant-trace: first-publish checklist

Nothing is published. Publishing is the PM's act and needs CireSnave's word; the first publish of a new name needs `cargo publish --allow-new`. Read at the commit named in "Evidence".

| Check | State | Evidence |
|---|---|---|
| Name free on crates.io | `ant-trace` and the seven `ontologicant-*` names were absent on 2026-12-20 | PM read of crates.io, 2026-12-20 |
| Description is neutral and accurate | yes: "Shared substrate of the Ant field projects: the reason trace (Reason, Verdict and ByteRange)" | `crates/ant-trace/Cargo.toml` |
| Licence files and notices | MIT OR Apache-2.0 files in the crate; credit for the copied `Reason`/`Verdict` kept (semanticant contributors, semanticant main 4bcb9c9d680c) | `crates/ant-trace/` |
| README works for a cold reader | yes: trial 1, README only, four tasks; gaps fixed; example is a doctest | `docs/FRESH-EYES-TRIAL.md` |
| Tests | 7 integration tests and 1 doctest pass; fmt and clippy clean | CI on the PR |
| Mutation check | range.rs run queued; reason.rs after it; result goes in `docs/MUTATION-RECORD.md` | see that file |
| Package dry run | `cargo package --workspace --locked` packaged and verified all eight at 0.0.10 (exit 0, 2026-12-20, branch head 4dd9585); order cargo used: ant-trace, core, graph, identity, alignment, kinds, constraints, pack | build-slot run |
| Version | the workspace version at the merge commit (one number per project) | PM allocates |
| Tag | annotated `v<version>` on the published commit | `tools/tag-release.sh` |

Publish order (PM, relayed 2026-12-20): `ant-trace` first, then semanticant 0.2.0 (its own READY), then the seven `ontologicant-*` crates in the order their dependencies require, each first publish with `--allow-new`. The PM publishes, on its go only.

No ontologicant crate depends on `ant-trace` at 0.0.10: `Verdict` and `Reason` come from `semanticant-core`. The dependency arrives through semanticant 0.2.0, and the seven take it transitively in a later minor release.
