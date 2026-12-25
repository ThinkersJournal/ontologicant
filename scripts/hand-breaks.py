# SPDX-License-Identifier: MIT OR Apache-2.0
"""Hand-applied wrong values for the mutants cargo-mutants could not try (whole-function replacements that do not compile).

For each one: a compiling wrong value, one edit at an exactly-once anchor, the crate's own tests, then the file is restored.
Everything runs in a scratch copy of a commit (git archive, sources touched, own target dir), never in the checkout.

  python scripts/hand-breaks.py <commit> <result-dir>            run (control first, then a known-bad, then every break)
  python scripts/hand-breaks.py <commit> <result-dir> --check    only count the anchors in the commit's blobs (no build)

Writes <result-dir>/RESULT.txt. A break is RED (names listed), SURVIVES (all tests pass) or BUILD-FAILED (the break itself
did not compile: it proves nothing and is not counted).
"""
import os
import re
import subprocess
import sys
import tempfile

K = "crates/ontologicant-kinds/src/"
G = "crates/ontologicant-graph/src/lib.rs"
C = "crates/ontologicant-core/src/lib.rs"
P = "crates/ontologicant-pack/src/lib.rs"

# (id, crate, file, mutant text it stands in for, old, new)
BREAKS = [
    # ---- kinds: mereology.rs
    ("K01", "ontologicant-kinds", K + "mereology.rs", "mereology.rs:55:9 Mereology::from_graph -> Ok(Default::default())",
     "            order: Order::from_graph(graph, rtype)?,", "            order: Order::default(),"),
    ("K02", "ontologicant-kinds", K + "mereology.rs", "mereology.rs:62:9 Mereology::parts",
     "    pub fn parts(&self, whole: EntityId) -> BTreeSet<EntityId> {\n        self.order.descendants(whole)",
     "    pub fn parts(&self, whole: EntityId) -> BTreeSet<EntityId> {\n        self.order.ancestors(whole)"),
    ("K03", "ontologicant-kinds", K + "mereology.rs", "mereology.rs:67:9 Mereology::wholes",
     "    pub fn wholes(&self, part: EntityId) -> BTreeSet<EntityId> {\n        self.order.ancestors(part)",
     "    pub fn wholes(&self, part: EntityId) -> BTreeSet<EntityId> {\n        self.order.descendants(part)"),
    ("K04", "ontologicant-kinds", K + "mereology.rs", "mereology.rs:82:9 Mereology::violations",
     "        let mut v = Vec::new();\n        for axiom in &axioms.0 {",
     "        let mut v = Vec::new();\n        for axiom in std::iter::empty::<&Axiom>() {"),
    # ---- kinds: order.rs
    ("K05", "ontologicant-kinds", K + "order.rs", "order.rs:45:9 Order::find_cycle -> Some(Default::default())",
     "        // 0 = unseen, 1 = on the stack, 2 = done\n",
     "        return Some(Cycle { path: Vec::new() });\n        // 0 = unseen, 1 = on the stack, 2 = done\n"),
    ("K06", "ontologicant-kinds", K + "order.rs", "order.rs:83:9 Order::nodes",
     "        self.up.keys().copied()\n    }\n\n    /// Direct upper neighbours",
     "        self.up.keys().copied().take(1)\n    }\n\n    /// Direct upper neighbours"),
    ("K07", "ontologicant-kinds", K + "order.rs", "order.rs:88:9 Order::parents",
     "        self.up.get(&e).cloned().unwrap_or_default()", "        self.down.get(&e).cloned().unwrap_or_default()"),
    ("K08", "ontologicant-kinds", K + "order.rs", "order.rs:93:9 Order::children",
     "        self.down.get(&e).cloned().unwrap_or_default()", "        self.up.get(&e).cloned().unwrap_or_default()"),
    ("K09", "ontologicant-kinds", K + "order.rs", "order.rs:98:9 Order::ancestors",
     "    pub fn ancestors(&self, e: EntityId) -> BTreeSet<EntityId> {\n        reach(&self.up, e)",
     "    pub fn ancestors(&self, e: EntityId) -> BTreeSet<EntityId> {\n        reach(&self.down, e)"),
    ("K10", "ontologicant-kinds", K + "order.rs", "order.rs:103:9 Order::descendants",
     "    pub fn descendants(&self, e: EntityId) -> BTreeSet<EntityId> {\n        reach(&self.down, e)",
     "    pub fn descendants(&self, e: EntityId) -> BTreeSet<EntityId> {\n        reach(&self.up, e)"),
    ("K11", "ontologicant-kinds", K + "order.rs", "order.rs:108:9 Order::roots",
     "            .filter(|(_, u)| u.is_empty())", "            .filter(|(_, u)| !u.is_empty())"),
    ("K12", "ontologicant-kinds", K + "order.rs", "order.rs:117:9 Order::path -> Some(vec![Default::default()])",
     "        let mut prev: BTreeMap<EntityId, EntityId> = BTreeMap::new();\n        let mut q = VecDeque::from([from]);",
     "        return Some(vec![from, to]);\n        #[allow(unreachable_code)]\n        let mut prev: BTreeMap<EntityId, EntityId> = BTreeMap::new();\n        let mut q = VecDeque::from([from]);"),
    ("K13", "ontologicant-kinds", K + "order.rs", "order.rs:143:5 reach",
     "    }\n    seen\n}", "    }\n    seen.insert(e);\n    seen\n}"),
    # ---- kinds: taxonomy.rs
    ("K14", "ontologicant-kinds", K + "taxonomy.rs", "taxonomy.rs:18:9 Taxonomy::from_graph -> Ok(Default::default())",
     "            order: Order::from_graph(graph, rtype)?,", "            order: Order::default(),"),
    ("K15", "ontologicant-kinds", K + "taxonomy.rs", "taxonomy.rs:30:9 Taxonomy::ancestors",
     "    pub fn ancestors(&self, e: EntityId) -> BTreeSet<EntityId> {\n        self.order.ancestors(e)",
     "    pub fn ancestors(&self, e: EntityId) -> BTreeSet<EntityId> {\n        self.order.descendants(e)"),
    ("K16", "ontologicant-kinds", K + "taxonomy.rs", "taxonomy.rs:35:9 Taxonomy::descendants",
     "    pub fn descendants(&self, e: EntityId) -> BTreeSet<EntityId> {\n        self.order.descendants(e)",
     "    pub fn descendants(&self, e: EntityId) -> BTreeSet<EntityId> {\n        self.order.ancestors(e)"),
    ("K17", "ontologicant-kinds", K + "taxonomy.rs", "taxonomy.rs:55:9 Taxonomy::is_a -> Verdict::new() (1 of 5): always true, no reasons",
     "        match self.order.path(a, b) {\n            Some(p) => {",
     "        if true {\n            return Verdict::new(true);\n        }\n        match self.order.path(a, b) {\n            Some(p) => {"),
    ("K18", "ontologicant-kinds", K + "taxonomy.rs", "taxonomy.rs:55:9 Taxonomy::is_a -> Verdict::from_iter([true]) (2 of 5): always false, no reasons",
     "        match self.order.path(a, b) {\n            Some(p) => {",
     "        if true {\n            return Verdict::new(false);\n        }\n        match self.order.path(a, b) {\n            Some(p) => {"),
    ("K19", "ontologicant-kinds", K + "taxonomy.rs", "taxonomy.rs:55:9 Taxonomy::is_a -> Verdict::from(true) (3 of 5): the chain branch says false",
     "                Verdict::new(true).because(Reason::new(\n                    \"kinds.taxonomy.is-a-chain\",",
     "                Verdict::new(false).because(Reason::new(\n                    \"kinds.taxonomy.is-a-chain\","),
    ("K20", "ontologicant-kinds", K + "taxonomy.rs", "taxonomy.rs:55:9 Taxonomy::is_a -> Verdict::from_iter([false]) (4 of 5): the no-chain branch says true",
     "            None => Verdict::new(false).because(Reason::new(\n                \"kinds.taxonomy.no-chain\",",
     "            None => Verdict::new(true).because(Reason::new(\n                \"kinds.taxonomy.no-chain\","),
    ("K21", "ontologicant-kinds", K + "taxonomy.rs", "taxonomy.rs:55:9 Taxonomy::is_a -> Verdict::from(false) (5 of 5): is-a is not strict (a is a a)",
     "        match self.order.path(a, b) {\n            Some(p) => {",
     "        let found = if a == b { Some(vec![a]) } else { self.order.path(a, b) };\n        match found {\n            Some(p) => {"),
    ("K22", "ontologicant-kinds", K + "taxonomy.rs", "taxonomy.rs:73:9 Taxonomy::lowest_common_ancestors",
     ".any(|d| d != c && self.order.ancestors(*d).contains(c))", ".any(|d| d != c && self.order.ancestors(*c).contains(d))"),
    # ---- kinds: vocab.rs
    ("K23", "ontologicant-kinds", K + "vocab.rs", "vocab.rs:60:9 Vocabulary::decls",
     "        self.decls.iter()\n    }\n\n    /// What is declared about", "        self.decls.iter().take(0)\n    }\n\n    /// What is declared about"),
    ("K24", "ontologicant-kinds", K + "vocab.rs", "vocab.rs:70:9 Vocabulary::closure -> Default::default()",
     "        let decl = self.decls.get(rtype).cloned().unwrap_or_default();\n        let has = |p: Property| decl.properties.contains(&p);",
     "        return Closure {\n            pairs: BTreeMap::new(),\n        };\n        #[allow(unreachable_code)]\n        let decl = self.decls.get(rtype).cloned().unwrap_or_default();\n        let has = |p: Property| decl.properties.contains(&p);"),
    ("K25", "ontologicant-kinds", K + "vocab.rs", "vocab.rs:195:9 Closure::pairs",
     "        self.pairs.keys().copied()", "        self.pairs.keys().copied().skip(1)"),
    ("K26", "ontologicant-kinds", K + "vocab.rs", "vocab.rs:200:9 Closure::derivation",
     "        self.pairs.get(&(a, b)).map(Vec::as_slice)", "        self.pairs.get(&(b, a)).map(Vec::as_slice)"),
    ("K27", "ontologicant-kinds", K + "vocab.rs", "vocab.rs:205:9 Closure::explain -> Verdict::new() (1 of 5): always true, no reasons",
     "        match self.derivation(a, b) {\n            Some(chain) => chain.iter().fold(",
     "        if true {\n            return Verdict::new(true);\n        }\n        match self.derivation(a, b) {\n            Some(chain) => chain.iter().fold("),
    ("K28", "ontologicant-kinds", K + "vocab.rs", "vocab.rs:205:9 Closure::explain -> Verdict::from_iter([true]) (2 of 5): always false, no reasons",
     "        match self.derivation(a, b) {\n            Some(chain) => chain.iter().fold(",
     "        if true {\n            return Verdict::new(false);\n        }\n        match self.derivation(a, b) {\n            Some(chain) => chain.iter().fold("),
    ("K29", "ontologicant-kinds", K + "vocab.rs", "vocab.rs:205:9 Closure::explain -> Verdict::from(true) (3 of 5): a derived pair says false",
     "            Some(chain) => chain.iter().fold(Verdict::new(true), |v, e| {",
     "            Some(chain) => chain.iter().fold(Verdict::new(false), |v, e| {"),
    ("K30", "ontologicant-kinds", K + "vocab.rs", "vocab.rs:205:9 Closure::explain -> Verdict::from_iter([false]) (4 of 5): a missing pair says true",
     "            None => Verdict::new(false).because(Reason::new(\n                \"kinds.closure.no-derivation\",",
     "            None => Verdict::new(true).because(Reason::new(\n                \"kinds.closure.no-derivation\","),
    ("K31", "ontologicant-kinds", K + "vocab.rs", "vocab.rs:205:9 Closure::explain -> Verdict::from(false) (5 of 5): the no-derivation reason carries another rule id",
     "                \"kinds.closure.no-derivation\",", "                \"kinds.closure.no-such-thing\","),
    # ---- core
    ("C01", "ontologicant-core", C, "core lib.rs:106:9 AssertionSource::asserted",
     "    pub fn asserted(source: impl Into<String>) -> Self {\n        AssertionSource {\n            source: source.into(),\n            origin: Origin::Asserted,",
     "    pub fn asserted(source: impl Into<String>) -> Self {\n        AssertionSource {\n            source: source.into(),\n            origin: Origin::Derived,"),
    ("C02", "ontologicant-core", C, "core lib.rs:113:9 AssertionSource::derived",
     "    pub fn derived(source: impl Into<String>) -> Self {\n        AssertionSource {\n            source: source.into(),\n            origin: Origin::Derived,",
     "    pub fn derived(source: impl Into<String>) -> Self {\n        AssertionSource {\n            source: source.into(),\n            origin: Origin::Asserted,"),
    # ---- graph
    ("G01", "ontologicant-graph", G, "graph lib.rs:167:9 Graph::relation",
     "        self.relations\n            .get(&id)\n            .ok_or(GraphError::NoSuchRelation(id))\n    }",
     "        self.relations\n            .get(&id)\n            .or_else(|| self.relations.values().next())\n            .ok_or(GraphError::NoSuchRelation(id))\n    }"),
    ("G02", "ontologicant-graph", G, "graph lib.rs:174:9 Graph::entities -> once((Default, \"\"))",
     "        self.entities.iter().map(|(id, l)| (*id, l.as_str()))", "        self.entities.iter().map(|(id, _)| (*id, \"\"))"),
    ("G03", "ontologicant-graph", G, "graph lib.rs:174:9 Graph::entities -> once((Default, \"xyzzy\"))",
     "        self.entities.iter().map(|(id, l)| (*id, l.as_str()))", "        self.entities.iter().map(|(id, _)| (*id, \"xyzzy\"))"),
    ("G04", "ontologicant-graph", G, "graph lib.rs:179:9 Graph::relations",
     "    pub fn relations(&self) -> impl Iterator<Item = &Relation> {\n        self.relations.values()",
     "    pub fn relations(&self) -> impl Iterator<Item = &Relation> {\n        self.relations.values().skip(1)"),
    ("G05", "ontologicant-graph", G, "graph lib.rs:187:9 Graph::relations_of_type",
     "        self.relations.values().filter(move |r| &r.rtype == rtype)", "        self.relations.values().filter(move |r| &r.rtype != rtype)"),
    ("G06", "ontologicant-graph", G, "graph lib.rs:192:9 Graph::remove_relation",
     "            s.remove(&id);\n        }\n        Ok(rel)", "            s.remove(&id);\n        }\n        Ok(Relation {\n            from: rel.to,\n            to: rel.from,\n            ..rel\n        })"),
    ("G07", "ontologicant-graph", G, "graph lib.rs:208:9 Graph::remove_entity",
     "        self.inc.remove(&id);\n        Ok(removed)", "        self.inc.remove(&id);\n        Ok(Vec::new())"),
    ("G08", "ontologicant-graph", G, "graph lib.rs:368:9 Graph::to_petgraph (petgraph feature)",
     "            graph.add_edge(nodes[&r.from], nodes[&r.to], r.clone());", "            graph.add_edge(nodes[&r.to], nodes[&r.from], r.clone());"),
    ("G09", "ontologicant-graph", G, "graph lib.rs:475:9 GraphStore::add_entity",
     "        self.entities.insert(id, label.to_owned());\n        id\n", "        self.entities.insert(id, label.to_owned());\n        EntityId(id.0 + 1)\n"),
    ("G10", "ontologicant-graph", G, "graph lib.rs:488:9 GraphStore::add_relation",
     "        self.inc.entry(to).or_default().insert(id);\n        Ok(id)", "        self.inc.entry(to).or_default().insert(id);\n        Ok(RelationId(id.0 + 1))"),
    ("G11", "ontologicant-graph", G, "graph lib.rs:515:9 GraphStore::neighbours",
     "        v.sort();\n        Ok(v)", "        v.sort();\n        v.clear();\n        Ok(v)"),
    # ---- ant-trace (whole-function mutants cargo-mutants could not compile, run at bc9286c)
    ("A01", "ant-trace", "crates/ant-trace/src/range.rs", "range.rs:58:9 TryFrom<(usize, usize)> for ByteRange::try_from",
     "        ByteRange::new(start, end)\n    }\n}", "        Ok(ByteRange { start, end })\n    }\n}"),
    ("A02", "ant-trace", "crates/ant-trace/src/reason.rs", "reason.rs:51:9 Reason::at",
     "            span: Some(span.into()),", "            span: None,"),
    ("A03", "ant-trace", "crates/ant-trace/src/reason.rs", "reason.rs:78:9 Verdict::because",
     "        self.reasons.push(reason);", "        let _ = reason;"),
    ("A04", "ant-trace", "crates/ant-trace/src/reason.rs", "reason.rs:83:9 Verdict::map (1 of 2): drops the reasons",
     "            value: f(self.value),\n            reasons: self.reasons,", "            value: f(self.value),\n            reasons: Vec::new(),"),
    ("A05", "ant-trace", "crates/ant-trace/src/reason.rs", "reason.rs:83:9 Verdict::map (2 of 2): reverses the reasons",
     "            value: f(self.value),\n            reasons: self.reasons,", "            value: f(self.value),\n            reasons: self.reasons.into_iter().rev().collect(),"),
    ("A06", "ant-trace", "crates/ant-trace/src/reason.rs", "reason.rs:90:9 Verdict::and_then (1 of 2): drops the next verdict's reasons",
     "        self.reasons.extend(next.reasons);", "        let _ = &next.reasons;"),
    ("A07", "ant-trace", "crates/ant-trace/src/reason.rs", "reason.rs:90:9 Verdict::and_then (2 of 2): puts the next verdict's reasons first",
     "        self.reasons.extend(next.reasons);\n        Verdict {\n            value: next.value,\n            reasons: self.reasons,\n        }",
     "        let mut r = next.reasons;\n        r.extend(self.reasons);\n        Verdict {\n            value: next.value,\n            reasons: r,\n        }"),
    # ---- ontologicant-pack (run at 09cd7f7)
    ("P01", "ontologicant-pack", P, "pack lib.rs:133:9 From<PackError> for LoadError::from",
     "        Self::Pack(e)\n", "        Self::NotText(e.to_string())\n"),
    ("P02", "ontologicant-pack", P, "pack lib.rs:153:5 source_of",
     'format!("pack:{}@{}", m.name, m.version)', 'format!("pack:{}@{}", m.version, m.name)'),
    ("P03", "ontologicant-pack", P, "pack lib.rs:159:5 constraints: wrong source",
     "ConstraintSet::from_text(t).map_err(LoadError::Constraints)?,\n        source: source_of(pack),",
     'ConstraintSet::from_text(t).map_err(LoadError::Constraints)?,\n        source: AssertionSource::asserted("pack"),'),
    ("P04", "ontologicant-pack", P, "pack lib.rs:159:5 constraints: reads a graph-kind pack",
     "text(pack, KIND_CONSTRAINTS, file)?", "text(pack, KIND_GRAPH, file)?"),
    ("P05", "ontologicant-pack", P, "pack lib.rs:159:5 constraints: reads an empty text instead of the file",
     "ConstraintSet::from_text(t)", 'ConstraintSet::from_text("")'),
    ("P06", "ontologicant-pack", P, "pack lib.rs:168:5 graph: value is a new empty graph",
     "Graph::from_text(t).map_err(LoadError::Graph)?,", "{\n            Graph::from_text(t).map_err(LoadError::Graph)?;\n            Graph::new()\n        },"),
    ("P07", "ontologicant-pack", P, "pack lib.rs:168:5 graph: wrong source",
     "Graph::from_text(t).map_err(LoadError::Graph)?,\n        source: source_of(pack),",
     'Graph::from_text(t).map_err(LoadError::Graph)?,\n        source: AssertionSource::asserted("pack"),'),
    ("P08", "ontologicant-pack", P, "pack lib.rs:168:5 graph: reads a constraints-kind pack",
     "text(pack, KIND_GRAPH, file)?", "text(pack, KIND_CONSTRAINTS, file)?"),
    ("P09", "ontologicant-pack", P, "pack lib.rs:177:5 identity: reads a graph-kind pack",
     "text(pack, KIND_IDENTITY, file)?", "text(pack, KIND_GRAPH, file)?"),
    ("P10", "ontologicant-pack", P, "pack lib.rs:177:5 identity: wrong source",
     "IdentityIndex::from_text(t).map_err(LoadError::Identity)?,\n        source: source_of(pack),",
     'IdentityIndex::from_text(t).map_err(LoadError::Identity)?,\n        source: AssertionSource::asserted("pack"),'),
    ("P11", "ontologicant-pack", P, "pack lib.rs:177:5 identity: reads an empty text instead of the file",
     "IdentityIndex::from_text(t)", 'IdentityIndex::from_text("")'),
    ("P12", "ontologicant-pack", P, "pack lib.rs:186:5 open_constraints: ignores the file name",
     "    constraints(&Pack::open(dir)?, file)", '    constraints(&Pack::open(dir)?, "")'),
    ("P13", "ontologicant-pack", P, "pack lib.rs:191:5 open_graph: ignores the file name",
     "    graph(&Pack::open(dir)?, file)", '    graph(&Pack::open(dir)?, "")'),
    ("P14", "ontologicant-pack", P, "pack lib.rs:196:5 open_identity: ignores the file name",
     "    identity(&Pack::open(dir)?, file)", '    identity(&Pack::open(dir)?, "")'),
]

# A break already known red from the claim census, run first to show the harness can see a red.
KNOWN_BAD = ("KB", "ontologicant-kinds", K + "taxonomy.rs", "known-bad: is-a reason text loses `is` (red by name in the 2026-12-25 census)",
             'format!("{a} is below {b} via {}", chain.join(" -> "))', 'format!("{a} below {b} via {}", chain.join(" -> "))')


def blob(commit, path):
    return subprocess.run(["git", "show", f"{commit}:{path}"], capture_output=True, check=True).stdout.decode("utf-8")


def eol(text, s):
    return s.replace("\n", "\r\n") if "\r\n" in text else s


def check(commit):
    bad = 0
    for (i, crate, f, what, old, new) in [KNOWN_BAD] + BREAKS:
        n = blob(commit, f).count(eol(blob(commit, f), old))
        flag = "ok" if n == 1 else "ANCHOR COUNT %d" % n
        bad += n != 1
        print(f"{i} {flag} {f}")
    print("anchors: %d of %d exactly once" % (len(BREAKS) + 1 - bad, len(BREAKS) + 1))
    return bad


def run(cmd, cwd, log):
    p = subprocess.run(cmd, cwd=cwd, capture_output=True, text=True, encoding="utf-8", errors="replace")
    open(log, "w", encoding="utf-8").write(p.stdout + "\n--- stderr ---\n" + p.stderr)
    return p.returncode, p.stdout + p.stderr


def test(crate, tree, log):
    rc, out = run(["cargo", "test", "--locked", "--all-features", "--no-fail-fast", "-p", crate], tree, log)
    passed = len(re.findall(r"^test .* \.\.\. ok$", out, re.M))
    failed = re.findall(r"^test (.*) \.\.\. FAILED$", out, re.M)
    built = bool(re.search(r"^test result:", out, re.M))
    return rc, passed, failed, built


def main():
    commit, rd = sys.argv[1], sys.argv[2]
    if "--check" in sys.argv:
        sys.exit(1 if check(commit) else 0)
    os.makedirs(rd, exist_ok=True)
    out = open(os.path.join(rd, "RESULT.txt"), "w", encoding="utf-8")

    def say(s):
        print(s, flush=True)
        out.write(s + "\n")
        out.flush()

    tree = os.path.join(rd, "tree")
    if os.path.exists(tree):
        raise SystemExit("result dir already has a tree: use a new one")
    os.makedirs(tree)
    arch = subprocess.run(["git", "archive", commit], capture_output=True, check=True).stdout
    subprocess.run(["tar", "-x", "-C", tree], input=arch, check=True)
    for root, _, files in os.walk(tree):
        for name in files:
            os.utime(os.path.join(root, name), None)  # git archive stamps the commit time: older than reused build output
    os.environ["CARGO_TARGET_DIR"] = os.path.join(rd, "target")
    subprocess.run(["git", "init", "-q", "."], cwd=tree, check=True)
    subprocess.run(["git", "add", "-A"], cwd=tree, check=True, capture_output=True)
    sha = subprocess.run(["git", "rev-parse", commit], capture_output=True, text=True, check=True).stdout.strip()
    say(f"commit={sha} rustc={subprocess.run(['rustc', '--version'], capture_output=True, text=True).stdout.strip()}")
    if check(commit):
        say("ANCHOR CHECK FAILED: nothing run")
        sys.exit(1)
    crates = ["ontologicant-kinds", "ontologicant-core", "ontologicant-graph", "ant-trace", "ontologicant-pack"]
    say("== CONTROL (clean tree, must be green) ==")
    for c in crates:
        rc, passed, failed, built = test(c, tree, os.path.join(rd, f"control-{c}.log"))
        say(f"  [{c}] exit={rc} passed={passed} failed={len(failed)}")
        if rc != 0:
            say("CONTROL RED: stopping")
            sys.exit(1)
    results = []
    say("== KNOWN-BAD first, then the breaks ==")
    only = os.environ.get("HB_ONLY")  # comma-separated ids: rerun just these (and the known-bad)
    for (i, crate, f, what, old, new) in [KNOWN_BAD] + BREAKS:
        if only and i != "KB" and i not in only.split(","):
            continue
        path = os.path.join(tree, f)
        orig = open(path, "rb").read()
        text = orig.decode("utf-8")
        o, n = eol(text, old), eol(text, new)
        if text.count(o) != 1:
            say(f"{i} ANCHOR COUNT {text.count(o)}: not applied")
            results.append((i, what, "NOT-APPLIED", []))
            continue
        open(path, "wb").write(text.replace(o, n).encode("utf-8"))
        rc, passed, failed, built = test(crate, tree, os.path.join(rd, f"{i}.log"))
        open(path, "wb").write(orig)
        st = "" if subprocess.run(["git", "diff", "--quiet"], cwd=tree).returncode == 0 else "tree differs from the commit"
        if rc == 0:
            res = "SURVIVES"
        elif not built or (rc != 0 and not failed):
            res = "BUILD-FAILED"
        else:
            res = "RED"
        say(f"{i} {res} [{crate}] passed={passed} failed={len(failed)} restored_clean={'yes' if not st else 'NO: ' + st} :: {what}")
        for t in failed[:8]:
            say(f"      red: {t}")
        results.append((i, what, res, failed))
    say("== SUMMARY ==")
    for res in ("RED", "SURVIVES", "BUILD-FAILED", "NOT-APPLIED"):
        say(f"{res}: {[r[0] for r in results if r[2] == res]}")
    say(f"total breaks run (incl. known-bad): {len(results)}")
    out.close()


main()
