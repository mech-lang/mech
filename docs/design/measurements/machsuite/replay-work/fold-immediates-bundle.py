"""Package the two fixed schedules, linked checks, proofs and retained diagnostics."""
from pathlib import Path
from hashlib import sha256
import tarfile,json
s="fold-immediates"
p="rotated-offsets"
report=Path.cwd().parent/(s+'-timings.md')
output=report.with_name(s+'-evidence.tar.gz')
files=set(map(Path,[
    'RESUME.md','fold-immediates-bundle.py','fixtures.json','typed-driver.rs','recover_compilers.py','link_trial_compiler.py',
    'recover_workers.py','recover_holdout_workers.py','qualify_selected_holdout.py','time_recovered_matrix.py','time_recovered_holdout.py',
    'report_matched_iteration.py','report_intervals.py','check_sparse_placement.py','fold-immediates-verify.py','verify_nested_grid.py','verify_md_grid_recovery.py',
    'verify_range_replay.py','attribute_score_row.py','verify_literal_grid.py','attribute_literal_grid.py','verify_literal_gather.py','attribute_literal_gather.py','attribute_window.py','profile_md_knn.py','verify_md_knn_recovery.py','attribute_float_range.py','fold-immediates-focused-tests.py',
    'profile_md_grid.py','profile_backprop_regression.py','profile_radix_hot_paths.py',
    'fold-immediates.patch','fold-immediates-selection.json','fold-immediates-summary.json',
    'fold-immediates-probe-objects/results.json','fold-immediates-proof/results.json','fold-immediates-direct/results.json','fold-immediates-replay/results.json',
    'fold-immediates-knn-direct/results.json','fold-immediates-knn-replay/results.json','fold-immediates-knn-proof/results.json','float-empty-tests.log',
]))
for label in (p,s):
    files.update(Path(label+'-compiler')/x for x in ['commit','provenance.json','driver-link.json'])
    files.update(Path(label+'-'+x)/'qualification.json' for x in ['qualified','holdout-qualified'])
    folder=Path(label+'-qualified')
    files.update(path for path in folder.rglob('*') if path.is_file() and ('md-grid' in path.parts or 'md' in path.parts) and path.name in (
        'entry.o','entry.metadata.json','entry.rs','packets.rs','whole.rs','entry-link.json','whole-link.json','qualification.json'))
for folder in ['direct','knn-direct']:
    for item in Path(s+'-'+folder).glob('**/before/outcomes.json'):
        assert item.read_bytes()==(item.parent.parent/'after/outcomes.json').read_bytes()
assert len(list(Path(s+'-direct').glob('**/before/outcomes.json')))==30
assert len(list(Path(s+'-replay').glob('**/before/probe.stdout')))==6
assert len(list(Path(s+'-knn-direct').glob('**/before/outcomes.json')))==24
assert len(list(Path(s+'-knn-replay').glob('**/before/probe.stdout')))==6
for sub in ('matched','holdout-matched'):
    base=Path(s+'-'+sub)
    files.update(base/x for x in ['observations.jsonl','results.json','plan.json'])
    files.update(t for t in (base/'placements').rglob('*') if t.name in ['entry.o','link.json'])
for d in ('proof','direct','replay','md-profile','knn-direct','knn-replay','knn-profile','knn-proof'):
    for label in ([s,'rotated-offsets'] if d in ('md-profile','knn-profile') else [s]):
        folder=Path(label+'-'+d)
        for path in folder.rglob('*'):
            if not path.is_file() or 'compact_runtime' in path.parts:continue
            if path.suffix in ['.samples','.asm','.rs','.c','.json','.o','.mec','.stdout'] or path.match('samples-*.txt'):
                files.add(path)
for m in ('small','stock','large'):
    files.update(x for k in ['md','md-grid'] for x in Path('cases',k,m).iterdir() if x.suffix in ['.h','.c','.mec','.json','.data'])
for ext in ('log','jsonl'):
    files.update(path for path in Path.cwd().glob(s+'-*.'+ext) if not path.name.endswith('-archive.log'))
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
