// SPDX-License-Identifier: MIT OR Apache-2.0
//! The README's first program, run by CI. Its printed output is compared with the output block in the README.

use ontologicant_graph::{AssertionSource, Graph, GraphStore, RelationType};
use ontologicant_kinds::Taxonomy;

fn main() {
    let mut g = Graph::new();
    let (tabby, cat, animal) = (
        g.add_entity("tabby"),
        g.add_entity("cat"),
        g.add_entity("animal"),
    );
    let isa = RelationType::new("is-a");
    let src = AssertionSource::asserted("example");
    g.add_relation(tabby, isa.clone(), cat, src.clone())
        .unwrap();
    g.add_relation(cat, isa.clone(), animal, src).unwrap();
    let verdict = Taxonomy::from_graph(&g, &isa).unwrap().is_a(tabby, animal);
    assert!(verdict.value);
    for reason in &verdict.reasons {
        println!("[{}] {}", reason.rule, reason.note);
    }
}
