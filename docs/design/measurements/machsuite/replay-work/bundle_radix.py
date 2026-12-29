"""Bundle one completed Radix comparison and verify its archived receipts."""
from hashlib import sha256
from pathlib import Path
import json
import sys
import tarfile

baseline, stem = sys.argv[1:]
root = Path.cwd()
report = root.parent / (stem + '-timings.md')
archive = root.parent / (stem + '-evidence.tar.gz')
paths = set()


def include(*files):
    for name in files:
        path = Path(name)
        assert path.is_file(), path
        assert not path.is_absolute() and '..' not in path.parts, path
        paths.add(path)


include(
    'bundle_radix.py', 'RESUME.md', 'fixtures.json', 'typed-driver.rs', 'link_trial_compiler.py',
    'recover_compilers.py', 'recover_workers.py', 'recover_holdout_workers.py',
    'qualify_selected_holdout.py', 'time_recovered_matrix.py', 'time_recovered_holdout.py',
    'report_matched_iteration.py', 'check_sparse_placement.py', 'verify_range_replay.py',
    'verify_grouped_add_runs.py', 'verify_stable_scatter_runs.py',
    'profile_radix_hot_paths.py', 'attribute_score_row.py', 'attribute_segmented_prefix.py',
    baseline+'-compiler/provenance.json', baseline+'-qualified/qualification.json',
    baseline+'-holdout-qualified/qualification.json', stem+'.patch',
    'verify_'+stem.replace('-','_')+'.py', 'attribute_'+stem.replace('-','_')+'.py',
)
direct = 'probes' if stem == 'segmented-prefix' else 'direct'
for part, names in (
    ('compiler', ('commit', 'provenance.json', 'driver-link.json')),
    ('qualified', ('qualification.json',)),
    ('holdout-qualified', ('qualification.json',)),
    (direct, ('results.json',)),
    ('replay', ('results.json',)),
    ('matched', ('plan.json', 'observations.jsonl', 'results.json')),
    ('holdout-matched', ('plan.json', 'observations.jsonl', 'results.json')),
):
    folder = Path(stem + '-' + part)
    include(*(folder / name for name in names))
    include(*(path for path in (folder / 'placements').rglob('*') if path.name in ('entry.o', 'link.json')))
include(*(stem + '-' + suffix for suffix in (
    'build.jsonl', 'build.log', 'qualification.log', direct+'.log', 'replay.log',
    'tests-build.jsonl', 'tests-build.log', 'tests.log', 'timing.log', 'holdout-qualification.log',
    'holdout-timing.log', 'selection.json', 'summary.json', 'work.json', 'radix-profile.log',
)))
include(*(p for p in Path(stem+'-inspection').iterdir() if p.is_file()))
for version in ('scatter-run' if baseline=='float-empty' else baseline, stem):
    for path in Path(version+'-radix-profile').rglob('*'):
        if path.is_file() and 'compact_runtime' not in path.parts and (
            path.name in ('results.json','entry.o','entry.rs','order.txt') or
            path.suffix in ('.asm','.c','.samples')
        ):
            include(path)
for source in Path('cases/radix').glob('*/*'):
    if source.is_file() and source.suffix in ('.mec','.c','.h','.data','.json'):
        include(source)
for variant in Path(stem+'-'+direct).glob('*/*/*/*'):
    if variant.name in ('outcomes.json', 'main.mec', 'inputs.json', 'probe.rs', 'entry.metadata.json'):
        include(variant)
for path in Path(stem+'-replay').rglob('run.stdout'):
    include(path)
for path in Path(stem+'-qualified/radix').glob('*/*/entry.metadata.json'):
    include(path)
records = {path.as_posix(): path for path in sorted(paths)}
records[report.name] = report
with tarfile.open(archive, 'w:gz', compresslevel=5) as output:
    for name, path in records.items():
        output.add(path, arcname=name, recursive=False)
with tarfile.open(archive) as saved:
    assert len(saved.getmembers()) == len(records)
    for item in saved.getmembers():
        assert item.isfile() and saved.extractfile(item).read()==records[item.name].read_bytes(), item.name
    summary = json.load(saved.extractfile(stem+'-summary.json'))
    assert sorted(value['cases'] for value in summary.values()) == [9,9,30,30]
    choice = json.load(saved.extractfile(stem+'-selection.json'))
    assert choice['candidate'] == saved.extractfile(stem+'-compiler/commit').read().decode().strip()
    for kind, rows in (('matched',2880),('holdout-matched',864)):
        directory = stem+'-'+kind+'/'
        result = json.load(saved.extractfile(directory+'results.json'))
        assert result['candidate']==choice['candidate'] and result['baseline']==choice['baseline']
        data = saved.extractfile(directory+'observations.jsonl').read()
        assert len(data.splitlines())==rows and sha256(data).hexdigest()==result['observation_sha256']
        assert sha256(saved.extractfile(directory+'plan.json').read()).hexdigest()==result['plan_sha256']
parts = report.read_text().split('## Optimization cases\n')[1].split('## Frozen holdout cases\n')
assert [sum(line.startswith('| ') for line in segment.splitlines())-2 for segment in
        (parts[0],parts[1].split('## Compiler evidence')[0])] == [30,9]
print(stem,len(records),'verified files',archive.stat().st_size,'bytes',sha256(archive.read_bytes()).hexdigest())
