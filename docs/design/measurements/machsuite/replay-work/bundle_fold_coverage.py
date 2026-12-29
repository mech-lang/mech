"""Archive the exact fold-selection comparison, including the mixed state and recovery probes."""
from pathlib import Path
from hashlib import sha256
import tarfile
import json

stem = 'fold-coverage'
report = Path.cwd().parent / (stem+'-timings.md')
target = Path.cwd().parent / (stem+'-evidence.tar.gz')
files = set()
for name in (
    'bundle_fold_coverage.py','RESUME.md','fixtures.json','typed-driver.rs',
    'link_trial_compiler.py','recover_compilers.py','recover_workers.py','recover_holdout_workers.py',
    'qualify_selected_holdout.py','time_recovered_matrix.py','time_recovered_holdout.py',
    'report_matched_iteration.py','check_sparse_placement.py','verify_float_range_fold.py',
    'verify_fold_coverage.py','verify_ordered_square_fold.py','verify_range_replay.py',
    'verify_backprop_square_recovery.py','profile_backprop_regression.py','profile_radix_hot_paths.py',
    'profile_ordered_folds.py','profile_sparse_rows.py','profile_md_grid.py',
    'counter-fold-compiler/provenance.json','counter-fold-qualified/qualification.json',
    'counter-fold-holdout-qualified/qualification.json','float-empty-backprop-attribution.json',
    'fold-coverage.patch','fold-coverage-work.json','fold-coverage-selection.json',
    'fold-coverage-summary.json','fold-coverage-compiler/commit','fold-coverage-compiler/provenance.json',
    'fold-coverage-compiler/driver-link.json','fold-coverage-qualified/qualification.json',
    'fold-coverage-holdout-qualified/qualification.json','fold-coverage-mixed/results.json',
    'fold-coverage-direct/results.json','fold-coverage-replay/results.json',
):
    files.add(Path(name))
for ext in ('log','jsonl'):
    files.update(Path('.').glob('fold-coverage-*.'+ext))
for name in ('matched','holdout-matched'):
    directory=Path(stem+'-'+name)
    for f in ('observations.jsonl','results.json','plan.json'):
        files.add(directory/f)
    for path in (directory/'placements').rglob('*'):
        if path.name in ('entry.o','link.json'):
            files.add(path)
for name in ('mixed','direct','replay','inspection','profile','sparse-profile'):
    for path in Path(stem+'-'+name).rglob('*'):
        if path.is_file() and 'compact_runtime' not in path.parts and (
            path.name in ['entry.o','main.mec','inputs.json','entry.metadata.json','outcomes.json',
                          'results.json','probe.rs','probe.stdout','run.stdout','sampler.c','entry.rs',
                          'source-cfg.json','machine-source-ranges.json'] or
            path.suffix in ('.clif','.asm','.samples') or path.match('samples-*.txt')
        ):
            files.add(path)
for path in Path('cases/backprop').glob('*/*'):
    if path.is_file() and path.suffix in ('.mec','.c','.h','.json','.data'):
        files.add(path)
for label in ('counter-fold','fold-coverage'):
    files.update(Path(label+'-qualified/backprop').glob('*/*/entry.metadata.json'))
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
