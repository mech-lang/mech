"""Build a patch against the selected compiler. No writes to the checkout here."""
from pathlib import Path
import subprocess
base=Path('./mech/hosts/gpu/src/native_artifact/program/compact/private_indexed_runs/ordered_float_fold')
for name,x,y in [
 ('ranges.rs', 'grid.intervals(b, &params, first, ordinary)', 'grid.intervals(b, &params, first, ordinary, false)'),
 ('ranges/schedule.rs', 'grid.intervals(b, params, first, ordinary)', 'grid.intervals(b, params, first, ordinary, true)'),
 ('ranges/clipped.rs', 'let end = b.ins().umin(limit, hi);', '''let end = b.ins().umin(limit, hi);
            if on_schedule_miss {
                // A hit jumps directly to the ordered records. Keep the
                // clipping operations on the rebuild edge, even when their
                // inputs are invariant in the inner fold.
                for bound in [limit, start, end] {
                    b.func.preserve_value_placement(bound);
                }
            }''')]:
    original=(base/name).read_text()
    assert original.count(x)==1
    src=original.replace(x,y)
    if name.endswith('/clipped.rs'):
        i=src.index('    pub(super) fn intervals(')
        j=src.index('    ) -> Vec<(Value, Value)> {',i)
        src=src[:j]+'        on_schedule_miss: bool,\n'+src[j:]
    suffix=Path(name).name
    Path("before-miss-intervals-"+suffix).write_text(original)
    p=Path("miss-intervals-"+suffix)
    p.write_text(src)
    subprocess.run(['rustfmt','--edition','2024','--config','skip_children=true',str(p)],check=True)
