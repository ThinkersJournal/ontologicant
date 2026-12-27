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
# README: the semanticant crates are registry dependencies (a version and nothing else), in core and in pack
s=0
for m in crates/ontologicant-core/Cargo.toml crates/ontologicant-pack/Cargo.toml; do
  while IFS= read -r line; do
    s=$((s+1))
    case "$line" in
      *path*|*git*) echo "semanticant dependency is not a registry dependency: $m: $line" >&2; fail=1;;
      *'= "'[0-9]*'"') ;;
      *) echo "semanticant dependency is not a plain version: $m: $line" >&2; fail=1;;
    esac
  done < <(git show ":$m" | grep -E '^semanticant-[a-z]+ *=' || true)
done
[ "$s" -ge 3 ] || { echo "only $s semanticant dependency lines found, expected 3" >&2; fail=1; }
# README: the crates a program needs are the ones listed. First program: the toml block names exactly the ontologicant crates its
# code imports (core comes in with them). Pack program: the pack line lists every other crate the program imports, with the pinned versions.
readme=$(git show :README.md | tr -d '\r')
fence() { printf '%s\n' "$readme" | awk -v want="$1" -v key="$2" '/^```/ { if (inb) { if (hit) { printf "%s", buf; exit } inb=0; buf=""; hit=0; next } inb=1; hit=0; buf=""; if ($0 ~ "^```" want) { ok=1 } else { ok=0 } next } inb && ok { buf = buf $0 "\n"; if (index($0, key)) hit=1 }'; }
toml=$(fence toml 'ontologicant-graph')
first=$(fence rust 'use ontologicant_graph::{AssertionSource, Graph, GraphStore, RelationType};')
[ -n "$toml" ] && [ -n "$first" ] || { echo "README: first-program toml or rust block not found" >&2; fail=1; }
used=$(printf '%s\n' "$first" | grep -oE '^use ontologicant_[a-z]+' | sed 's/use ontologicant_/ontologicant-/' | grep -v '^ontologicant-core$' | sort -u)
listed=$(printf '%s\n' "$toml" | grep -oE '^ontologicant-[a-z]+' | sort -u)
[ -n "$used" ] && [ "$used" = "$listed" ] || { echo "README: first program imports [$(echo $used)] but its toml block lists [$(echo $listed)]" >&2; fail=1; }
pack=$(fence rust 'use ontologicant_pack::{KIND_GRAPH, Pack, graph};')
[ -n "$pack" ] || { echo "README: pack program block not found" >&2; fail=1; }
packline=$(printf '%s\n' "$readme" | grep -E '^- `ontologicant-pack`:.* Add `' | head -1)
[ -n "$packline" ] || { echo "README: the pack line (the one that says what to Add) not found" >&2; fail=1; }
for c in $(printf '%s\n' "$pack" | grep -oE '^use (ontologicant|semanticant)_[a-z]+' | sed 's/use //; s/_/-/' | sort -u | grep -v '^ontologicant-pack$'); do
  case "$packline" in *"\`$c"*) ;; *) echo "README: the pack program imports $c but the pack line does not list it" >&2; fail=1;; esac
done
for c in semanticant-core semanticant-pack; do
  v=$(git show :crates/ontologicant-pack/Cargo.toml | sed -n "s/^$c *= *\"\([0-9.]*\)\".*/\1/p" | head -1)
  case "$packline" in *"$c = \"$v\""*) ;; *) echo "README: the pack line does not give $c = \"$v\" as in Cargo.toml" >&2; fail=1;; esac
done
# README: ontologicant-core comes in with graph and kinds (each depends on it)
for c in graph kinds; do
  git show ":crates/ontologicant-$c/Cargo.toml" | grep -Eq '^ontologicant-core *=' || { echo "README: ontologicant-core comes in with $c, but $c does not depend on it" >&2; fail=1; }
done
# README: "The programs further down need more crates": each program imports exactly the crates its group lists
need_line=$(printf '%s\n' "$readme" | grep -E 'The programs further down need more crates' | head -1 || true)
[ -n "$need_line" ] || { echo "README: the 'programs further down need more crates' sentence not found" >&2; fail=1; }
group_check() {
  blk=$(fence rust "$2")
  [ -n "$blk" ] || { echo "README: the $1 program block not found" >&2; fail=1; return; }
  imp=$(printf '%s\n' "$blk" | grep -oE '^use (ontologicant|semanticant)_[a-z]+' | sed 's/use //; s/_/-/' | sort -u || true)
  lst=$(printf '%s\n' "$need_line" | grep -oE "(^|[ ;])$1, [^;]*" | grep -oE '(ontologicant|semanticant)-[a-z]+' | sort -u || true)
  [ -n "$imp" ] && [ "$imp" = "$lst" ] || { echo "README: the $1 program imports [$(echo $imp)] but the sentence lists [$(echo $lst)]" >&2; fail=1; }
}
group_check identity 'use ontologicant_identity::{AssertionSource, EntityId, IdentityIndex, NormalisedMatcher};'
group_check alignment 'use ontologicant_alignment::{propose, Alignment, GraphName, Ref, Side};'
group_check constraints 'use ontologicant_constraints::{Constraint, ConstraintSet};'
group_check pack 'use ontologicant_pack::{KIND_GRAPH, Pack, graph};'
# README: the alignment bullet says to add graph, identity and core
alline=$(printf '%s\n' "$readme" | grep -E '^- `ontologicant-alignment`: `propose' | head -1 || true)
[ -n "$alline" ] || { echo "README: the alignment bullet not found" >&2; fail=1; }
for c in ontologicant-graph ontologicant-identity ontologicant-core; do
  case "$alline" in *"\`$c\`"*) ;; *) echo "README: the alignment bullet does not list $c" >&2; fail=1;; esac
done
# README: every .md file it names in backticks is a tracked file, and UPGRADING.md covers the ant-trace and semanticant-core types
m=0
for f in $(printf '%s\n' "$readme" | grep -oE '`[A-Za-z0-9_./-]+\.md`' | tr -d '`' | sort -u || true); do
  m=$((m+1))
  git ls-files --error-unmatch -- "$f" >/dev/null 2>&1 || { echo "README names $f but it is not a tracked file" >&2; fail=1; }
done
[ "$m" -ge 2 ] || { echo "only $m .md files named in the README, expected 2 (UPGRADING.md and docs/SPEC-STEP1.md)" >&2; fail=1; }
for w in ant-trace semanticant-core; do
  git show :UPGRADING.md | grep -q -- "$w" || { echo "README sends the reader to UPGRADING.md for the $w types, which does not mention $w" >&2; fail=1; }
done
# ant-trace README: its dependency line is a version the workspace crate satisfies (same 0.minor, patch not above the workspace patch)
atr=$(git show :crates/ant-trace/README.md)
atv=$(printf '%s\n' "$atr" | sed -n 's/^ant-trace = "\([0-9][0-9.]*\)"$/\1/p' || true)
wsv=$(git show :Cargo.toml | sed -n 's/^version = "\([0-9][0-9.]*\)"$/\1/p' | sed -n 1p || true)
if [ -z "$atv" ] || [ -z "$wsv" ]; then echo "ant-trace README dependency line ($atv) or workspace version ($wsv) not found" >&2; fail=1
else
  [ "${atv%.*}" = "${wsv%.*}" ] || { echo "ant-trace README says ant-trace = \"$atv\" but the workspace is $wsv (not the same 0.minor)" >&2; fail=1; }
  [ "${atv##*.}" -le "${wsv##*.}" ] || { echo "ant-trace README says ant-trace = \"$atv\", above the workspace $wsv" >&2; fail=1; }
fi
[ "$n" -ge 16 ] || { echo "only $n sibling dependency lines found, expected 16" >&2; fail=1; }
[ "$fail" -eq 0 ] && echo "readme feature and dependency facts hold"
exit "$fail"
