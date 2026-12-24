// SPDX-License-Identifier: MIT OR Apache-2.0
//! Tests for sentences in the README that no other test asserted.
#![allow(missing_docs)]
use ontologicant_core::{EntityId, Reason, Verdict};

#[test]
fn an_entity_id_parses_back_from_its_printed_form() {
    let id: EntityId = "e3".parse().unwrap();
    assert_eq!(id, EntityId(3));
    assert_eq!(EntityId(3).to_string(), "e3");
    assert_eq!(
        EntityId(41).to_string().parse::<EntityId>().unwrap(),
        EntityId(41)
    );
}

#[test]
fn reason_and_verdict_are_reachable_through_the_core_crate() {
    let v = Verdict::new(7).because(Reason::new("t.rule", "a note"));
    assert_eq!(v.value, 7);
    assert_eq!(
        (v.reasons[0].rule, v.reasons[0].note.as_str()),
        ("t.rule", "a note")
    );
}
