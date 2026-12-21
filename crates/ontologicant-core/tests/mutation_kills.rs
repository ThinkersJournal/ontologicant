// SPDX-License-Identifier: MIT OR Apache-2.0
#![allow(missing_docs)]
use ontologicant_core::{EntityId, RelationId, RelationType};

#[test]
fn parse_id_error_display_is_exact() {
    let e = "x9".parse::<EntityId>().unwrap_err();
    assert_eq!(e.to_string(), "not a valid identifier: \"x9\"");
    let e = "e1".parse::<RelationId>().unwrap_err();
    assert_eq!(e.to_string(), "not a valid identifier: \"e1\"");
}

#[test]
fn relation_type_as_str_is_the_given_name() {
    assert_eq!(RelationType::new("part-of").as_str(), "part-of");
    assert_eq!(RelationType::new("is-a").as_str(), "is-a");
}

#[test]
fn constructors_set_the_origin() {
    use ontologicant_core::{AssertionSource, Origin};
    assert_eq!(AssertionSource::asserted("s").origin, Origin::Asserted);
    assert_eq!(AssertionSource::derived("s").origin, Origin::Derived);
    assert_ne!(Origin::Asserted, Origin::Derived);
}
