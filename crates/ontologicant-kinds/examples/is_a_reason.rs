// SPDX-License-Identifier: MIT OR Apache-2.0
//! The reason text of an is-a answer, true and false. CI runs this and checks its output against
//! `is_a_reason.expected`; the reasons name entities by id (`e0`), never by label.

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
    let tax = Taxonomy::from_graph(&g, &isa).unwrap();
    for (a, b) in [(tabby, animal), (animal, tabby)] {
        let verdict = tax.is_a(a, b);
        println!("{a} is-a {b}: {}", verdict.value);
        for r in &verdict.reasons {
            println!("[{}] {}", r.rule, r.note);
        }
    }
}
