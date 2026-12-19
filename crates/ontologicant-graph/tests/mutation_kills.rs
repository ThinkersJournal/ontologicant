// SPDX-License-Identifier: MIT OR Apache-2.0
#![allow(missing_docs)]
use ontologicant_graph::{
    AssertionSource, EntityId, Graph, GraphError, GraphStore, RelationId, RelationType,
};

#[test]
fn graph_error_display_is_exact() {
    assert_eq!(
        GraphError::NoSuchEntity(EntityId(3)).to_string(),
        "no such entity e3"
    );
    assert_eq!(
        GraphError::NoSuchRelation(RelationId(4)).to_string(),
        "no such relation r4"
    );
    assert_eq!(
        GraphError::Parse {
            line: 2,
            message: "bad".into()
        }
        .to_string(),
        "line 2: bad"
    );
    assert_eq!(GraphError::Json("x".into()).to_string(), "json: x");
}

#[test]
fn relations_lists_all_and_relations_of_type_filters() {
    let mut g = Graph::new();
    let (a, b) = (g.add_entity("a"), g.add_entity("b"));
    let src = AssertionSource::asserted("t");
    let r1 = g
        .add_relation(a, RelationType::new("x"), b, src.clone())
        .unwrap();
    let r2 = g
        .add_relation(b, RelationType::new("y"), a, src.clone())
        .unwrap();
    let r3 = g.add_relation(a, RelationType::new("x"), a, src).unwrap();
    let all: Vec<RelationId> = g.relations().map(|r| r.id).collect();
    assert_eq!(all, vec![r1, r2, r3]);
    let x = RelationType::new("x");
    let of_x: Vec<RelationId> = g.relations_of_type(&x).map(|r| r.id).collect();
    assert_eq!(of_x, vec![r1, r3]);
    let none = RelationType::new("zzz");
    assert_eq!(g.relations_of_type(&none).count(), 0);
}
