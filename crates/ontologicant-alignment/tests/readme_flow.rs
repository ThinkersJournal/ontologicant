// SPDX-License-Identifier: MIT OR Apache-2.0
//! The umbrella README's whole flow, end to end across the crates: a graph, a kinds verdict with its reason, a
//! constraint violation, an identity merge, an alignment between two graphs (proposed, accepted, narrower, disjoint,
//! saved, loaded, retracted), with both graphs unchanged at the end. Each step depends on the one before it.
#![allow(missing_docs)]
use ontologicant_alignment::{Alignment, Correspondence, GraphName, Ref, Relation, Side, propose};
use ontologicant_constraints::{Constraint, ConstraintSet};
use ontologicant_core::{AssertionSource, EntityId, Reason};
use ontologicant_graph::{Graph, GraphStore, RelationType};
use ontologicant_identity::{IdentityIndex, NormalisedMatcher};
use ontologicant_kinds::Taxonomy;

#[test]
fn the_readme_flow_runs_end_to_end() {
    let src = || AssertionSource::asserted("flow");
    let isa = RelationType::new("is-a");

    // 1. A graph of pets, and a taxonomy verdict with its reason.
    let mut pets = Graph::new();
    let (tabby, cat, animal, dog, tom) = (
        pets.add_entity("tabby"),
        pets.add_entity("cat"),
        pets.add_entity("animal"),
        pets.add_entity("dog"),
        pets.add_entity("tom"),
    );
    for (a, b) in [(tabby, cat), (cat, animal), (tom, cat), (tom, dog)] {
        pets.add_relation(a, isa.clone(), b, src()).unwrap();
    }
    let verdict = Taxonomy::from_graph(&pets, &isa)
        .unwrap()
        .is_a(tabby, animal);
    assert!(verdict.value);
    assert_eq!(verdict.reasons[0].note, "e0 is below e2 via e0 -> e1 -> e2");

    // 2. A constraint broken by one entity, with a reason that names it by id.
    let mut set = ConstraintSet::new();
    set.add(Constraint::Disjoint { a: cat, b: dog });
    let report = set.check(&pets, &isa).unwrap();
    assert!(!report.is_consistent());
    assert_eq!(report.violations[0].entities[0], tom);

    // 3. Identity: two aliases in another graph merge by an explicit, logged step.
    let mut animals = Graph::new();
    let (acat, kitty) = (animals.add_entity("Cat"), animals.add_entity("Kitty"));
    let mut ix = IdentityIndex::new();
    ix.add_alias(acat, "Cat", src());
    ix.add_alias(kitty, "cat", src());
    let merges = ix.propose_merges(&NormalisedMatcher);
    assert_eq!(merges.len(), 1);
    assert!(!ix.same(acat, kitty));
    ix.apply(&merges[0], src()).unwrap();
    assert!(ix.same(acat, kitty));

    // 4. Alignment: propose between the two graphs by name, accept, and read equivalence back.
    let (before_pets, before_animals) = (pets.to_text(), animals.to_text());
    let (np, na) = (
        GraphName::new("pets").unwrap(),
        GraphName::new("animals").unwrap(),
    );
    let side = |name, graph| Side {
        name,
        graph,
        identity: None,
    };
    let proposals = propose(side(&np, &pets), side(&na, &animals), &NormalisedMatcher).unwrap();
    let cat_pair = proposals
        .iter()
        .find(|c| c.left.entity == cat && c.right.entity == acat)
        .expect("cat and Cat are proposed as the same thing");
    assert_eq!(cat_pair.relation, Relation::Equivalent);
    let mut alignment = Alignment::new();
    let eq_id = alignment.accept(cat_pair, src()).unwrap();
    let r = |g: &GraphName, e: EntityId| Ref {
        graph: g.clone(),
        entity: e,
    };
    assert!(alignment.equivalent(&r(&np, cat), &r(&na, acat)));

    // 5. Narrower and disjoint statements ride on that equivalence.
    let nt = GraphName::new("things").unwrap();
    let said = |relation, left: &Ref, right: &Ref| Correspondence {
        left: left.clone(),
        right: right.clone(),
        relation,
        score: 0.9,
        reasons: vec![Reason::new("review.note", "stated by the reviewer")],
    };
    let (rock, tabby_ref) = (r(&nt, EntityId(0)), r(&np, tabby));
    alignment
        .accept(&said(Relation::Disjoint, &r(&na, acat), &rock), src())
        .unwrap();
    alignment
        .accept(&said(Relation::Narrower, &tabby_ref, &r(&na, acat)), src())
        .unwrap();
    assert!(
        alignment.narrower(&tabby_ref, &r(&np, cat)),
        "narrower passes through equivalence"
    );
    assert!(
        alignment.disjoint(&rock, &tabby_ref),
        "disjoint is inherited by what is narrower"
    );

    // 6. Save, load, and retract.
    let loaded = Alignment::from_text(&alignment.to_text()).unwrap();
    assert_eq!(loaded.to_text(), alignment.to_text());
    assert!(loaded.equivalent(&r(&np, cat), &r(&na, acat)));
    alignment.retract(eq_id).unwrap();
    assert!(!alignment.equivalent(&r(&np, cat), &r(&na, acat)));

    // 7. Nothing above changed either graph.
    assert_eq!(pets.to_text(), before_pets);
    assert_eq!(animals.to_text(), before_animals);
}
