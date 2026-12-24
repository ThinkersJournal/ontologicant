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
