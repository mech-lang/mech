from pathlib import Path
import subprocess
p=Path('./mech/hosts/gpu/src/native_artifact/program/compact/private_indexed_runs/ordered_float_fold/ranges/schedule.rs')
src=p.read_text()
before=Path('before-schedule-admission-schedule.rs')
before.write_text(src)
dst=Path('schedule-admission-schedule.rs')
line='        let valid = b.ins().band(valid, counts);'
assert src.count(line)==1
src=src.replace(line,line+'''
        // These facts depend only on immutable input descriptors. Keep
        // them at call entry when rebuilding expressions, even if their
        // first use is deep in an outer loop. No payload access or failure
        // moves here. Each reached fold still tests the original predicates.
        for fact in [bound, valid, reusable] {
            b.func.preserve_value_placement(fact);
        }''')
dst.write_text(src)
subprocess.run(['rustfmt','--edition','2024','--config','skip_children=true',str(dst)],check=True)
