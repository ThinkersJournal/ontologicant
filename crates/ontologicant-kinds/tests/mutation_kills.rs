// SPDX-License-Identifier: MIT OR Apache-2.0
#![allow(missing_docs)]
use std::collections::BTreeSet;

use ontologicant_graph::{AssertionSource, EntityId, Graph, GraphStore, RelationType};
use ontologicant_kinds::{Axiom, Axioms, Mereology, Order, Property, Vocabulary};

fn link(g: &mut Graph, a: EntityId, ty: &str, b: EntityId) {
    g.add_relation(a, RelationType::new(ty), b, AssertionSource::asserted("t"))
        .unwrap();
}

#[test]
fn parents_and_children_are_direct_neighbours() {
    let mut g = Graph::new();
    let e: Vec<EntityId> = (0..3).map(|i| g.add_entity(&format!("n{i}"))).collect();
    link(&mut g, e[0], "is-a", e[1]);
    link(&mut g, e[1], "is-a", e[2]);
    let o = Order::from_graph(&g, &RelationType::new("is-a")).unwrap();
    assert_eq!(o.parents(e[0]), BTreeSet::from([e[1]]));
    assert_eq!(o.children(e[2]), BTreeSet::from([e[1]]));
    assert_eq!(o.children(e[1]), BTreeSet::from([e[0]]));
}

#[test]
fn path_prefers_first_discovered_predecessor() {
    // 0 -> 1 -> 3 -> 4 and 0 -> 2 -> 3: the shortest path via the lowest id goes through 1.
    let mut g = Graph::new();
    let e: Vec<EntityId> = (0..5).map(|i| g.add_entity(&format!("n{i}"))).collect();
    link(&mut g, e[0], "is-a", e[1]);
    link(&mut g, e[0], "is-a", e[2]);
    link(&mut g, e[1], "is-a", e[3]);
    link(&mut g, e[2], "is-a", e[3]);
    link(&mut g, e[3], "is-a", e[4]);
    let o = Order::from_graph(&g, &RelationType::new("is-a")).unwrap();
    assert_eq!(o.path(e[0], e[4]), Some(vec![e[0], e[1], e[3], e[4]]));
}

#[test]
fn default_axioms_check_nothing() {
    // Two wholes with the same single part violate Extensionality, so any selected axiom would report it.
    let mut g = Graph::new();
    let e: Vec<EntityId> = (0..3).map(|i| g.add_entity(&format!("n{i}"))).collect();
    link(&mut g, e[0], "part-of", e[1]);
    link(&mut g, e[0], "part-of", e[2]);
    let m = Mereology::from_graph(&g, &RelationType::new("part-of")).unwrap();
    assert!(
        !m.violations(&Axioms::with(Axioms::none(), Axiom::Extensionality))
            .is_empty()
    );
    assert!(m.violations(&Axioms::none()).is_empty());
}

#[test]
fn vocabulary_decls_yields_declarations() {
    let mut v = Vocabulary::new();
    assert_eq!(v.decls().count(), 0);
    v.declare(RelationType::new("b"), Property::Symmetric);
    v.declare(RelationType::new("a"), Property::Transitive);
    let names: Vec<&str> = v.decls().map(|(r, _)| r.as_str()).collect();
    assert_eq!(names, vec!["a", "b"]);
    let (_, d) = v.decls().next().unwrap();
    assert!(d.properties.contains(&Property::Transitive));
}

#[test]
fn declared_only_properties_are_recorded_as_declared() {
    let mut v = Vocabulary::new();
    let r = RelationType::new("r");
    v.declare(r.clone(), Property::Irreflexive)
        .declare(r.clone(), Property::Functional)
        .declare(r.clone(), Property::InverseFunctional);
    let (_, d) = v.decls().find(|(t, _)| **t == r).unwrap();
    let want: BTreeSet<Property> = [
        Property::Irreflexive,
        Property::Functional,
        Property::InverseFunctional,
    ]
    .into_iter()
    .collect();
    assert_eq!(d.properties, want);
    assert!(!d.properties.contains(&Property::Reflexive));
}
