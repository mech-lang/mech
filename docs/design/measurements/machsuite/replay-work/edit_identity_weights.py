from pathlib import Path
import subprocess
home=Path('./mech/hosts/gpu/src/native_artifact/program/compact/integer_windows')
p=home/'kernel/reuse.rs'
src=p.read_text()
assert 'fn identity_weights' not in src
Path('before-identity-weights-reuse.rs').write_text(src)
base=(home/'kernel.rs').read_text()
Path('before-identity-weights-kernel.rs').write_text(base)
original='                _ => self.invariants[i],'
assert base.count(original)==1
base=base.replace(original,'''                // A carried strip may also have preselected broadcast
                // coefficients for the two borders of a complete row.
                Cell::Load(_, Index::Literal(_)) => carried.get(i).copied().flatten().or(self.invariants[i]),
                _ => self.invariants[i],''')
src=src.replace('use super::{Bank, Cell, Extent, Index, Window};','use super::{Bank, Cell, Expression, Extent, Index, Window};')
i=src.index("impl Bank<'_>")
src=src[:i]+'''// Find two independently replaceable weights in a sum of products.
// On the border the result must be exactly the requested input cell.
// Selecting 1 for its factor and 0 for the other suffices, including
// when the second product also reads the first factor.
fn identity_weights(
    expr: &Expression,
    edge: usize,
    is_weight: impl Fn(usize) -> bool,
) -> Option<[usize;2]> {
    let Cell::Add(left, right) = expr.cells[expr.result] else { return None };
    let product = |index: usize| match expr.cells[index] {
        Cell::Mul(x, y) => Some([x, y]),
        _ => None,
    };
    let a = product(left)?;
    let b = product(right)?;
    for ([x,y], other) in [(a,b), (b,a)] {
        for (value, one) in [(x,y), (y,x)] {
            if value == edge && is_weight(one)
                && let Some(zero) = other.into_iter().find(|&k| k != one && is_weight(k))
            {
                return Some([one, zero]);
            }
        }
    }
    None
}

impl Bank<'_> {
    // Only replace scanned input broadcasts. Both 0 and 1 are inside
    // their proved range. Literal constants retain their exact bounds.
    fn border_weights(
        &self, b: &mut FunctionBuilder<'_>, edge: usize,
        first: u64, valid: &std::ops::Range<u64>
    ) -> Option<[(usize, Value); 2]> {
        if valid.contains(&first) && valid.contains(&(first + 7)) {
            return None;
        }
        let [one, zero] = identity_weights(self.expression, edge, |k| {
            matches!(self.expression.cells[k], Cell::Load(_, Index::Literal(_)))
        })?;
        let bytes = (first..first+8)
            .flat_map(|column| if valid.contains(&column) { [0xff;2] } else { [0;2] })
            .collect::<Vec<u8>>();
        let mask = b.func.dfg.constants.insert(ConstantData::from(bytes));
        let mask = b.ins().vconst(types::I16X8, mask);
        let unit = b.ins().iconst(types::I16, 1);
        let unit = b.ins().splat(types::I16X8, unit);
        let center = b.ins().bitselect(mask, self.invariants[one]?, unit);
        let others = b.ins().band(mask, self.invariants[zero]?);
        Some([(one, center), (zero, others)])
    }

'''+src[i+len("impl Bank<'_> {\n"):]
src=src.replace('        let width = columns.size as i64;', '''        // Select border coefficients once, before the row loop. All
        // other expressions retain the checked result blend.
        let weights = (0..strip.groups).map(|group| {
            self.border_weights(b, full.edge_cell, (group*8) as u64, &columns.valid)
        }).collect::<Vec<_>>();
        let width = columns.size as i64;''')
src=src.replace('            for group in 0..strip.groups {','            for (group, weights) in weights.iter().enumerate() {')
src=src.replace('                let loads = strip','                let mut loads = strip')
i=src.index('                self.blended_group(')
src=src[:i]+'''                if let Some(weights) = weights {
                    for &(index, value) in weights {
                        loads[index] = Some(value);
                    }
                    let values = self.evaluate::<2>(b, position, false, None, &loads);
                    let destination = super::address(b, self.output, position);
                    self.store_pair(b, destination, values[self.expression.result]);
                    continue;
                }
'''+src[i:]
src+='''
#[test]
fn border_identity_requires_independent_weights_and_the_requested_cell() {
    // Stand-ins for three varying cells and two input broadcasts.
    let mut expr = Expression {
        cells:vec![Cell::Literal(0);5],
        result:7,
    };
    expr.cells.extend([Cell::Mul(3,1), Cell::Mul(2,4), Cell::Add(6,5)]);
    let weights = |edge| identity_weights(&expr, edge, |i| i==3||i==4);
    assert_eq!(weights(1), Some([3,4]));
    assert_eq!(weights(2), Some([4,3]));
    assert_eq!(weights(0), None);
    assert_eq!(identity_weights(&expr,1,|i|i==3),None);
    expr.cells[6] = Cell::Mul(2,3);
    assert_eq!(identity_weights(&expr,1,|i|i==3||i==4),None);
    expr.cells[7] = Cell::Sub(5,6);
    assert_eq!(identity_weights(&expr,1,|i|i==3||i==4),None);
}
'''
for name,data in [('kernel',base),('reuse',src)]:
 dst=Path('identity-weights-'+name+'.rs')
 dst.write_text(data)
 subprocess.run(['rustfmt','--edition','2024','--config','skip_children=true',str(dst)],check=True)
