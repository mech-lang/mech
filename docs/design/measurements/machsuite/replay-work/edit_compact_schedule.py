from pathlib import Path
import sys
b=sys.argv[1]
assert b in ('schedule-admission','miss-intervals')
base=Path('./mech/hosts/gpu/src/native_artifact/program/compact/private_indexed_runs/ordered_float_fold')
for rel in ['ranges.rs','ranges/schedule.rs','ranges/clipped.rs']:
    key=Path(rel).name
    old=(base/rel).read_text()
    parent=('before-' if b=='schedule-admission' else '')+'miss-intervals-'+key
    assert old==Path(parent).read_text()
    target=Path('miss-intervals-'+key).read_text()
    if key=='schedule.rs':
        plain=Path('before-direct-range-tails-schedule.rs').read_text()
        packed=Path('direct-range-tails-schedule.rs').read_text()
        lo=packed.index('        // Paired origins already')
        hi=packed.index('            .then(|| {',lo)
        assert target.count('        let packed = rebase_cursor\n')==1
        assert plain.replace('        let packed = rebase_cursor\n',packed[lo:hi])==packed
        target=target.replace('        let packed = rebase_cursor\n',packed[lo:hi])
    Path('before-compact-schedule-'+key).write_text(old)
    Path('compact-schedule-'+key).write_text(target)
from runpy import run_path
run_path('edit_local_record_bases.py')
for pre in ('before-',''):
    Path(pre+'compact-schedule-origins.rs').write_bytes(Path(pre+'local-record-bases-origins.rs').read_bytes())
