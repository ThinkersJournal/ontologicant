// SPDX-License-Identifier: MIT OR Apache-2.0
#![allow(missing_docs)]
use ontologicant_alignment::{AlignError, Alignment, Correspondence, GraphName, Ref, Relation};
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

fn with(rels: &[(Relation, &Ref, &Ref)]) -> Alignment {
    let mut al = Alignment::new();
    for (rel, l, rr) in rels {
        al.accept(&c(*rel, l, rr), src()).unwrap();
    }
    al
}

#[test]
fn narrower_implies_broader_the_other_way_round() {
    let (x, y) = (r("a", 1), r("b", 1));
    let al = with(&[(Relation::Narrower, &x, &y)]);
    assert!(al.narrower(&x, &y));
    assert!(al.broader(&y, &x));
    assert!(!al.narrower(&y, &x));
    assert!(!al.broader(&x, &y));
}

#[test]
fn broader_accepted_reads_as_narrower_reversed() {
    let (x, y) = (r("a", 1), r("b", 1));
    let al = with(&[(Relation::Broader, &x, &y)]);
    assert!(al.broader(&x, &y));
    assert!(al.narrower(&y, &x));
    assert!(!al.narrower(&x, &y));
}

#[test]
fn disjoint_is_symmetric() {
    let (x, y) = (r("a", 1), r("b", 1));
    let al = with(&[(Relation::Disjoint, &x, &y)]);
    assert!(al.disjoint(&x, &y));
    assert!(al.disjoint(&y, &x));
    assert!(!al.disjoint(&x, &r("b", 2)));
}

#[test]
fn only_equivalent_makes_things_equivalent() {
    let (x, y, z) = (r("a", 1), r("b", 1), r("c", 1));
    let al = with(&[
        (Relation::Narrower, &x, &y),
        (Relation::Broader, &y, &z),
        (Relation::Disjoint, &x, &z),
    ]);
    assert!(!al.equivalent(&x, &y));
    assert!(al.equivalents(&x).is_empty());
    assert!(al.equivalents(&y).is_empty());
    assert!(!al.disjoint(&x, &y) && !al.narrower(&x, &z));
}

#[test]
fn narrower_is_transitive_across_three_graphs() {
    let (x, y, z) = (r("a", 1), r("b", 1), r("c", 1));
    let al = with(&[(Relation::Narrower, &x, &y), (Relation::Narrower, &y, &z)]);
    assert!(al.narrower(&x, &z));
    assert!(al.broader(&z, &x));
    assert!(!al.narrower(&z, &x));
}

#[test]
fn narrower_moves_through_equivalence() {
    let (x, y, y2) = (r("a", 1), r("b", 1), r("c", 1));
    let al = with(&[
        (Relation::Narrower, &x, &y),
        (Relation::Equivalent, &y, &y2),
    ]);
    assert!(al.narrower(&x, &y2));
    assert!(!al.narrower(&y, &y2) && !al.narrower(&y2, &y));
}

#[test]
fn nothing_is_narrower_than_itself_or_its_equivalent() {
    let (x, y) = (r("a", 1), r("b", 1));
    let al = with(&[(Relation::Equivalent, &x, &y)]);
    assert!(!al.narrower(&x, &x));
    assert!(!al.narrower(&x, &y));
    assert!(!al.broader(&y, &x));
}

#[test]
fn disjoint_is_inherited_downwards_never_upwards() {
    // p (graph a) and q (graph b) are disjoint; s (graph c) is narrower than p; t (graph d) is broader than p.
    let (p, q, s, t) = (r("a", 1), r("b", 1), r("c", 1), r("d", 1));
    let al = with(&[
        (Relation::Disjoint, &p, &q),
        (Relation::Narrower, &s, &p),
        (Relation::Broader, &t, &p),
    ]);
    assert!(al.disjoint(&s, &q));
    assert!(al.disjoint(&q, &s));
    assert!(!al.disjoint(&t, &q));
    assert!(!al.disjoint(&q, &t));
}

#[test]
fn disjoint_follows_equivalence() {
    let (p, q, p2) = (r("a", 1), r("b", 1), r("c", 1));
    let al = with(&[
        (Relation::Disjoint, &p, &q),
        (Relation::Equivalent, &p, &p2),
    ]);
    assert!(al.disjoint(&p2, &q));
}

#[test]
fn a_retracted_relation_is_gone() {
    let (x, y, z) = (r("a", 1), r("b", 1), r("c", 1));
    let mut al = Alignment::new();
    let n = al.accept(&c(Relation::Narrower, &x, &y), src()).unwrap();
    let d = al.accept(&c(Relation::Disjoint, &x, &z), src()).unwrap();
    al.retract(n).unwrap();
    al.retract(d).unwrap();
    assert!(!al.narrower(&x, &y) && !al.broader(&y, &x));
    assert!(!al.disjoint(&x, &z));
    assert_eq!(al.log()[0].relation, Relation::Narrower);
}

#[test]
fn a_second_relation_for_the_same_pair_is_refused_either_way_round() {
    let (x, y) = (r("a", 1), r("b", 1));
    let mut al = Alignment::new();
    let first = al.accept(&c(Relation::Narrower, &x, &y), src()).unwrap();
    for rel in [Relation::Equivalent, Relation::Disjoint, Relation::Broader] {
        assert_eq!(
            al.accept(&c(rel, &y, &x), src()),
            Err(AlignError::AlreadyAccepted(first))
        );
    }
}

#[test]
fn a_narrower_cycle_is_refused() {
    let (x, y, z) = (r("a", 1), r("b", 1), r("c", 1));
    let mut al = with(&[(Relation::Narrower, &x, &y), (Relation::Narrower, &y, &z)]);
    // z narrower than x would close the loop x < y < z < x; so would x broader than z.
    assert_eq!(
        al.accept(&c(Relation::Narrower, &z, &x), src()),
        Err(AlignError::NarrowerCycle)
    );
    assert_eq!(
        al.accept(&c(Relation::Broader, &x, &z), src()),
        Err(AlignError::NarrowerCycle)
    );
    assert_eq!(al.log().len(), 2);
    // through equivalence: y2 is y, so y2 narrower than x is a cycle as well
    let y2 = r("d", 1);
    al.accept(&c(Relation::Equivalent, &y, &y2), src()).unwrap();
    assert_eq!(
        al.accept(&c(Relation::Narrower, &y2, &x), src()),
        Err(AlignError::NarrowerCycle)
    );
    assert_eq!(
        AlignError::NarrowerCycle.to_string(),
        "that would make a thing narrower than itself"
    );
}

#[test]
fn the_text_form_keeps_each_relation() {
    let (x, y, z, w) = (r("a", 1), r("b", 1), r("c", 1), r("d", 1));
    let al = with(&[
        (Relation::Equivalent, &x, &y),
        (Relation::Narrower, &y, &z),
        (Relation::Broader, &z, &w),
        (Relation::Disjoint, &x, &w),
    ]);
    let text = al.to_text();
    let back = Alignment::from_text(&text).unwrap();
    assert_eq!(back.log(), al.log());
    assert_eq!(back.to_text(), text);
    let rels: Vec<Relation> = back.log().iter().map(|e| e.relation).collect();
    assert_eq!(
        rels,
        [
            Relation::Equivalent,
            Relation::Narrower,
            Relation::Broader,
            Relation::Disjoint
        ]
    );
    assert!(back.narrower(&y, &z) && back.disjoint(&w, &x));
}

#[test]
fn a_line_without_a_relation_field_reads_as_equivalent() {
    // the form 0.0.13 wrote: 11 fields
    let old = "accept\t0\ta\t1\tb\t1\t0.9\tasserted\tt\twhy\tlive\n";
    let al = Alignment::from_text(old).unwrap();
    assert_eq!(al.log()[0].relation, Relation::Equivalent);
    assert!(al.equivalent(&r("a", 1), &r("b", 1)));
}

#[test]
fn an_unknown_relation_word_is_a_parse_error() {
    let bad = "accept\t0\ta\t1\tb\t1\tnearly\t0.9\tasserted\tt\twhy\tlive\n";
    assert!(matches!(
        Alignment::from_text(bad),
        Err(AlignError::Parse { line: 1, .. })
    ));
}

#[test]
fn a_loaded_narrower_cycle_is_refused_like_accept() {
    let text = "accept\t0\ta\t1\tb\t1\tnarrower\t0.9\tasserted\tt\tw\tlive\n\
                accept\t1\tb\t1\ta\t2\tnarrower\t0.9\tasserted\tt\tw\tlive\n\
                accept\t2\ta\t2\ta2\t1\tnarrower\t0.9\tasserted\tt\tw\tlive\n";
    // c0: a1<b1; c1: b1<a2 ; c2 same graph a/a2? a2 is a different graph name here, so valid
    assert!(Alignment::from_text(text).is_ok());
    let cyc = "accept\t0\ta\t1\tb\t1\tnarrower\t0.9\tasserted\tt\tw\tlive\n\
               accept\t1\tb\t1\ta\t1\tnarrower\t0.9\tasserted\tt\tw\tlive\n";
    assert!(Alignment::from_text(cyc).is_err());
}

#[test]
fn an_equivalent_that_closes_a_narrower_loop_is_refused() {
    let (x, y, z) = (r("a", 1), r("b", 1), r("c", 1));
    let mut al = with(&[(Relation::Narrower, &x, &y), (Relation::Equivalent, &y, &z)]);
    assert_eq!(
        al.accept(&c(Relation::Equivalent, &z, &x), src()),
        Err(AlignError::NarrowerCycle)
    );
    assert_eq!(al.log().len(), 2);
    assert!(!al.equivalent(&z, &x));
}

#[cfg(feature = "json")]
#[test]
fn json_keeps_the_relation_and_a_missing_one_means_equivalent() {
    let (x, y) = (r("a", 1), r("b", 1));
    let al = with(&[(Relation::Narrower, &x, &y)]);
    let json = al.to_json();
    let v: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(v["entries"][0]["relation"], "narrower");
    let back = Alignment::from_json(&json).unwrap();
    assert_eq!(back.log(), al.log());
    let old = json.replace("\"relation\":\"narrower\",", "");
    assert!(!old.contains("\"relation\":"));
    assert_eq!(
        Alignment::from_json(&old).unwrap().log()[0].relation,
        Relation::Equivalent
    );
}
