// SPDX-License-Identifier: MIT OR Apache-2.0
//! Tests for sentences in the README that no other test asserted.
#![allow(missing_docs)]
use ontologicant_core::{AssertionSource, EntityId};
use ontologicant_identity::*;

fn src() -> AssertionSource {
    AssertionSource::asserted("test")
}

#[test]
fn apply_returns_the_op_id_that_undo_then_takes_back() {
    let mut id = IdentityIndex::new();
    id.add_alias(EntityId(1), "cat", src());
    id.add_alias(EntityId(2), "cat", src());
    let p = id.propose_merges(&ExactMatcher);
    let op = id.apply(&p[0], src()).unwrap();
    assert!(id.same(EntityId(1), EntityId(2)));
    let undone = id.undo(op, "mistake", src()).unwrap();
    assert_ne!(op, undone);
    assert!(!id.same(EntityId(1), EntityId(2)));
}

#[test]
fn the_readme_signatures_for_apply_undo_same_and_propose_merges_are_the_real_ones() {
    // The README's identity bullet states these signatures in prose, which nothing compiles; this does.
    let _apply: fn(
        &mut IdentityIndex,
        &MergeProposal,
        AssertionSource,
    ) -> Result<OpId, IdentityError> = IdentityIndex::apply;
    let _undo: fn(&mut IdentityIndex, OpId, &str, AssertionSource) -> Result<OpId, IdentityError> =
        IdentityIndex::undo;
    let _same: fn(&IdentityIndex, EntityId, EntityId) -> bool = IdentityIndex::same;
    let _propose: fn(&IdentityIndex, &dyn Matcher) -> Vec<MergeProposal> =
        IdentityIndex::propose_merges;
    let _unit: &dyn Matcher = &NormalisedMatcher; // a unit struct: written `&NormalisedMatcher`
}
