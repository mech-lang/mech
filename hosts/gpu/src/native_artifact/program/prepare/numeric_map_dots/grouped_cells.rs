//! A quotient and remainder can describe two axes of one different rectangle.
//! Reconstruct only a complete dense, straight-line map. The ordinary affine
//! builder never treats a quotient or remainder as an affine expression.
use super::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::native_artifact) struct Grouping {
    pub columns: u64,
    pub width: u64,
}

fn binary(
    source: &mut affine::Builder<'_>,
    value: u32,
    expected: NativeScalarOp,
) -> Option<[u32; 2]> {
    let &(site, action) = source.definitions.get(&value)?;
    let Action::Scalar(Scalar::Primitive { op, operands, .. }) = action else {
        return None;
    };
    let [a, b] = operands.as_ref() else {
        return None;
    };
    if *op != expected {
        return None;
    }
    source.used.insert(site);
    Some([a.get(), b.get()])
}

fn parts(index: &Index, expected: NativeScalarOp) -> Option<(&Index, &Index)> {
    let Expr::Binary { op, left, right } = &index.expr else {
        return None;
    };
    (*op == expected).then_some((left, right))
}

// The admitted one-based grid has exactly columns * rows cells. Every
// intermediate is between zero and that checked product, including the
// one-based term before subtracting one. Reject algebraic equivalents with
// different overflow behavior.
fn source_columns(index: &Index) -> Option<u64> {
    use NativeScalarOp::*;
    let (one_based, one) = parts(index, U64Sub)?;
    let (row_base, column) = parts(one_based, U64Add)?;
    let (row_zero, stride) = parts(row_base, U64Mul)?;
    let (row, origin) = parts(row_zero, U64Sub)?;
    let Expr::Constant(width) = stride.expr else {
        return None;
    };
    (one.expr == Expr::Constant(1)
        && origin.expr == Expr::Constant(1)
        && row.expr == Expr::Coordinate(1)
        && column.expr == Expr::Coordinate(0)
        && (1..=i64::MAX as u64).contains(&width))
    .then_some(width)
}

fn axis(axis: u8) -> Index {
    Index {
        expr: Expr::Coordinate(axis),
        dependencies: [axis == 0, axis == 1],
    }
}

#[derive(Default)]
pub(super) struct Groups {
    shape: Option<Grouping>,
    axes: [bool; 2],
    matrices: BTreeSet<usize>,
    vectors: BTreeSet<usize>,
}
impl Groups {
    pub(super) fn read(
        &mut self,
        source: &mut affine::Builder<'_>,
        value: u32,
        depth: usize,
    ) -> Option<Operand> {
        use NativeScalarOp::*;
        let (matrix, indices, depth) = source.selectors(value, depth)?;
        let indices = match indices {
            [row, column] => {
                if self.vectors.contains(&matrix) {
                    return None;
                }
                let row = source.index(*row, depth + 1)?;
                let column = source.index(*column, depth + 1)?;
                if row.expr != Expr::Coordinate(1) || column.expr != Expr::Coordinate(0) {
                    return None;
                }
                self.matrices.insert(matrix);
                vec![row, column]
            }
            [selected] => {
                if self.matrices.contains(&matrix) {
                    return None;
                }
                let [part, one] = binary(source, *selected, U64Add)?;
                if constant(source.plan, one) != Some(1) {
                    return None;
                }
                let direction = match source.definitions.get(&part)?.1 {
                    Action::Scalar(Scalar::Primitive { op: U64Div, .. }) => 1,
                    Action::Scalar(Scalar::Primitive { op: U64Rem, .. }) => 0,
                    _ => return None,
                };
                let [flat, divisor] =
                    binary(source, part, if direction == 1 { U64Div } else { U64Rem })?;
                let width = constant(source.plan, divisor)?;
                if !(1..=i64::MAX as u64).contains(&width) {
                    return None;
                }
                let columns = source_columns(&source.index(flat, depth + 1)?)?;
                let next = Grouping { columns, width };
                if self.shape.replace(next).is_some_and(|prior| prior != next) {
                    return None;
                }
                self.axes[direction] = true;
                self.vectors.insert(matrix);
                vec![axis(direction as u8)]
            }
            _ => return None,
        };
        Some(Operand { matrix, indices })
    }
}

impl Grouping {
    pub(in crate::native_artifact) fn derive(
        plan: &Plan,
        region: &Region,
    ) -> Option<(CellProgram, Self)> {
        if !region.range
            || region.output_width != 8
            || !region.nested.is_empty()
            || region.reduction.is_some()
            || region.transpose.is_some()
            || region.body.len() > 256
            || plan.values().get(region.result as usize)?.scalar_kind()
                != Some(NativeScalarKind::F64)
        {
            return None;
        }
        let rectangle = region.rectangle.as_ref()?;
        let latch = plan
            .iterations()
            .get(rectangle.inner_iteration as usize)?
            .as_ref()
            .latch();
        let (path, _) = trace_fixed(plan, region, latch, BTreeMap::new(), None)?;
        if path.sites.len() != region.body.len() {
            return None;
        }
        let mut groups = Groups::default();
        let closed = expression_with_groups(plan, region, &path, Some(&mut groups))?;
        if groups.axes != [true, true] {
            return None;
        }
        Some((
            CellProgram {
                paths: vec![closed.cell],
            },
            groups.shape?,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mech_syntax::document::{
        AstNode, DocumentId, DocumentSyntax, ParseConfig, Revision, TextSnapshot,
        parse_canonical_document,
    };
    const SOURCE: &str = "a := matrix<[f64]:5,6>\nx := factors<[f64]:3,1>\ny := coefficients<[f64]:1,10>\nresult := [[a[i,j] - (x[((i - 1u64) * 6u64 + j - 1u64) / 10u64 + 1u64] * y[((i - 1u64) * 6u64 + j - 1u64) % 10u64 + 1u64]) * 0.125 | i <- 1u64..=5u64]' | j <- 1u64..=6u64]\n";

    fn proof(source: &str) -> Option<Grouping> {
        let parsed = parse_canonical_document(
            TextSnapshot::new(DocumentId(0x47525043), Revision(1), source).unwrap(),
            ParseConfig::default(),
        );
        assert!(parsed.is_strictly_clean(), "{:?}", parsed.diagnostics);
        let catalog = mech_stdlib::source_catalog();
        let artifact = mech_engine::CanonicalSourceFrontend
            .compile_document_with_catalog(
                &DocumentSyntax::cast(parsed.syntax()).unwrap(),
                catalog.clone(),
            )
            .unwrap()
            .compile_artifact()
            .unwrap();
        let plan = mech_engine::native_artifact::lower_native_program_artifact(&artifact, &catalog)
            .unwrap();
        let layout =
            crate::native_artifact::program::prepare::numeric_maps::Layout::derive(&plan).unwrap();
        layout
            .regions
            .iter()
            .find_map(|region| Grouping::derive(&plan, region).map(|(_, grid)| grid))
    }

    #[test]
    fn grouped_selectors_must_share_a_checked_dense_ordinal() {
        assert_eq!(
            proof(SOURCE),
            Some(Grouping {
                columns: 6,
                width: 10
            })
        );
        for (old, new) in [
            ("% 10u64", "% 9u64"),
            ("/ 10u64", "/ 9u64"),
            ("6u64 + j", "6u64 + i"),
            ("i - 1u64", "i - 2u64"),
            ("a[i,j]", "a[j,i]"),
            ("+ j - 1u64", "+ j - 2u64"),
            ("% 10u64", "/ 10u64"),
        ] {
            assert_eq!(proof(&SOURCE.replace(old, new)), None, "{old} -> {new}");
        }
    }
}
