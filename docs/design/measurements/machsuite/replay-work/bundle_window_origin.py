"""Archive the shared window origins comparisons, machine evidence and checked probes."""
from pathlib import Path
from hashlib import sha256
import tarfile
import json

stem = 'window-origin'
report = Path.cwd().parent / (stem+'-timings.md')
target = Path.cwd().parent / (stem+'-evidence.tar.gz')
files = set()
for name in (
    'bundle_window_origin.py','window-origin-focused-tests.py','profile_alignment.py','profile_merge_hot_paths.py','measure_alignment_leaf.py','window-origin-alignment-work.json','RESUME.md','fixtures.json','typed-driver.rs',
    'link_trial_compiler.py','recover_compilers.py','recover_workers.py','recover_holdout_workers.py',
    'qualify_selected_holdout.py','time_recovered_matrix.py','time_recovered_holdout.py',
    'report_matched_iteration.py','check_sparse_placement.py','verify_packed_windows.py','verify_range_replay.py','verify_origin_schedule.py','profile_integer_windows.py','attribute_window_origin.py','attribute_window.py','profile_md_knn.py','profile_backprop_regression.py',
    'before-page-alignment-check_sparse_placement.py','before-page-alignment-time_recovered_matrix.py','compare_origin_samples.py','window-origin-window-evidence.json',
    'profile_radix_hot_paths.py','integer-mla-compiler/provenance.json','integer-mla-qualified/qualification.json',
    'integer-mla-holdout-qualified/qualification.json','profile_md_grid.py',
    'window-origin.patch','window-origin-probe-objects/results.json',
    'window-origin-selection.json','window-origin-summary.json','window-origin-compiler/commit',
    'window-origin-compiler/provenance.json','window-origin-compiler/driver-link.json',
    'window-origin-qualified/qualification.json','window-origin-holdout-qualified/qualification.json',
    'window-origin-replay/results.json','window-origin-census/results.json',
):
    files.add(Path(name))
for subpath in Path('integer-mla-window-profile').rglob('*'):
    if subpath.is_file() and (subpath.suffix in ('.asm','.samples') or subpath.name=='results.json'
                             or subpath.match('samples-*.txt') or subpath.name=='entry.o'):
        files.add(subpath)
for log in Path('window-origin-replay').rglob('probe.stdout'):
    assert log.read_bytes()==(log.parent.parent/('after' if log.parent.name=='before' else 'before')/'probe.stdout').read_bytes()
    files.add(log)
for ext in ('log','jsonl'):
    files.update(p for p in Path('.').glob('window-origin-*.'+ext) if 'preview' not in p.name)
for name in ('matched','holdout-matched'):
    directory=Path(stem+'-'+name)
    for f in ('observations.jsonl','results.json','plan.json'):
        files.add(directory/f)
    for path in (directory/'placements').rglob('*'):
        if path.name in ('entry.o','link.json'):
            files.add(path)
for name in ('census','replay','window-profile','alignment-profile'):
    for path in Path(stem+'-'+name).rglob('*'):
        if path.is_file() and 'compact_runtime' not in path.parts and (
            path.name in ['emit.stderr','cleanup.diff','entry.o','main.mec','profile-c.c','inputs.json','entry.metadata.json','outcomes.json',
                          'results.json','probe.rs','probe.stdout','run.stdout','sampler.c','entry.rs',
                          'source-cfg.json','machine-source-ranges.json'] or
            path.suffix in ('.clif','.asm','.samples') or path.match('samples-*.txt')
        ):
            if path.stat().st_size < 8_000_000 or path.name.endswith(".clif"):
                files.add(path)
for case in ('stencil2d','stencil3d'):
    for path in Path('cases',case).glob('*/*'):
        if path.is_file() and path.suffix in ('.mec','.c','.h','.json','.data'):
            files.add(path)
    for label in ('integer-mla','window-origin'):
        files.update(Path(label+'-qualified',case).glob('*/*/entry.metadata.json'))
        files.update(Path(label+'-qualified',case).glob('*/*/entry.o'))
        files.update(Path(label+'-qualified',case).glob('*/qualification.json'))
files.add(Path('window-origin-tests.log'))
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
