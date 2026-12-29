"""Archive the piecewise affine grid fills comparisons, machine evidence and checked probes."""
from pathlib import Path
from hashlib import sha256
import tarfile
import json

stem = 'affine-grid'
report = Path.cwd().parent / (stem+'-timings.md')
target = Path.cwd().parent / (stem+'-evidence.tar.gz')
files = set()
for name in (
    'bundle_affine_grid.py','check_grid_placement.py','affine-grid-focused-tests.py','profile_alignment.py','profile_merge_hot_paths.py','measure_alignment_leaf.py','affine-grid-alignment-work.json','RESUME.md','fixtures.json','typed-driver.rs',
    'link_trial_compiler.py','recover_compilers.py','recover_workers.py','recover_holdout_workers.py',
    'qualify_selected_holdout.py','time_recovered_matrix.py','time_recovered_holdout.py',
    'report_matched_iteration.py','check_sparse_placement.py','verify_coordinate_replay.py','verify_range_replay.py','verify_grid_schedule.py','verify_affine_grid.py','verify_score_row_runs.py','attribute_window.py','profile_md_knn.py','profile_backprop_regression.py',
    'before-page-alignment-check_sparse_placement.py','before-page-alignment-time_recovered_matrix.py','measure_alignment_leaf.py','affine-grid-alignment-work.json',
    'profile_radix_hot_paths.py','window-origin-compiler/provenance.json','window-origin-qualified/qualification.json',
    'window-origin-holdout-qualified/qualification.json','profile_md_grid.py',
    'window-origin-alignment-work.json','window-origin-alignment-profile.log','affine-grid.patch','affine-grid-probe-objects/results.json',
    'affine-grid-selection.json','affine-grid-summary.json','affine-grid-compiler/commit',
    'affine-grid-compiler/provenance.json','affine-grid-compiler/driver-link.json',
    'affine-grid-qualified/qualification.json','affine-grid-holdout-qualified/qualification.json',
    'affine-grid-replay/results.json','affine-grid-direct/results.json',
):
    files.add(Path(name))
first=Path('affine-grid-first-attempt')
for file in ('affine-grid-replay.log','affine-grid.patch','affine-grid-compiler/commit','affine-grid-shared-allocation.patch'):
    files.add(first/file)
files.update((first/'affine-grid-replay').rglob('probe.stdout'))
for subpath in Path('window-origin-alignment-profile').rglob('*'):
    if subpath.is_file() and (subpath.suffix in ('.asm','.samples') or subpath.name=='results.json'
                             or subpath.match('samples-*.txt') or subpath.name=='entry.o'):
        files.add(subpath)
for log in Path('affine-grid-replay').rglob('probe.stdout'):
    assert log.read_bytes()==(log.parent.parent/('candidate' if log.parent.name=='baseline' else 'baseline')/'probe.stdout').read_bytes()
    files.add(log)
for log in Path('affine-grid-direct').rglob('probe.stdout'):
    assert log.read_bytes()==(log.parent.parent/('after' if log.parent.name=='before' else 'before')/'probe.stdout').read_bytes()
    files.add(log)
for ext in ('log','jsonl'):
    files.update(p for p in Path('.').glob('affine-grid-*.'+ext) if 'preview' not in p.name)
for name in ('matched','holdout-matched'):
    directory=Path(stem+'-'+name)
    for f in ('observations.jsonl','results.json','plan.json'):
        files.add(directory/f)
    for path in (directory/'placements').rglob('*'):
        if path.name in ('entry.o','link.json'):
            files.add(path)
for name in ('direct','replay','alignment-profile','md-profile'):
    for path in Path(stem+'-'+name).rglob('*'):
        if path.is_file() and 'compact_runtime' not in path.parts and (
            path.name in ['emit.stderr','compile.stderr','cleanup.diff','entry.o','main.mec','profile-c.c','inputs.json','entry.metadata.json','outcomes.json',
                          'results.json','probe.rs','probe.stdout','run.stdout','sampler.c','entry.rs',
                          'source-cfg.json','machine-source-ranges.json'] or
            path.suffix in ('.clif','.asm','.samples') or path.match('samples-*.txt')
        ):
            if path.stat().st_size < 8_000_000 or path.name.endswith(".clif"):
                files.add(path)
for case in ('nw',):
    for path in Path('cases',case).glob('*/*'):
        if path.is_file() and path.suffix in ('.mec','.c','.h','.json','.data'):
            files.add(path)
    for label in ('window-origin','affine-grid'):
        files.update(Path(label+'-qualified',case).glob('*/*/entry.metadata.json'))
        files.update(Path(label+'-qualified',case).glob('*/*/entry.o'))
        files.update(Path(label+'-qualified',case).glob('*/qualification.json'))
files.add(Path('affine-grid-tests.log'))
records={str(p):p for p in sorted(files)}
records[report.name]=report
with tarfile.open(target,'w:gz',compresslevel=5) as archive:
    for name,path in records.items():
        assert path.is_file() and not name.startswith('/'),name
        archive.add(path,arcname=name,recursive=False)
with tarfile.open(target) as archive:
    assert len(archive.getmembers())==len(records)
    for entry in archive.getmembers():
        assert entry.isfile() and archive.extractfile(entry).read()==records[entry.name].read_bytes(),entry.name
    for kind,count in (('matched',2880),('holdout-matched',864)):
        prefix=stem+'-'+kind+'/'
        results=json.load(archive.extractfile(prefix+'results.json'))
        raw=archive.extractfile(prefix+'observations.jsonl').read()
        assert len(raw.splitlines())==count and sha256(raw).hexdigest()==results['observation_sha256']
        assert sha256(archive.extractfile(prefix+'plan.json').read()).hexdigest()==results['plan_sha256']
    summary=json.load(archive.extractfile(stem+'-summary.json'))
    assert sorted(s['cases'] for s in summary.values())==[9,9,30,30]
parts=report.read_text().split("## Optimization cases\n")[1].split("## Frozen holdout cases\n")
assert [sum(line.startswith('| ') for line in group.splitlines())-2 for group in
        (parts[0],parts[1].split('## Compiler evidence')[0])]==[30,9]
print(stem,len(records),'verified files',target.stat().st_size,'bytes',sha256(target.read_bytes()).hexdigest())
