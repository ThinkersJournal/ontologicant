// SPDX-License-Identifier: MIT OR Apache-2.0
//! Build a verified graph pack in memory and load a graph from it. CI runs this and checks its output against
//! `load_graph.expected`.

use ontologicant_core::{AssertionSource, RelationType};
use ontologicant_graph::{Graph, GraphStore};
use ontologicant_pack::{KIND_GRAPH, Pack, graph};
use semanticant_core::Provenance;
use semanticant_core::pack::{FileEntry, Manifest, Sha256Hex};
use semanticant_pack::sha256_hex;
use std::collections::HashMap;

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
    let body = g.to_text();
    let manifest = Manifest {
        name: "demo".into(),
        version: "1.2.3".into(),
        kind: KIND_GRAPH.into(),
        schema: 1,
        lang: None,
        provenance: Provenance {
            source: "hand-written".into(),
            licence: "MIT OR Apache-2.0".into(),
            credit: "example".into(),
            url: None,
            retrieved: None,
        },
        files: vec![FileEntry {
            name: "g.txt".into(),
            sha256: Sha256Hex::parse(&sha256_hex(body.as_bytes())).unwrap(),
        }],
    };
    let files = HashMap::from([("g.txt".to_owned(), body.into_bytes())]);
    let pack = Pack::from_parts(manifest, files).unwrap();
    let loaded = graph(&pack, "g.txt").unwrap();
    println!("entities: {}", loaded.value.entities().count());
    println!("source: {}", loaded.source.source);
}
