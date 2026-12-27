// SPDX-License-Identifier: MIT OR Apache-2.0
//! `ontologicant-kinds`: kinds and relations over an [`ontologicant_graph::Graph`].
//!
//! In your `Cargo.toml`: `ontologicant-kinds` and `ontologicant-graph` (the graph the kinds are read from). Give every ontologicant crate the same version: they pin each other exactly (the repository README says how).
//!
//! * [`Order`]: a transitive, acyclic relation (is-a, part-of, any strict order) read from the graph, with cycle detection
//!   that names the cycle, ancestors, descendants and shortest witness paths.
//! * [`Taxonomy`]: an [`Order`] over an is-a relation, with `is_a` verdicts and lowest common ancestors.
//!   [`Taxonomy::from_graph`] and [`Order::from_graph`] take the graph and the [`RelationType`](ontologicant_graph::RelationType)
//!   to read, and return `Err(`[`Cycle`]`)` if the relation loops (the error names the cycle). `is_a` returns a
//!   `Verdict<bool>` (its `value`, and `reasons`, the steps that justify it); `ancestors` and `descendants` return a
//!   `BTreeSet<EntityId>`, and [`Taxonomy::lowest_common_ancestors`] the set of nearest shared ancestors.
//! * [`Mereology`]: an [`Order`] over a part-of relation (proper parthood) whose axioms are **selected by the user**
//!   ([`Axioms`]); nothing is checked unless asked for, because mereology is contested.
//! * [`Vocabulary`] and [`Closure`]: declared relation properties (transitive, symmetric, reflexive, inverse) and the pairs
//!   they imply, each with the chain of steps that derives it. Functional and inverse-functional are declared here and
//!   enforced by the `ontologicant-constraints` crate.
//!
//! The axioms you can select are `Axiom::WeakSupplementation` and `Axiom::Extensionality` (`Axioms::none().with(axiom)`).
//! The declarable properties are `Property::{Transitive, Symmetric, Reflexive, Irreflexive, Functional,
//! InverseFunctional}`, and `Vocabulary::declare_inverse(a, b)` declares two relation types as inverses.
//!
//! Relation names are plain strings: nothing here is tied to English or to a particular relation name.
//!
//! # Example
//! ```
//! use ontologicant_graph::{AssertionSource, Graph, GraphStore, RelationType};
//! use ontologicant_kinds::Taxonomy;
//!
//! let mut g = Graph::new();
//! let (tabby, cat, animal) = (g.add_entity("tabby"), g.add_entity("cat"), g.add_entity("animal"));
//! let isa = RelationType::new("is-a");
//! let src = AssertionSource::asserted("example");
//! g.add_relation(tabby, isa.clone(), cat, src.clone()).unwrap();
//! g.add_relation(cat, isa.clone(), animal, src).unwrap();
//!
//! let t = Taxonomy::from_graph(&g, &isa).unwrap();
//! let verdict = t.is_a(tabby, animal);
//! assert!(verdict.value); // transitively, and the verdict says why
//! assert!(!verdict.reasons.is_empty());
//! assert!(t.ancestors(tabby).contains(&animal));
//! ```
//!
//! Parts and declared properties (the part-of relation points from part to whole):
//! ```
//! use ontologicant_graph::{AssertionSource, Graph, GraphStore, RelationType};
//! use ontologicant_kinds::{Axiom, Axioms, Mereology, Property, Vocabulary};
//!
//! let mut g = Graph::new();
//! let (wheel, car, fleet) = (g.add_entity("wheel"), g.add_entity("car"), g.add_entity("fleet"));
//! let part_of = RelationType::new("part-of");
//! let src = AssertionSource::asserted("example");
//! g.add_relation(wheel, part_of.clone(), car, src.clone()).unwrap();
//! g.add_relation(car, part_of.clone(), fleet, src).unwrap();
//!
//! let m = Mereology::from_graph(&g, &part_of).unwrap();
//! assert!(m.parts(fleet).contains(&wheel)); // parts are direct and indirect
//! assert!(m.violations(&Axioms::none()).is_empty()); // no axiom is checked unless you select it
//! for v in m.violations(&Axioms::none().with(Axiom::WeakSupplementation)) {
//!     assert_eq!(v.axiom, Axiom::WeakSupplementation); // each names its axiom, entities and a reason
//! }
//!
//! // Declare that part-of is transitive, then ask why a pair holds.
//! let mut vocab = Vocabulary::new();
//! vocab.declare(part_of.clone(), Property::Transitive);
//! let closure = vocab.closure(&g, &part_of);
//! assert!(closure.explain(wheel, fleet).value);
//! assert_eq!(closure.derivation(wheel, fleet).unwrap().len(), 2); // wheel->car, car->fleet
//! ```
#![forbid(unsafe_code)]

mod mereology;
mod order;
mod taxonomy;
mod vocab;

pub use mereology::{Axiom, Axioms, Mereology, Violation};
pub use order::{Cycle, Order};
pub use taxonomy::Taxonomy;
pub use vocab::{Closure, Edge, Property, RelationDecl, Step, Vocabulary};
