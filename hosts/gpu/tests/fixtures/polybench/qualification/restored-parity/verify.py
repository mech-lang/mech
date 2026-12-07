"""Check saved plan and actor hashes and recompute both parity counts."""
from collections import defaultdict
from decimal import Decimal
import gzip
from hashlib import sha256
import json
from pathlib import Path
from statistics import geometric_mean, median
import sys

root = Path(__file__).resolve().parent
groups = sys.argv[1:] or ['optimization', 'holdout']
split = json.loads((root.parent.parent / 'optimization-protocol.json').read_text())
sha = lambda data: sha256(data).hexdigest()

for group in groups:
    folder = root / group
    planning = 'plan.json' if group == 'optimization' else 'freeze.json'
    manifest = json.loads((folder / planning).read_text())
    names = split[group]
    plans = manifest.get('plans', manifest.get('sweeps'))
    assert manifest['split']['sha256'] == sha((root.parent.parent / 'optimization-protocol.json').read_bytes())
    ratios = json.loads((folder / 'pooled.json').read_text())
    for lane in ('whole', 'entry'):
        stage = f'{group}-{lane}'
        observed = defaultdict(list)
        for ref in plans:
            sub = folder / Path(ref['path']).parent.name
            plan_bytes = (sub / 'plan.json').read_bytes()
            assert sha(plan_bytes) == ref['sha256']
            plan = json.loads(plan_bytes)
            assert plan['stages'][stage]['scope'] == plan['stages'][stage]['population'] == names
            actors = plan['actors'][lane]
            data = gzip.decompress((sub / stage / 'observations.jsonl.gz').read_bytes())
            result = json.loads((sub / stage / 'result.json').read_text())
            assert result['plan_sha256'] == ref['sha256']
            assert result['observations_sha256'] == sha(data)
            assert result['coverage'] == result['population'] == 15
            times = defaultdict(lambda: defaultdict(list))
            for line in data.splitlines():
                row = json.loads(line, parse_float=Decimal)
                case, actor, seconds = row['case'], row['actor'], row['seconds']
                assert row['binary_sha256'] == actors[case][actor]['sha256']
                nanoseconds = seconds * 10**9
                times[case][actor].append(round(nanoseconds) if lane == 'whole' else nanoseconds)
            assert set(times) == set(names)
            for name in names:
                values = times[name]
                assert set(values) == set('ABC') and all(len(v) == 24 for v in values.values())
                a, b, reference = (median(values[actor]) for actor in 'ABC')
                observed[name].append((float(a / reference), float(b / reference)))
                if 'programs' in result:
                    for field, ratio in zip(('previous_ratio', 'new_ratio'), observed[name][-1]):
                        assert abs(ratio - result['programs'][name][field]) < 1e-12
            for index, field in enumerate(('previous_ratio', 'new_ratio')):
                sweep_mean = geometric_mean(observed[name][-1][index] for name in names)
                assert abs(sweep_mean - result['aggregate'][field]) < 1e-12
        fields = ('previous_ratio', 'new_ratio')
        rows = {name: dict(zip(fields, map(geometric_mean, zip(*values)))) for name, values in observed.items()}
        aggregate = {field: geometric_mean(rows[name][field] for name in names) for field in fields}
        wins = [name for name in names if rows[name]['new_ratio'] < 1]
        expected = ratios[stage]
        assert set(rows) == set(expected['programs'])
        for name in names:
            for field in fields:
                assert abs(rows[name][field] - expected['programs'][name][field]) < 1e-12
        for field in fields:
            assert abs(aggregate[field] - expected['aggregate'][field]) < 1e-12
        assert wins == ratios[stage]['wins']
        print(stage, f'{len(wins)}/15', f'{aggregate["previous_ratio"]:.4f}× → {aggregate["new_ratio"]:.4f}×')
