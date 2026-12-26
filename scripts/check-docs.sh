#!/usr/bin/env bash
# SPDX-License-Identifier: MIT OR Apache-2.0
# docs.rs readiness: builds the docs of every crate on its own (as docs.rs does), once with default features and once
# with all features, with `--cfg docsrs` set and every rustdoc warning (broken intra-doc links included) an error.
set -uo pipefail
cd "$(dirname "$0")/.."
export RUSTDOCFLAGS='--cfg docsrs -D warnings'
n=0
status=0
while IFS= read -r toml; do
  crate="$(basename "$(dirname "$toml")")"
  cargo doc --locked -q --no-deps -p "$crate" || { echo "docs of $crate (default features) failed" >&2; status=1; }
  cargo doc --locked -q --no-deps --all-features -p "$crate" || { echo "docs of $crate (all features) failed" >&2; status=1; }
  n=$((n+1))
done < <(git ls-files 'crates/*/Cargo.toml')
[ "$n" -gt 0 ] || { echo "no crates found" >&2; exit 2; }
[ "$status" -eq 0 ] && echo "docs of $n crates build with no warnings"
exit "$status"
