# OntologicAnt

Comprehensive tool libraries covering the whole field of ontology and ontological analysis.

**Status: early.** Seven crates and the shared `ant-trace` crate are built and tested, all eight published on crates.io at 0.1.1 (read 2026-12-25):

- `ant-trace`: the reason trace (`Reason`, `Verdict` and `ByteRange`) shared by the Ant projects.
- `ontologicant-core`: stable ids, relation types, assertion sources.
- `ontologicant-graph`: a labelled directed multigraph with a documented text form; optional `petgraph` interop.
- `ontologicant-kinds`: taxonomy and mereology with user-selected axioms, declared relation properties and their closures, every verdict with reasons.
- `ontologicant-identity`: aliases, canonical ids, merge / split / undo over an append-only log, matchers.
- `ontologicant-constraints`: disjointness, cardinality, domain/range, functional checks, each violation with reasons.
- `ontologicant-pack`: reads constraint sets, graphs and identity logs from a verified SemanticAnt data pack (`semanticant-pack` from crates.io).
- `ontologicant-alignment`: `Equivalent`, `Narrower`, `Broader` and `Disjoint` correspondences between named graphs (proposals by name matching, and shape-only structural proposals given anchors, are `Equivalent`), accepted as a retractable overlay.

## A first program

Depend on the crates from crates.io; they pin each other by exact version, so use the same version for every ontologicant crate you add. You need `ontologicant-graph` and `ontologicant-kinds`; `ontologicant-core` comes in with them (and itself depends on `semanticant-core` from crates.io; the pack crate also on `semanticant-pack`). In your own `Cargo.toml`:

```toml
[dependencies]
ontologicant-graph = "0.1.1"
ontologicant-kinds = "0.1.1"
```

Put the program below inside `fn main() { ... }` of a new binary crate (`cargo new`); every program further down that shows no `fn main` of its own goes inside one the same way, and one that has its own (like the pack ones) goes in as it is. To try several, give each its own file under `src/bin/` and run it with `cargo run --bin <name>`; it prints one line, shown after it. The programs further down need more crates, all at the same `0.1.1`: identity, `ontologicant-identity`; alignment, `ontologicant-core`, `ontologicant-graph`, `ontologicant-identity` and `ontologicant-alignment`; constraints, `ontologicant-constraints`, `ontologicant-graph` and `ontologicant-kinds`; pack, `ontologicant-pack`, `ontologicant-core`, `ontologicant-graph`, `semanticant-core` and `semanticant-pack` (the last two at `0.1.2`; see its bullet). Each program's `use` lines show which crates it takes.


```rust
use ontologicant_graph::{AssertionSource, Graph, GraphStore, RelationType};
use ontologicant_kinds::Taxonomy;

let mut g = Graph::new();
let (tabby, cat, animal) = (g.add_entity("tabby"), g.add_entity("cat"), g.add_entity("animal"));
let isa = RelationType::new("is-a");
let src = AssertionSource::asserted("example");
g.add_relation(tabby, isa.clone(), cat, src.clone()).unwrap();
g.add_relation(cat, isa.clone(), animal, src).unwrap();
let verdict = Taxonomy::from_graph(&g, &isa).unwrap().is_a(tabby, animal);
assert!(verdict.value);
for reason in &verdict.reasons {
    println!("[{}] {}", reason.rule, reason.note); // ids, not labels: "e0 is below e2 via e0 -> e1 -> e2"
}
```

`Taxonomy::from_graph` returns an error naming the cycle if the relation has one. To turn an id in a reason back into a name, call `graph.label(id)`. `GraphStore` must be imported or `add_entity` and `add_relation` are not in scope. A `Verdict` has `value` and `reasons`; at these versions `Verdict` and `Reason` come from `semanticant-core` (re-exported as `ontologicant_core::{Verdict, Reason}`, so you need no extra dependency to read them). `ant-trace` has its own `Reason`, `Verdict` and `ByteRange` that these crates do not use yet; do not mix the two sets of types in one program. See `UPGRADING.md`. The runnable version is the crate-level example in `crates/ontologicant-kinds/src/lib.rs`, which `cargo test --doc` runs. The same program is `crates/ontologicant-kinds/examples/quickstart.rs`; CI runs it with `cargo run -p ontologicant-kinds --example quickstart` and checks that it prints exactly this.

Output of the example:

```text
[kinds.taxonomy.is-a-chain] e0 is below e2 via e0 -> e1 -> e2
```

Where to start in the other crates (each has a runnable crate-level example at the top of its `src/lib.rs`, run by `cargo test --doc`):

- `ontologicant-identity`: `IdentityIndex::new()`, `add_alias(EntityId, &str, AssertionSource)`, `propose_merges(&NormalisedMatcher) -> Vec<MergeProposal>`, `apply(&proposal, source) -> Result<OpId, IdentityError>`, `merge(a, b, why: &str, source) -> Result<OpId, IdentityError>` (declares two entities the same directly, with no proposal, for names that do not match; `AlreadySame` if they already are), `undo(op: OpId, why: &str, source) -> Result<OpId, IdentityError>` (pass the `OpId` that `apply` or `merge` returned; an op can be undone once, and an undo cannot be undone), `same(a, b)`. `NormalisedMatcher` is a unit struct (write `&NormalisedMatcher`). Proposing changes nothing; applying is a separate logged step. An `EntityId` is `EntityId(0)`, `EntityId(1)`, ... (re-exported by the identity crate with `AssertionSource`), or one you got from `Graph::add_entity`; the identity crate does not need the graph crate:

```rust
use ontologicant_identity::{AssertionSource, EntityId, IdentityIndex, NormalisedMatcher};

let (a, b) = (EntityId(0), EntityId(1));
let mut ix = IdentityIndex::new();
ix.add_alias(a, "Cat", AssertionSource::asserted("example"));
ix.add_alias(b, "cat", AssertionSource::asserted("example"));
let proposals = ix.propose_merges(&NormalisedMatcher);
assert_eq!(proposals.len(), 1); // proposing changed nothing
let op = ix.apply(&proposals[0], AssertionSource::asserted("reviewer")).unwrap();
assert!(ix.same(a, b));
ix.undo(op, "not the same cat", AssertionSource::asserted("reviewer")).unwrap();
assert!(!ix.same(a, b)); // undone; the log still holds both steps
```

Two entities whose names do not match are merged directly. `merge` needs no `add_alias` first and its `OpId` is undone the same way:

```rust
use ontologicant_identity::{AssertionSource, EntityId, IdentityIndex};

let (tabby, kitty) = (EntityId(0), EntityId(1));
let mut ix = IdentityIndex::new();
let op = ix.merge(tabby, kitty, "same cat", AssertionSource::asserted("reviewer")).unwrap();
assert!(ix.same(tabby, kitty));
ix.undo(op, "mistake", AssertionSource::asserted("reviewer")).unwrap();
assert!(!ix.same(tabby, kitty));
```

- `ontologicant-alignment`: `propose(Side, Side, &NormalisedMatcher) -> Result<Vec<Correspondence>, _>`, then `Alignment::new()`, `accept(&correspondence, source) -> Result<CorrespondenceId, AlignError>` (the program below keeps only the `unwrap()`, not the id) and `equivalent(&Ref, &Ref)`. A `Side` is `Side { name: &GraphName, graph: &Graph, identity: None }` (`identity` is an `Option<&IdentityIndex>`); `GraphName::new("a")` returns a `Result`; a `Ref` is `Ref { graph: GraphName, entity: EntityId }`. Add `ontologicant-graph`, `ontologicant-identity` and `ontologicant-core` (for `AssertionSource`) as dependencies:

```rust
use ontologicant_alignment::{propose, Alignment, GraphName, Ref, Side};
use ontologicant_core::AssertionSource;
use ontologicant_graph::{Graph, GraphStore};
use ontologicant_identity::NormalisedMatcher;

let (mut a, mut b) = (Graph::new(), Graph::new());
let ea = a.add_entity("Cat");
let eb = b.add_entity("cat");
let (na, nb) = (GraphName::new("a").unwrap(), GraphName::new("b").unwrap());
let side = |name, graph| Side { name, graph, identity: None };
let proposals = propose(side(&na, &a), side(&nb, &b), &NormalisedMatcher).unwrap();
let mut alignment = Alignment::new();
alignment.accept(&proposals[0], AssertionSource::asserted("reviewer")).unwrap();
let (ra, rb) = (Ref { graph: na, entity: ea }, Ref { graph: nb, entity: eb });
assert!(alignment.equivalent(&ra, &rb)); // neither graph was changed
```

`propose` only ever says `Equivalent`, because a name never says "narrower". The other three relations come from you: build a `Correspondence { left, right, relation, score, reasons }` with `relation: Relation::Equivalent` (as `propose` gives), `Relation::Narrower` (left is strictly narrower than right: a kind of it), `Relation::Broader` (the same statement with the sides swapped) or `Relation::Disjoint` (nothing is both), and `accept` it. `Relation`, `Correspondence`, `Ref`, `GraphName` and `CorrespondenceId` are all imported from `ontologicant_alignment`. What you can ask, all returning `bool` (a pair nothing relates is simply `false`):

- `narrower(&a, &b)` and `broader(&a, &b)`: `Narrower(a, b)` accepted means `broader(&b, &a)` is true. `narrower` is transitive and passes through equivalent things, and `narrower(a, a)` is always false.
- `disjoint(&a, &b)`: symmetric, inherited by anything narrower than either side (not by anything broader), and it follows equivalents.
- `equivalent` and `equivalents` read only `Equivalent` entries.

What `accept` refuses (read `AlignError` with `Display`):

- `SameGraph`: both sides of a correspondence must be in different graphs, a thing against itself included. Two things of one graph are related only through entities of other graphs, for example a stand-in entity in a second graph joined to one of them with `Equivalent`.
- `AlreadyAccepted`: a pair has one live relation; a `Narrower` and the `Broader` of the same two things count as one pair, and so does `Narrower(a, b)` followed by `Narrower(b, a)` (the second is `AlreadyAccepted`, not `NarrowerCycle`). A retracted pair can be accepted again; it gets a new id.
- `NarrowerCycle`: a cycle of any length that would make a thing narrower than itself.
- Not checked: a `Disjoint` that contradicts an `Equivalent` or `Narrower` stated elsewhere is accepted without a warning, and both `narrower` and `disjoint` then answer true for the pair, so check such statements first.

Undo, save and load:

- `accept` returns a `CorrespondenceId` (`CorrespondenceId(pub u64)`, so `CorrespondenceId(9999)` is an id the log never held). `alignment.retract(id) -> Result<(), AlignError>` takes that statement back: a repeat is `AlreadyRetracted`, an unknown id is `Unknown`. Ids print as `c0`, `c1`, and so on. Answers change only if nothing else still supports them (a narrower that also follows through another chain stays true).
- `alignment.to_text() -> String` and `Alignment::from_text(&str) -> Result<Alignment, AlignError>` write and read tab-separated lines, one per correspondence, with no header line. The 12 fields in order: `accept`; id; left graph; left entity (the bare number of its `EntityId`, which counts per graph); right graph; right entity; the relation word (`equivalent`, `narrower`, `broader` or `disjoint`); score; origin (the kind of source, e.g. `asserted`); source (the name, e.g. `reviewer`; both come from the `AssertionSource` given to `accept`); reason (`rule: note`); `live` or `retracted`. A retracted line is kept, with its relation word.
- With `features = ["json"]` on the alignment crate, `to_json() -> String` and `from_json(&str) -> Result<Alignment, AlignError>` do the same, as `{"version":1,"entries":[...]}` with one object per correspondence and a `retracted` flag.

```rust
use ontologicant_alignment::{Alignment, Correspondence, GraphName, Ref, Relation};
use ontologicant_core::{AssertionSource, EntityId, Reason};

let r = |g: &str, e: u64| Ref { graph: GraphName::new(g).unwrap(), entity: EntityId(e) };
let (tabby, cat, rock) = (r("pets", 0), r("animals", 0), r("things", 0));
let said = |relation, left: &Ref, right: &Ref| Correspondence {
    left: left.clone(),
    right: right.clone(),
    relation,
    score: 0.9, // your confidence, in (0, 1]
    reasons: vec![Reason::new("review.note", "stated by the reviewer")],
};
let mut alignment = Alignment::new();
let who = AssertionSource::asserted("reviewer");
alignment.accept(&said(Relation::Narrower, &tabby, &cat), who.clone()).unwrap();
alignment.accept(&said(Relation::Disjoint, &cat, &rock), who).unwrap();
assert!(alignment.broader(&cat, &tabby) && !alignment.narrower(&cat, &tabby));
assert!(alignment.disjoint(&rock, &tabby)); // inherited by what is narrower
assert!(!alignment.equivalent(&tabby, &cat)); // narrower is not equivalent
```

- `ontologicant-constraints`: `ConstraintSet::add(Constraint::Disjoint { a, b })` then `check(&graph, &relation_type)`; the report lists each violation with reasons.
- `ontologicant-pack`: loads a verified SemanticAnt data pack (`Pack::from_parts`, then `graph(&pack, "file")`). Add `ontologicant-core`, `ontologicant-graph`, `semanticant-core = "0.1.2"` and `semanticant-pack = "0.1.2"` as dependencies (the pack's manifest and file-hash types live in those two). A pack is a manifest (`name`, `version`, `kind`, `schema`, `lang`, `provenance`, and `files`, each with a name and the SHA-256 of its bytes) plus the files' bytes by name; `Pack::from_parts` checks them and returns a `Result`. To load from a directory instead, see after the program. The program below builds one in memory holding a graph's text form, loads the graph back, and prints `entities: 2` then `source: pack:demo@1.2.3` (`graph` returns the graph with its assertion source):

```rust
use ontologicant_core::{AssertionSource, RelationType};
use ontologicant_graph::{Graph, GraphStore};
use ontologicant_pack::{KIND_GRAPH, Pack, graph};
use semanticant_core::Provenance;
use semanticant_core::pack::{FileEntry, Manifest, Sha256Hex};
use semanticant_pack::sha256_hex;
use std::collections::HashMap;

fn main() {
    let mut g = Graph::new();
    let cat = g.add_entity("cat");
    let animal = g.add_entity("animal");
    g.add_relation(
        cat,
        RelationType::new("is-a"),
        animal,
        AssertionSource::asserted("example"),
    )
    .unwrap();
    let body = g.to_text();
    let manifest = Manifest {
        name: "demo".into(),
        version: "1.2.3".into(),
        kind: KIND_GRAPH.into(),
        schema: 1,
        lang: None,
        provenance: Provenance {
            source: "hand-written".into(),
            licence: "MIT OR Apache-2.0".into(),
            credit: "example".into(),
            url: None,
            retrieved: None,
        },
        files: vec![FileEntry {
            name: "g.txt".into(),
            sha256: Sha256Hex::parse(&sha256_hex(body.as_bytes())).unwrap(),
        }],
    };
    let files = HashMap::from([("g.txt".to_owned(), body.into_bytes())]);
    let pack = Pack::from_parts(manifest, files).unwrap();
    let loaded = graph(&pack, "g.txt").unwrap();
    println!("entities: {}", loaded.value.entities().count());
    println!("source: {}", loaded.source.source);
}
```

Loading from a directory (the dependencies are the in-memory program's): to make the directory, write `g.to_text()` (the program's `body`) to `g.txt`, take `sha256_hex` of those same bytes for the manifest, and save the manifest as `pack.toml` beside it. `ontologicant_pack::open_graph(dir: &Path, "g.txt") -> Result<Loaded<Graph>, LoadError>` gives the same `Loaded` (value and source) as `graph(&pack, ...)`; `open_constraints` and `open_identity` do the same for the other two kinds. The pack's `kind` must be the one the loader reads: `"graph"` (`KIND_GRAPH`), `"constraints"` (`KIND_CONSTRAINTS`) or `"identity"` (`KIND_IDENTITY`). `dir` holds a file named `pack.toml` and every file it lists (a missing file is refused, and so is a symlink as the file itself). The files are checked against the manifest's SHA-256 values, so a file changed after the manifest was written fails with `LoadError::Pack(PackError::ChecksumMismatch ..)`. `sha256` is the lowercase hex SHA-256 of the file's bytes (the program's `sha256_hex(body.as_bytes())`, 64 characters); `lang`, and `url` and `retrieved` under `[provenance]`, are optional. A manifest for the graph above:

```toml
schema = 1
name = "demo"
version = "1.2.3"
kind = "graph"

[provenance]
source = "hand-written"
licence = "MIT OR Apache-2.0"
credit = "example"

[[files]]
name = "g.txt"
sha256 = "<64 lowercase hex characters>"
```

The whole route in one program (the same graph, the manifest from `format!` with the real hash, then `open_graph`; it prints `entities: 2`; `LoadError` and `PackError`, the error types, are also exported by `ontologicant_pack`):

```rust
use ontologicant_core::{AssertionSource, RelationType};
use ontologicant_graph::{Graph, GraphStore};
use ontologicant_pack::open_graph;
use semanticant_pack::sha256_hex;

fn main() {
    let mut g = Graph::new();
    let cat = g.add_entity("cat");
    let animal = g.add_entity("animal");
    g.add_relation(
        cat,
        RelationType::new("is-a"),
        animal,
        AssertionSource::asserted("example"),
    )
    .unwrap();
    let body = g.to_text();

    let dir = std::env::temp_dir().join(format!("ontologicant-readme-pack-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("g.txt"), &body).unwrap();
    let manifest = format!(
        "schema = 1\nname = \"demo\"\nversion = \"1.2.3\"\nkind = \"graph\"\n\n\
         [provenance]\nsource = \"hand-written\"\nlicence = \"MIT OR Apache-2.0\"\ncredit = \"example\"\n\n\
         [[files]]\nname = \"g.txt\"\nsha256 = \"{}\"\n",
        sha256_hex(body.as_bytes())
    );
    std::fs::write(dir.join("pack.toml"), manifest).unwrap();

    let loaded = open_graph(&dir, "g.txt").unwrap();
    assert_eq!(loaded.value.to_text(), body);
    println!("entities: {}", loaded.value.entities().count());
    std::fs::remove_dir_all(&dir).unwrap();
}
```

`AssertionSource`, `EntityId` and the other ids are defined in `ontologicant-core`; the graph and identity crates re-export what their own API uses, so either import path works.

Reading a graph back, checking a constraint and a part-of order, with names instead of ids (the report and the reasons hold ids; `graph.label(id)` returns a `Result`; reason text is free text with ids in it, so there is no structured field to map, only the `entities` of a violation):

```rust
use ontologicant_constraints::{Constraint, ConstraintSet};
use ontologicant_graph::{AssertionSource, Graph, GraphStore, RelationType};
use ontologicant_kinds::{Axioms, Mereology};

let mut g = Graph::new();
let (cat, dog, tom, tail) = (g.add_entity("cat"), g.add_entity("dog"), g.add_entity("tom"), g.add_entity("tail"));
let (isa, part_of) = (RelationType::new("is-a"), RelationType::new("part-of"));
let src = AssertionSource::asserted("example");
g.add_relation(tom, isa.clone(), cat, src.clone()).unwrap();
g.add_relation(tom, isa.clone(), dog, src.clone()).unwrap();
g.add_relation(tail, part_of.clone(), tom, src).unwrap(); // part -> whole

let mut set = ConstraintSet::new();
set.add(Constraint::Disjoint { a: cat, b: dog });
let report = set.check(&g, &isa).unwrap(); // Result<Report, Cycle>; is-a is the taxonomy relation
for v in &report.violations {
    let names: Vec<&str> = v.entities.iter().map(|e| g.label(*e).unwrap()).collect();
    println!("violation on {names:?}: {}", v.reasons[0].note);
}
assert!(!report.is_consistent());

let parts = Mereology::from_graph(&g, &part_of).unwrap(); // a cycle in part-of is an error
assert_eq!(parts.parts(tom).len(), 1);
assert!(parts.violations(&Axioms::none()).is_empty()); // no axiom is checked unless you ask

for (id, label) in g.entities() {
    println!("{id:?} = {label}");
}
for r in g.relations() {
    println!("{} {} {}", g.label(r.from).unwrap(), r.rtype.as_str(), g.label(r.to).unwrap());
}
```

What the calls return, so you can print names: `Taxonomy::ancestors(e)` and `descendants(e)`, `Mereology::parts(whole)` (all proper parts, direct and indirect) and `wholes(part)` return a `BTreeSet<EntityId>`; `Mereology::violations(&Axioms)` returns a `Vec<Violation>` (fields `axiom`, `entities`, and one `reason: String`; a constraint violation has `reasons: Vec<Reason>` instead); `Axiom` and `Axioms` are exported from `ontologicant_kinds`, and a non-empty `Axioms` is built with `Axioms::none().with(Axiom::WeakSupplementation)` (or `Axiom::Extensionality`); a constraint violation's `entities` lists the offender first, then the entities of the broken constraint; `Graph::relations()` yields `Relation { id, from, rtype, to, assertion }`, so `r.assertion` is the source a relation was asserted with; `Alignment::equivalents(&Ref)` returns a sorted `Vec<Ref>` of everything equivalent to a `Ref` through live correspondences, not including the `Ref` itself. An `EntityId` is `EntityId(u64)` (public field), prints as `e<n>` and parses back with `"e3".parse::<EntityId>()`; every reason (taxonomy, constraints, mereology) is written with those `e<n>` tokens, never labels; a disjointness reason names only the offender and the two classes, not the chain between them; `Axiom::WeakSupplementation` reports any proper part whose whole has no other part that stays clear of it, so a single part-of edge already violates it. This turns a reason into names:

```rust
use ontologicant_graph::{EntityId, Graph, GraphStore};

fn with_names(g: &Graph, text: &str) -> String {
    // split on anything that is not part of a word, so `e2,` and `(e2)` still map
    let mut out = String::new();
    let mut word = String::new();
    for c in text.chars().chain(std::iter::once(' ')) {
        if c.is_alphanumeric() {
            word.push(c);
            continue;
        }
        match word.parse::<EntityId>().ok().and_then(|id| g.label(id).ok()) {
            Some(name) => out.push_str(name),
            None => out.push_str(&word),
        }
        word.clear();
        out.push(c);
    }
    out.pop(); // the sentinel space
    out
}

let mut g = Graph::new();
let (tabby, cat) = (g.add_entity("tabby"), g.add_entity("cat"));
assert_eq!(with_names(&g, &format!("{tabby} is below {cat}, ok")), "tabby is below cat, ok");
```

`identity` works on ids only: no `IdentityIndex` method takes a graph, so merging in one cannot change a graph. An alignment `Side` holds its graph as `&Graph`, so a graph cannot be changed through it (a `compile_fail` doctest on `Side` shows that). The `readme-check` doctest compiles every block here.

The spec is `docs/SPEC-STEP1.md`. The graph, identity, constraints and alignment crates have an optional `json` feature (`to_json` / `from_json`) that round-trips and validates like the text forms. The core crate's `json` feature only adds `serde` derives to the shared types (it has no `to_json`); kinds and pack have no `json` feature. The graph, kinds, identity, constraints, pack and alignment crates have a crate-level example that runs as a doc test; the code sketches in the spec are design pseudo-code, not compiled.

Part of the field-library layer of the AnalysAnt family: these libraries are toolsets that AnalysAnt's lenses (and other projects, such as
SageAnt) use as dependencies. The standing rule (CireSnave, 2026-11-18): if a project needs a tool that falls in this field, the tool is
built here and used as a dependency by the project that needs it.

Licence: MIT OR Apache-2.0.
