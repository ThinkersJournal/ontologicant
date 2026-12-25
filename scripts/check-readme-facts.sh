#!/usr/bin/env bash
# SPDX-License-Identifier: MIT OR Apache-2.0
# Checks three README sentences about features and dependencies by reading the tracked manifests and sources.
# Every check has a positive control: the same grep must find the thing in a crate where it is present.
set -euo pipefail
cd "$(dirname "$0")/.."
fail=0
has()  { git ls-files -z -- "$2" | xargs -0 grep -Eq -- "$1"; }
need() { if has "$1" "$2"; then :; else echo "MISSING: $3" >&2; fail=1; fi; }
none() { if has "$1" "$2"; then echo "PRESENT but README says not: $3" >&2; fail=1; fi; }
# controls: the patterns do find what they look for where it exists
need '^json = ' crates/ontologicant-graph/Cargo.toml "control: graph has a json feature"
need 'pub fn to_json' crates/ontologicant-graph/src/lib.rs "control: graph has to_json"
need 'ontologicant-core' crates/ontologicant-graph/Cargo.toml "control: manifests name sibling crates"
# README: kinds and pack have no json feature
none '^json[ ]*=' crates/ontologicant-kinds/Cargo.toml "kinds has a json feature"
none '^json[ ]*=' crates/ontologicant-pack/Cargo.toml "pack has a json feature"
# README: core's json feature only adds serde derives
need '^json = \["dep:serde"\]' crates/ontologicant-core/Cargo.toml "core json feature is exactly dep:serde"
none 'fn (to|from)_json' 'crates/ontologicant-core/src/*.rs' "core has to_json/from_json"
need 'cfg_attr\(feature = "json"' 'crates/ontologicant-core/src/*.rs' "core derives serde under the json feature"
# README: the ontologicant crates do not use ant-trace yet
for m in $(git ls-files 'crates/ontologicant-*/Cargo.toml'); do
  if grep -q 'ant-trace' "$m"; then echo "PRESENT but README says not: $m names ant-trace" >&2; fail=1; fi
done
# README: the crates pin each other by exact version (so packaged archives need a [patch] entry)
n=0
for m in $(git ls-files 'crates/ontologicant-*/Cargo.toml'); do
  while IFS= read -r line; do
    n=$((n+1))
    case "$line" in *'version = "='*) ;; *) echo "not an exact pin: $m: $line" >&2; fail=1;; esac
  done < <(grep -E '^ontologicant-[a-z]+ *=' "$m" || true)
done
[ "$n" -ge 14 ] || { echo "only $n sibling dependency lines found, expected 14" >&2; fail=1; }
[ "$fail" -eq 0 ] && echo "readme feature and dependency facts hold"
exit "$fail"
