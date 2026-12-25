// SPDX-License-Identifier: MIT OR Apache-2.0
//! Tests for README sentences about `accept`, `retract` and the text form that no other test asserted.
#![allow(missing_docs)]
use ontologicant_alignment::{
    AlignError, Alignment, Correspondence, CorrespondenceId, GraphName, Ref, Relation,
};
use ontologicant_core::{AssertionSource, EntityId, Reason};

fn r(g: &str, e: u64) -> Ref {
    Ref {
        graph: GraphName::new(g).unwrap(),
        entity: EntityId(e),
    }
}

fn c(rel: Relation, l: &Ref, rr: &Ref) -> Correspondence {
    Correspondence {
        left: l.clone(),
        right: rr.clone(),
        relation: rel,
        score: 0.9,
        reasons: vec![Reason::new("test.relation", "given")],
    }
}

fn src() -> AssertionSource {
    AssertionSource::asserted("t")
}

fn acc(al: &mut Alignment, rel: Relation, l: &Ref, rr: &Ref) -> CorrespondenceId {
    al.accept(&c(rel, l, rr), src()).unwrap()
}

#[test]
fn a_thing_against_itself_is_a_same_graph_error() {
    let a1 = r("a", 1);
    let mut al = Alignment::new();
    assert_eq!(
        al.accept(&c(Relation::Equivalent, &a1, &a1), src()),
        Err(AlignError::SameGraph(GraphName::new("a").unwrap()))
    );
    assert!(al.log().is_empty());
}

#[test]
fn two_things_of_one_graph_relate_through_a_stand_in_in_another() {
    let (x, y, s) = (r("a", 1), r("a", 2), r("b", 1));
    let mut al = Alignment::new();
    assert!(al.accept(&c(Relation::Equivalent, &x, &y), src()).is_err());
    acc(&mut al, Relation::Equivalent, &x, &s);
    acc(&mut al, Relation::Equivalent, &y, &s);
    assert!(al.equivalent(&x, &y));
}

#[test]
fn narrower_then_the_reverse_narrower_is_already_accepted_not_a_cycle() {
    let (x, y) = (r("a", 1), r("b", 1));
    let mut al = Alignment::new();
    let first = acc(&mut al, Relation::Narrower, &x, &y);
    assert_eq!(
        al.accept(&c(Relation::Narrower, &y, &x), src()),
        Err(AlignError::AlreadyAccepted(first))
    );
}

#[test]
fn a_pair_accepted_again_after_retraction_gets_a_new_id() {
    let (x, y) = (r("a", 1), r("b", 1));
    let mut al = Alignment::new();
    let first = acc(&mut al, Relation::Equivalent, &x, &y);
    al.retract(first).unwrap();
    let second = acc(&mut al, Relation::Equivalent, &x, &y);
    assert_ne!(first, second);
    assert_eq!(second, CorrespondenceId(1));
    assert!(al.equivalent(&x, &y));
}

#[test]
fn a_disjoint_that_contradicts_other_relations_is_accepted_and_both_answer_true() {
    let (x, y, z) = (r("a", 1), r("b", 1), r("c", 1));
    let mut al = Alignment::new();
    acc(&mut al, Relation::Narrower, &x, &y);
    acc(&mut al, Relation::Equivalent, &y, &z);
    assert!(al.accept(&c(Relation::Disjoint, &x, &z), src()).is_ok());
    assert!(al.narrower(&x, &z));
    assert!(al.disjoint(&x, &z));
}

#[test]
fn an_answer_still_supported_by_another_chain_stays_true_after_a_retraction() {
    let (x, y, z) = (r("a", 1), r("b", 1), r("c", 1));
    let mut al = Alignment::new();
    let xy = acc(&mut al, Relation::Narrower, &x, &y);
    acc(&mut al, Relation::Narrower, &y, &z);
    acc(&mut al, Relation::Narrower, &x, &z);
    assert!(al.narrower(&x, &y));
    al.retract(xy).unwrap();
    assert!(!al.narrower(&x, &y), "the retracted pair itself is gone");
    assert!(al.narrower(&x, &z), "x < z is still asserted directly");
}

#[test]
fn disjoint_is_inherited_by_anything_narrower_than_the_right_side_too() {
    let (p, q, s) = (r("a", 1), r("b", 1), r("c", 1));
    let mut al = Alignment::new();
    acc(&mut al, Relation::Disjoint, &p, &q);
    acc(&mut al, Relation::Narrower, &s, &q);
    assert!(al.disjoint(&s, &p));
    assert!(al.disjoint(&p, &s));
}

#[test]
fn equivalents_are_sorted_whatever_order_they_were_accepted_in() {
    let (a, b, cc) = (r("a", 1), r("b", 1), r("c", 1));
    let mut al = Alignment::new();
    acc(&mut al, Relation::Equivalent, &cc, &b);
    acc(&mut al, Relation::Equivalent, &a, &b);
    assert_eq!(al.equivalents(&b), vec![a, cc]);
}

#[test]
fn the_text_form_has_no_header_one_line_per_entry_and_keeps_retracted_lines() {
    let (x, y, z) = (r("a", 1), r("b", 1), r("c", 1));
    let mut al = Alignment::new();
    let first = acc(&mut al, Relation::Narrower, &x, &y);
    acc(&mut al, Relation::Equivalent, &y, &z);
    al.retract(first).unwrap();
    let text = al.to_text();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), al.log().len());
    assert!(
        lines[0].starts_with("accept\t0\t"),
        "no header line: {}",
        lines[0]
    );
    let f0: Vec<&str> = lines[0].split('\t').collect();
    assert_eq!(f0.len(), 12);
    assert_eq!(f0[6], "narrower");
    assert_eq!(f0[10], "test.relation: given", "the reason is `rule: note`");
    assert_eq!(f0[11], "retracted", "a retracted line is kept");
    assert_eq!(lines[1].split('\t').nth(11), Some("live"));
    assert_eq!(al.log()[0].why, "test.relation: given");
}
