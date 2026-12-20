// SPDX-License-Identifier: MIT OR Apache-2.0
//! `ant-trace`: the small shared substrate of the Ant field projects (OntologicAnt, EpistemologicAnt, SemanticAnt).
//!
//! Holds only what at least two field libraries use (design note `docs/ANT-TRACE-DESIGN-NOTE.md` in the OntologicAnt
//! repository): [`Reason`] and [`Verdict`], with [`ByteRange`] as the span of a reason.
#![doc = include_str!("../README.md")]
#![forbid(unsafe_code)]

mod range;
mod reason;

pub use range::{ByteRange, InvalidRange};
pub use reason::{Reason, Verdict};
