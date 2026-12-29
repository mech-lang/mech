from pathlib import Path
import subprocess
p=Path('./mech/hosts/gpu/src/native_artifact/program/compact/private_indexed_runs/ordered_float_fold/ranges/schedule.rs')
src=p.read_text()
Path("before-direct-range-tails-schedule.rs").write_text(src)
line="        let packed = rebase_cursor\n"
assert src.count(line)==1
src=src.replace(line,'''        // Paired origins already share the input loads and reduce from
        // the original records. A schedule hit then need not mean a
        // second single-origin traversal: a lone tail may be the only
        // consumer of a copy. Keep those tails on the admitted records.
        let packed = (rebase_cursor && origins.is_none())
''')
dst=Path("direct-range-tails-schedule.rs")
dst.write_text(src)
subprocess.run(["rustfmt","--edition","2024","--config","skip_children=true",str(dst)],check=True)
