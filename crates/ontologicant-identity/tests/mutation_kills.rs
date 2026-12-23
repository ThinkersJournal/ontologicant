// SPDX-License-Identifier: MIT OR Apache-2.0
#![allow(missing_docs)]
use ontologicant_identity::{
    AssertionSource, EntityId, ExactMatcher, IdentityError, IdentityIndex, Matcher,
    NormalisedMatcher, OpId,
};

fn src() -> AssertionSource {
    AssertionSource::asserted("t")
}

#[test]
fn display_impls_are_exact() {
    assert_eq!(OpId(12).to_string(), "o12");
    let (a, b) = (EntityId(1), EntityId(2));
    assert_eq!(
        IdentityError::AlreadySame(a, b).to_string(),
        "e1 and e2 are already the same entity"
    );
    assert_eq!(
        IdentityError::NotMerged(a).to_string(),
        "e1 is not merged with anything"
    );
    assert_eq!(
        IdentityError::UnknownOp(OpId(5)).to_string(),
        "no such operation o5"
    );
    assert_eq!(
        IdentityError::AlreadyUndone(OpId(5)).to_string(),
        "operation o5 was already undone"
    );
    assert_eq!(
        IdentityError::NotUndoable(OpId(5)).to_string(),
        "operation o5 is an undo and cannot be undone"
    );
    assert_eq!(
        IdentityError::Parse {
            line: 3,
            problem: "p".into()
        }
        .to_string(),
        "line 3: p"
    );
    assert_eq!(IdentityError::Json("m".into()).to_string(), "json: m");
}

#[test]
fn matcher_names() {
    assert_eq!(ExactMatcher.name(), "exact");
    assert_eq!(NormalisedMatcher.name(), "normalised");
}

#[test]
fn propose_merges_keeps_first_of_tied_alias_pairs() {
    let mut ix = IdentityIndex::new();
    ix.add_alias(EntityId(0), "cat", src());
    ix.add_alias(EntityId(1), "cat!", src());
    ix.add_alias(EntityId(1), "CAT", src());
    let p = ix.propose_merges(&NormalisedMatcher);
    assert_eq!(p.len(), 1);
    assert_eq!(p[0].score, 0.9);
    assert!(p[0].reasons[0].note.contains("\"cat!\""), "{:?}", p[0]);
}

#[test]
fn propose_merges_takes_higher_later_pair() {
    let mut ix = IdentityIndex::new();
    ix.add_alias(EntityId(0), "cat", src());
    ix.add_alias(EntityId(1), "Cat", src());
    ix.add_alias(EntityId(1), "cat", src());
    let p = ix.propose_merges(&NormalisedMatcher);
    assert_eq!(p[0].score, 1.0);
}

#[test]
fn from_text_reports_one_based_line_numbers() {
    let e = IdentityIndex::from_text("garbage\n").unwrap_err();
    assert!(matches!(e, IdentityError::Parse { line: 1, .. }), "{e:?}");
    let e = IdentityIndex::from_text("alias\t0\tasserted\tt\tx\ngarbage\n").unwrap_err();
    assert!(matches!(e, IdentityError::Parse { line: 2, .. }), "{e:?}");
}

#[test]
fn split_survives_a_text_round_trip() {
    let mut ix = IdentityIndex::new();
    let (a, b, c) = (EntityId(5), EntityId(6), EntityId(7));
    ix.merge(a, b, "m1", src()).unwrap();
    ix.merge(a, c, "m2", src()).unwrap();
    ix.split(c, "s", src()).unwrap();
    let back = IdentityIndex::from_text(&ix.to_text()).unwrap();
    assert_eq!(back.log(), ix.log());
    assert!(back.same(a, b));
    assert!(!back.same(a, c));
    assert_eq!(back.to_text(), ix.to_text());
}

#[test]
fn the_log_records_merge_split_and_undo_kinds_in_order() {
    use ontologicant_identity::OpKind;
    let (a, b, c) = (EntityId(0), EntityId(1), EntityId(2));
    let mut ix = IdentityIndex::new();
    let merge = ix.merge(a, b, "same", src()).unwrap();
    ix.merge(b, c, "same", src()).unwrap();
    ix.split(c, "no", src()).unwrap();
    ix.undo(merge, "oops", src()).unwrap();
    let kinds: Vec<&OpKind> = ix.log().iter().map(|o| &o.kind).collect();
    assert!(matches!(kinds[0], OpKind::Merge { a: x, b: y } if *x == a && *y == b));
    assert!(matches!(kinds[1], OpKind::Merge { .. }));
    assert!(matches!(kinds[2], OpKind::Split { entity } if *entity == c));
    assert!(matches!(kinds[3], OpKind::Undo { .. }));
    assert_eq!(kinds.len(), 4);
}
