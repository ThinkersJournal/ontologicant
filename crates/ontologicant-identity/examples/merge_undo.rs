// SPDX-License-Identifier: MIT OR Apache-2.0
//! Propose, apply and undo a merge; the log is append-only. CI runs this and checks its output against
//! `merge_undo.expected`.

use ontologicant_identity::{AssertionSource, EntityId, IdentityIndex, NormalisedMatcher};

fn main() {
    let (a, b) = (EntityId(0), EntityId(1));
    let mut ix = IdentityIndex::new();
    ix.add_alias(a, "Cat", AssertionSource::asserted("example"));
    ix.add_alias(b, "cat", AssertionSource::asserted("example"));
    let proposals = ix.propose_merges(&NormalisedMatcher);
    println!(
        "proposals: {}; same before: {}",
        proposals.len(),
        ix.same(a, b)
    );
    let op = ix
        .apply(&proposals[0], AssertionSource::asserted("reviewer"))
        .unwrap();
    println!("same after apply: {}", ix.same(a, b));
    ix.undo(op, "second thoughts", AssertionSource::asserted("reviewer"))
        .unwrap();
    println!(
        "same after undo: {}; log length: {}",
        ix.same(a, b),
        ix.log().len()
    );
}
