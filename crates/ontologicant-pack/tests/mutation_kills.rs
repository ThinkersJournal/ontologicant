// SPDX-License-Identifier: MIT OR Apache-2.0
#![allow(missing_docs)]
use ontologicant_constraints::ConstraintSet;
use ontologicant_graph::Graph;
use ontologicant_identity::IdentityIndex;
use ontologicant_pack::{LoadError, PackError};

#[test]
fn load_error_display_is_exact() {
    assert_eq!(
        LoadError::WrongKind {
            expected: "graph",
            found: "identity".into()
        }
        .to_string(),
        "pack kind is `identity`, expected `graph`"
    );
    assert_eq!(
        LoadError::NotListed("f.txt".into()).to_string(),
        "file `f.txt` is not listed in the pack manifest"
    );
    assert_eq!(
        LoadError::NotText("f.txt".into()).to_string(),
        "file `f.txt` is not valid UTF-8"
    );
    let ce = ConstraintSet::from_text("nonsense\n").unwrap_err();
    assert_eq!(
        LoadError::Constraints(ce.clone()).to_string(),
        format!("constraints: {ce}")
    );
    let ge = Graph::from_text("nonsense\n").unwrap_err();
    assert_eq!(
        LoadError::Graph(ge.clone()).to_string(),
        format!("graph: {ge}")
    );
    let ie = IdentityIndex::from_text("nonsense\n").unwrap_err();
    assert_eq!(
        LoadError::Identity(ie.clone()).to_string(),
        format!("identity: {ie}")
    );
    let pe = PackError::Toml("boom".into());
    let expect = format!("pack: {pe}");
    assert_eq!(LoadError::Pack(pe).to_string(), expect);
}
