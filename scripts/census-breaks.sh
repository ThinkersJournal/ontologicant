#!/bin/bash
# SPDX-License-Identifier: MIT OR Apache-2.0
# Hand-break census for docs/README-CLAIMS.md: runs in a scratch copy of a commit, never in the checkout.
# Usage: scripts/census-breaks.sh <commit> <result-dir>   (run under build-slot; writes <result-dir>/RESULT.txt)
COMMIT=${1:?commit}; R=${2:?result dir}
mkdir -p "$R"; SC="$R/tree"; rm -rf "${SC:?}"; mkdir -p "$SC"
git archive "$COMMIT" | tar -x -C "$SC" || { echo "archive failed"; exit 2; }
export CARGO_TARGET_DIR="$R/target"
OUT="$R/RESULT.txt"; : > "$OUT"
say() { echo "$*" | tee -a "$OUT"; }
say "commit=$(git rev-parse "$COMMIT") started=$(date -u +%FT%TZ) rustc=$(rustc --version)"
cd "$SC" || exit 2
# git archive stamps files with the commit time, older than the reused target dir: touch every file so cargo rebuilds
find . -type f -exec touch {} +
git init -q . && git add -A >/dev/null 2>&1 || say "scratch git init failed"

edit() { # file old new : assert exactly one anchor, then replace
python -I - "$1" "$2" "$3" <<'P'
import sys
p, old, new = sys.argv[1:4]
s = open(p, encoding='utf-8', newline='').read()
if '\r\n' in s:
    old = old.replace('\n', '\r\n'); new = new.replace('\n', '\r\n')
n = s.count(old)
if n != 1:
    print("ANCHOR COUNT", n, "for", old); sys.exit(3)
open(p, 'w', encoding='utf-8', newline='').write(s.replace(old, new))
P
}

run_tests() { # label, then cargo args; prints exit and failing test names
  local label=$1; shift
  cargo test --locked --all-features --no-fail-fast "$@" > "$R/$label.log" 2>&1
  local rc=$?
  say "  [$label] exit=$rc passed_lines=$(grep -c '^test .* ok$' "$R/$label.log") failed_lines=$(grep -c '^test .* FAILED$' "$R/$label.log")"
  grep -E '^test .* FAILED$' "$R/$label.log" | sed 's/^/    RED: /' | tee -a "$OUT"
  return $rc
}

restore() { cp "$R/orig/$(echo "$1" | tr '/' '_')" "$1"; }
keep() { mkdir -p "$R/orig"; cp "$1" "$R/orig/$(echo "$1" | tr '/' '_')"; }

breakcase() { # id, file, old, new, then cargo args for the red run
  local id=$1 f=$2 old=$3 new=$4; shift 4
  keep "$f"
  say "BREAK $id: $f"
  if ! edit "$f" "$old" "$new"; then say "  ANCHOR FAILED (not applied); break $id invalid"; restore "$f"; return; fi
  say "  applied: $(diff <(cat "$R/orig/$(echo "$f" | tr '/' '_')") "$f" | grep -c '^[<>]') changed diff lines"
  run_tests "break$id" "$@"; say "  break $id result: exit=$? (nonzero = red)"
  restore "$f"
}

if [ -n "$BATCH3" ]; then
  say "== BATCH 3: control, then known-bads =="
  run_tests b3base_identity -p ontologicant-identity || { say "CONTROL RED (identity): stopping"; exit 1; }
  run_tests b3base_alignment -p ontologicant-alignment || { say "CONTROL RED (alignment): stopping"; exit 1; }
  say "  control line: $(grep -E '^test the_readme_signatures_for_apply_undo_same_and_propose_merges_are_the_real_ones \.\.\. ' "$R/b3base_identity.log" | tr -d '\r')"
  say "  control line: $(grep -E '^test json_signatures_and_one_entry_per_correspondence_retracted_ones_kept \.\.\. ' "$R/b3base_alignment.log" | tr -d '\r')"
  I=crates/ontologicant-identity/src/lib.rs
  breakcase K6 $I '        target: OpId,
        why: &str,' '        target: OpId,
        why: &String,' -p ontologicant-identity --test claims
  say "  K6 compiler lines: $(grep -E '^error|^ *--> ' "$R/breakK6.log" | tr -d '\r' | tr '\n' '|')"
  A=crates/ontologicant-alignment/src/lib.rs
  breakcase K7 $A '                .log
                .iter()
                .map(|e| JsonEntry {' '                .log
                .iter()
                .filter(|e| !e.retracted)
                .map(|e| JsonEntry {' -p ontologicant-alignment --test json
  run_tests b3after_identity -p ontologicant-identity; say "  restored identity control exit=$?"
  run_tests b3after_alignment -p ontologicant-alignment; say "  restored alignment control exit=$?"
  say "finished=$(date -u +%FT%TZ)"
  exit 0
fi

if [ -n "$BATCH2" ]; then
  say "== BATCH 2: control, then known-bads =="
  run_tests b2base -p ontologicant-alignment || { say "CONTROL RED: stopping"; exit 1; }
  say "  control line: $(grep -E '^test claims::a_structural_proposal_pairs_the_neighbours_of_an_anchor_and_scores_them \.\.\. ' "$R/b2base.log" | tr -d '\r')"
  bash scripts/check-example.sh > "$R/b2ex0.log" 2>&1; say "  check-example.sh control: exit=$? : $(tr -d '\r' < "$R/b2ex0.log" | tr '\n' ' ')"
  A=crates/ontologicant-alignment/src/lib.rs
  breakcase K4 $A '            if shared > 0 {' '            if shared > 1 {' -p ontologicant-alignment
  breakcase K5 $A 'shared as f64 / (ln.len() + rn.len() - shared) as f64' 'shared as f64 / (ln.len() + rn.len()) as f64' -p ontologicant-alignment
  Q=crates/ontologicant-kinds/examples/quickstart.rs
  keep $Q
  if edit $Q 'AssertionSource::asserted("example")' 'AssertionSource::asserted("exampl")'; then
    bash scripts/check-example.sh > "$R/b2exK3.log" 2>&1; say "  K3 quickstart source name changed (output unchanged): check-example.sh exit=$? (1 = red): $(tr -d '\r' < "$R/b2exK3.log" | head -c 200 | tr '\n' ' ')"
  else say "  K3 anchor failed"; fi
  restore $Q
  bash scripts/check-example.sh > "$R/b2ex9.log" 2>&1; say "  check-example.sh restored control: exit=$?"
  run_tests b2after -p ontologicant-alignment; say "  restored control exit=$?"
  say "finished=$(date -u +%FT%TZ)"
  exit 0
fi

if [ -n "$TESTS" ]; then
  # Tests written for weak rows of docs/README-CLAIMS.md: green control, then one known-bad each, red by name.
  say "== NEW TESTS: control, then known-bads =="
  run_tests tbase -p ontologicant-constraints || { say "CONTROL RED: stopping"; exit 1; }
  for t in json_names_every_kind_in_kebab_case_and_round_trips_all_seven from_text_rejects_a_wrong_field_count_for_every_kind_and_names_the_one_based_line; do
    say "  control line: $(grep -E "^test $t \.\.\. " "$R/tbase.log" | tr -d '\r')"
  done
  C=crates/ontologicant-constraints/src/lib.rs
  breakcase K1 $C '#[cfg_attr(feature = "json", serde(rename_all = "kebab-case"))]' '#[cfg_attr(feature = "json", serde(rename_all = "snake_case"))]' -p ontologicant-constraints
  breakcase K2 $C '                line: n + 1,' '                line: n,' -p ontologicant-constraints
  run_tests tcontrol_after -p ontologicant-constraints; say "  restored control exit=$?"
  say "finished=$(date -u +%FT%TZ)"
  exit 0
fi

if [ -n "$NARROW" ]; then
  # Narrow variants of break 3 (one comparison, not a blunt a == b), and the examples under breaks 1 and 2.
  say "== NARROW BREAK 3 CANDIDATES (control first) =="
  run_tests nbase_alignment -p ontologicant-alignment || { say "CONTROL RED: stopping"; exit 1; }
  A=crates/ontologicant-alignment/src/lib.rs
  OLD='        reached.contains(b)
    }

    /// Whether `a` is strictly broader'
  breakcase N1 $A "$OLD" '        reached.contains(b) || self.equivalents(a).contains(b)
    }

    /// Whether `a` is strictly broader' -p ontologicant-alignment
  breakcase N3 $A "$OLD" '        reached.contains(b) || (a == b && reached.is_empty())
    }

    /// Whether `a` is strictly broader' -p ontologicant-alignment
  say "== EXAMPLES (control must be 0 and include is_a_reason; breaks 1 and 2 must exit 1) =="
  bash scripts/check-examples.sh > "$R/nex0.log" 2>&1; say "  check-examples control: exit=$? : $(tr -d '\r' < "$R/nex0.log" | tr '\n' ' ')"
  for spec in "1|crates/ontologicant-kinds/src/taxonomy.rs|format!(\"{a} is below {b} via {}\", chain.join(\" -> \"))|format!(\"{a} below {b} via {}\", chain.join(\" -> \"))" "2|crates/ontologicant-constraints/src/lib.rs|which are declared disjoint|which are disjoint"; do
    IFS='|' read -r id f old new <<<"$spec"
    keep "$f"; if edit "$f" "$old" "$new"; then
      bash scripts/check-examples.sh > "$R/nex$id.log" 2>&1; say "  check-examples under break $id: exit=$? (1 = red); differing: $(grep -o 'example [a-z_]*: output differs' "$R/nex$id.log" | tr '\n' ' ')"
    else say "  anchor failed for break $id"; fi
    restore "$f"
  done
  bash scripts/check-examples.sh > "$R/nex9.log" 2>&1; say "  check-examples restored control: exit=$?"
  say "finished=$(date -u +%FT%TZ)"
  exit 0
fi

say "== BASELINE (clean control, must be 0) =="
run_tests base_kinds -p ontologicant-kinds; b1=$?
run_tests base_constraints -p ontologicant-constraints; b2=$?
run_tests base_alignment -p ontologicant-alignment; b3=$?
run_tests base_core_graph -p ontologicant-core -p ontologicant-graph; b4=$?
say "baseline exits: kinds=$b1 constraints=$b2 alignment=$b3 core_graph=$b4"
if [ $b1 -ne 0 ] || [ $b2 -ne 0 ] || [ $b3 -ne 0 ] || [ $b4 -ne 0 ]; then say "BASELINE NOT GREEN: breaks not run"; exit 1; fi

say "== FIVE CLAIM BREAKS =="
if [ -z "$REST" ]; then
breakcase 1 crates/ontologicant-kinds/src/taxonomy.rs 'format!("{a} is below {b} via {}", chain.join(" -> "))' 'format!("{a} below {b} via {}", chain.join(" -> "))' -p ontologicant-kinds
breakcase 2 crates/ontologicant-constraints/src/lib.rs 'which are declared disjoint' 'which are disjoint' -p ontologicant-constraints
fi
breakcase 3 crates/ontologicant-alignment/src/lib.rs '        reached.contains(b)
    }

    /// Whether `a` is strictly broader' '        reached.contains(b) || a == b
    }

    /// Whether `a` is strictly broader' -p ontologicant-alignment
breakcase 4 crates/ontologicant-kinds/src/mereology.rs '    pub fn none() -> Self {
        Self::default()' '    pub fn none() -> Self {
        Self::default().with(Axiom::WeakSupplementation)' -p ontologicant-kinds
breakcase 5 crates/ontologicant-core/src/lib.rs '    EntityId,
    "e"' '    EntityId,
    "E"' -p ontologicant-core -p ontologicant-graph -p ontologicant-kinds

say "== EXAMPLE SCRIPT under breaks 1 and 2 (check-examples.sh must exit 1) =="
for spec in "1|crates/ontologicant-kinds/src/taxonomy.rs|format!(\"{a} is below {b} via {}\", chain.join(\" -> \"))|format!(\"{a} below {b} via {}\", chain.join(\" -> \"))" "2|crates/ontologicant-constraints/src/lib.rs|which are declared disjoint|which are disjoint"; do
  IFS='|' read -r id f old new <<<"$spec"
  keep "$f"; if edit "$f" "$old" "$new"; then
    bash scripts/check-examples.sh > "$R/ex$id.log" 2>&1; say "  check-examples under break $id: exit=$? (1 = red)"
  else say "  anchor failed for break $id example run"; fi
  restore "$f"
done
bash scripts/check-examples.sh > "$R/ex0.log" 2>&1; say "  check-examples restored control: exit=$? (0 = green)"

if [ -z "$REST" ]; then
say "== CARDINALITY (item 70) =="
run_tests card_base -p ontologicant-constraints --test claims cardinality_bounds_are_inclusive_on_both_sides_and_one_outside_fails; say "  green baseline exit above"
F=crates/ontologicant-constraints/src/lib.rs
breakcase C1 $F 'n < u64::from(min)' 'n <= u64::from(min)' -p ontologicant-constraints --test claims cardinality_bounds_are_inclusive_on_both_sides_and_one_outside_fails
breakcase C2 $F 'n > u64::from(m)' 'n >= u64::from(m)' -p ontologicant-constraints --test claims cardinality_bounds_are_inclusive_on_both_sides_and_one_outside_fails

say "== COMPILE_FAIL CODE ENFORCEMENT (stable rustdoc) =="
CF="$R/cf"; rm -rf "${CF:?}"; mkdir -p "$CF/src"
cat > "$CF/Cargo.toml" <<'T'
[package]
name = "cf"
version = "0.0.0"
edition = "2024"
T
cat > "$CF/src/lib.rs" <<'T'
//! ```compile_fail,E0596
//! let v = vec![1]; v.push(2);
//! ```
//! ```compile_fail,E0599
//! struct S; S.nothing();
//! ```
//! ```compile_fail,E0596
//! let x: u8 = undefined_name;
//! ```
//! ```compile_fail,E0599
//! let x: u8 = "text";
//! ```
T
( cd "$CF" && cargo test --doc > "$R/cf.log" 2>&1; say "  cf doctests exit=$? ; lines: $(grep -E '^test .* (ok|FAILED)$' "$R/cf.log" | sed 's/^/\n    /' | tr -d '\r')" )
say "  expected if codes ARE enforced: the two real-code doctests ok, the two wrong-code doctests FAILED; if all four ok, stable rustdoc does not enforce the code"
fi
say "finished=$(date -u +%FT%TZ)"
