// SPDX-License-Identifier: MIT OR Apache-2.0
//! Tests for sentences in the README that no other test asserted.
#![allow(missing_docs)]
use ant_trace::{ByteRange, Reason, Verdict};

#[test]
fn an_empty_range_is_valid_and_is_not_bound_to_any_text() {
    let r = ByteRange::new(3, 3).unwrap();
    assert_eq!((r.start(), r.end()), (3, 3));
    assert!(ByteRange::new(0, usize::MAX).is_ok());
}

#[test]
fn reason_fields_are_public_and_span_is_none_without_a_range() {
    let plain = Reason::new("t.a", "plain");
    assert_eq!(
        (plain.rule, plain.span, plain.note.as_str()),
        ("t.a", None, "plain")
    );
    let at = Reason::at("t.b", ByteRange::new(1, 4).unwrap(), "ranged");
    assert_eq!(at.span, Some(ByteRange::new(1, 4).unwrap()));
}

#[test]
fn reason_and_verdict_clone_and_compare() {
    let v = Verdict::new(2).because(Reason::new("t.a", "x"));
    let w = v.clone();
    assert_eq!(v, w);
    assert_ne!(v, Verdict::new(2));
    assert_eq!(v.reasons[0], w.reasons[0]);
}

#[test]
fn map_and_and_then_keep_reasons_in_the_order_they_were_added() {
    let v = Verdict::new(1)
        .because(Reason::new("t.1", "first"))
        .map(|n| n + 1)
        .and_then(|n| Verdict::new(n * 10).because(Reason::new("t.2", "second")));
    assert_eq!(v.value, 20);
    let rules: Vec<&str> = v.reasons.iter().map(|r| r.rule).collect();
    assert_eq!(rules, ["t.1", "t.2"]);
}

#[test]
fn a_new_verdict_starts_with_no_reasons() {
    assert!(Verdict::new(1).reasons.is_empty());
}

#[test]
fn a_downstream_type_can_convert_into_a_byte_range_for_reason_at() {
    struct Local(usize, usize);
    impl From<Local> for ByteRange {
        fn from(l: Local) -> ByteRange {
            ByteRange::new(l.0, l.1).unwrap()
        }
    }
    let r = Reason::at("r", Local(2, 5), "n");
    assert_eq!(r.span, Some(ByteRange::new(2, 5).unwrap()));
}

#[test]
fn the_listed_traits_are_implemented() {
    fn range<T: std::fmt::Debug + Copy + Eq + std::hash::Hash + Ord>() {}
    fn error<T: std::fmt::Debug + std::fmt::Display + std::error::Error>() {}
    fn reason<T: std::fmt::Debug + Clone + PartialEq + Eq>() {}
    range::<ByteRange>();
    error::<ant_trace::InvalidRange>();
    reason::<Reason>();
    let mut set = std::collections::HashSet::new();
    set.insert(ByteRange::new(1, 2).unwrap());
    assert!(set.contains(&ByteRange::new(1, 2).unwrap()));
    assert!(ByteRange::new(1, 2).unwrap() < ByteRange::new(1, 3).unwrap());
    assert!(format!("{:?}", Reason::new("the.rule", "n")).contains("the.rule"));
}

#[test]
fn try_from_a_reversed_pair_gives_the_same_error_as_new() {
    let via_new = ByteRange::new(5, 2).unwrap_err();
    let via_pair = ByteRange::try_from((5usize, 2usize)).unwrap_err();
    assert_eq!(via_new.to_string(), via_pair.to_string());
}

#[test]
fn map_and_and_then_accept_a_closure_that_can_only_be_called_once() {
    // README: `map` and `and_then` take `FnOnce`. Moving a captured String out makes the closure FnOnce only.
    let s = String::from("moved");
    let v = Verdict::new(1usize).map(move |n| (n, s));
    assert_eq!(v.value, (1, String::from("moved")));
    let t = String::from("again");
    let w = Verdict::new(2usize).and_then(move |n| Verdict::new((n, t)));
    assert_eq!(w.value, (2, String::from("again")));
}

#[test]
fn a_reason_note_may_be_a_string_or_a_str() {
    // README: `note: impl Into<String>`, for `Reason::new` and `Reason::at`.
    let r = ByteRange::new(0, 1).unwrap();
    assert_eq!(Reason::new("r", String::from("owned")).note, "owned");
    assert_eq!(Reason::new("r", "borrowed").note, "borrowed");
    assert_eq!(Reason::at("r", r, String::from("owned")).note, "owned");
    assert_eq!(Reason::at("r", r, "borrowed").note, "borrowed");
}
