// SPDX-License-Identifier: MIT OR Apache-2.0
//! The README shows a `pack.toml` for the graph pack its program builds, and says `open_graph` reads such a
//! directory. A reader will copy that block, so this test takes it out of the README, puts the real SHA-256 of a
//! graph's text form where the README has its placeholder, writes it beside the file it lists, and opens it.
//!
//! `README_PATH` (a file) replaces the README, so a changed copy can show this test going red.
#![allow(missing_docs)]
use ontologicant_core::{AssertionSource, RelationType};
use ontologicant_graph::{Graph, GraphStore};
use ontologicant_pack::open_graph;
use semanticant_pack::sha256_hex;

const PLACEHOLDER: &str = "<64 lowercase hex characters>";

fn readme() -> String {
    let path = std::env::var("README_PATH")
        .unwrap_or_else(|_| format!("{}/../../README.md", env!("CARGO_MANIFEST_DIR")));
    std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("cannot read {path}: {e}"))
        .replace("\r\n", "\n")
}

/// The one fenced `toml` block of the README that is a pack manifest (it holds `[[files]]`).
fn manifest_block(text: &str) -> String {
    let mut found = Vec::new();
    let mut lines = text.lines();
    while let Some(l) = lines.next() {
        if l.trim() == "```toml" {
            let body: Vec<&str> = lines.by_ref().take_while(|x| x.trim() != "```").collect();
            let body = body.join("\n");
            if body.contains("[[files]]") {
                found.push(body);
            }
        }
    }
    assert_eq!(
        found.len(),
        1,
        "expected exactly one toml block with [[files]] in the README, found {}",
        found.len()
    );
    found.remove(0)
}

fn sample_graph() -> Graph {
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
    g
}

#[test]
fn the_readme_pack_toml_opens_as_a_graph_pack_and_a_changed_file_is_refused() {
    let block = manifest_block(&readme());
    assert!(
        block.contains(PLACEHOLDER),
        "the README block no longer holds the placeholder {PLACEHOLDER}"
    );
    let body = sample_graph().to_text();
    let dir = std::env::temp_dir().join(format!("ontologicant-readme-pack-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("pack.toml"),
        block.replace(PLACEHOLDER, &sha256_hex(body.as_bytes())),
    )
    .unwrap();
    std::fs::write(dir.join("g.txt"), &body).unwrap();

    let loaded = open_graph(&dir, "g.txt").unwrap();
    assert_eq!(loaded.value.entities().count(), 2);
    assert_eq!(loaded.source.source, "pack:demo@1.2.3");

    // The README says a file changed after the manifest was written is refused.
    std::fs::write(dir.join("g.txt"), "tampered\n").unwrap();
    assert!(open_graph(&dir, "g.txt").is_err());
    std::fs::remove_dir_all(&dir).unwrap();
}
