// SPDX-License-Identifier: MIT OR Apache-2.0
#![allow(missing_docs)]
//! README: `Verdict` and `Reason` come from `semanticant-core`. The core crate re-exports those very types.
use std::any::TypeId;

#[test]
fn verdict_and_reason_are_the_semanticant_core_types() {
    assert_eq!(
        TypeId::of::<ontologicant_core::Verdict<bool>>(),
        TypeId::of::<semanticant_core::Verdict<bool>>()
    );
    assert_eq!(
        TypeId::of::<ontologicant_core::Reason>(),
        TypeId::of::<semanticant_core::Reason>()
    );
}
