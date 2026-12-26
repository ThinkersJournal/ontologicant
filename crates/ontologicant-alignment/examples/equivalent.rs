// SPDX-License-Identifier: MIT OR Apache-2.0
//! Propose and accept a correspondence between two graphs, then retract it. CI runs this and checks its output against
//! `equivalent.expected`.

use ontologicant_alignment::{Alignment, GraphName, Ref, Side, propose};
use ontologicant_core::AssertionSource;
use ontologicant_graph::{Graph, GraphStore};
use ontologicant_identity::NormalisedMatcher;

fn main() {
    let (mut a, mut b) = (Graph::new(), Graph::new());
    let ea = a.add_entity("Cat");
    let eb = b.add_entity("cat");
    let (na, nb) = (GraphName::new("a").unwrap(), GraphName::new("b").unwrap());
    let side = |name, graph| Side {
        name,
        graph,
        identity: None,
    };
    let proposals = propose(side(&na, &a), side(&nb, &b), &NormalisedMatcher).unwrap();
    println!(
        "proposals: {} ({:?})",
        proposals.len(),
        proposals[0].relation
    );
    let mut alignment = Alignment::new();
    let id = alignment
        .accept(&proposals[0], AssertionSource::asserted("reviewer"))
        .unwrap();
    let (ra, rb) = (
        Ref {
            graph: na,
            entity: ea,
        },
        Ref {
            graph: nb,
            entity: eb,
        },
    );
    println!(
        "accepted {id}; equivalent: {}",
        alignment.equivalent(&ra, &rb)
    );
    alignment.retract(id).unwrap();
    println!(
        "after retract, equivalent: {}",
        alignment.equivalent(&ra, &rb)
    );
}
