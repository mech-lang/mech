"""Package the two fixed schedules, linked checks, proofs and retained diagnostics."""
from pathlib import Path
from hashlib import sha256
import tarfile,json
s="pack-lanes"
p="gather-products"
report=Path.cwd().parent/(s+'-timings.md')
output=report.with_name(s+'-evidence.tar.gz')
files=set(map(Path,[
    'RESUME.md','pack-lanes-bundle.py','fixtures.json','typed-driver.rs','recover_compilers.py','link_trial_compiler.py',
    'recover_workers.py','recover_holdout_workers.py','qualify_selected_holdout.py','time_recovered_matrix.py','time_recovered_holdout.py',
    'report_matched_iteration.py','report_intervals.py','check_sparse_placement.py','pack-lanes-verify.py','verify_coordinate_replay.py',
    'verify_range_replay.py','verify_gather_span.py','profile_backprop_regression.py','pack-lanes-focused-tests.py',
    'inspect_radix_shares.py','profile_alignment.py','profile_merge_hot_paths.py','attribute_score_row.py','profile_radix_hot_paths.py','attribute_pack_lanes.py','profile_pack_lanes.py','attribute_pack_knn.py','profile_md_knn.py','verify_md_knn_recovery.py','verify_pack_terms.py','profile_md_grid.py',
    'attribute_window.py','pack-lanes.patch','pack-lanes-selection.json','pack-lanes-summary.json',
    'pack-lanes-probe-objects/results.json','pack-lanes-proof/results.json','gather-products-profile/results.json','fold-coverage-sparse-summary.json','pack-lanes-replay/results.json',
    'float-empty-tests.log',
]))
for label in (p,s):
    files.update(Path(label+'-compiler')/x for x in ['commit','provenance.json','driver-link.json'])
    files.update(Path(label+'-'+x)/'qualification.json' for x in ['qualified','holdout-qualified'])
    folder=Path(label+'-qualified')
    files.update(path for path in folder.rglob('*') if path.is_file() and ('ellpack' in path.parts or 'md' in path.parts) and path.name in (
        'entry.o','entry.metadata.json','entry.rs','packets.rs','whole.rs','entry-link.json','whole-link.json','qualification.json'))
replay=list(Path(s+'-replay').glob('**/before/run.stdout'))
assert len(replay)==12
for item in replay:
    assert item.read_bytes()==(item.parent.parent/'after/run.stdout').read_bytes()
replay=list(Path(s+'-knn-replay').glob('**/before/probe.stdout'))
assert len(replay)==6
for item in replay:
    assert item.read_bytes()==(item.parent.parent/'after/probe.stdout').read_bytes()
direct=list(Path(s+'-direct').glob('**/before/outcomes.json'))
assert len(direct)==10
for item in direct:assert item.read_bytes()==(item.parent.parent/'after/outcomes.json').read_bytes()
for sub in ('matched','holdout-matched'):
    base=Path(s+'-'+sub)
    files.update(base/x for x in ['observations.jsonl','results.json','plan.json'])
    files.update(t for t in (base/'placements').rglob('*') if t.name in ['entry.o','link.json'])
for d in ('proof','replay','profile','knn-replay','knn-profile','knn-proof','direct'):
    for label in ([s,'gather-products'] if d=='profile' else [s,'paired-terms'] if d=='knn-profile' else [s]):
        folder=Path(label+'-'+d)
        for path in folder.rglob('*'):
            if not path.is_file() or 'compact_runtime' in path.parts:continue
            if path.suffix in ['.samples','.asm','.rs','.c','.json','.o','.mec','.stdout'] or path.match('samples-*.txt'):
                files.add(path)
for m in ('small','stock','large'):
    files.add(Path('fold-coverage-sparse-profile','ellpack',m,'frozen-c.asm'))
    files.update(x for k in ['ellpack','spmv','md'] for x in Path('cases',k,m).iterdir() if x.suffix in ['.h','.c','.mec','.json','.data'])
for ext in ('log','jsonl'):
    files.update(path for path in Path.cwd().glob(s+'-*.'+ext) if not path.name.endswith('-archive.log'))
files.update(map(Path,['inspect_gather_placement.py','pack-lanes-placement-census.json']))
for d in Path.cwd().glob(s+'-placement-*'):
    if not d.is_dir():continue
    files.update(f for f in d.rglob('*') if f.is_file() and f.name in ['entry.o','link.json','placement.s','order.txt','plan.json','results.json','observations.jsonl'])
records={str(p.relative_to(Path.cwd()) if p.is_absolute() else p):p for p in files}
records[report.name]=report
intervals=report.with_name(s+'-intervals.md')
records[intervals.name]=intervals
with tarfile.open(output,'w:gz',compresslevel=5) as arc:
    for name,path in sorted(records.items()):
        assert path.is_file() and not name.startswith('/') and '..' not in Path(name).parts, name
        arc.add(path,arcname=name,recursive=False)
with tarfile.open(output) as arc:
    assert len(arc.getmembers())==len(records)
    for file in arc.getmembers():
        assert file.isfile() and arc.extractfile(file).read()==records[file.name].read_bytes()
    for section,n in [('matched',2880),('holdout-matched',864)]:
        prefix=s+'-'+section+'/'
        raw=arc.extractfile(prefix+'observations.jsonl').read()
        plan=arc.extractfile(prefix+'plan.json').read()
        res=json.load(arc.extractfile(prefix+'results.json'))
        assert len(raw.splitlines())==n and sha256(raw).hexdigest()==res['observation_sha256']
        assert sha256(plan).hexdigest()==res['plan_sha256']
    summary=json.load(arc.extractfile(s+'-summary.json'))
    assert sorted(v['cases'] for v in summary.values())==[9,9,30,30]
body=report.read_text().split('## Optimization cases\n')[1].split('## Frozen holdout cases\n')
assert [sum(row.startswith('| ') for row in part.splitlines())-2 for part in [body[0],body[1].split('## Compiler evidence')[0]]]==[30,9]
print(s,len(records),'verified files',output.stat().st_size,'bytes',sha256(output.read_bytes()).hexdigest())
