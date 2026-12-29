from pathlib import Path
p=Path('hosts/gpu/src/native_artifact/program/compact/integer_windows/kernel.rs')
src=p.read_text()
a="""        previous: Option<(&RowBatch, &[[Value; N]])>,
    ) -> Vec<[Value; N]> {"""
b="""        previous: Option<(&RowBatch, &[[Value; N]])>,
        interleave: bool,
    ) -> Vec<[Value; N]> {"""
assert src.count(a)==1
src=src.replace(a,b)
a="""                match *cell {
                    Cell::Add(a, c) => b.ins().iadd(results[a][half], results[c][half]),"""
b="""                match *cell {
                    Cell::Add(a, c) => {
                        let sum = b.ins().iadd(results[a][half], results[c][half]);
                        let product = |cell| matches!(cell, Cell::Mul(..));
                        let accumulated = |cell| matches!(cell, Cell::Add(..) | Cell::Mul(..));
                        let left = self.expression.cells[a];
                        let right = self.expression.cells[c];
                        if interleave
                            && (product(left) && accumulated(right)
                                || product(right) && accumulated(left))
                        {
                            // Keep adjacent additions from independent halves
                            // together through expression rebuilding. Each
                            // product still feeds its original ordered sum.
                            b.func.preserve_value_placement(sum);
                        }
                        sum
                    }"""
assert src.count(a)==1
src=src.replace(a,b)
a="""            let next = self.evaluate::<N>(b, row_at, batch.zip(values.as_deref()));"""
b="""            let next = self.evaluate::<N>(
                b,
                row_at,
                batch.zip(values.as_deref()),
                N == 2 && batch.is_some(),
            );"""
assert src.count(a)==1
p.write_text(src.replace(a,b))
