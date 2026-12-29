from pathlib import Path
import subprocess
p=Path('./mech/hosts/gpu/src/native_artifact/program/compact/private_indexed_runs/ordered_float_fold/ranges/schedule.rs')
src=p.read_text()
before=Path('before-record-cursor-schedule.rs')
before.write_text(src)
dst=Path('record-cursor-schedule.rs')
src=src.replace('        let advance = b.create_block();\n','')
i=src.index('        b.append_block_param(advance, types::I64);')
j=src.index('        for (axis, key) in key.into_iter()',i)
src=src[:i]+'''        seed.push(records.into());
        b.ins().jump(head, &seed);
        b.switch_to_block(head);
        let args = b.block_params(head).to_vec();
        let (coordinates, cursor) = args.split_at(spans.len());
        let cursor = cursor[0];
        let ([start, end], nonempty) =
            grid.counted_range(b, &self.tables, coordinates, self.bound, ordinary);
        // Each coordinate reserves at most one record. Before this visit
        // the private cursor is at most the number of preceding visits
        // past the base, so even an empty final range has a writable slot.
        // Do not advance for empty ranges. Their provisional values are
        // overwritten or remain outside the published prefix.
        b.ins().store(MemFlags::new(), start, cursor, 0);
        b.ins().store(MemFlags::new(), end, cursor, 8);
        let next = b.ins().iadd_imm(cursor, 16);
        let cursor = b.ins().select(nonempty, next, cursor);
        advance_coordinates(b, head, Some(grid), &spans, coordinates, &[cursor]);
        let bytes = b.ins().isub(cursor, records);
        let count = b.ins().ushr_imm(bytes, 4);
'''+src[j:]
dst.write_text(src)
subprocess.run(['rustfmt','--edition','2024','--config','skip_children=true',str(dst)],check=True)
