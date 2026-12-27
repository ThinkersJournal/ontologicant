// SPDX-License-Identifier: MIT OR Apache-2.0
//! `ontologicant-alignment`: when are entities in two different graphs the same thing?
//!
//! In your `Cargo.toml`: `ontologicant-alignment`, plus `ontologicant-core`, `ontologicant-graph` and `ontologicant-identity` for the example below. Give every ontologicant crate the same version: they pin each other exactly (the repository README says how).
//!
//! A deliberately small first version of cross-graph alignment (the plan it belongs to is in [the note](https://github.com/ThinkersJournal/ontologicant/blob/main/docs/STEP2-ALIGNMENT-NOTE.md)), over `(GraphName, EntityId)` pairs.
//! A correspondence is `Equivalent`, `Narrower`, `Broader` or `Disjoint` ([`Relation`]; section 6 of the note says what
//! each means). `Narrower(a, b)` and `Broader(b, a)` say the same thing, and `Disjoint` is symmetric.
//!
//! * [`propose`] compares the names (label and aliases) of two graphs with an `ontologicant_identity::Matcher` and
//!   returns [`Correspondence`] proposals with reasons, always `Equivalent`: a name says "same", never "narrower".
//!   Proposing changes nothing. The other relations come from a caller that builds a [`Correspondence`] and accepts it.
//! * A [`Side`] is one graph to compare: `name: &GraphName`, `graph: &Graph`, and `identity: Option<&IdentityIndex>` (extra
//!   names from an identity index, or `None`). [`Alignment::accept`] returns the new [`CorrespondenceId`];
//!   [`Alignment::retract`] takes it back; [`Alignment::log`] is the list of [`Entry`] values.
//! * [`Alignment`] is an overlay: accepting a proposal is a separate, logged, undoable step, and neither graph is ever
//!   mutated. Equivalence is transitive over live (accepted, not retracted) correspondences.
//!
//! The graph-name scheme is a plain validated string here, because the addressing that SageAnt, another project in this family, will eventually fix
//! (graph id, chunk id, version, content hash) does not exist yet. [`Ref`] is the one place to change.

//! # Example
//! ```
//! use ontologicant_alignment::{propose, Alignment, GraphName, Ref, Side};
//! use ontologicant_core::AssertionSource;
//! use ontologicant_graph::{Graph, GraphStore};
//! use ontologicant_identity::NormalisedMatcher;
//!
//! let (mut a, mut b) = (Graph::new(), Graph::new());
//! let ea = a.add_entity("Cat");
//! let eb = b.add_entity("cat");
//! let (na, nb) = (GraphName::new("a").unwrap(), GraphName::new("b").unwrap());
//! let side = |name, graph| Side { name, graph, identity: None };
//! let proposals = propose(side(&na, &a), side(&nb, &b), &NormalisedMatcher).unwrap();
//! assert_eq!(proposals.len(), 1);
//!
//! let mut alignment = Alignment::new();
//! alignment.accept(&proposals[0], AssertionSource::asserted("reviewer")).unwrap();
//! let (ra, rb) = (Ref { graph: na, entity: ea }, Ref { graph: nb, entity: eb });
//! assert!(alignment.equivalent(&ra, &rb)); // a and b themselves were never changed
//! ```
//!
//! A correspondence you build yourself (here `Narrower`: everything that is the left entity is also the right one), and a
//! retraction:
//! ```
//! use ontologicant_alignment::{Alignment, Correspondence, GraphName, Ref, Relation};
//! use ontologicant_core::{AssertionSource, EntityId, Reason};
//!
//! let kitten = Ref { graph: GraphName::new("a").unwrap(), entity: EntityId(0) };
//! let cat = Ref { graph: GraphName::new("b").unwrap(), entity: EntityId(0) };
//! let c = Correspondence {
//!     left: kitten.clone(),
//!     right: cat.clone(),
//!     relation: Relation::Narrower,
//!     score: 1.0, // in (0, 1]
//!     reasons: vec![Reason::new("example", "a reviewer said a kitten is a cat")],
//! };
//! let mut alignment = Alignment::new();
//! let id = alignment.accept(&c, AssertionSource::asserted("reviewer")).unwrap();
//! assert!(alignment.narrower(&kitten, &cat) && alignment.broader(&cat, &kitten));
//! alignment.retract(id).unwrap(); // the log keeps the entry, marked retracted
//! assert!(!alignment.narrower(&kitten, &cat));
//! assert_eq!(alignment.log().len(), 1);
//! ```

use ontologicant_core::{AssertionSource, EntityId, Origin, Reason};
use ontologicant_graph::Graph;
use ontologicant_identity::{IdentityIndex, Matcher};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fmt;

/// The name of a graph in an alignment. Non-empty, no control characters.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct GraphName(String);

impl GraphName {
    /// Validate and wrap a name.
    pub fn new(name: impl Into<String>) -> Result<Self, AlignError> {
        let name = name.into();
        if name.is_empty() || name.chars().any(char::is_control) {
            return Err(AlignError::BadGraphName(name));
        }
        Ok(GraphName(name))
    }
    /// The name.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for GraphName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// An entity in a named graph. Entity ids are only unique within one graph.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Ref {
    /// The graph.
    pub graph: GraphName,
    /// The entity in that graph.
    pub entity: EntityId,
}

/// How two entities correspond.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Relation {
    /// The two are the same thing. Symmetric and transitive.
    Equivalent,
    /// `left` is strictly narrower than `right`: everything that is `left` is also `right`, not the reverse.
    Narrower,
    /// `left` is strictly broader than `right`: the same statement as `Narrower` with the sides swapped.
    Broader,
    /// Nothing is both `left` and `right`. Symmetric.
    Disjoint,
}

impl Relation {
    /// The word used in the text form: `equivalent`, `narrower`, `broader` or `disjoint`.
    pub fn as_str(&self) -> &'static str {
        match self {
            Relation::Equivalent => "equivalent",
            Relation::Narrower => "narrower",
            Relation::Broader => "broader",
            Relation::Disjoint => "disjoint",
        }
    }

    fn from_word(w: &str) -> Option<Relation> {
        [
            Relation::Equivalent,
            Relation::Narrower,
            Relation::Broader,
            Relation::Disjoint,
        ]
        .into_iter()
        .find(|r| r.as_str() == w)
    }
}

/// A suggested correspondence. Proposing changes nothing; see [`Alignment::accept`].
#[derive(Clone, Debug, PartialEq)]
pub struct Correspondence {
    /// The entity in the left graph.
    pub left: Ref,
    /// The entity in the right graph.
    pub right: Ref,
    /// How they correspond.
    pub relation: Relation,
    /// Best matcher score over all name pairs, in `(0, 1]`.
    pub score: f64,
    /// The evidence.
    pub reasons: Vec<Reason>,
}

/// One side of a comparison: a named graph, plus optional aliases for its entities.
///
/// A side holds the graph by shared reference, so nothing reached through it can change the graph. This is what the
/// README means by "neither graph was changed". Reading through a side compiles:
///
/// ```
/// use ontologicant_alignment::{GraphName, Side};
/// use ontologicant_graph::{Graph, GraphStore};
///
/// let mut g = Graph::new();
/// g.add_entity("x");
/// let n = GraphName::new("a").unwrap();
/// let side = Side { name: &n, graph: &g, identity: None };
/// assert_eq!(side.graph.label(ontologicant_graph::EntityId(0)).unwrap(), "x");
/// ```
///
/// and changing the graph through it does not:
///
/// ```compile_fail
/// use ontologicant_alignment::{GraphName, Side};
/// use ontologicant_graph::{Graph, GraphStore};
///
/// let g = Graph::new();
/// let n = GraphName::new("a").unwrap();
/// let side = Side { name: &n, graph: &g, identity: None };
/// side.graph.add_entity("x");
/// ```
#[derive(Clone, Copy, Debug)]
pub struct Side<'a> {
    /// The graph's name.
    pub name: &'a GraphName,
    /// The graph.
    pub graph: &'a Graph,
    /// Extra names for its entities, if any.
    pub identity: Option<&'a IdentityIndex>,
}

fn names<'a>(side: &Side<'a>, label: &'a str, e: EntityId) -> Vec<&'a str> {
    let mut v = vec![label];
    if let Some(ix) = side.identity {
        v.extend(ix.aliases(e).iter().map(|a| a.text.as_str()));
    }
    v
}

/// Propose `Equivalent` correspondences between the entities of two graphs, best name pair each. Both graphs'
/// names must differ (within one graph, use `ontologicant-identity`). Ordered by descending score, then by ids.
pub fn propose(
    left: Side<'_>,
    right: Side<'_>,
    matcher: &dyn Matcher,
) -> Result<Vec<Correspondence>, AlignError> {
    if left.name == right.name {
        return Err(AlignError::SameGraph(left.name.clone()));
    }
    let mut out = Vec::new();
    for (le, ll) in left.graph.entities() {
        let ln = names(&left, ll, le);
        for (re, rl) in right.graph.entities() {
            let rn = names(&right, rl, re);
            let mut best: Option<(f64, String)> = None;
            for x in &ln {
                for y in &rn {
                    if let Some(m) = matcher.compare(x, y)
                        && best.as_ref().is_none_or(|(s, _)| m.score > *s)
                    {
                        best = Some((
                            m.score,
                            format!("{}: {x:?} ~ {y:?} ({})", matcher.name(), m.note),
                        ));
                    }
                }
            }
            if let Some((score, note)) = best {
                out.push(Correspondence {
                    left: Ref {
                        graph: left.name.clone(),
                        entity: le,
                    },
                    right: Ref {
                        graph: right.name.clone(),
                        entity: re,
                    },
                    relation: Relation::Equivalent,
                    score,
                    reasons: vec![Reason::new("alignment.match", note)],
                });
            }
        }
    }
    out.sort_by(|a, b| {
        b.score
            .total_cmp(&a.score)
            .then_with(|| (&a.left, &a.right).cmp(&(&b.left, &b.right)))
    });
    Ok(out)
}

/// Propose correspondences from **shared anchored neighbours**, given correspondences already accepted in `anchors`.
///
/// **What it matches:** a left entity `l` and a right entity `r` (not already equivalent through `anchors`) are proposed
/// when at least one neighbour of `l` is equivalent, through live correspondences in `anchors`, to a neighbour of `r`.
/// A neighbour is any entity joined by a relation in either direction. The score is
/// `shared / (|N(l)| + |N(r)| - shared)`, where `shared` is the number of neighbours of `l` that are anchored to some
/// neighbour of `r`.
///
/// **What it does NOT match or claim:** it looks at nothing but graph shape plus your anchors. With no anchors it
/// proposes nothing. It ignores names, relation types, relation direction and the taxonomy, so two entities that are
/// both linked to the same anchored hub (say, two unrelated things that are each "part of" the same car) are proposed
/// as equally as two genuine duplicates. A proposal is a lead with a count behind it, not evidence of sameness; accept
/// only after review or after combining it with a name match. Ordered by descending score, then by ids.
pub fn propose_structural(
    left: Side<'_>,
    right: Side<'_>,
    anchors: &Alignment,
) -> Result<Vec<Correspondence>, AlignError> {
    if left.name == right.name {
        return Err(AlignError::SameGraph(left.name.clone()));
    }
    fn adjacency(g: &Graph) -> BTreeMap<EntityId, BTreeSet<EntityId>> {
        let mut m: BTreeMap<EntityId, BTreeSet<EntityId>> = BTreeMap::new();
        for r in g.relations() {
            if r.from != r.to {
                m.entry(r.from).or_default().insert(r.to);
                m.entry(r.to).or_default().insert(r.from);
            }
        }
        m
    }
    let (la, ra) = (adjacency(left.graph), adjacency(right.graph));
    // For each left entity, the right-graph entities it is equivalent to through live anchors, computed once.
    let mut anchored: BTreeMap<EntityId, BTreeSet<EntityId>> = BTreeMap::new();
    for (e, _) in left.graph.entities() {
        let lref = Ref {
            graph: left.name.clone(),
            entity: e,
        };
        let eq: BTreeSet<EntityId> = anchors
            .equivalents(&lref)
            .into_iter()
            .filter(|x| x.graph == *right.name)
            .map(|x| x.entity)
            .collect();
        if !eq.is_empty() {
            anchored.insert(e, eq);
        }
    }
    let mut out = Vec::new();
    for (&le, ln) in &la {
        for (&re, rn) in &ra {
            if anchored.get(&le).is_some_and(|eq| eq.contains(&re)) {
                continue;
            }
            let shared = ln
                .iter()
                .filter(|n| {
                    anchored
                        .get(n)
                        .is_some_and(|eq| rn.iter().any(|m| eq.contains(m)))
                })
                .count();
            if shared > 0 {
                out.push(Correspondence {
                    left: Ref {
                        graph: left.name.clone(),
                        entity: le,
                    },
                    right: Ref {
                        graph: right.name.clone(),
                        entity: re,
                    },
                    relation: Relation::Equivalent,
                    score: shared as f64 / (ln.len() + rn.len() - shared) as f64,
                    reasons: vec![Reason::new(
                        "alignment.structural",
                        format!(
                            "{shared} of {} neighbours of {le} are anchored to a neighbour of {re} ({} neighbours)",
                            ln.len(),
                            rn.len()
                        ),
                    )],
                });
            }
        }
    }
    out.sort_by(|a, b| {
        b.score
            .total_cmp(&a.score)
            .then_with(|| (&a.left, &a.right).cmp(&(&b.left, &b.right)))
    });
    Ok(out)
}

/// Identifier of an accepted correspondence in the log. Never reused. Displays as `c<n>`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CorrespondenceId(pub u64);

impl fmt::Display for CorrespondenceId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "c{}", self.0)
    }
}

/// Why an alignment operation or a text load failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AlignError {
    /// A graph name was empty or had control characters.
    BadGraphName(String),
    /// Both sides are the same graph; that is identity's job, not alignment's.
    SameGraph(GraphName),
    /// That live correspondence already exists (either direction).
    AlreadyAccepted(CorrespondenceId),
    /// No such correspondence.
    Unknown(CorrespondenceId),
    /// Already retracted.
    AlreadyRetracted(CorrespondenceId),
    /// A score was not finite or not in `(0, 1]`.
    BadScore,
    /// Accepting it would make a thing narrower than itself (or than something equivalent to it).
    NarrowerCycle,
    /// The text form is malformed.
    Parse {
        /// 1-based line number.
        line: usize,
        /// What was wrong.
        problem: String,
    },
}

impl fmt::Display for AlignError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadGraphName(n) => write!(f, "bad graph name {n:?}"),
            Self::SameGraph(g) => {
                write!(f, "both sides are graph {g}; use identity within a graph")
            }
            Self::AlreadyAccepted(c) => write!(f, "already accepted as {c}"),
            Self::Unknown(c) => write!(f, "no such correspondence {c}"),
            Self::AlreadyRetracted(c) => write!(f, "{c} was already retracted"),
            Self::BadScore => f.write_str("score must be finite and in (0, 1]"),
            Self::NarrowerCycle => f.write_str("that would make a thing narrower than itself"),
            Self::Parse { line, problem } => write!(f, "line {line}: {problem}"),
        }
    }
}

impl std::error::Error for AlignError {}

/// An accepted correspondence in the log.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    /// Its id.
    pub id: CorrespondenceId,
    /// What was accepted.
    pub left: Ref,
    /// What was accepted.
    pub right: Ref,
    /// How `left` corresponds to `right`.
    pub relation: Relation,
    /// The score it was proposed with.
    pub score: f64,
    /// Why it was accepted (the proposal's reasons, joined).
    pub why: String,
    /// Who accepted it.
    pub source: AssertionSource,
    /// Whether it has been retracted.
    pub retracted: bool,
}

/// Accepted correspondences between graphs: an append-only log with retraction. An overlay: it never mutates a graph.
#[derive(Clone, Debug, Default)]
pub struct Alignment {
    log: Vec<Entry>,
}

impl Alignment {
    /// An empty alignment.
    pub fn new() -> Self {
        Self::default()
    }

    /// Every entry ever accepted, in order, retracted ones included.
    pub fn log(&self) -> &[Entry] {
        &self.log
    }

    fn live(&self) -> impl Iterator<Item = &Entry> {
        self.log.iter().filter(|e| !e.retracted)
    }

    /// Accept a proposal as a logged correspondence, with the proposal's reasons as the `why`.
    pub fn accept(
        &mut self,
        c: &Correspondence,
        source: AssertionSource,
    ) -> Result<CorrespondenceId, AlignError> {
        if c.left.graph == c.right.graph {
            return Err(AlignError::SameGraph(c.left.graph.clone()));
        }
        if !(c.score.is_finite() && c.score > 0.0 && c.score <= 1.0) {
            return Err(AlignError::BadScore);
        }
        if let Some(e) = self.live().find(|e| {
            (e.left == c.left && e.right == c.right) || (e.left == c.right && e.right == c.left)
        }) {
            return Err(AlignError::AlreadyAccepted(e.id));
        }
        let why = c
            .reasons
            .iter()
            .map(|r| format!("{}: {}", r.rule, r.note))
            .collect::<Vec<_>>()
            .join("; ");
        let id = self.push(
            c.left.clone(),
            c.right.clone(),
            c.relation,
            c.score,
            why,
            source,
        );
        if c.relation != Relation::Disjoint && self.narrower(&c.left, &c.left) {
            self.log.pop();
            return Err(AlignError::NarrowerCycle);
        }
        Ok(id)
    }

    fn push(
        &mut self,
        left: Ref,
        right: Ref,
        relation: Relation,
        score: f64,
        why: String,
        source: AssertionSource,
    ) -> CorrespondenceId {
        let id = CorrespondenceId(self.log.len() as u64);
        self.log.push(Entry {
            id,
            left,
            right,
            relation,
            score,
            why,
            source,
            retracted: false,
        });
        id
    }

    /// Retract an accepted correspondence. The log keeps it, marked retracted.
    ///
    /// ```
    /// use ontologicant_alignment::{propose, Alignment, GraphName, Ref, Side};
    /// use ontologicant_core::AssertionSource;
    /// use ontologicant_graph::{Graph, GraphStore};
    /// use ontologicant_identity::NormalisedMatcher;
    ///
    /// let (mut a, mut b) = (Graph::new(), Graph::new());
    /// let (ea, eb) = (a.add_entity("Cat"), b.add_entity("cat"));
    /// let (na, nb) = (GraphName::new("a").unwrap(), GraphName::new("b").unwrap());
    /// let side = |name, graph| Side { name, graph, identity: None };
    /// let proposals = propose(side(&na, &a), side(&nb, &b), &NormalisedMatcher).unwrap();
    /// let mut alignment = Alignment::new();
    /// let id = alignment.accept(&proposals[0], AssertionSource::asserted("reviewer")).unwrap();
    /// let (ra, rb) = (Ref { graph: na, entity: ea }, Ref { graph: nb, entity: eb });
    /// assert!(alignment.equivalent(&ra, &rb));
    /// alignment.retract(id).unwrap();
    /// assert!(!alignment.equivalent(&ra, &rb)); // retracted: no longer live
    /// ```
    pub fn retract(&mut self, id: CorrespondenceId) -> Result<(), AlignError> {
        let e = self
            .log
            .get_mut(id.0 as usize)
            .ok_or(AlignError::Unknown(id))?;
        if e.retracted {
            return Err(AlignError::AlreadyRetracted(id));
        }
        e.retracted = true;
        Ok(())
    }

    /// Everything equivalent to `r` through live correspondences (transitively), excluding `r` itself, sorted.
    pub fn equivalents(&self, r: &Ref) -> Vec<Ref> {
        let mut adj: BTreeMap<&Ref, Vec<&Ref>> = BTreeMap::new();
        for e in self.live().filter(|e| e.relation == Relation::Equivalent) {
            adj.entry(&e.left).or_default().push(&e.right);
            adj.entry(&e.right).or_default().push(&e.left);
        }
        let mut seen: BTreeSet<&Ref> = BTreeSet::from([r]);
        let mut q = VecDeque::from([r]);
        while let Some(x) = q.pop_front() {
            for &n in adj.get(x).into_iter().flatten() {
                if seen.insert(n) {
                    q.push_back(n);
                }
            }
        }
        seen.into_iter().filter(|x| *x != r).cloned().collect()
    }

    /// Whether `a` and `b` are the same thing through live correspondences.
    pub fn equivalent(&self, a: &Ref, b: &Ref) -> bool {
        a == b || self.equivalents(a).contains(b)
    }

    fn class(&self, r: &Ref) -> Vec<Ref> {
        let mut v = self.equivalents(r);
        v.push(r.clone());
        v
    }

    /// Whether `a` is strictly narrower than `b` through live correspondences: a chain of `Narrower` (or reversed
    /// `Broader`) steps, moving freely between equivalent things. Transitive; nothing is narrower than itself.
    pub fn narrower(&self, a: &Ref, b: &Ref) -> bool {
        let steps: Vec<(&Ref, &Ref)> = self
            .live()
            .filter_map(|e| match e.relation {
                Relation::Narrower => Some((&e.left, &e.right)),
                Relation::Broader => Some((&e.right, &e.left)),
                _ => None,
            })
            .collect();
        let mut reached: BTreeSet<Ref> = BTreeSet::new();
        let mut done: BTreeSet<Ref> = BTreeSet::new();
        let mut queue: VecDeque<Ref> = self.class(a).into();
        while let Some(x) = queue.pop_front() {
            if !done.insert(x.clone()) {
                continue;
            }
            for (lo, hi) in &steps {
                if **lo == x {
                    for n in self.class(hi) {
                        reached.insert(n.clone());
                        queue.push_back(n);
                    }
                }
            }
        }
        reached.contains(b)
    }

    /// Whether `a` is strictly broader than `b`: `b` is narrower than `a`.
    pub fn broader(&self, a: &Ref, b: &Ref) -> bool {
        self.narrower(b, a)
    }

    /// Whether nothing can be both `a` and `b`: some live `Disjoint` pair (either way round) has `a` at or below one
    /// side and `b` at or below the other, where "at or below" is the same, equivalent or narrower. Disjointness is
    /// inherited by narrower things, never by broader ones.
    pub fn disjoint(&self, a: &Ref, b: &Ref) -> bool {
        let at_or_below = |x: &Ref, y: &Ref| x == y || self.equivalent(x, y) || self.narrower(x, y);
        self.live()
            .filter(|e| e.relation == Relation::Disjoint)
            .any(|e| {
                (at_or_below(a, &e.left) && at_or_below(b, &e.right))
                    || (at_or_below(a, &e.right) && at_or_below(b, &e.left))
            })
    }

    /// The line-oriented text form, one `accept` line per log entry in log order (tab separated, `\\`, `\t`, `\n`
    /// escaped in free text), ending in `live` or `retracted`. Loading replays it.
    pub fn to_text(&self) -> String {
        let mut s = String::new();
        for e in &self.log {
            s.push_str(&format!(
                "accept\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
                e.id.0,
                esc(e.left.graph.as_str()),
                e.left.entity.0,
                esc(e.right.graph.as_str()),
                e.right.entity.0,
                e.relation.as_str(),
                e.score,
                if e.source.origin == Origin::Asserted {
                    "asserted"
                } else {
                    "derived"
                },
                esc(&e.source.source),
                esc(&e.why),
                if e.retracted { "retracted" } else { "live" },
            ));
        }
        s
    }

    /// Read the text form written by [`Alignment::to_text`], validating as it replays.
    pub fn from_text(text: &str) -> Result<Alignment, AlignError> {
        let mut out = Alignment::new();
        for (n, line) in text.lines().enumerate() {
            let perr = |p: &str| AlignError::Parse {
                line: n + 1,
                problem: p.to_owned(),
            };
            if line.is_empty() {
                continue;
            }
            let mut f: Vec<&str> = line.split('\t').collect();
            // The form 0.0.13 wrote has no relation field: those lines are `Equivalent`.
            if f.len() == 11 && f[0] == "accept" {
                f.insert(6, "equivalent");
            }
            match f.as_slice() {
                [
                    "accept",
                    id,
                    lg,
                    le,
                    rg,
                    re,
                    relation,
                    score,
                    origin,
                    source,
                    why,
                    state,
                ] => {
                    let id: u64 = id.parse().map_err(|_| perr("bad id"))?;
                    if id != out.log.len() as u64 {
                        return Err(perr("ids must be consecutive from 0"));
                    }
                    let ent = |s: &str| {
                        s.parse::<u64>()
                            .map(EntityId)
                            .map_err(|_| perr("bad entity id"))
                    };
                    let left = Ref {
                        graph: GraphName::new(unesc(lg))?,
                        entity: ent(le)?,
                    };
                    let right = Ref {
                        graph: GraphName::new(unesc(rg))?,
                        entity: ent(re)?,
                    };
                    let score: f64 = score.parse().map_err(|_| perr("bad score"))?;
                    let source = match *origin {
                        "asserted" => AssertionSource::asserted(unesc(source)),
                        "derived" => AssertionSource::derived(unesc(source)),
                        _ => return Err(perr("origin must be asserted or derived")),
                    };
                    let relation = Relation::from_word(relation).ok_or_else(|| {
                        perr("relation must be equivalent, narrower, broader or disjoint")
                    })?;
                    let c = Correspondence {
                        left,
                        right,
                        relation,
                        score,
                        reasons: vec![],
                    };
                    let retracted = match *state {
                        "live" => false,
                        "retracted" => true,
                        _ => return Err(perr("state must be live or retracted")),
                    };
                    // A retracted entry is history, so it may repeat a pair; a live one is checked like `accept`.
                    let got = if retracted {
                        if c.left.graph == c.right.graph {
                            return Err(AlignError::SameGraph(c.left.graph));
                        }
                        if !(c.score.is_finite() && c.score > 0.0 && c.score <= 1.0) {
                            return Err(AlignError::BadScore);
                        }
                        let id = out.push(c.left, c.right, c.relation, c.score, unesc(why), source);
                        out.retract(id)?;
                        id
                    } else {
                        let id = out.accept(&c, source)?;
                        out.log[id.0 as usize].why = unesc(why);
                        id
                    };
                    debug_assert_eq!(got.0, out.log.len() as u64 - 1);
                }
                _ => return Err(perr("unrecognised line")),
            }
        }
        Ok(out)
    }
}

#[cfg(feature = "json")]
#[derive(serde::Serialize, serde::Deserialize)]
struct JsonEntry {
    left_graph: String,
    left_entity: u64,
    right_graph: String,
    right_entity: u64,
    #[serde(default = "default_relation")]
    relation: String,
    score: f64,
    origin: String,
    source: String,
    why: String,
    retracted: bool,
}

#[cfg(feature = "json")]
fn default_relation() -> String {
    "equivalent".to_owned()
}

#[cfg(feature = "json")]
#[derive(serde::Serialize, serde::Deserialize)]
struct JsonAlignment {
    version: u32,
    entries: Vec<JsonEntry>,
}

#[cfg(feature = "json")]
impl Alignment {
    /// Serialise to JSON: `{"version":1,"entries":[{left_graph,left_entity,right_graph,right_entity,relation,score,origin,source,why,retracted}]}`
    /// in log order (the entry's id is its position).
    pub fn to_json(&self) -> String {
        let doc = JsonAlignment {
            version: 1,
            entries: self
                .log
                .iter()
                .map(|e| JsonEntry {
                    left_graph: e.left.graph.as_str().to_owned(),
                    left_entity: e.left.entity.0,
                    right_graph: e.right.graph.as_str().to_owned(),
                    right_entity: e.right.entity.0,
                    relation: e.relation.as_str().to_owned(),
                    score: e.score,
                    origin: if e.source.origin == Origin::Asserted {
                        "asserted".into()
                    } else {
                        "derived".into()
                    },
                    source: e.source.source.clone(),
                    why: e.why.clone(),
                    retracted: e.retracted,
                })
                .collect(),
        };
        serde_json::to_string(&doc).expect("alignment always serialises")
    }

    /// Read the JSON form written by [`Alignment::to_json`]. It is replayed through the text form's validation, so both
    /// forms accept and refuse exactly the same alignments; a [`AlignError::Parse`] `line` is the 1-based entry number
    /// (0 for a document-level problem).
    pub fn from_json(json: &str) -> Result<Alignment, AlignError> {
        let bad = |m: String| AlignError::Parse {
            line: 0,
            problem: m,
        };
        let doc: JsonAlignment = serde_json::from_str(json).map_err(|e| bad(e.to_string()))?;
        if doc.version != 1 {
            return Err(bad("unsupported version".into()));
        }
        let mut text = String::new();
        for (i, e) in doc.entries.iter().enumerate() {
            text.push_str(&format!(
                "accept\t{i}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
                esc(&e.left_graph),
                e.left_entity,
                esc(&e.right_graph),
                e.right_entity,
                esc(&e.relation),
                e.score,
                e.origin,
                esc(&e.source),
                esc(&e.why),
                if e.retracted { "retracted" } else { "live" },
            ));
        }
        Alignment::from_text(&text)
    }
}

fn esc(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('\t', "\\t")
        .replace('\n', "\\n")
}

fn unesc(s: &str) -> String {
    let mut out = String::new();
    let mut it = s.chars();
    while let Some(c) = it.next() {
        if c == '\\' {
            match it.next() {
                Some('t') => out.push('\t'),
                Some('n') => out.push('\n'),
                Some(o) => out.push(o),
                None => out.push('\\'),
            }
        } else {
            out.push(c);
        }
    }
    out
}
