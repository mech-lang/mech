from pathlib import Path
import subprocess
p=Path('./mech/hosts/gpu/src/native_artifact/program/compact/integer_windows/proof.rs')
src=p.read_text()
Path('before-split-window-products-proof.rs').write_text(src)
dst=Path('split-window-products-proof.rs')
src=src.replace('impl Expression {','''#[derive(Clone, Copy)]
enum SumOrder {
    Balanced,
    ProductChains,
}

impl Expression {''',1)
src=src.replace('fn balance_additions(self, magnitude: i64)','fn regroup_additions(self, magnitude: i64, order: SumOrder)')
line='            if depth > (terms.len() - 1).ilog2() + 1 {'
assert src.count(line)==1
src=src.replace(line,'''            let shorter = match order {
                SumOrder::Balanced => depth > (terms.len() - 1).ilog2() + 1,
                // Splitting a long multiply-accumulate chain costs one
                // vector add. Keep at least three products per chain and
                // require a strictly shorter dependency path.
                SumOrder::ProductChains => {
                    terms.len() >= 6
                        && depth as usize > terms.len().div_ceil(2)
                        && terms.iter().all(|&i| matches!(self.cells[i], Cell::Mul(..)))
                }
            };
            if shorter {''')
src=src.replace('                balanced_sum(&mut cells, &terms)','''                match order {
                    SumOrder::Balanced => balanced_sum(&mut cells, &terms),
                    SumOrder::ProductChains => {
                        let (left, right) = terms.split_at(terms.len()/2);
                        let mut chain = |terms: &[usize]| {
                            terms[1..].iter().fold(terms[0], |sum, &term| {
                                cells.push(Cell::Add(sum, term));
                                cells.len() - 1
                            })
                        };
                        let a = chain(left);
                        let b = chain(right);
                        cells.push(Cell::Add(a, b));
                        cells.len() - 1
                    }
                }''')
src=src.replace('interior.expression.balance_additions(magnitude)','''interior.expression.regroup_additions(magnitude, SumOrder::Balanced)
        } else if cfg!(target_arch = "aarch64") && axes.len() == 2 && lane == Lane::I16 {
            // Keep widening multiplies available to instruction selection
            // on planar windows. A fully balanced tree breaks those chains.
            interior.expression.regroup_additions(magnitude, SumOrder::ProductChains)''')
for num in [1,5]:
 src=src.replace(f'.balance_additions({num})',f'.regroup_additions({num}, SumOrder::Balanced)')
assert 'balance_additions(' not in src
src+='''
#[test]
fn split_window_products_keep_both_partial_chains_in_the_original_range() {
    let make = |terms: &[i64]| {
        let mut cells = vec![Cell::Literal(1)];
        for &term in terms {
            cells.push(Cell::Literal(term));
            cells.push(Cell::Mul(cells.len()-1,0));
        }
        let mut result=2;
        for term in 1..terms.len() {
            cells.push(Cell::Add(result,2*term+2));
            result=cells.len()-1;
        }
        Expression { cells,result }
    };
    for count in 3..=15 {
        let expression = make(&vec![1;count]);
        let prior=expression.cells.clone();
        let result=expression.regroup_additions(1,SumOrder::ProductChains);
        if count < 6 {
            assert_eq!(result.cells,prior);
            continue;
        }
        let Cell::Add(a,b)=result.cells[result.result] else { panic!() };
        let chain = |mut root: usize| {
            let mut terms=Vec::new();
            while let Cell::Add(left,right)=result.cells[root] {
                terms.push(right);
                root=left;
            }
            terms.push(root);
            terms.reverse();
            terms
        };
        assert_eq!(chain(a).len(),count/2);
        assert_eq!(chain(b).len(),count.div_ceil(2));
        assert_eq!([chain(a),chain(b)].concat(),(1..=count).map(|i|2*i).collect::<Vec<_>>());
    }
    // Every source prefix fits. The proposed second partial sum overflows.
    let max = i64::from(i32::MAX);
    let expr = make(&[-max, 0, 0, max, max, 0]);
    assert!(fits_signed_lanes(&expr.cells,1));
    let original=expr.cells.clone();
    assert_eq!(expr.regroup_additions(1,SumOrder::ProductChains).cells, original);
}
'''
dst.write_text(src)
subprocess.run(['rustfmt','--edition','2024','--config','skip_children=true',str(dst)],check=True)
