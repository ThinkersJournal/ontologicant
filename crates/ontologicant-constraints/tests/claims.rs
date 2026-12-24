// SPDX-License-Identifier: MIT OR Apache-2.0
//! Tests for sentences in the README that no other test asserted.
#![allow(missing_docs)]
use ontologicant_constraints::*;
use ontologicant_graph::{AssertionSource, EntityId, Graph, GraphStore, RelationType};

fn link(g: &mut Graph, a: EntityId, b: EntityId) {
    g.add_relation(
        a,
        RelationType::new("is-a"),
        b,
        AssertionSource::asserted("t"),
    )
    .unwrap();
}

#[test]
fn a_disjointness_reason_names_the_offender_and_the_two_classes_by_id() {
    let mut g = Graph::new();
    let cat = g.add_entity("cat");
    let dog = g.add_entity("dog");
    let tabby = g.add_entity("tabby");
    link(&mut g, tabby, cat);
    link(&mut g, tabby, dog);
    let mut set = ConstraintSet::new();
    set.add(Constraint::Disjoint { a: cat, b: dog });
    let r = set.check(&g, &RelationType::new("is-a")).unwrap();
    let note = &r.violations[0].reasons[0].note;
    assert_eq!(
        note,
        "e2 is of kind e0 and of kind e1, which are declared disjoint"
    );
    for label in ["tabby", "cat", "dog"] {
        assert!(!note.contains(label));
    }
}
