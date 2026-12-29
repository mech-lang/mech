"""Archive the ELLPACK shared-prefix experiment, with neither vendor C sources nor binaries."""
from argparse import ArgumentParser
from pathlib import Path
from collections import Counter
import json
import tarfile

from recover_workers import digest, read
from report_matched_iteration import LANES, geomean, make_table, speedup, verified


parser = ArgumentParser(description=__doc__)
parser.add_argument('--reason', required=True)
args = parser.parse_args()
stem = 'shared-gather-prefix'
parent = 'packed-exponent-maxima'
sizes = ('small', 'stock')
lanes = (('whole', 'Complete call'), ('entry', 'Compiled entry'))
matched = Path(stem + '-matched')
selection = Path(stem + '-selection.json')
promoted = selection.is_file()
assert promoted == Path(stem + '-holdout-matched/results.json').is_file()
data = verified(matched, selection) if promoted else read(matched / 'results.json')
assert data['plan_sha256'] == digest(matched / 'plan.json')
assert data['observation_sha256'] == digest(matched / 'observations.jsonl')

audit = Path(stem + '-verify.py')
audit_program = audit.read_text()
if not promoted:
    audit_program = audit_program.replace("[('matched',30),('holdout-matched',9)]", "[('matched',30)]")
    audit_program = audit_program.replace("result=verified(folder,Path(stem+'-selection.json'),not opt)",
                                          "result=read(folder/'results.json')")
exec(compile(audit_program, str(audit), 'exec'), {})

assert '628 passed; 0 failed;' in Path(stem + '-tests.log').read_text()
direct = read(Path(stem + '-direct/results.json'))
assert len(direct) == 70 and sum(row['cases'] for row in direct.values()) == 152712
linked = [read(Path(stem + '-' + variant, 'results.json')) for variant in ('replay', 'prefix-replay')]
assert [sum(row['cases'] for row in group.values()) for group in linked] == [654, 1356]
proof = read(Path(stem + '-proof/results.json'))
assert {name for name in proof} == {'ellpack/' + size for size in sizes}
assert all(item['before']['timed_addresses'] == item['after']['timed_addresses'] for item in proof.values())
diags = read(Path(stem + '-diagnostic-audit.json'))
assert len(diags) == 4
for kind, orders in [('loop-placement', {'ABC','ACB','BAC','BCA','CAB','CBA'}),
                     ('complete-stages', {'AB','BA'})]:
    receipt = Path(stem + '-' + kind)
    results = read(receipt / 'results.json')
    plan = read(receipt / 'plan.json')
    assert results['plan_sha256'] == digest(receipt / 'plan.json')
    assert results['observations_sha256' if kind=='loop-placement' else 'observation_sha256'] == digest(receipt / 'observations.jsonl')
    expected_schedule = [(i, name, order) for i, slots in enumerate(plan['schedule']) for name, order in slots]
    observations = [json.loads(line) for line in (receipt / 'observations.jsonl').read_text().splitlines()]
    schedule = [(row['block'], row.get('boundary',row.get('mode')),row['order']) for row in observations]
    assert schedule == expected_schedule and len(schedule) == 96
    names = {name for _,name,_ in schedule}
    for name in names:
        counts = Counter(order for _,label,order in schedule if name==label)
        assert set(counts)==orders and set(counts.values())=={48//len(orders)}
    for group in plan['actors'].values():
        for actor in group.values():
            assert digest(Path(actor['path'], actor['binary'])) == actor['binary_sha256']
report = Path.cwd().parent / (stem + ('-timings.md' if promoted else '-trial.md'))

if not promoted:
    lines = [
        '# MachSuite shared ELLPACK gather prefixes', '',
        f"Previous compiler {data['baseline'][:10]} and trial {data['candidate'][:10]} against strict Clang 23.1.4 C on Apple M3.", '',
        args.reason, '',
        'All 30 optimization cases ran 48 matched blocks at both boundaries. Two ELLPACK cases changed objects. '
        'All 628 focused tests, 152,712 direct input comparisons in 70 forms, and 1,356 linked recovery checks passed. '
        'The holdout stayed frozen.', '',
        '| Optimization set | Previous Mech/C | Trial Mech/C | Speedup | Strict parity count |',
        '| --- | ---: | ---: | ---: | ---: |',
    ]
    for lane, title in lanes:
        rows = data[lane]['cases'].values()
        a,b,s = [geomean(row[side]['ratio'] for row in rows) for side in ('baseline','candidate','speedup')]
        n = sum(row['candidate']['ci95'][1] < 1 for row in rows)
        lines.append(f'| {title} | {a:.3f}× | {b:.3f}× | {speedup(s)} | {n}/30 |')
    lines.extend(['','## All optimization cases','',*make_table(data),''])
    report.write_text('\n'.join(lines))

notes = [
    '## Reached ELLPACK instructions and placement', '',
    'The checked pair prefix runs before the padding gate. Both routes consume those two rounded prefix sums. '
    'An ordered padded pair uses one raw reduction and one SIMD-to-integer transfer. '
    'An ordinary pair checks each remaining suffix and publishes the completed results with one 16-byte store. '
    'Unordered prefixes and a final odd row use the original accumulator path. The exact reached traces preserve '
    'the indirect reads, ordered multiplies and additions, and destination cells.',
    '',
    '| ELLPACK size | Padded pairs | Reached loop instructions | First gather index | Output stores | Indirect loads |',
    '| --- | ---: | ---: | ---: | ---: | ---: |',
]
for size in sizes:
    item = proof['ellpack/' + size]
    a,b = [item[r]['full'] for r in ('before', 'after')]
    notes.append(f"| {size.title()} | {item['after']['padded_pairs']:,} | "
                 f"{a['instructions']:,} → {b['instructions']:,} | "
                 f"{item['before']['first_gather_index']} → {item['after']['first_gather_index']} | "
                 f"{a['writes']:,} → {b['writes']:,} | {b['value_loads']:,} |")
notes += ['', 'Matched root and helper addresses and helper instruction words were verified. '
             'Each alternate placement has its own preselected 48 blocks and exact results.',
          '', '| Size | Boundary | Primary speedup and 95% interval | Offset 0x2e00 | Offset 0x2e80 |',
          '| --- | --- | ---: | ---: | ---: |']
for size in sizes:
    for lane,title in lanes:
        cells = [f'{point:+.1f}% ({lo:+.1f}% to {hi:+.1f}%)' for point,lo,hi in diags[size+'/'+lane]]
        notes.append('| '+' | '.join([size.title(),title,*cells])+' |')
prior = report.read_text()
if notes[0] not in prior:
    report.write_text(prior.rstrip() + '\n\n' + '\n'.join(notes) + '\n')

files = {report.name: report}
scripts = [
    'bundle_shared_gather_prefix.py', 'attribute_shared_gather_prefix.py', 'prepare_shared_gather_prefix.py',
    'verify_gather_prefix.py', 'verify_gather_recovery.py', 'verify_range_replay.py',
    'check_sparse_placement.py', 'inspect_gather_placement.py', 'audit_fixed_placements.py',
    'align_macho_text.py', 'recover_workers.py', 'link_trial_compiler.py', 'time_recovered_matrix.py', 'time_recovered_holdout.py',
    'qualify_selected_holdout.py', 'report_matched_iteration.py', 'report_intervals.py',
    'profile_radix_hot_paths.py', 'attribute_window.py', 'typed-driver.rs', 'fixtures.json', 'RESUME.md',
]
files.update((name, Path(name)) for name in scripts)
for item in Path.cwd().glob(stem + '*'):
    if item.is_file() and item.suffix in ('.log','.json','.jsonl','.py','.patch','.rs') and 'initial' not in item.name and not item.name.endswith('-archive.log'):
        files[item.name] = item
for folder in ('matched', 'proof', 'probe-objects', 'qualified', 'direct', 'replay', 'prefix-replay',
               'placement-small', 'placement-stock', 'loop-placement', 'complete-stages', 'compiler', 'holdout-matched', 'holdout-qualified'):
    for item in Path(stem + '-' + folder).rglob('*'):
        if not item.is_file() or 'compact_runtime' in item.parts:
            continue
        if folder in ('qualified', 'probe-objects', 'holdout-qualified') and 'ellpack' not in item.parts and item.name not in ('qualification.json', 'results.json'):
            continue
        if item.name == 'commit' or item.suffix in ('.json', '.jsonl', '.asm', '.mec', '.rs', '.stdout'):
            files[str(item)] = item
for compiler in (parent, stem):
    for name in ('commit', 'driver-link.json', 'provenance.json'):
        item = Path(compiler + '-compiler', name)
        files[str(item)] = item
for size in sizes + ('large',):
    for item in Path('cases', 'ellpack', size).iterdir():
        if item.suffix in ('.mec', '.json'):
            files[str(item)] = item
if promoted:
    bounds = report.with_name(stem + '-intervals.md')
    files[bounds.name] = bounds

out = report.with_name(stem + ('-evidence.tar.gz' if promoted else '-diagnostic.tar.gz'))
with tarfile.open(out, 'w:gz', compresslevel=4) as archive:
    for name, item in sorted(files.items()):
        assert item.is_file()
        archive.add(item, arcname=name, recursive=False)
with tarfile.open(out) as archive:
    assert len(archive.getmembers()) == len(files)
    for item in archive.getmembers():
        assert item.isfile() and archive.extractfile(item).read() == files[item.name].read_bytes()
print(out.name, len(files), 'verified members', digest(out))
