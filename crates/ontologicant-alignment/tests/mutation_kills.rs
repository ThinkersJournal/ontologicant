// SPDX-License-Identifier: MIT OR Apache-2.0
#![allow(missing_docs)]
use ontologicant_alignment::{
    AlignError, Alignment, Correspondence, CorrespondenceId, GraphName, Ref, Relation, Side,
    propose,
};
use ontologicant_core::{AssertionSource, EntityId, Reason};
use ontologicant_graph::{Graph, GraphStore};
use ontologicant_identity::{IdentityIndex, NormalisedMatcher};

fn gn(s: &str) -> GraphName {
    GraphName::new(s).unwrap()
}

fn corr(lg: &str, le: u64, rg: &str, re: u64, score: f64) -> Correspondence {
    Correspondence {
        left: Ref {
            graph: gn(lg),
            entity: EntityId(le),
        },
        right: Ref {
            graph: gn(rg),
            entity: EntityId(re),
        },
        relation: Relation::Equivalent,
        score,
        reasons: vec![Reason::new("t", "n")],
    }
}

fn src() -> AssertionSource {
    AssertionSource::asserted("t")
}

#[test]
fn display_impls_are_exact() {
    assert_eq!(gn("graph-a").to_string(), "graph-a");
    assert_eq!(CorrespondenceId(7).to_string(), "c7");
    assert_eq!(
        AlignError::BadGraphName("x".into()).to_string(),
        "bad graph name \"x\""
    );
    assert_eq!(
        AlignError::SameGraph(gn("g")).to_string(),
        "both sides are graph g; use identity within a graph"
    );
    assert_eq!(
        AlignError::AlreadyAccepted(CorrespondenceId(1)).to_string(),
        "already accepted as c1"
    );
    assert_eq!(
        AlignError::Unknown(CorrespondenceId(2)).to_string(),
        "no such correspondence c2"
    );
    assert_eq!(
        AlignError::AlreadyRetracted(CorrespondenceId(3)).to_string(),
        "c3 was already retracted"
    );
    assert_eq!(
        AlignError::BadScore.to_string(),
        "score must be finite and in (0, 1]"
    );
    assert_eq!(
        AlignError::Parse {
            line: 4,
            problem: "oops".into()
        }
        .to_string(),
        "line 4: oops"
    );
}

fn two_graphs(right_label: &str) -> (Graph, Graph) {
    let mut a = Graph::new();
    a.add_entity("cat");
    let mut b = Graph::new();
    b.add_entity(right_label);
    (a, b)
}

#[test]
fn propose_keeps_first_of_tied_name_pairs() {
    let (a, b) = two_graphs("Cat");
    let mut ix = IdentityIndex::new();
    ix.add_alias(EntityId(0), "CAT", src());
    let (na, nb) = (gn("a"), gn("b"));
    let l = Side {
        name: &na,
        graph: &a,
        identity: None,
    };
    let r = Side {
        name: &nb,
        graph: &b,
        identity: Some(&ix),
    };
    let out = propose(l, r, &NormalisedMatcher).unwrap();
    assert_eq!(out.len(), 1);
    assert_eq!(out[0].score, 0.9);
    assert!(out[0].reasons[0].note.contains("\"Cat\""), "{:?}", out[0]);
}

#[test]
fn propose_takes_the_higher_later_name_pair() {
    let (a, b) = two_graphs("Cat");
    let mut ix = IdentityIndex::new();
    ix.add_alias(EntityId(0), "cat", src());
    let (na, nb) = (gn("a"), gn("b"));
    let l = Side {
        name: &na,
        graph: &a,
        identity: None,
    };
    let r = Side {
        name: &nb,
        graph: &b,
        identity: Some(&ix),
    };
    let out = propose(l, r, &NormalisedMatcher).unwrap();
    assert_eq!(out[0].score, 1.0);
    assert!(out[0].reasons[0].note.contains("identical text"));
}

#[test]
fn accept_rejects_zero_score_and_allows_one() {
    let mut al = Alignment::new();
    assert_eq!(
        al.accept(&corr("a", 0, "b", 0, 0.0), src()),
        Err(AlignError::BadScore)
    );
    assert!(al.accept(&corr("a", 0, "b", 0, 1.0), src()).is_ok());
}

#[test]
fn accept_duplicate_check_needs_both_ends_of_the_reverse_pair() {
    let mut al = Alignment::new();
    al.accept(&corr("a", 0, "b", 0, 0.5), src()).unwrap();
    // shares only (b,0) with the existing entry's right end as its left end: not a duplicate
    assert!(al.accept(&corr("b", 0, "c", 0, 0.5), src()).is_ok());
    // the exact reverse is a duplicate
    assert_eq!(
        al.accept(&corr("b", 0, "a", 0, 0.5), src()),
        Err(AlignError::AlreadyAccepted(CorrespondenceId(0)))
    );
}

fn line(score: &str, state: &str) -> String {
    format!("accept\t0\ta\t1\tb\t2\t{score}\tasserted\tsrc\twhy\t{state}\n")
}

#[test]
fn from_text_reports_one_based_line_numbers() {
    let e = Alignment::from_text("garbage\n").unwrap_err();
    assert!(matches!(e, AlignError::Parse { line: 1, .. }), "{e:?}");
    let e = Alignment::from_text(&format!("{}garbage\n", line("0.5", "live"))).unwrap_err();
    assert!(matches!(e, AlignError::Parse { line: 2, .. }), "{e:?}");
}

#[test]
fn from_text_checks_scores_of_retracted_entries_too() {
    assert!(Alignment::from_text(&line("0.5", "retracted")).is_ok());
    assert!(Alignment::from_text(&line("1", "retracted")).is_ok());
    for bad in ["0", "5", "-1", "NaN"] {
        assert_eq!(
            Alignment::from_text(&line(bad, "retracted")).unwrap_err(),
            AlignError::BadScore,
            "retracted score {bad}"
        );
        assert_eq!(
            Alignment::from_text(&line(bad, "live")).unwrap_err(),
            AlignError::BadScore,
            "live score {bad}"
        );
    }
}
