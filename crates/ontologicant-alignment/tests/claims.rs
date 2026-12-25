// SPDX-License-Identifier: MIT OR Apache-2.0
//! Tests for sentences in the README that no other test asserted.
#![allow(missing_docs)]
mod claims {
    use ontologicant_alignment::*;
    use ontologicant_core::{AssertionSource, EntityId};
    use ontologicant_graph::{Graph, GraphStore};
    use ontologicant_identity::NormalisedMatcher;

    fn gn(s: &str) -> GraphName {
        GraphName::new(s).unwrap()
    }

    #[test]
    fn proposing_and_accepting_changes_neither_graph() {
        let mut a = Graph::new();
        let ae = a.add_entity("Cat");
        let mut b = Graph::new();
        let be = b.add_entity("cat");
        let (before_a, before_b) = (a.to_text(), b.to_text());
        let (na, nb) = (gn("a"), gn("b"));
        let side = |n, g| Side {
            name: n,
            graph: g,
            identity: None,
        };
        let p = propose(side(&na, &a), side(&nb, &b), &NormalisedMatcher).unwrap();
        let mut al = Alignment::new();
        al.accept(&p[0], AssertionSource::asserted("t")).unwrap();
        assert!(al.equivalent(
            &Ref {
                graph: na.clone(),
                entity: ae
            },
            &Ref {
                graph: nb.clone(),
                entity: be
            }
        ));
        assert_eq!((a.to_text(), b.to_text()), (before_a, before_b));
        let _: EntityId = ae;
    }

    #[test]
    fn structural_proposals_are_equivalent() {
        let mut a = Graph::new();
        let ah = a.add_entity("h1");
        let ax = a.add_entity("x");
        a.add_relation(
            ax,
            ontologicant_core::RelationType::new("r"),
            ah,
            AssertionSource::asserted("t"),
        )
        .unwrap();
        let mut b = Graph::new();
        let bh = b.add_entity("H1");
        let bx = b.add_entity("X");
        b.add_relation(
            bx,
            ontologicant_core::RelationType::new("r"),
            bh,
            AssertionSource::asserted("t"),
        )
        .unwrap();
        let (na, nb) = (gn("a"), gn("b"));
        let side = |n, g| Side {
            name: n,
            graph: g,
            identity: None,
        };
        let mut al = Alignment::new();
        let anchor = Correspondence {
            left: Ref {
                graph: na.clone(),
                entity: ah,
            },
            right: Ref {
                graph: nb.clone(),
                entity: bh,
            },
            relation: Relation::Equivalent,
            score: 1.0,
            reasons: vec![ontologicant_core::Reason::new("t.anchor", "anchor")],
        };
        al.accept(&anchor, AssertionSource::asserted("t")).unwrap();
        let p = propose_structural(side(&na, &a), side(&nb, &b), &al).unwrap();
        assert!(!p.is_empty());
        assert!(p.iter().all(|c| c.relation == Relation::Equivalent));
    }

    #[test]
    fn a_structural_proposal_pairs_the_neighbours_of_an_anchor_and_scores_them() {
        // h1 is anchored to H1; x hangs off h1 and X off H1, so x and X are the one proposal, scored by shared neighbours.
        let mut a = Graph::new();
        let (ah, ax) = (a.add_entity("h1"), a.add_entity("x"));
        a.add_relation(
            ax,
            ontologicant_core::RelationType::new("r"),
            ah,
            AssertionSource::asserted("t"),
        )
        .unwrap();
        let mut b = Graph::new();
        let (bh, bx) = (b.add_entity("H1"), b.add_entity("X"));
        b.add_relation(
            bx,
            ontologicant_core::RelationType::new("r"),
            bh,
            AssertionSource::asserted("t"),
        )
        .unwrap();
        let (na, nb) = (gn("a"), gn("b"));
        let side = |n, g| Side {
            name: n,
            graph: g,
            identity: None,
        };
        let mut al = Alignment::new();
        let anchor = Correspondence {
            left: Ref {
                graph: na.clone(),
                entity: ah,
            },
            right: Ref {
                graph: nb.clone(),
                entity: bh,
            },
            relation: Relation::Equivalent,
            score: 1.0,
            reasons: vec![ontologicant_core::Reason::new("t.anchor", "anchor")],
        };
        al.accept(&anchor, AssertionSource::asserted("t")).unwrap();
        let p = propose_structural(side(&na, &a), side(&nb, &b), &al).unwrap();
        assert_eq!(
            p.len(),
            1,
            "only x and X: the anchored pair is not proposed again"
        );
        assert_eq!((p[0].left.entity, p[0].right.entity), (ax, bx));
        assert_eq!(
            (p[0].left.graph.clone(), p[0].right.graph.clone()),
            (na, nb)
        );
        assert_eq!(
            p[0].score, 1.0,
            "one shared neighbour out of one on each side"
        );
        assert_eq!(p[0].reasons[0].rule, "alignment.structural");
    }

    #[test]
    fn merging_in_an_identity_index_never_changes_a_graph() {
        use ontologicant_identity::IdentityIndex;
        let mut g = Graph::new();
        let a = g.add_entity("cat");
        let b = g.add_entity("cat");
        g.add_relation(
            a,
            ontologicant_core::RelationType::new("is-a"),
            b,
            AssertionSource::asserted("t"),
        )
        .unwrap();
        let before = g.to_text();
        let mut id = IdentityIndex::new();
        id.merge(a, b, "same cat", AssertionSource::asserted("t"))
            .unwrap();
        assert!(id.same(a, b));
        assert_eq!(g.to_text(), before);
    }
}
