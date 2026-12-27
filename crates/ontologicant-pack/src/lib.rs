// SPDX-License-Identifier: MIT OR Apache-2.0
//! `ontologicant-pack`: read OntologicAnt data from a SemanticAnt data pack.
//!
//! In your `Cargo.toml`: `ontologicant-pack`, plus `ontologicant-core`, `ontologicant-graph`, `semanticant-core` and `semanticant-pack` for the example below. Give every ontologicant crate the same version: they pin each other exactly (the repository README says how).
//!
//! The pack format and its verification (licence, source and credit required; every listed file's SHA-256 checked;
//! symlinks refused) belong to `semanticant-pack`; this crate only consumes a [`Pack`] that has already passed that
//! and turns one listed file into one of our types. Three pack kinds are understood:
//!
//! | manifest `kind` | file text form | result |
//! |---|---|---|
//! | `constraints` | `ConstraintSet::to_text` | [`ConstraintSet`] |
//! | `graph` | `Graph::to_text` | [`Graph`] |
//! | `identity` | `IdentityIndex::to_text` | [`IdentityIndex`] |
//!
//! The loaders are [`graph`], [`constraints`] and [`identity`] (from a [`Pack`] in memory; each takes the pack and a file
//! name) and [`open_graph`], [`open_constraints`] and [`open_identity`] (from a directory holding `pack.toml`).
//!
//! Signatures: `graph(pack: &Pack, file: &str) -> Result<Loaded<Graph>, LoadError>` (the same shape for `constraints` and
//! `identity`), and `open_graph(dir: &Path, file: &str) -> Result<Loaded<Graph>, LoadError>` (the same shape for
//! `open_constraints` and `open_identity`). [`LoadError`] has one variant for each failure: `Pack` (the pack did not open or
//! verify), `WrongKind`, `NotListed`, `NotText` (not UTF-8), and `Constraints`, `Graph` or `Identity` (the text did not
//! parse). The kind strings are [`KIND_GRAPH`] (`"graph"`), [`KIND_CONSTRAINTS`] (`"constraints"`) and [`KIND_IDENTITY`]
//! (`"identity"`). `Pack` and `PackError` are `semanticant-pack`'s types, re-exported here; `Pack::open(dir)` and
//! `Pack::from_parts` are defined there.
//!
//! Each result comes back in a [`Loaded`] (fields `value` and `source`) with an [`AssertionSource`] naming the pack (`pack:<name>@<version>`), so
//! callers can stamp what they assert from it. The pack's licence and credit stay on the pack's manifest
//! (`semanticant_core::Provenance`); they are deliberately not folded into `AssertionSource`.
//!
//! # Example
//!
//! Build a verified graph pack in memory (a real one comes from [`Pack::open`]) and load it:
//!
//! ```
//! use ontologicant_core::{AssertionSource, Origin, RelationType};
//! use ontologicant_graph::{Graph, GraphStore};
//! use ontologicant_pack::{graph, Pack, KIND_GRAPH};
//! use semanticant_core::pack::{FileEntry, Manifest, Sha256Hex};
//! use semanticant_core::Provenance;
//! use semanticant_pack::sha256_hex;
//! use std::collections::HashMap;
//!
//! let mut g = Graph::new();
//! let cat = g.add_entity("cat");
//! let animal = g.add_entity("animal");
//! g.add_relation(cat, RelationType::new("is-a"), animal, AssertionSource::asserted("example"))
//!     .unwrap();
//! let body = g.to_text();
//!
//! let manifest = Manifest {
//!     name: "demo".into(),
//!     version: "1.2.3".into(),
//!     kind: KIND_GRAPH.into(),
//!     schema: 1,
//!     lang: None,
//!     provenance: Provenance {
//!         source: "hand-written".into(),
//!         licence: "MIT OR Apache-2.0".into(),
//!         credit: "example".into(),
//!         url: None,
//!         retrieved: None,
//!     },
//!     files: vec![FileEntry {
//!         name: "g.txt".into(),
//!         sha256: Sha256Hex::parse(&sha256_hex(body.as_bytes())).unwrap(),
//!     }],
//! };
//! let files = HashMap::from([("g.txt".to_owned(), body.into_bytes())]);
//! let pack = Pack::from_parts(manifest, files).unwrap();
//!
//! let loaded = graph(&pack, "g.txt").unwrap();
//! assert_eq!(loaded.value.entities().count(), 2);
//! assert_eq!(loaded.source.source, "pack:demo@1.2.3");
//! assert_eq!(loaded.source.origin, Origin::Asserted);
//! ```
//!
//! The same route from a directory: write the file and a `pack.toml` that lists it with its SHA-256, then `open_graph`:
//! ```
//! use ontologicant_core::{AssertionSource, RelationType};
//! use ontologicant_graph::{Graph, GraphStore};
//! use ontologicant_pack::open_graph;
//! use semanticant_pack::sha256_hex;
//!
//! let mut g = Graph::new();
//! let (cat, animal) = (g.add_entity("cat"), g.add_entity("animal"));
//! g.add_relation(cat, RelationType::new("is-a"), animal, AssertionSource::asserted("example")).unwrap();
//! let body = g.to_text();
//!
//! let dir = std::env::temp_dir().join(format!("ontologicant-pack-doc-{}", std::process::id()));
//! std::fs::create_dir_all(&dir).unwrap();
//! std::fs::write(dir.join("g.txt"), &body).unwrap();
//! let manifest = format!(
//!     "schema = 1\nname = \"demo\"\nversion = \"1.2.3\"\nkind = \"graph\"\n\n\
//!      [provenance]\nsource = \"hand-written\"\nlicence = \"MIT OR Apache-2.0\"\ncredit = \"example\"\n\n\
//!      [[files]]\nname = \"g.txt\"\nsha256 = \"{}\"\n",
//!     sha256_hex(body.as_bytes())
//! );
//! std::fs::write(dir.join("pack.toml"), manifest).unwrap();
//!
//! let loaded = open_graph(&dir, "g.txt").unwrap();
//! assert_eq!(loaded.value.to_text(), body);
//! std::fs::remove_dir_all(&dir).unwrap();
//! ```

use ontologicant_constraints::{ConstraintSet, ParseError};
use ontologicant_core::AssertionSource;
use ontologicant_graph::{Graph, GraphError};
use ontologicant_identity::{IdentityError, IdentityIndex};
pub use semanticant_pack::{Pack, PackError};
use std::fmt;
use std::path::Path;

/// Manifest `kind` of a constraint-set pack.
pub const KIND_CONSTRAINTS: &str = "constraints";
/// Manifest `kind` of a graph pack.
pub const KIND_GRAPH: &str = "graph";
/// Manifest `kind` of an identity-log pack.
pub const KIND_IDENTITY: &str = "identity";

/// A value read from a pack, with where it came from.
#[derive(Clone, Debug)]
pub struct Loaded<T> {
    /// The value.
    pub value: T,
    /// `pack:<name>@<version>`, as an asserted source.
    pub source: AssertionSource,
}

/// Why loading from a pack failed.
#[derive(Debug)]
pub enum LoadError {
    /// The pack itself could not be opened or verified.
    Pack(PackError),
    /// The manifest `kind` is not the one this loader reads.
    WrongKind {
        /// The kind required.
        expected: &'static str,
        /// The kind the manifest declares.
        found: String,
    },
    /// The named file is not listed in the manifest.
    NotListed(String),
    /// The named file is not valid UTF-8 text.
    NotText(String),
    /// The constraint text did not parse.
    Constraints(ParseError),
    /// The graph text did not parse.
    Graph(GraphError),
    /// The identity text did not replay.
    Identity(IdentityError),
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Pack(e) => write!(f, "pack: {e}"),
            Self::WrongKind { expected, found } => {
                write!(f, "pack kind is `{found}`, expected `{expected}`")
            }
            Self::NotListed(n) => write!(f, "file `{n}` is not listed in the pack manifest"),
            Self::NotText(n) => write!(f, "file `{n}` is not valid UTF-8"),
            Self::Constraints(e) => write!(f, "constraints: {e}"),
            Self::Graph(e) => write!(f, "graph: {e}"),
            Self::Identity(e) => write!(f, "identity: {e}"),
        }
    }
}

impl std::error::Error for LoadError {}

impl From<PackError> for LoadError {
    fn from(e: PackError) -> Self {
        Self::Pack(e)
    }
}

fn text<'a>(pack: &'a Pack, kind: &'static str, file: &str) -> Result<&'a str, LoadError> {
    let found = &pack.manifest().kind;
    if found != kind {
        return Err(LoadError::WrongKind {
            expected: kind,
            found: found.clone(),
        });
    }
    if pack.file(file).is_none() {
        return Err(LoadError::NotListed(file.to_owned()));
    }
    pack.text(file)
        .ok_or_else(|| LoadError::NotText(file.to_owned()))
}

fn source_of(pack: &Pack) -> AssertionSource {
    let m = pack.manifest();
    AssertionSource::asserted(format!("pack:{}@{}", m.name, m.version))
}

/// Read a [`ConstraintSet`] from `file` of a `constraints` pack.
pub fn constraints(pack: &Pack, file: &str) -> Result<Loaded<ConstraintSet>, LoadError> {
    let t = text(pack, KIND_CONSTRAINTS, file)?;
    Ok(Loaded {
        value: ConstraintSet::from_text(t).map_err(LoadError::Constraints)?,
        source: source_of(pack),
    })
}

/// Read a [`Graph`] from `file` of a `graph` pack.
pub fn graph(pack: &Pack, file: &str) -> Result<Loaded<Graph>, LoadError> {
    let t = text(pack, KIND_GRAPH, file)?;
    Ok(Loaded {
        value: Graph::from_text(t).map_err(LoadError::Graph)?,
        source: source_of(pack),
    })
}

/// Read an [`IdentityIndex`] from `file` of an `identity` pack.
pub fn identity(pack: &Pack, file: &str) -> Result<Loaded<IdentityIndex>, LoadError> {
    let t = text(pack, KIND_IDENTITY, file)?;
    Ok(Loaded {
        value: IdentityIndex::from_text(t).map_err(LoadError::Identity)?,
        source: source_of(pack),
    })
}

/// Open and verify the pack in `dir`, then read a [`ConstraintSet`] from `file`.
pub fn open_constraints(dir: &Path, file: &str) -> Result<Loaded<ConstraintSet>, LoadError> {
    constraints(&Pack::open(dir)?, file)
}

/// Open and verify the pack in `dir`, then read a [`Graph`] from `file`.
pub fn open_graph(dir: &Path, file: &str) -> Result<Loaded<Graph>, LoadError> {
    graph(&Pack::open(dir)?, file)
}

/// Open and verify the pack in `dir`, then read an [`IdentityIndex`] from `file`.
pub fn open_identity(dir: &Path, file: &str) -> Result<Loaded<IdentityIndex>, LoadError> {
    identity(&Pack::open(dir)?, file)
}
