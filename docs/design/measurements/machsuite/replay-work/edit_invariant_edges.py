from pathlib import Path
p=Path("masked-window-edges-proof.rs").read_text()
i=p.index('    fn collect_sum(')
p=p[:i]+'''    // Choose fixed weights for the discarded lanes, then prove the
    // complete expression is the required edge copy. A weight may be
    // shared by several terms. A local match alone is therefore insufficient.
    pub(super) fn edge_weights(&self, edge: usize) -> Option<BTreeMap<usize,i64>> {
        let mut weights: BTreeMap<usize,i64> = self.cells.iter().enumerate()
            .filter_map(|(i,cell)| matches!(cell,Cell::Load(_, Index::Literal(_))).then_some((i,0)))
            .collect();
        if weights.is_empty() { return None; }
        for &cell in &self.cells {
            if let Cell::Mul(a,c) = cell {
                for (x, k) in [(a,c),(c,a)] {
                    if x == edge && let Some(weight) = weights.get_mut(&k) {
                        *weight=1;
                    }
                }
            }
        }
        self.copies_edge(edge,&weights).then_some(weights)
    }

    fn copies_edge(&self,edge:usize,weights:&BTreeMap<usize,i64>)->bool {
        #[derive(Clone,Copy,PartialEq)]
        enum LaneValue { Zero, One, Edge, Unknown }
        use LaneValue::*;
        let mut facts = Vec::with_capacity(self.cells.len());
        for (i, &cell) in self.cells.iter().enumerate() {
            let value = if i==edge { Edge }
            else if let Some(&weight)=weights.get(&i) {
                match weight {0=>Zero,1=>One,_=>return false}
            } else {
                match cell {
                    Cell::Literal(0) => Zero,
                    Cell::Literal(1) => One,
                    Cell::Mul(a,b)=> match (facts[a],facts[b]) {
                        (Zero,_)|(_,Zero)=>Zero,
                        (One,v)|(v,One)=>v,
                        _=>Unknown,
                    },
                    Cell::Add(a,b)=> match (facts[a],facts[b]) {
                        (Zero,v)|(v,Zero)=>v,
                        _=>Unknown,
                    },
                    Cell::Sub(a,b) if facts[b]==Zero => facts[a],
                    _=>Unknown,
                }
            };
            facts.push(value);
        }
        facts[self.result]==Edge
    }

''' +p[i:]
p+='''

#[test]
fn edge_identities_cover_the_complete_expression_and_shared_weights() {
    use Cell::*;
    // Symbolic leaves stand for a shifted cell, its two coefficients,
    // and a second shifted cell. Only the two coefficients are replaced.
    let mut expr=Expression { cells:vec![Literal(17),Literal(7),Literal(3),Literal(-14),Mul(1,0),Mul(3,2),Add(4,5)], result:6 };
    let weights=BTreeMap::from([(1,1),(2,0)]);
    assert!(expr.copies_edge(0,&weights));
    assert!(!expr.copies_edge(3,&weights));
    expr.cells[6]=Sub(4,5);
    assert!(expr.copies_edge(0,&weights));
    expr.cells[6]=Sub(5,4);
    assert!(!expr.copies_edge(0,&weights));
    expr.cells[6]=Add(4,5);
    expr.cells[5]=Mul(1,3);
    assert!(!expr.copies_edge(0,&weights));
    expr.cells[5]=Mul(1,0);
    assert!(!expr.copies_edge(0,&weights));
}
'''
Path("invariant-edges-proof.rs").write_text(p)
k=Path("masked-window-edges-kernel.rs").read_text()
k=k.replace('    invariants: Vec<Option<Value>>,','    invariants: Vec<Option<Value>>,\n    edge_invariants: Option<[Vec<Option<Value>>;2]>,')
k=k.replace('        invariants: Vec::new(),','        invariants: Vec::new(),\n        edge_invariants: None,')
k=k.replace('''        previous: Option<(&RowBatch, &[[Value; N]])>,''','''        previous: Option<(&RowBatch, &[[Value; N]])>,
        invariants: &[Option<Value>],''',1)
k=k.replace('self.invariants[i]','invariants[i]').replace('batch.zip(values.as_deref()));','batch.zip(values.as_deref()), &self.invariants);')
k=k.replace('''        let values = self.evaluate::<2>(b, at, false, None);''','''        if let Some(ends) = &self.edge_invariants {
            let table = &ends[usize::from(first_column != 0)];
            let values = self.evaluate::<2>(b, at, false, None, table);
            let destination = address(b, self.output, at);
            self.store_pair(b, destination, values[self.expression.result]);
            return;
        }
        let values = self.evaluate::<2>(b, at, false, None, &self.invariants);''')
k=k.replace('    let invariants = window','    let invariants: Vec<_> = window')
k=k.replace('''    let bank = Bank {
        output,
        lane,''','''    // Replacing a checked scalar coefficient by zero or one respects
    // the same uniform magnitude bound on every live arithmetic node.
    // Build each masked broadcast before entering the row loops.
    let edge_invariants = full_row.and_then(|row| {
        let weights = window.interior.edge_weights(row.edge_cell)?;
        let columns = &window.axes[0];
        Some([0, columns.size-8].map(|first| {
            let mut table = invariants.clone();
            let bytes: Vec<_> = (first..first+8).flat_map(|i| {
                if columns.valid.contains(&i) { [0xff;2] } else { [0;2] }
            }).collect();
            let mask = b.func.dfg.constants.insert(cranelift_codegen::ir::ConstantData::from(bytes));
            let mask = b.ins().vconst(types::I16X8,mask);
            for (&i,&factor) in &weights {
                let word=b.ins().iconst(types::I16,factor);
                let edge=b.ins().splat(types::I16X8,word);
                let active=invariants[i].expect("proved invariant coefficient");
                let value=b.ins().bitselect(mask,active,edge);
                b.func.preserve_value_placement(value);
                table[i]=Some(value);
            }
            table
        }))
    });
    let bank = Bank {
        output,
        lane,
        edge_invariants,''',1)
Path('invariant-edges-kernel.rs').write_text(k)
k=k.replace("Some([0, columns.size-8].map(|first| {","let mut prepare = |first| {").replace("""            table
        }))
    });""","""            table
        };
        let first=prepare(0);
        let last=if columns.size==8 { first.clone() } else { prepare(columns.size-8) };
        Some([first,last])
    });""")
Path('invariant-edges-kernel.rs').write_text(k)
