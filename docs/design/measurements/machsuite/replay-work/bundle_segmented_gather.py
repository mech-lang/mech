"""Archive the checked gather comparison, machine evidence and checked probes."""
from pathlib import Path
from hashlib import sha256
import tarfile
import json

stem = 'segmented-gather'
report = Path.cwd().parent / (stem+'-timings.md')
target = Path.cwd().parent / (stem+'-evidence.tar.gz')
files = set()
for name in (
    'bundle_segmented_gather.py','RESUME.md','fixtures.json','typed-driver.rs',
    'link_trial_compiler.py','recover_compilers.py','recover_workers.py','recover_holdout_workers.py',
    'qualify_selected_holdout.py','time_recovered_matrix.py','time_recovered_holdout.py',
    'report_matched_iteration.py','check_sparse_placement.py','verify_grouped_squares.py',
    'verify_ordered_square_fold.py','verify_range_replay.py','verify_backprop_square_recovery.py',
    'profile_ordered_folds.py','profile_backprop_regression.py','profile_radix_hot_paths.py',
    'attribute_grouped_squares.py','attribute_ordered_profiles.py','attribute_score_row.py',
    'profile_sparse_rows.py','attribute_sparse_rows.py','fold-coverage-sparse-summary.json',
    'profile_md_grid.py','grouped-squares-compiler/provenance.json','grouped-squares-qualified/qualification.json',
    'grouped-squares-holdout-qualified/qualification.json','profile_md_knn.py',
    'segmented-gather.patch','profile_gather_folds.py','verify_gather_recovery.py',
    'segmented-gather-selection.json','segmented-gather-summary.json','segmented-gather-compiler/commit',
    'segmented-gather-compiler/provenance.json','segmented-gather-compiler/driver-link.json',
    'segmented-gather-qualified/qualification.json','segmented-gather-holdout-qualified/qualification.json',
    'segmented-gather-profile/results.json','segmented-gather-knn-profile/results.json','segmented-gather-replay/results.json',
):
    files.add(Path(name))
for subpath in Path('fold-coverage-sparse-profile').rglob('*'):
    if subpath.is_file() and (subpath.suffix in ('.asm','.samples') or subpath.name=='results.json'
                             or subpath.match('samples-*.txt') or subpath.name=='entry.o'):
        files.add(subpath)
for ext in ('log','jsonl'):
    files.update(p for p in Path('.').glob('segmented-gather-*.'+ext) if p.name!='segmented-gather-direct.log')
for name in ('matched','holdout-matched'):
    directory=Path(stem+'-'+name)
    for f in ('observations.jsonl','results.json','plan.json'):
        files.add(directory/f)
    for path in (directory/'placements').rglob('*'):
        if path.name in ('entry.o','link.json'):
            files.add(path)
for name in ('spmv-inspection','ellpack-inspection','md-inspection','replay','profile','knn-profile'):
    for path in Path(stem+'-'+name).rglob('*'):
        if path.is_file() and 'compact_runtime' not in path.parts and (
            path.name in ['entry.o','main.mec','inputs.json','entry.metadata.json','outcomes.json',
                          'results.json','probe.rs','probe.stdout','run.stdout','sampler.c','entry.rs',
                          'source-cfg.json','machine-source-ranges.json'] or
            path.suffix in ('.clif','.asm','.samples') or path.match('samples-*.txt')
        ):
            files.add(path)
for case in ('ellpack','spmv','md'):
    for path in Path('cases',case).glob('*/*'):
        if path.is_file() and path.suffix in ('.mec','.c','.h','.json','.data'):
            files.add(path)
    for label in ('grouped-squares','segmented-gather'):
        files.update(Path(label+'-qualified',case).glob('*/*/entry.metadata.json'))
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
