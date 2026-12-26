// SPDX-License-Identifier: MIT OR Apache-2.0
//! Behaviour tests for `Reason`, `Verdict` and `ByteRange`.
use ant_trace::{ByteRange, InvalidRange, Reason, Verdict};

#[test]
fn byte_range_rejects_start_after_end() {
    assert_eq!(ByteRange::new(5, 4), Err(InvalidRange { start: 5, end: 4 }));
    let r = ByteRange::new(2, 7).unwrap();
    assert_eq!((r.start(), r.end()), (2, 7));
    assert!(ByteRange::new(3, 3).is_ok(), "empty range is allowed");
}

#[test]
fn invalid_range_message_names_both_ends() {
    assert_eq!(
        InvalidRange { start: 9, end: 1 }.to_string(),
        "invalid byte range 9..1: start is after end"
    );
}

#[test]
fn try_from_pair_matches_new() {
    assert_eq!(ByteRange::try_from((1, 4)), ByteRange::new(1, 4));
    assert!(ByteRange::try_from((4, 1)).is_err());
}

#[test]
fn reason_new_has_no_span_and_at_has_one() {
    let a = Reason::new("r.one", "plain");
    assert_eq!((a.rule, a.span, a.note.as_str()), ("r.one", None, "plain"));
    let range = ByteRange::new(1, 3).unwrap();
    let b = Reason::at("r.two", range, "ranged");
    assert_eq!(b.span, Some(range));
    assert_eq!((b.rule, b.note.as_str()), ("r.two", "ranged"));
}

#[test]
fn verdict_accumulates_reasons_in_order() {
    let v = Verdict::new(1)
        .because(Reason::new("a", "first"))
        .because(Reason::new("b", "second"));
    assert_eq!(v.value, 1);
    assert_eq!(
        v.reasons.iter().map(|r| r.rule).collect::<Vec<_>>(),
        ["a", "b"]
    );
}

#[test]
fn map_keeps_reasons_and_changes_value() {
    let v = Verdict::new(2)
        .because(Reason::new("a", "x"))
        .map(|n| n * 10);
    assert_eq!(v.value, 20);
    assert_eq!(v.reasons.len(), 1);
}

#[test]
fn and_then_appends_next_reasons_after_existing() {
    let v = Verdict::new(1)
        .because(Reason::new("a", "x"))
        .and_then(|n| Verdict::new(n + 1).because(Reason::new("b", "y")));
    assert_eq!(v.value, 2);
    assert_eq!(
        v.reasons.iter().map(|r| r.rule).collect::<Vec<_>>(),
        ["a", "b"]
    );
}

#[test]
fn map_keeps_three_reasons_in_the_order_they_were_added() {
    let v = Verdict::new(1)
        .because(Reason::new("a", "x"))
        .because(Reason::new("b", "y"))
        .because(Reason::new("c", "z"))
        .map(|n| n + 1);
    let rules: Vec<&str> = v.reasons.iter().map(|r| r.rule).collect();
    assert_eq!(rules, vec!["a", "b", "c"]);
    assert_eq!(v.value, 2);
}
