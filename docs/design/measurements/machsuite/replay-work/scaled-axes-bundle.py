"""Package the two fixed schedules, linked checks, proofs and retained diagnostics."""
from pathlib import Path
from hashlib import sha256
import tarfile,json
s="scaled-axes"
p="inactive-suffixes"
report=Path.cwd().parent/(s+'-timings.md')
output=report.with_name(s+'-evidence.tar.gz')
files=set(map(Path,[
    'RESUME.md','verify_scaled_transpose.py','verify_scaled_declines.py','verify_scaled_edges.py','verify_scaled_grid.py','verify_scaled_commuted.py','verify_nested_fold.py','scaled-axes-bundle.py','fixtures.json','typed-driver.rs','recover_compilers.py','link_trial_compiler.py',
    'recover_workers.py','recover_holdout_workers.py','qualify_selected_holdout.py','time_recovered_matrix.py','time_recovered_holdout.py',
    'report_matched_iteration.py','report_intervals.py','check_sparse_placement.py','scaled-axes-verify.py','verify_nested_grid.py','verify_md_grid_recovery.py',
    'verify_range_replay.py','attribute_score_row.py','verify_read_edges.py','attribute_scaled_axes.py','attribute_window.py','profile_grid_setup.py','inactive-suffixes-md-profile/results.json','attribute_float_range.py','scaled-axes-focused-tests.py',
    'profile_md_grid.py','profile_backprop_regression.py','profile_radix_hot_paths.py',
    'scaled-axes.patch','scaled-axes-selection.json','scaled-axes-summary.json',
    'scaled-axes-probe-objects/results.json','scaled-axes-proof/results.json','scaled-axes-replay/results.json',
    'float-empty-tests.log',
]))
for label in (p,s):
    files.update(Path(label+'-compiler')/x for x in ['commit','provenance.json','driver-link.json'])
    files.update(Path(label+'-'+x)/'qualification.json' for x in ['qualified','holdout-qualified'])
    folder=Path(label+'-qualified')
    files.update(path for path in folder.rglob('*') if path.is_file() and 'md-grid' in path.parts and path.name in (
        'entry.o','entry.metadata.json','entry.rs','packets.rs','whole.rs','entry-link.json','whole-link.json','qualification.json'))
assert len(list(Path(s+'-replay').glob('**/before/probe.stdout')))==6


for item in Path(s+'-replay').glob('**/before/probe.stdout'):
    assert item.read_bytes()==(item.parent.parent/'after/probe.stdout').read_bytes()
    lines=[line for line in item.read_text().splitlines() if line.startswith('case ')]
    assert len(lines)==47
    assert sum(line.startswith('case guard-short-') and ' 103425 56 ' in line for line in lines)==4
    assert sum(line.startswith('case guard-retry 0 0 ') for line in lines)==4
for sub in ('matched','holdout-matched'):
    base=Path(s+'-'+sub)
    files.update(base/x for x in ['observations.jsonl','results.json','plan.json'])
    files.update(t for t in (base/'placements').rglob('*') if t.name in ['entry.o','link.json'])
for d in ('proof','replay','md-profile','probe-objects','direct','commuted','edge-probes','transpose','declines'):
    for label in ([s,'inactive-suffixes'] if d=='md-profile' else [p] if d=='grid-setup' else [s]):
        folder=Path(label+'-'+d)
        for path in folder.rglob('*'):
            if not path.is_file() or 'compact_runtime' in path.parts:continue
            if path.suffix in ['.clif','.log','.samples','.asm','.rs','.c','.json','.o','.mec','.stdout'] or path.match('samples-*.txt'):
                files.add(path)
files.add(Path(s+'-verify-placement.py'))
for m in ('small','stock','large'):
    variant=Path(s+'-placement-'+m)
    files.update(variant/x for x in ['plan.json','observations.jsonl','results.json'])
    files.update(k for k in variant.rglob('*') if k.name in ['link.json','entry.o','order.txt','placement.o'])
    files.update(x for k in ['md-grid'] for x in Path('cases',k,m).iterdir() if x.suffix in ['.h','.c','.mec','.json','.data'])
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
