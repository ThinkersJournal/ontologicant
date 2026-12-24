// SPDX-License-Identifier: MIT OR Apache-2.0
//! Tests for README sentences about `Graph::relations` that no other test asserted.
#![allow(missing_docs)]
use ontologicant_graph::{AssertionSource, Graph, GraphStore, RelationType};

#[test]
fn relations_yield_id_from_rtype_to_and_the_source_they_were_asserted_with() {
    let mut g = Graph::new();
    let (a, b) = (g.add_entity("a"), g.add_entity("b"));
    let rt = RelationType::new("r");
    let id = g
        .add_relation(a, rt.clone(), b, AssertionSource::derived("rule-x"))
        .unwrap();
    let all: Vec<_> = g.relations().collect();
    assert_eq!(all.len(), 1);
    let r = all[0];
    assert_eq!(r.id, id);
    assert_eq!((r.from, r.to), (a, b));
    assert_eq!(r.rtype, rt);
    assert_eq!(r.assertion, AssertionSource::derived("rule-x"));
    assert_ne!(r.assertion, AssertionSource::asserted("rule-x"));
}
