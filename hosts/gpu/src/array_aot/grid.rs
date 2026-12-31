//! Solve (M*R, K*S) × (K*S, N*T) → (R, T) over natural extents.
//! A unit tile infers a product's logical shape. A larger tile infers
//! complete groups only if the same operand evidence admits an exact
//! specialization. A failed tiling is not a failed logical product.
use mech_core::type_system::{
    kind::{Kind, Param, Signature, Size},
    quantity::{NumericKind, Repr},
};
use std::collections::BTreeMap;

fn matrix(axes: [Size; 2]) -> Kind {
    Kind::Matrix(
        Box::new(Kind::Numeric(NumericKind::scalar(Repr::F32))),
        axes.into(),
    )
}

fn argument(axes: [Size; 2]) -> Param {
    Param {
        name: None,
        kind: matrix(axes),
        consume: false,
        temporal: Default::default(),
    }
}

fn scale(tile: usize, extent: Size) -> Size {
    if tile == 1 {
        extent
    } else {
        Size::Mul(Box::new(Size::Fixed(tile as u64)), Box::new(extent))
    }
}

pub(super) fn product(
    left: [usize; 2],
    right: [usize; 2],
    [m, k, n]: [usize; 3],
) -> Result<[usize; 2], String> {
    use Size::{Bind, Fixed, Name};
    let signature = Signature {
        inputs: vec![
            argument([scale(m, Bind("r".into())), scale(k, Bind("s".into()))]),
            argument([scale(k, Name("s".into())), scale(n, Bind("t".into()))]),
        ],
        result: Box::new(matrix([Name("r".into()), Name("t".into())])),
        writes: Some(0),
        guarantees: Vec::new(),
    };
    let actual = [left, right].map(|shape| matrix(shape.map(|axis| Fixed(axis as u64))));
    let solved = signature.specialize(&actual, &BTreeMap::new())?;
    // Specialization solves binders. Require *exact* arguments here too:
    // accepting a conversion or a live extent would be unsafe for indexing.
    if !solved.inputs.iter().map(|p| &p.kind).eq(actual.iter()) {
        return Err("unproved product input extents".into());
    }
    let Kind::Matrix(_, axes) = *solved.result else {
        return Err("expected a matrix result".into());
    };
    let &[Fixed(rows), Fixed(columns)] = axes.as_slice() else {
        return Err("expected fixed output axes".into());
    };
    Ok([rows as usize, columns as usize])
}

#[cfg(test)]
mod tests {
    use super::product;

    #[test]
    fn partial_tiles_still_have_a_logical_product() {
        for m in [95, 96, 97] {
            for k in [47, 48, 49] {
                for n in [159, 160, 161] {
                    assert_eq!(product([m, k], [k, n], [1; 3]), Ok([m, n]));
                    let tile = product([m, k], [k, n], [32, 16, 32]);
                    if (m, k, n) == (96, 48, 160) {
                        assert_eq!(tile, Ok([3, 5]));
                    } else {
                        assert!(tile.is_err());
                    }
                }
            }
        }
    }

    #[test]
    fn aligned_operands_must_share_the_contracted_axis() {
        for tile in [[1; 3], [8, 1, 8], [32, 16, 32]] {
            assert!(product([96, 48], [64, 160], tile).is_err());
            assert!(product([96, 64], [48, 160], tile).is_err());
        }
    }
}
