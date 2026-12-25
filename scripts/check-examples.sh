#!/usr/bin/env bash
# SPDX-License-Identifier: MIT OR Apache-2.0
# Runs every examples/<name>.rs that has an examples/<name>.expected beside it and checks its printed output equals
# that file. The files come from `git ls-files`, so a stray file on disk is not run.
set -euo pipefail
cd "$(dirname "$0")/.."
n=0
status=0
while IFS= read -r exp; do
  dir="$(dirname "$exp")"; name="$(basename "$exp" .expected)"; crate="$(basename "$(dirname "$dir")")"
  [ -f "$dir/$name.rs" ] || { echo "$exp has no $name.rs beside it" >&2; status=1; continue; }
  expected="$(tr -d '\r' < "$exp")"
  actual="$(cargo run --locked -q --all-features -p "$crate" --example "$name" | tr -d '\r')"
  n=$((n+1))
  if [ "$expected" != "$actual" ]; then
    echo "$crate example $name: output differs from $exp" >&2
    printf 'expected:\n%s\nactual:\n%s\n' "$expected" "$actual" >&2
    status=1
  fi
done < <(git ls-files 'crates/*/examples/*.expected')
[ "$n" -gt 0 ] || { echo "no .expected files found" >&2; exit 2; }
[ "$status" -eq 0 ] && echo "all $n examples match their expected output"
exit "$status"
