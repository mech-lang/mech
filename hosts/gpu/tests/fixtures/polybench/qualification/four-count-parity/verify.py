"""Recompute the locked PolyBench parity estimates from every matched sweep."""
import argparse
from collections import defaultdict
from decimal import Decimal
import gzip
from hashlib import sha256
import json
from pathlib import Path
from statistics import geometric_mean, median

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--write', action='store_true', help='Save the verified pooled estimates')
args = parser.parse_args()
root = Path(__file__).resolve().parent
old = root.parent / 'restored-parity'
read = lambda path: json.loads(path.read_bytes())
fingerprint = lambda data: sha256(data).hexdigest()
freeze = read(root / 'freeze.json')
split_path = root.parent.parent / 'optimization-protocol.json'
assert freeze['split_sha256'] == fingerprint(split_path.read_bytes())
assert freeze['source_commit'] == (old / 'source-commit').read_text().strip()
assert freeze['recorded_extension_observations_before_freeze'] == 0
assert freeze['partitions'].keys() == {'optimization', 'holdout'}
assert freeze['boundaries'] == ['whole', 'entry']
split = read(split_path)
results = {}
fields = ('previous_ratio', 'new_ratio')

for group, extension in freeze['partitions'].items():
    names = split[group]
    assert len(names) == len(set(names)) == 15
    previous = old / group
    manifest = previous / ('plan.json' if group == 'optimization' else 'freeze.json')
    assert extension['prior_plan_sha256'] == fingerprint(manifest.read_bytes())
    original = read(manifest)
    original_refs = original.get('plans', original.get('sweeps'))
    assert len(original_refs) == extension['prior_sweeps'] == (9 if group == 'optimization' else 3)
    paths = [(previous / Path(ref['path']).parent.name, ref['sha256']) for ref in original_refs]
    extras = extension['additional_sweeps']
    assert [ref['sweep'] for ref in extras] == [
        f'sweep-{index:02d}' for index in range(len(original_refs)+1, len(original_refs)+7)]
    paths.extend((root / group / ref['sweep'], ref['sha256']) for ref in extras)
    plans = []
    for folder, checksum in paths:
        path = folder / 'plan.json'
        assert fingerprint(path.read_bytes()) == checksum
        plans.append((folder, checksum, read(path)))

    selected = plans[0][2]
    for folder, _, plan in plans:
        for key in ('compilers', 'arms', 'c_index', 'sources', 'boundaries', 'actors'):
            assert plan[key] == selected[key], (group, folder.name, key)
        if folder.parent == root / group:
            assert plan['compiler_source_commit'] == freeze['source_commit']

    for lane in freeze['boundaries']:
        step = group + '-' + lane
        history = {name: [] for name in names}
        seeds = set()
        for folder, checksum, plan in plans:
            stage = plan['stages'][step]
            assert stage['scope'] == stage['population'] == names
            assert stage['seed'] not in seeds
            seeds.add(stage['seed'])
            actors = plan['actors'][stage['lane']]
            data = gzip.decompress((folder / step / 'observations.jsonl.gz').read_bytes())
            receipt = read(folder / step / 'result.json')
            assert receipt['plan_sha256'] == checksum
            assert receipt['coverage'] == receipt['population'] == len(names)
            assert receipt['observations_sha256'] == fingerprint(data)
            expected = ((block['block'], name, role)
                        for block in stage['schedule']
                        for name in block['cases']
                        for role in block['order'])
            samples = defaultdict(lambda: defaultdict(list))
            for raw, scheduled in zip(data.splitlines(), expected, strict=True):
                row = json.loads(raw, parse_float=Decimal)
                block, name, role = scheduled
                assert (row['block'], row['case'], row['actor']) == scheduled
                assert row['binary_sha256'] == actors[name][role]['sha256']
                seconds = row['seconds']
                assert seconds.is_finite() and seconds > 0
                nanoseconds = seconds * 10**9
                samples[name][role].append(round(nanoseconds) if lane == 'whole' else nanoseconds)
            for name in names:
                values = samples[name]
                assert set(values) == set('ABC') and all(
                    len(v) == freeze['replicates_per_sweep_per_program_and_boundary'] for v in values.values()
                )
                baseline, candidate, c = (median(values[role]) for role in 'ABC')
                pair = float(baseline/c), float(candidate/c)
                history[name].append(pair)
                if 'programs' in receipt:
                    for field, ratio in zip(fields, pair):
                        assert abs(receipt['programs'][name][field] - ratio) < 1e-12
            for index, field in enumerate(fields):
                sweep_mean = geometric_mean(history[name][-1][index] for name in names)
                assert abs(sweep_mean - receipt['aggregate'][field]) < 1e-12

        programs = {name: dict(zip(fields, map(geometric_mean, zip(*series))))
                    for name, series in history.items()}
        aggregate = {field: geometric_mean(p[field] for p in programs.values()) for field in fields}
        wins = [name for name in names if programs[name]['new_ratio'] < 1.0]
        previous_wins = [name for name in names if programs[name]['previous_ratio'] < 1.0]
        results[step] = {'sweeps': len(plans), 'programs': programs, 'aggregate': aggregate,
                         'wins': wins, 'previous_wins': previous_wins}
        print(step, f'{len(wins)}/15', f'{aggregate["previous_ratio"]:.4f}× → {aggregate["new_ratio"]:.4f}×')
        print('  Closest margins', ', '.join(
            f'{name} {row["new_ratio"]:.5f}×'
            for name, row in sorted(programs.items(), key=lambda item: -item[1]['new_ratio'])[:3]))
        for name in names:
            if name not in wins:
                print('  Above or at C', name, programs[name])

result_file = root / 'pooled.json'
if args.write:
    result_file.write_text(json.dumps(results, indent=2) + '\n')
else:
    assert read(result_file) == results
