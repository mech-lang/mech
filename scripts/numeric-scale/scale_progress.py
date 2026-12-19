"""Verify matched samples, carry forward only identical builds and render the scale matrix."""
import argparse
import gzip
import hashlib
import json
import math
from functools import cache
from pathlib import Path
from statistics import geometric_mean, median
import subprocess

from check_liveouts import verify as verify_liveouts
from patch_identity import BASE, capture, verify
from patch_report import analyze
from scale_match import CACHE, CONTROLS, LANES, check, read, sha
from scale_report import replay, summary
from scale_sizes import historical
from scale_run import SEED, schedule

SIZES = ('mini', 'small', 'medium', 'large', 'extralarge')
TITLES = ('Compiled entry', 'Complete call')
SCRIPTS = ('scale_run.py', 'scale_build.py', 'scale_match.py', 'row_compare.py', 'check_stream.rs', 'check_liveouts.py')


@cache
def original_runner():
    # The first runner canonicalized one particular direct-output ABI.
    # Its SHA is recorded in the first archives but not in each plan.
    version = 'f132b0d7f67b46ee620e3cd735ea61f92e72039e'
    content = subprocess.check_output(
        ['git', 'show', version + ':scripts/numeric-scale/scale_match.py'], cwd=BASE)
    return hashlib.sha256(content).hexdigest()


def verify_recipe(scripts, stages):
    current = sha(Path(__file__).with_name('scale_match.py'))
    for name, digest in scripts.items():
        if sha(Path(__file__).with_name(name)) != digest:
            check(name == 'scale_match.py' and digest == original_runner(), 'recipe')
    for stage in stages:
        runner = stage['plan'].get('runner')
        if runner is None:
            runner = original_runner()
        check(runner == current or runner == original_runner(), 'unknown measurement runner')


def unpack(path):
    return json.loads(gzip.decompress(path.read_bytes()))


def applications(build):
    rows = {(r['size'], r['name']): (r['object'], r['app']) for r in build['cases']}
    check(len(rows) == len(build['cases']), 'duplicate build')
    return rows


def baseline():
    folder = BASE/'literal-runs-scale'
    original = unpack(folder/'identities.json.gz')
    verify(original)
    patches = analyze(unpack(folder/'observations.json.gz'))
    survey = summary(unpack(BASE/'full-scale/observations.json.gz'))
    data = {s: historical(s) if s in SIZES[:2] else survey[s]['cases'] for s in SIZES}
    for size in SIZES:
        data[size]['adi'] = {k: dict(ratio=patches[size][k]['patches']) for k in LANES}
    return applications(original), {(s, name): {k: r[k]['ratio'] for k in LANES if 'ratio' in r.get(k, {})}
                                    for s, cases in data.items() for name, r in cases.items()}


@cache
def surveyed_outputs():
    # A new schedule can reproduce the exact input and both complete output
    # streams of the frozen survey. Reuse only its correctness evidence. The
    # current run still validates every output cell after every measurement.
    survey = unpack(BASE/'full-scale/observations.json.gz')
    _, _, verified = replay(survey)
    return {(r['size'], r['name']): (r, verified[r['size'], r['name']])
            for r in survey['plan']['build']['cases'] if (r['size'], r['name']) in verified}


def prior_validation(new, event):
    identity = (new['size'], new['name'])
    record, (source, outputs, validation) = surveyed_outputs()[identity]
    check(all(record[k] == new[k] for k in CONTROLS), ('changed survey control', identity))
    check(source == event['input'] and outputs == dict(C=event['outputs']['C'],
          Mech=event['outputs']['after']), ('changed survey streams', identity))
    check(validation['cells'] == new['cells'] == sum(math.prod(s) for s in new['shapes']),
          ('survey length', identity))
    return validation


def measure(group, liveouts=None):
    p = group['plan']
    it = iter(group['events'])
    name = p['name']
    check(p['lanes'] == list(LANES) and p['cache'] == CACHE and p['repeats'] > 0, 'plan')
    check(len(set(p['sizes'])) == len(p['sizes']) and all(s in SIZES for s in p['sizes']), 'sizes')
    check(all(len(v) == 40 for v in p['revisions'].values()), 'source revisions')
    for size in p['sizes']:
        builds = p['builds']
        def row(actor):
            item, = [r for r in builds[actor]['cases'] if (r['name'], r['size']) == (name, size)]
            return item
        old, new = row('before'), row('after')
        check(all(old[k] == new[k] for k in CONTROLS), ('control', size, name))
        check({'-O3', '-fno-fast-math', '-ffp-contract=off'} <= set(new['flags']), 'strict C')
        results = {k: [] for k in LANES}
        identity = None
        for i in range(p['repeats']):
            for lane in LANES if i % 2 == 0 else reversed(LANES):
                key = f'{size}/{i}/{lane}'
                order = ['before', 'C', 'after']
                if (i + LANES.index(lane)) % 2:
                    order.reverse()
                check(next(it) == dict(id=key, order=order, status='start'), ('launch', key))
                e = next(it)
                check((e['id'], e['iteration'], e['size'], e['lane'], e['order'], e['status']) ==
                      (key, i, size, lane, order, 'ok'), ('order', key))
                check(set(e['seconds']) == set(e['outputs']) == set(order) and
                      all(0 < t < math.inf for t in e['seconds'].values()), ('clocks', key))
                check(e['outputs']['before'] == e['outputs']['after'], ('changed Mech output', key))
                validation = dict(cells=new['cells'], unequal_bits=0, max_error=0)
                if e['validation'] != validation:
                    # Source evaluation order can differ between languages.
                    # Require either the full live-outs or exact reproduction
                    # of all the streams already checked in the frozen survey.
                    witness = (liveouts or {}).get(new['app'])
                    if witness is None:
                        validation = prior_validation(new, e)
                    else:
                        check(witness['input'] == e['input'], ('output evidence', key))
                        validation = verify_liveouts(witness, new['shapes'], e['outputs'])
                        check(validation['cells'] == new['cells'] and validation == witness['validation'],
                              ('output witness', key))
                check(e['validation'] == validation, ('output', key))
                current = e['input'], e['outputs']
                check(identity is None or identity == current, ('input or live-out changed', key))
                identity = current
                results[lane].append(e['seconds'])
        def ratios(samples):
            c = median(s['C'] for s in samples)
            return [median(s[a] for s in samples)/c for a in ('before', 'after')]
        yield (size, name), old, new, {k: ratios(v) for k, v in results.items()}
    check(next(it, None) is None, 'extra observations')


def matrix(values):
    out = ['# Runtime of public compact builds relative to strict Clang C', '',
           'Each cell uses the latest recorded result for the corresponding object and executable. '
           'The [component comparisons](RESULTS.md) use fresh controls. Unchanged executables retain '
           'their earlier measurements. A dash marks an unmeasured complete call. '
           'The counts use unrounded point estimates. No confidence claim is implied.']
    for lane, title in zip(LANES, TITLES):
        flat = [r[lane] for r in values.values() if lane in r]
        out += ['', '## '+title, '', f'{sum(v < 1 for v in flat)}/{len(flat)} below 1×. '
                f'Equal-weight geometric mean {geometric_mean(flat):.3f}×.', '',
                '| Benchmark | MINI | SMALL | MEDIUM | LARGE | EXTRALARGE |',
                '|---|---:|---:|---:|---:|---:|']
        cols = [[r[lane] for (s, _), r in values.items() if s == size and lane in r] for size in SIZES]
        def add(label, items):
            out.append('| '+label+' | '+' | '.join(items)+' |')
        add('Below 1×', [f'{sum(v < 1 for v in col)}/{len(col)}' for col in cols])
        add('Geometric mean', [f'{geometric_mean(col):.3f}×' for col in cols])
        def row(n):
            return [values[s, n].get(lane) for s in SIZES]
        for name in sorted({n for s, n in values}, key=lambda n: (-max(v or 0 for v in row(n)), n)):
            add(name, ['—' if v is None else f'{v:.3f}×' for v in row(name)])
    return '\n'.join(out)+'\n'


def package(args):
    stages = []
    for d in args.groups:
        stages.append(dict(plan=read(d/'plan.json'),
                           events=list(map(json.loads, (d/'events.jsonl').read_text().splitlines()))))
    apps = capture([args.build])
    apps['revision'] = args.revision
    result = dict(identity=apps, groups=stages, extras={f.name: read(f) for f in args.extra},
                  scripts={key: sha(Path(__file__).with_name(key)) for key in SCRIPTS})
    if args.coverage:
        folder = args.coverage
        result['coverage'] = dict(plan=read(folder/'plan.json'),
                                  events=list(map(json.loads, (folder/'events.jsonl').read_text().splitlines())))
    return result


def fill_missing(group, previous, values):
    """Replay the original actor order and refuse to replace an existing observation."""
    plan = group['plan']
    check(applications(plan['build']) == previous, 'changed coverage builds')
    check(plan['cache'] == CACHE and plan['seed'] == SEED and plan['timeout'] is None
          and plan['blocks'] == 0 and len(plan['revision']) == 40, 'coverage schedule')
    check(plan['runner'] == sha(Path(__file__).with_name('scale_run.py')) and
          plan['controller'] == sha(Path(__file__).with_name('scale_missing.py')), 'coverage scripts')
    missing = sorted([s, n, lane] for (s, n), lanes in values.items()
                     for lane in LANES if lane not in lanes)
    check(missing == plan['missing'] and missing, 'wrong missing boundaries')
    additions = {}
    events = iter(group['events'])
    out = ['## Previously unmeasured boundaries', '',
           f'One paired observation per missing boundary on the [published build]({link_url(plan["revision"])}). '
           'Each input and both full output streams match the prior entry validation.', '',
           '| Program | Size | Boundary | Mech/C |', '|---|---|---|---:|']
    for block, rotation, record, lane, order in schedule(plan):
        size, name = key = record['size'], record['name']
        if [size, name, lane] not in missing:
            continue
        event_id = f'{block}/{rotation}/{size}/{name}/{lane}'
        start, e = next(events, None), next(events, None)
        check(start is not None and e is not None, 'missing coverage pair')
        check(start['id'] == event_id and start['status'] == 'start' and
              e['started'] == start['started'] and e['finished'] >= e['started'], 'coverage launch')
        check((e['id'], e['status'], e['size'], e['name'], e['lane'], e['order']) ==
              (event_id, 'ok', size, name, lane, order), 'incomplete or reordered coverage')
        check(set(e['seconds']) == set(e['outputs']) == set(order) and
              all(0 < t < math.inf for t in e['seconds'].values()), 'coverage clocks')
        original, (source, outputs, validation) = surveyed_outputs()[key]
        check(all(record[k] == original[k] for k in CONTROLS), 'changed coverage control')
        check((source, outputs, validation) == (e['input'], e['outputs'], e['validation']),
              ('changed coverage validation', key))
        check(lane not in values[key] and (key, lane) not in additions, 'duplicate coverage')
        ratio = e['seconds']['Mech'] / e['seconds']['C']
        additions[key, lane] = ratio
        out.append(f'| {name} | {size.upper()} | {lane} | {ratio:.3f}× |')
    check(next(events, None) is None and len(additions) == len(missing),
          'incomplete or extra coverage')
    for (key, lane), ratio in additions.items():
        values[key][lane] = ratio
    return out + ['']


def render(data, previous, values):
    check(set(previous) == set(values) and len(values) == 150, 'baseline')
    apps = applications(data['identity'])
    check(set(apps) == set(previous), 'build coverage')
    verify_recipe(data['scripts'], data['groups'])
    observations = {}
    accepted = set()
    out = ['# Matched scale measurements', '', '[Matrix](MATRIX.md) · [Method](README.md) · '
           '[Measurements and build identities](observations.json.gz)', '',
           'Each ratio divides the median for that build by the median for its concurrent strict C '
           'control. Positive speedup means less Mech time. Each block uses fresh observations on '
           'both builds, including any regressions. The results are descriptive.', '']
    if 'coverage' in data:
        out += fill_missing(data['coverage'], previous, values)
    known = {key: {pair} for key, pair in previous.items()}
    for stage in data['groups']:
        p = stage['plan']
        def link(rev):
            return f'[{rev[:10]}](https://github.com/mech-lang/mech/commit/{rev})'
        out += [f'## {p["name"]} · {link(p["revisions"]["before"])} → {link(p["revisions"]["after"])}',
                '', f'{p["repeats"]} matched observation(s) per size and boundary.', '',
                '| Size | Entry before | Entry after | Speedup | Call before | Call after | Speedup |',
                '|---|---:|---:|---:|---:|---:|---:|']
        for key, old, new, ratios in measure(stage, data['extras'].get('liveouts.json')):
            pair = (new['object'], new['app'])
            check((old['object'], old['app']) in known[key], ('unknown comparator', key))
            known[key].add(pair)
            after = p['revisions']['after']
            check((key, after) not in observations, ('repeated candidate', key, after))
            observations[key, after] = pair
            if apps[key] == pair and pair != previous[key]:
                check(key not in accepted, ('ambiguous timings', key))
                accepted.add(key)
                values[key] = {k: r[1] for k, r in ratios.items()}
            cells = [key[0].upper()]
            for k in LANES:
                a, b = ratios[k]
                cells += [f'{a:.3f}×', f'{b:.3f}×', f'{100*(a/b-1):+.1f}%']
            out.append('| '+' | '.join(cells)+' |')
        out.append('')
    changed = {key for key in apps if apps[key] != previous[key]}
    check(changed == accepted, ('changed application without timings', changed-accepted))
    out.append(f'The [final build]({link_url(data["identity"]["revision"])}) changed {len(changed)} of '
               f'150 applications. The other {150-len(changed)} retained identical object and executable hashes.')
    return apps, '\n'.join(out)+'\n'


def link_url(rev):
    return 'https://github.com/mech-lang/mech/commit/'+rev


if __name__ == '__main__':
    p = argparse.ArgumentParser()
    p.add_argument('out', type=Path)
    p.add_argument('--previous', type=Path, action='append', default=[])
    p.add_argument('--build', type=Path)
    p.add_argument('--revision')
    p.add_argument('--groups', type=Path, nargs='+', default=[])
    p.add_argument('--coverage', type=Path)
    p.add_argument('--extra', type=Path, action='append', default=[])
    args = p.parse_args()
    archive = args.out/'observations.json.gz'
    if args.build:
        check(args.revision and len(args.revision) == 40 and (args.groups or args.coverage) and not archive.exists(),
              'provide full revision, groups and a new archive')
        args.out.mkdir(parents=True, exist_ok=True)
        archive.write_bytes(gzip.compress(json.dumps(package(args), sort_keys=True,
                                                     allow_nan=False).encode(), mtime=0))
    apps, values = baseline()
    for folder in args.previous + [args.out]:
        apps, report = render(unpack(folder/'observations.json.gz'), apps, values)
    (args.out/'RESULTS.md').write_text(report)
    (args.out/'MATRIX.md').write_text(matrix(values))
    print('\n'.join(line for line in matrix(values).splitlines() if 'Equal-weight' in line))
