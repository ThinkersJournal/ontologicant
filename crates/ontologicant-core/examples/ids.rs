// SPDX-License-Identifier: MIT OR Apache-2.0
//! Ids print as `e<n>` / `r<n>` and parse back; a source says where an assertion came from. CI runs this and checks
//! its output against `ids.expected`.

use ontologicant_core::{AssertionSource, EntityId, Origin, RelationId, RelationType};

fn main() {
    let id: EntityId = "e3".parse().unwrap();
    println!("{id} {} {}", id.0, RelationId(7));
    let src = AssertionSource::derived("rule-x");
    println!("{} {}", src.source, src.origin == Origin::Derived);
    println!("{}", RelationType::new("is-a").as_str());
    println!("{}", "x3".parse::<EntityId>().is_err());
}
