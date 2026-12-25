// SPDX-License-Identifier: MIT OR Apache-2.0
//! A disjointness constraint broken by one entity, with the reason. CI runs this and checks its output against
//! `disjoint.expected`.

use ontologicant_constraints::{Constraint, ConstraintSet};
use ontologicant_graph::{AssertionSource, Graph, GraphStore, RelationType};

fn main() {
    let mut g = Graph::new();
    let (cat, dog, tom) = (
        g.add_entity("cat"),
        g.add_entity("dog"),
        g.add_entity("tom"),
    );
    let isa = RelationType::new("is-a");
    let src = AssertionSource::asserted("example");
    g.add_relation(tom, isa.clone(), cat, src.clone()).unwrap();
    g.add_relation(tom, isa.clone(), dog, src).unwrap();
    let mut set = ConstraintSet::new();
    set.add(Constraint::Disjoint { a: cat, b: dog });
    let report = set.check(&g, &isa).unwrap();
    println!("consistent: {}", report.is_consistent());
    for v in &report.violations {
        for r in &v.reasons {
            println!("[{}] {}", r.rule, r.note);
        }
    }
}
