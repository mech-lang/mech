from pathlib import Path
import sys

root=Path(sys.argv[1])/'hosts/gpu/src/native_artifact/program/compact/private_indexed_runs/ordered_float_fold'
path=root/'paired/origins.rs'
p=path.read_text()
anchor='''impl<'a> OriginPair<'a> {'''
assert p.count(anchor)==1
p=p.replace(anchor,'''pub(in super::super) struct ScalarGuard {
    fixed: [Value; 2],
    cursor: usize,
    cursor_first: bool,
}

'''+anchor)
a=p.index('    pub(in super::super) fn reduce(')
p=p[:a]+'''    pub(in super::super) fn scalar_guard(
        &self,
        b: &mut FunctionBuilder<'_>,
        inputs: &Inputs,
    ) -> Option<ScalarGuard> {
        let [left, right] = self.guard.cells;
        let (fixed, cursor, cursor_first) = match (inputs.stable[left], inputs.stable[right]) {
            (Some(fixed), None) => (fixed, right, false),
            (None, Some(fixed)) => (fixed, left, true),
            _ => return None,
        };
        let fixed = [0, 1].map(|lane| b.ins().extractlane(fixed, lane));
        Some(ScalarGuard {
            fixed,
            cursor,
            cursor_first,
        })
    }

'''+p[a:]
before='''        inputs: &Inputs,
    ) -> Vec<Value> {'''
# The other function taking Inputs accepts more trailing arguments.
assert p.count(before)==1
p=p.replace(before,'''        inputs: &Inputs,
        scalar: Option<&ScalarGuard>,
    ) -> Vec<Value> {''')
a=p.index('        let flags = MemFlags::new().with_readonly();')
c=p.index('        b.switch_to_block(update);',a)
p=p[:a]+'''        let flags = MemFlags::new().with_readonly();
        let mut scalar_cell = None;
        let cells: Vec<_> = fold
            .reads
            .iter()
            .zip(&inputs.stable)
            .enumerate()
            .map(|(index, (read, fixed))| {
                fixed.unwrap_or_else(|| {
                    let ptr = b.ins().iadd(inputs.pointers[&read.source.get()], offset);
                    let neighbor = b.ins().load(types::F64, flags, ptr, 0);
                    if scalar.is_some_and(|guard| guard.cursor == index) {
                        scalar_cell = Some(neighbor);
                    }
                    b.ins().splat(types::F64X2, neighbor)
                })
            })
            .collect();
        let next = b.ins().iadd_imm(offset, 8);
        let more = b.ins().icmp(IntCC::UnsignedLessThan, next, stop);
        if let Some(check) = scalar {
            // Compare the shared scalar load to both fixed coordinates
            // directly in floating flags. Reject either undecided lane.
            let neighbor = scalar_cell.expect("proved cursor comparison");
            let check_other = b.create_block();
            for (fixed, accept) in check.fixed.into_iter().zip([check_other, update]) {
                let [left, right] = if check.cursor_first {
                    [neighbor, fixed]
                } else {
                    [fixed, neighbor]
                };
                let condition = f64_comparison(b, self.guard.test, left, right);
                if self.guard.take_if_true {
                    b.ins().brif(condition, accept, &[], mixed, &[]);
                } else {
                    b.ins().brif(condition, mixed, &[], accept, &[]);
                }
                if accept == check_other {
                    b.switch_to_block(check_other);
                    b.seal_block(check_other);
                }
            }
        } else {
            let [left, right] = self.guard.cells.map(|i| cells[i]);
            let condition = f64_comparison(b, self.guard.test, left, right);
            if self.guard.take_if_true {
                let both = b.ins().vall_true(condition);
                b.ins().brif(both, update, &[], mixed, &[]);
            } else {
                let any = b.ins().vany_true(condition);
                b.ins().brif(any, mixed, &[], update, &[]);
            }
        }

'''+p[c:]
path.write_text(p)
path=root/'ranges/schedule/origins.rs'
p=path.read_text()
anchor='''        let sums = fold_records('''
assert p.count(anchor)==1
p=p.replace(anchor,'''        let scalar = pair.scalar_guard(b, &inputs);
'''+anchor)
anchor='''|b, start, stop, carried, inputs| pair.reduce(fold, b, start..stop, carried, inputs),'''
assert p.count(anchor)==1
p=p.replace(anchor,'''|b, start, stop, carried, inputs| {
                pair.reduce(fold, b, start..stop, carried, inputs, scalar.as_ref())
            },''')
path.write_text(p)
