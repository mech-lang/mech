"""Display previously qualified smaller sizes alongside the single-pass size survey."""
import argparse
import gzip
import json
from pathlib import Path
from statistics import geometric_mean, median

from scale_build import check, h, root, mini
from scale_report import render_coverage, summary
from scale_run import LANES


def historical(size):
    tag = 'packet-'+size
    path = root/h['FIXTURE']/'qualification/symbolic-scale'/(tag+'.json.gz')
    data = json.loads(gzip.decompress(path.read_bytes()))
    check(data['plan']['revision']=='f5693ab7288ba73c4f4c52acdcd7f416a5fd826a', tag)
    rows = {}
    for name,lanes in data['observations'][tag].items():
        rows[name] = {}
        for lane,record in lanes.items():
            obs = record['observations']
            check(len(obs)==24, name)
            def value(actor):
                return median(t for block in obs for t in block[actor])
            ratio = value(record['refs']['after'])/value('C')
            check(ratio==data['statistics'][tag]['cases'][name][lane]['after'][0], (tag,name,lane))
            rows[name][lane] = dict(ratio=ratio)
    check(set(rows)==set(mini), tag)
    return rows


def render(archive):
    data = json.loads(gzip.decompress(archive.read_bytes()))
    check('scope' in data or 'screen' in data,'expected the single-pair survey')
    render_coverage(data)
    cases = {size:historical(size) for size in ('mini','small')}
    cases.update({s:c['cases'] for s,c in summary(data).items()})
    lines = ['# Mech runtime relative to strict Clang C by input size', '',
        'A ratio below 1× means Mech ran faster for that program and size. '
        'The [MINI and SMALL columns](../symbolic-scale/PUBLIC.md) use the previously published '
        'public executable medians. The [three larger sizes](RESULTS.md) use a single paired '
        'observation per boundary. The compiler and host source are unchanged between revisions. '
        'Treat this table as a guide to profiling. No confidence claim or cross-campaign speedup is implied.', '',
        '[Input dimensions and types](INPUTS.md) · [Reproduction](README.md)', '',
        '| Size | Entry / C | Below 1× | Complete / C | Below 1× |',
        '|---|---:|---:|---:|---:|']
    for size, records in cases.items():
        row = [size.upper()]
        for lane in LANES:
            values = [v[lane]['ratio'] for v in records.values() if 'ratio' in v.get(lane,{})]
            if values:
                row.extend([f'{geometric_mean(values):.3f}×',f'{sum(v<1 for v in values)}/{len(values)}'])
            else:
                row.extend(['Pending','—'])
        lines.append('| '+' | '.join(row)+' |')
    if 'screen' in data:
        lines += ['', 'The remaining survey uses compiled entry only. Existing complete-call '
                  'pairs are retained. A dash indicates a deferred complete call.']
    lines += ['', 'Each mean weights all measured ratios in its column equally. Counts give the '
              'number below 1× over the number of valid comparisons. The tables are ordered by '
              'the highest measured Mech/C ratio in each row.']
    common = [name for name in mini if all('ratio' in rows.get(name,{}).get('entry',{})
                                           for rows in cases.values())]
    if 0 < len(common) < len(mini):
        omitted = ', '.join(n for n in mini if n not in common)
        values = [geometric_mean(cases[s][n]['entry']['ratio'] for n in common) for s in cases]
        lines += ['',f'### Same {len(common)} programs across all five sizes', '',
                  f'The following compiled-entry means omit {omitted} from every size because '
                  'those programs do not yet have entry results at all five sizes.', '',
                  '| MINI | SMALL | MEDIUM | LARGE | EXTRALARGE |', '|---:|---:|---:|---:|---:|',
                  '| '+' | '.join(f'{v:.3f}×' for v in values)+' |']
    for lane, title in zip(LANES,('Compiled entry','Complete call')):
        lines += ['',f'## {title}', '', '| Benchmark | MINI | SMALL | MEDIUM | LARGE | EXTRALARGE |',
                  '|---|---:|---:|---:|---:|---:|']
        def at(n):
            return [cases[s].get(n,{}).get(lane,{}) for s in cases]
        def key(name):
            return -max(v.get('ratio',0) for v in at(name))
        for name in sorted(mini,key=key):
            row = [name]
            for rec in at(name):
                if 'ratio' in rec:
                    row.append(f"{rec['ratio']:.3f}×")
                elif 'error' in rec:
                    row.append('Timed out' if 'timed out' in rec['error'] else 'Failed')
                else:
                    row.append('—' if 'screen' in data and lane=='whole' else 'Pending')
            lines.append('| '+' | '.join(row)+' |')
    return '\n'.join(lines)+'\n'


if __name__=='__main__':
    p=argparse.ArgumentParser()
    p.add_argument('archive',type=Path)
    p.add_argument('out',type=Path)
    args=p.parse_args()
    args.out.write_text(render(args.archive))
