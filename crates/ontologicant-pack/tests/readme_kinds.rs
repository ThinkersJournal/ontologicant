// SPDX-License-Identifier: MIT OR Apache-2.0
#![allow(missing_docs)]
//! README: the pack's `kind` must be `"graph"` (`KIND_GRAPH`), `"constraints"` (`KIND_CONSTRAINTS`) or
//! `"identity"` (`KIND_IDENTITY`). The constants carry those strings, and the README text names each pair.
use ontologicant_pack::{KIND_CONSTRAINTS, KIND_GRAPH, KIND_IDENTITY};

fn readme() -> String {
    let path = std::env::var("README_PATH").unwrap_or_else(|_| "../../README.md".into());
    std::fs::read_to_string(path).unwrap().replace("\r\n", "\n")
}

#[test]
fn the_kind_constants_carry_the_strings_the_readme_names() {
    assert_eq!(KIND_GRAPH, "graph");
    assert_eq!(KIND_CONSTRAINTS, "constraints");
    assert_eq!(KIND_IDENTITY, "identity");
}

#[test]
fn the_readme_names_each_kind_string_with_its_constant() {
    let text = readme();
    for (s, c) in [
        (KIND_GRAPH, "KIND_GRAPH"),
        (KIND_CONSTRAINTS, "KIND_CONSTRAINTS"),
        (KIND_IDENTITY, "KIND_IDENTITY"),
    ] {
        let pair = format!("`\"{s}\"` (`{c}`)");
        assert_eq!(
            text.matches(&pair).count(),
            1,
            "README must name {pair} once"
        );
    }
}
