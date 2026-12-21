// SPDX-License-Identifier: MIT OR Apache-2.0
//! Compiles and runs every Rust code block of the repository `README.md` as a doctest, so the README a reader copies from is one that compiled.
//! This crate is not published. CI (and you, locally) first copy `../README.md` to `readme-check/README.md`, which is not committed.
#![doc = include_str!("../README.md")]

// The crates the README programs use; named here so they are visibly used.
use ontologicant_alignment as _;
use ontologicant_constraints as _;
use ontologicant_core as _;
use ontologicant_graph as _;
use ontologicant_identity as _;
use ontologicant_kinds as _;
use semanticant_core as _;
