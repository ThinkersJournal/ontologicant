// SPDX-License-Identifier: MIT OR Apache-2.0
//! Tests for sentences in the README that no other test asserted.
#![allow(missing_docs)]
use ontologicant_graph::{AssertionSource, EntityId, Graph, GraphStore, RelationType};
use ontologicant_kinds::{Axiom, Axioms, Mereology, Taxonomy};

fn link(g: &mut Graph, a: EntityId, ty: &str, b: EntityId) {
    g.add_relation(a, RelationType::new(ty), b, AssertionSource::asserted("t"))
        .unwrap();
}

#[test]
fn the_is_a_reason_note_names_the_chain_with_ids_not_labels() {
    let mut g = Graph::new();
    let tabby = g.add_entity("tabby");
    let cat = g.add_entity("cat");
    let animal = g.add_entity("animal");
    link(&mut g, tabby, "is-a", cat);
    link(&mut g, cat, "is-a", animal);
    let tax = Taxonomy::from_graph(&g, &RelationType::new("is-a")).unwrap();
    let v = tax.is_a(tabby, animal);
    assert!(v.value);
    assert_eq!(v.reasons[0].note, "e0 is below e2 via e0 -> e1 -> e2");
    for label in ["tabby", "cat", "animal"] {
        assert!(!v.reasons[0].note.contains(label));
    }
}

#[test]
fn weak_supplementation_reports_an_indirect_proper_part_too() {
    // leaf is part of mid, mid is part of whole: leaf is a proper part of whole by transitivity,
    // and whole has no part that stays clear of leaf except mid, which contains it.
    let mut g = Graph::new();
    let whole = g.add_entity("whole");
    let mid = g.add_entity("mid");
    let leaf = g.add_entity("leaf");
    link(&mut g, mid, "part-of", whole);
    link(&mut g, leaf, "part-of", mid);
    let m = Mereology::from_graph(&g, &RelationType::new("part-of")).unwrap();
    let v = m.violations(&Axioms::none().with(Axiom::WeakSupplementation));
    let firsts: Vec<EntityId> = v.iter().map(|x| x.entities[0]).collect();
    assert!(firsts.contains(&leaf), "{v:?}");
    assert!(firsts.contains(&mid), "{v:?}");
    assert!(
        v.iter().any(|x| x.entities == vec![leaf, whole]),
        "the indirect pair (leaf, whole) is not reported: {v:?}"
    );
    for x in &v {
        for label in ["whole", "mid", "leaf"] {
            assert!(
                !x.reason.contains(label),
                "reason uses a label: {}",
                x.reason
            );
        }
    }
}

#[test]
fn the_no_chain_reason_names_both_ends_by_id_not_label() {
    let mut g = Graph::new();
    let cat = g.add_entity("cat");
    let animal = g.add_entity("animal");
    link(&mut g, cat, "is-a", animal);
    let tax = Taxonomy::from_graph(&g, &RelationType::new("is-a")).unwrap();
    let v = tax.is_a(animal, cat);
    assert!(!v.value);
    assert_eq!(v.reasons[0].rule, "kinds.taxonomy.no-chain");
    assert_eq!(
        v.reasons[0].note,
        "no chain of is-a edges leads from e1 up to e0"
    );
    for label in ["cat", "animal"] {
        assert!(!v.reasons[0].note.contains(label));
    }
}

#[test]
fn the_extensionality_reason_names_both_wholes_by_id_not_label() {
    let mut g = Graph::new();
    let first = g.add_entity("firstWhole");
    let second = g.add_entity("secondWhole");
    let part = g.add_entity("sharedPart");
    link(&mut g, part, "part-of", first);
    link(&mut g, part, "part-of", second);
    let m = Mereology::from_graph(&g, &RelationType::new("part-of")).unwrap();
    let violations = m.violations(&Axioms::none().with(Axiom::Extensionality));
    assert_eq!(violations.len(), 1);
    assert_eq!(
        violations[0].reason,
        "e0 and e1 are different but have exactly the same proper parts"
    );
    for label in ["firstWhole", "secondWhole", "sharedPart"] {
        assert!(!violations[0].reason.contains(label));
    }
}
