"""Archive the paired observations, correspondence checks, emitted code and selection."""
import tarfile
from argparse import ArgumentParser
from pathlib import Path
from recover_workers import digest, read
from report_matched_iteration import make_table, speedup, verified, LANES, geomean

parser = ArgumentParser(description=__doc__)
parser.add_argument('--reason', required=True)
parser.add_argument('--stem',default='checked-gather-pairs')
parser.add_argument('--baseline',default='packed-squares')
args = parser.parse_args()
stem = args.stem
parent = args.baseline
matched = Path(stem + '-matched')
selection = Path(stem + '-selection.json')
promotion = selection.is_file()
assert promotion == Path(stem + '-holdout-matched/results.json').is_file()
data = verified(matched, selection) if promotion else read(matched / 'results.json')
assert data['plan_sha256'] == digest(matched / 'plan.json')
assert data['observation_sha256'] == digest(matched / 'observations.jsonl')

audit = Path(stem + '-verify.py')
body = audit.read_text()
if not promotion:
    body = body.replace("[('matched',30),('holdout-matched',9)]","[('matched',30)]")
    body = body.replace("result=verified(folder,Path(stem+'-selection.json'),not opt)","result=read(folder/'results.json')")
exec(compile(body, str(audit), 'exec'), {})

tests = Path(stem + '-tests.log').read_text()
assert '628 passed; 0 failed;' in tests
counts = read(Path(stem + '-proof/results.json'))
assert len(counts) == 3
assert all(row['before']['addresses'] == row['after']['addresses'] for row in counts.values())
diags = read(Path(stem + '-diagnostic-audit.json'))
assert len(diags) == 6
report = Path.cwd().parent / (stem + ('-timings.md' if promotion else '-trial.md'))

if not promotion:
    lines = [
        '# MachSuite fixed sparse row experiment', '',
        f"Previous compiler `{data['baseline'][:10]}` and trial `{data['candidate'][:10]}` against strict Clang 23.1.4 C on Apple M3.", '',
        args.reason, '',
        'All 30 optimization cases used the established 48 matched blocks at both timing boundaries. '
        'The three ELLPACK cases were the only changed binaries. All 628 focused tests, 38,976 direct fixture checks, '
        'and 654 linked checks passed, including exceptional floating values, invalid indices, allocation denial and recovery. '
        'The holdout stayed frozen.', '',
        '| Optimization set | Previous Mech/C | Trial Mech/C | Speedup | Strict parity count |',
        '| --- | ---: | ---: | ---: | ---: |',
    ]
    for lane, title in [('whole', 'Complete call'), ('entry','Compiled entry')]:
        rows = data[lane]['cases'].values()
        a,c,s = [geomean(row[side]['ratio'] for row in rows) for side in ('baseline','candidate','speedup')]
        n = sum(row['candidate']['ci95'][1]<1 for row in rows)
        lines.append(f'| {title} | {a:.3f}× | {c:.3f}× | {speedup(s)} | {n}/30 |')
    lines.extend(['','## All optimization cases','',*make_table(data),''])
    report.write_text('\n'.join(lines))

if stem.startswith('hot-gather-prefix'):
    change = (
        'The fixed loop checks the first two indices before gathering the first pair. '
        'A single check covers each later group of four. The prefetch cutoff and final output address '
        'are computed once before the row loop. Each checked row uses the same floating-point order '
        'and the same validated private buffers.'
    )
else:
    change = (
        'The fixed loop loads two weights packs together and checks each pair of indices immediately before gathering its values. '
        'One register holds the bound across all rows. The first pair can issue its value loads before the second pair finishes its bounds check. '
        'The order of the floating-point additions, the zero-padding check, and the private failure recovery follow the prior compiler.'
    )
notes = [
    '## Sparse row instructions and placement diagnostics', '',
    change, '',
    '| Size | Reached row instructions | Branches | Indirect reads |',
    '| --- | ---: | ---: | ---: |',
]
for key in ('small','stock','large'):
    result = counts['ellpack/'+key]
    a,b = [result[t]['rows'] for t in ('before', 'after')]
    notes.append(f"| {key.title()} | {a['instructions']:,} → {b['instructions']:,} | {a['branches']:,} → {b['branches']:,} | {b['gathers']:,} |")
notes.extend(['',
    'The counts use the actual emitted row branches and fixture values. Root and numerical function addresses match inside each pair. '
    'The two additional fixed offsets provide separate placement diagnostics. Each uses all 48 preselected blocks, '
    'with every output verified and all six execution orders equally represented.', '',
    '| Size | Boundary | Primary speedup and 95% interval | Offset 0x2e00 | Offset 0x2e80 |',
    '| --- | --- | ---: | ---: | ---: | ---: |',
])
for key in ('small','stock','large'):
    for lane,title in [('whole','Complete call'),('entry','Compiled entry')]:
        cells = [f'{point:+.1f}% ({lo:+.1f}% to {hi:+.1f}%)' for point,lo,hi in diags[key+'/'+lane]]
        notes.append('| '+' | '.join([key.title(),title,*cells])+' |')
text = report.read_text()
if notes[0] not in text:
    report.write_text(text.rstrip()+'\n\n'+'\n'.join(notes)+'\n')

files = {report.name: report}
scripts = [
    'bundle_checked_gather_pairs.py','attribute_checked_gather_pairs.py','verify_checked_gather_pairs.py',
    stem+'-verify.py',stem+'-focused-tests.py','verify_gather_recovery.py',
    'verify_range_replay.py','check_sparse_placement.py','inspect_gather_placement.py','audit_fixed_placements.py',
    'recover_workers.py','recover_compilers.py','link_trial_compiler.py','time_recovered_matrix.py',
    'time_recovered_holdout.py','qualify_selected_holdout.py','report_matched_iteration.py','report_intervals.py',
    'profile_current_ellpack.py','profile_sparse_guard_pairs.py','profile_sparse_rows.py','profile_radix_hot_paths.py','profile_backprop_regression.py',
    'attribute_window.py','typed-driver.rs','fixtures.json','RESUME.md',
]
for name in scripts:
    files[name] = Path(name)
for item in Path.cwd().glob(stem+'-*'):
    if item.is_file() and item.suffix in ('.log','.json','.jsonl','.py','.patch') and not item.name.endswith('-archive.log'):
        files[item.name] = item
files[stem+'.patch'] = Path(stem+'.patch')
for sub in ('matched','proof','probe-objects','qualified','direct','replay','placement-small','placement-stock',
            'placement-large','ellpack-hot-profile','stock-entry-profile','compiler','holdout-matched','holdout-qualified'):
    folder = Path(stem+'-'+sub)
    for item in folder.rglob('*'):
        if not item.is_file() or 'compact_runtime' in item.parts:
            continue
        if sub in ('qualified','probe-objects','holdout-qualified') and 'ellpack' not in item.parts and item.name not in ('qualification.json','results.json'):
            continue
        if item.name=='commit' or item.suffix in ('.json','.jsonl','.o','.asm','.mec','.rs','.c','.stdout','.samples') or item.match('samples-*.txt'):
            files[str(item)] = item
for name in ('commit','driver-link.json','provenance.json'):
    item = Path(parent+'-compiler',name)
    files[str(item)] = item
for size in ('small','stock','large'):
    for item in Path('cases','ellpack',size).iterdir():
        if item.suffix in ('.mec','.data','.c','.h','.json'):
            files[str(item)] = item
if promotion:
    bounds = report.with_name(stem+'-intervals.md')
    files[bounds.name] = bounds
out = report.with_name(stem+('-evidence.tar.gz' if promotion else '-diagnostic.tar.gz'))
with tarfile.open(out,'w:gz',compresslevel=4) as archive:
    for name, item in sorted(files.items()):
        assert item.is_file()
        archive.add(item, arcname=name, recursive=False)
with tarfile.open(out) as archive:
    assert len(archive.getmembers()) == len(files)
    for item in archive.getmembers():
        assert item.isfile() and archive.extractfile(item).read() == files[item.name].read_bytes()
print(out.name, len(files), 'verified members', digest(out))
