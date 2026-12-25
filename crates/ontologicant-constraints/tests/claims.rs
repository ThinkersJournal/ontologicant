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

#[test]
fn every_kind_of_violation_writes_its_reason_with_ids_never_labels() {
    let mut g = Graph::new();
    let a = g.add_entity("alphaLabel");
    let b = g.add_entity("betaLabel");
    let j = g.add_entity("julietLabel");
    let k = g.add_entity("kappaLabel");
    let r = RelationType::new("rel");
    let src = || AssertionSource::asserted("t");
    g.add_relation(a, r.clone(), b, src()).unwrap();
    g.add_relation(a, r.clone(), j, src()).unwrap();
    g.add_relation(j, r.clone(), b, src()).unwrap();
    g.add_relation(a, r.clone(), a, src()).unwrap();
    let mut set = ConstraintSet::new();
    set.add(Constraint::Cardinality {
        rtype: r.clone(),
        min: 2,
        max: Some(2),
        of: None,
    });
    set.add(Constraint::Domain {
        rtype: r.clone(),
        kind: k,
    });
    set.add(Constraint::Range {
        rtype: r.clone(),
        kind: k,
    });
    set.add(Constraint::Functional(r.clone()));
    set.add(Constraint::InverseFunctional(r.clone()));
    set.add(Constraint::Irreflexive(r.clone()));
    let report = set.check(&g, &RelationType::new("is-a")).unwrap();
    let mut rules = std::collections::BTreeSet::new();
    for v in &report.violations {
        assert!(!v.reasons.is_empty());
        for reason in &v.reasons {
            rules.insert(reason.rule);
            let offender = v.entities[0].to_string();
            assert!(
                reason.note.contains(&offender),
                "{} does not name {offender}",
                reason.note
            );
            for label in ["alphaLabel", "betaLabel", "julietLabel", "kappaLabel"] {
                assert!(
                    !reason.note.contains(label),
                    "{} contains a label",
                    reason.note
                );
            }
        }
    }
    assert!(
        rules.len() >= 6,
        "each of the six kinds of constraint must have produced a violation, saw {rules:?}"
    );
}

#[test]
fn a_violation_and_a_reason_have_exactly_the_fields_the_readme_names() {
    // An exhaustive pattern stops compiling if a field is added: the README says reason text is free text and the
    // only structured thing a violation carries is its `entities`.
    let mut g = Graph::new();
    let (a, b) = (g.add_entity("a"), g.add_entity("b"));
    g.add_relation(a, RelationType::new("r"), b, AssertionSource::asserted("t"))
        .unwrap();
    g.add_relation(a, RelationType::new("r"), a, AssertionSource::asserted("t"))
        .unwrap();
    let mut set = ConstraintSet::new();
    set.add(Constraint::Irreflexive(RelationType::new("r")));
    let report = set.check(&g, &RelationType::new("is-a")).unwrap();
    let Violation {
        constraint: _,
        entities,
        reasons,
    } = report.violations[0].clone();
    assert_eq!(entities, vec![a]);
    let ontologicant_core::Reason { rule, span, note } = reasons[0].clone();
    assert_eq!(rule, "constraints.irreflexive");
    assert!(span.is_none());
    assert!(note.contains("e0"));
}

#[test]
fn cardinality_bounds_are_inclusive_on_both_sides_and_one_outside_fails() {
    // min 2, max 3, every entity: the subject with n outgoing `eats` edges is a violation exactly when n < 2 or n > 3.
    // The target entities have no outgoing edges, so they are violations too and are ignored by looking at the subject.
    let mut seen = Vec::new();
    for n in 1..=4usize {
        let mut g = Graph::new();
        let subject = g.add_entity("subject");
        for i in 0..n {
            let target = g.add_entity(&format!("t{i}"));
            g.add_relation(
                subject,
                RelationType::new("eats"),
                target,
                AssertionSource::asserted("t"),
            )
            .unwrap();
        }
        let mut set = ConstraintSet::new();
        set.add(Constraint::Cardinality {
            rtype: RelationType::new("eats"),
            min: 2,
            max: Some(3),
            of: None,
        });
        let report = set.check(&g, &RelationType::new("is-a")).unwrap();
        let hit = report.violations.iter().find(|v| v.entities[0] == subject);
        if let Some(v) = hit {
            assert_eq!(
                v.reasons[0].note,
                format!("e0 has {n} \"eats\" relation(s), allowed 2..=3")
            );
        }
        seen.push((n, hit.is_some()));
    }
    assert_eq!(
        seen,
        [(1, true), (2, false), (3, false), (4, true)],
        "1 is below min, 2 and 3 are the bounds, 4 is above max"
    );
}
