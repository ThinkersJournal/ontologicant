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
# The program itself must be the README's program, not just print the same line: compare the README's first ```rust
# block (after "Put the program below") with the example's `use` lines and the body of main, ignoring whitespace,
# comments and rustfmt's trailing commas.
squash() { sed 's#//.*$##' | tr -d ' \t\r\n' | sed 's/,)/)/g'; }
readme_code="$(awk '/Put the program below/{f=1;next} f&&/^```rust/{g=1;next} g&&/^```/{exit} g{print}' README.md | squash)"
example_code="$(sed -n '/^use /,$p' crates/ontologicant-kinds/examples/quickstart.rs | squash | sed -e 's/fnmain(){//' -e 's/}$//')"
[ -n "$readme_code" ] || { echo "no program block found in README.md" >&2; exit 2; }
if [ "$readme_code" != "$example_code" ]; then
  echo "README program differs from crates/ontologicant-kinds/examples/quickstart.rs" >&2
  printf 'README:\n%s\nexample:\n%s\n' "$readme_code" "$example_code" >&2
  exit 1
fi
echo "example program and output match README"
