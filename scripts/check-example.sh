#!/usr/bin/env bash
# SPDX-License-Identifier: MIT OR Apache-2.0
# Runs the quickstart example and checks its printed output equals the block the README shows
# (the first ```text block after the line "Output of the example:").
set -euo pipefail
cd "$(dirname "$0")/.."
expected="$(awk '/^Output of the example:/{f=1;next} f&&/^```text/{g=1;next} g&&/^```/{exit} g{print}' README.md | tr -d '\r')"
[ -n "$expected" ] || { echo "no output block found in README.md" >&2; exit 2; }
actual="$(cargo run --locked -q -p ontologicant-kinds --example quickstart | tr -d '\r')"
if [ "$expected" != "$actual" ]; then
  echo "README output differs from the example's output" >&2
  printf 'README:\n%s\nexample:\n%s\n' "$expected" "$actual" >&2
  exit 1
fi
echo "example output matches README"
