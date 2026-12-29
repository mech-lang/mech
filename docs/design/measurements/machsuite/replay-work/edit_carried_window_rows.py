from pathlib import Path
import subprocess
root=Path('./mech')/'hosts/gpu/src/native_artifact/program/compact/integer_windows'
p=root/'kernel.rs'
s=p.read_text()
Path("before-carried-window-rows-kernel.rs").write_text(s)
def rep(a,b,n=1):
 global s
 assert s.count(a)==n,(a,s.count(a))
 s=s.replace(a,b)
rep('use super::proof::{','mod reuse;\nuse super::proof::{')
rep('        previous: Option<(&RowBatch, &[[Value; N]])>,','        previous: Option<(&RowBatch, &[[Value; N]])>,\n        carried: &[Option<Value>],')
rep('                    Some(self.narrow(b, input.get(), index, at, two_columns, &mut origins))','                    Some(carried.get(i).copied().flatten().unwrap_or_else(|| self.narrow(b, input.get(), index, at, two_columns, &mut origins)))')
rep('batch.zip(values.as_deref()));','batch.zip(values.as_deref()), &[]);')
rep('        edge_cell: usize,\n    ) {','        edge_cell: usize,\n        carried: &[Option<Value>],\n    ) {')
rep('self.evaluate::<2>(b, at, false, None);','self.evaluate::<2>(b, at, false, None, carried);')
rep('&columns.valid, row.edge_cell);','&columns.valid, row.edge_cell, &[]);',2)
rep('''        let after = chunks(b, interior, length, axis.stride, |b, slab| {
            self.rectangular_rows(b, slab, window, inner);
        });''','''        let after = if inner.is_empty()
            && let Some(end) = self.carried_rows(b, window, axis, interior)
        {
            end
        } else {
            chunks(b, interior, length, axis.stride, |b, slab| {
                self.rectangular_rows(b, slab, window, inner);
            })
        };''')
Path('carried-window-rows-kernel.rs').write_text(s)
subprocess.run(['rustfmt','--edition','2024','--config','skip_children=true','carried-window-rows-kernel.rs','carried-window-rows-reuse.rs'],check=True)
