"""Shorten the lifetime of cursor bases to one reached ordered reduction."""
from pathlib import Path
import subprocess
p=Path('./mech/hosts/gpu/src/native_artifact/program/compact/private_indexed_runs/ordered_float_fold/paired/origins.rs')
src=p.read_text()
Path('before-local-record-bases-origins.rs').write_text(src)
old='''            .map(|(&id, &ptr)| (id, b.ins().iadd_imm(ptr, -8)))
            .collect::<BTreeMap<_, _>>();'''
new='''            .map(|(&id, &ptr)| {
                let base = b.ins().iadd_imm(ptr, -8);
                // Each biased base is used by every member in the chosen
                // traversal. Keep it after the memo and width branches so
                // it does not stay live across those branches or a rebuild.
                b.func.preserve_value_placement(base);
                (id, base)
            })
            .collect::<BTreeMap<_, _>>();'''
assert src.count(old)==1
target=Path('local-record-bases-origins.rs')
target.write_text(src.replace(old,new))
subprocess.run(['rustfmt','--edition','2024','--config','skip_children=true',str(target)],check=True)
