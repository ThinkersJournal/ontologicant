// SPDX-License-Identifier: MIT OR Apache-2.0
#![allow(missing_docs)]
use ontologicant_constraints::{ConstraintSet, ParseError};

#[test]
fn parse_error_display_is_exact() {
    let e = ParseError {
        line: 3,
        problem: "bad".into(),
    };
    assert_eq!(e.to_string(), "line 3: bad");
}

#[test]
fn from_text_reports_one_based_line_numbers() {
    let e = ConstraintSet::from_text("nonsense\n").unwrap_err();
    assert_eq!(e.line, 1);
    let e = ConstraintSet::from_text("functional\tr\nnonsense\n").unwrap_err();
    assert_eq!(e.line, 2);
}
