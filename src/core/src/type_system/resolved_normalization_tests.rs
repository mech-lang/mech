use super::*;

#[test]
fn closing_independent_evidence_checks_its_own_extents() {
    use DimensionExpr::{Constant, Hole, Max, Min, Parameter};
    for extent in [
        Constant(3),
        Min(Box::new([Constant(4), Constant(3), Constant(4)])),
        Max(Box::new([Constant(2), Constant(5)])),
        Hole,
        Parameter(DimensionParameterId::new(2)),
        Min(Box::new([])),
    ] {
        let evidence_kind = KindExpr::Matrix {
            element: Box::new(KindExpr::Id),
            dimensions: Box::new([Constant(1), extent]),
        };
        let evidence = vec![KindPredicateEvidence::new(
            evidence_kind,
            BuiltinKindPredicateSet::empty(),
        )];
        let unused = DimensionParameterDeclaration {
            id: DimensionParameterId::new(0),
            origin: DimensionParameterOrigin::Inferred,
            lifetime: DimensionLifetime::Turn,
            lower_bound: Constant(0),
            upper_bound: None,
        };
        let closed = ResolvedType::new_with_evidence(KindExpr::Id, Box::new([]), evidence.clone());
        let general = ResolvedType::new_with_evidence(KindExpr::Id, Box::new([unused]), evidence);
        match (closed, general) {
            (Ok(a), Ok(b)) => assert!(a.has_same_normalized_evidence(&b)),
            (Err(a), Err(b)) => assert_eq!(a, b),
            results => panic!("closed evidence diverges from the general remap: {results:?}"),
        }
    }
}

#[test]
fn equal_display_keys_keep_their_evidence_order() {
    let single = KindExpr::Record(Box::new([KindField {
        name: "x:id,y".into(),
        kind: KindExpr::Id,
    }]));
    let pair = KindExpr::Record(Box::new([
        KindField {
            name: "x".into(),
            kind: KindExpr::Id,
        },
        KindField {
            name: "y".into(),
            kind: KindExpr::Id,
        },
    ]));
    assert_ne!(single, pair);
    assert_eq!(semantic_kind_name(&single), semantic_kind_name(&pair));
    for (first, second) in [(single.clone(), pair.clone()), (pair, single)] {
        let kind = KindExpr::Tuple(Box::new([first.clone(), second.clone()]));
        let resolved = ResolvedType::new(kind, Box::new([])).unwrap();
        let records = resolved
            .evidence()
            .iter()
            .map(KindPredicateEvidence::kind)
            .filter(|kind| matches!(kind, KindExpr::Record(_)))
            .collect::<Vec<_>>();
        assert_eq!(records, vec![&first, &second]);
    }
}
