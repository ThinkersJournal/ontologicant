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
