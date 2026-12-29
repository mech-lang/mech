from pathlib import Path
import subprocess,sys
root=Path('./mech')/'hosts/gpu/src/native_artifact/program/compact/private_indexed_runs/ordered_float_fold'
stem='continuous-ranges'
a=(root/'paired/origins.rs').read_text()
z=(root/'ranges/schedule/origins.rs').read_text()
for label,src in [('origins',a),('memo',z)]:Path('before-'+stem+'-'+label+'.rs').write_text(src)
a=a.replace('//! Evaluate one admitted neighbor range','//! Evaluate admitted neighbor ranges').replace('use std::{collections::BTreeMap, ops::Range};','use std::collections::BTreeMap;\n\nmod records;')
a=a.replace('pub(in super::super) fn reduce(', 'pub(in super::super) fn reduce_records(').replace('        span: Range<Value>,','        records: Value,\n        count: Value,')
i=a.index('        let head = b.create_block();')
j=a.index('        let flags = MemFlags::new().with_readonly();',i)
a=a[:i]+'''        // Index the one-based cursors directly. Only the sum of the biased
        // base and scaled cursor is dereferenced, at base + 8 * (index - 1).
        let bases = inputs.pointers.iter().map(|(&id, &ptr)| {
            (id, b.ins().iadd_imm(ptr, -8))
        }).collect::<BTreeMap<_, _>>();
        let record = records::Loop::begin(b, records, count, seeds);
        let sums = record.sums(b);
        let offset = b.ins().ishl_imm(record.index, 3);
        let update = b.create_block();
        let mixed = b.create_block();
        b.set_cold_block(mixed);
'''+a[j:]
a=a.replace('b.ins().iadd(inputs.pointers[&read.source.get()], offset)','b.ins().iadd(bases[&read.source.get()], offset)')
a=a.replace('        let next = b.ins().iadd_imm(offset, 8);\n        let more = b.ins().icmp(IntCC::UnsignedLessThan, next, stop);\n','')
a=a.replace('        let forward = args(next, &carried);\n        b.ins().brif(more, head, &forward, done, &forward[1..]);','        record.advance(b, &carried);')
a=a.replace('        b.seal_block(head);\n        b.switch_to_block(done);\n        b.seal_block(done);\n        b.block_params(done).to_vec()', '        record.finish(b)')
a=a.replace('Value, condcodes::IntCC, types','Value, types')
assert a.count('record.advance(')==2 and a.count('record.finish(')==1 and 'IntCC' not in a
i=z.index('        let packed = seeds');j=z.index('        let result = self',i)
z=z[:i]+z[i:j].replace('.collect();','.collect::<Vec<_>>();').split('        let sums = fold_records(')[0]+'''        // The group admission required multiple records. Preparation skips empty
        // spans and proves the end of every span before publishing the list.
        let sums = pair.reduce_records(borrowed_fold, b, records.base, records.count, &packed, &inputs);
'''.replace('borrowed_fold','fold')+z[j:]
for label,src in [('origins',a),('memo',z)]:
 f=Path(stem+'-'+label+'.rs');f.write_text(src)
 subprocess.run(['rustfmt','--edition','2024','--config','skip_children=true',str(f)],check=True)
