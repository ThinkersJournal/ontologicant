// SPDX-License-Identifier: MIT OR Apache-2.0
//! `ByteRange`: a half-open byte range into some original text.
//!
//! Replaces `semanticant_core::Span` inside [`crate::Reason`] so `ant-trace` needs no text-specific type; `Span` converts into it
//! (`impl From<Span> for ByteRange` lives in `semanticant-core`).

use std::fmt;

/// A half-open byte range `start..end` into the ORIGINAL text, so a caller can quote evidence.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ByteRange {
    start: usize,
    end: usize,
}

/// `start` was greater than `end`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidRange {
    /// The offending start.
    pub start: usize,
    /// The offending end.
    pub end: usize,
}

impl fmt::Display for InvalidRange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "invalid byte range {}..{}: start is after end",
            self.start, self.end
        )
    }
}

impl std::error::Error for InvalidRange {}

impl ByteRange {
    /// Build a range; `start > end` is an error.
    pub fn new(start: usize, end: usize) -> Result<Self, InvalidRange> {
        if start > end {
            return Err(InvalidRange { start, end });
        }
        Ok(Self { start, end })
    }
    /// First byte (inclusive).
    pub fn start(&self) -> usize {
        self.start
    }
    /// Last byte (exclusive).
    pub fn end(&self) -> usize {
        self.end
    }
}

impl TryFrom<(usize, usize)> for ByteRange {
    type Error = InvalidRange;
    fn try_from((start, end): (usize, usize)) -> Result<Self, InvalidRange> {
        ByteRange::new(start, end)
    }
}
