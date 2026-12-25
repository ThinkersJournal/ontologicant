// SPDX-License-Identifier: MIT OR Apache-2.0
//! Build a two-entity graph, print its text form and read it back. CI runs this and checks its output against
//! `text_form.expected`.

use ontologicant_graph::{AssertionSource, Graph, GraphStore, RelationType};

fn main() {
    let mut g = Graph::new();
    let cat = g.add_entity("cat");
    let animal = g.add_entity("animal");
    g.add_relation(
        cat,
        RelationType::new("is-a"),
        animal,
        AssertionSource::asserted("example"),
    )
    .unwrap();
    let text = g.to_text();
    print!("{text}");
    let back = Graph::from_text(&text).unwrap();
    println!("same text after reading back: {}", back.to_text() == text);
    println!("entities: {}", back.entities().count());
}
