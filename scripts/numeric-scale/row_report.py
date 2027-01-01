"""Pack and independently replay the public row-staging comparison."""
import argparse
import gzip
import json
import math
from pathlib import Path
from statistics import median

from scale_run import CACHE, LANES, REVISION, check, read, sha

AFTER = '55070b5a722f22e0a8c3c43a030e87fdfff4cafd'
HERE = Path(__file__).resolve().parent
SCRIPTS = ['row_compare.py','row_profile.py','row_moves.c','test_row_staging.py','scale_build.py',
           'scale_run.py','check_stream.rs','row_pc.c','row_pc.py']
GROUPS = [('smaller',['mini','small','medium'],4),('large',['large'],1),('xl',['extralarge'],1)]


def pack(work):
    groups = {}
    for label,_,_ in GROUPS:
        folder = work/('compare-'+label)
        groups[label] = dict(plan=read(folder/'plan.json'),
             events=list(map(json.loads,(folder/'events.jsonl').read_text().splitlines())))
    return dict(groups=groups,profile=read(work/'row-profile.json'),tests=read(work/'transfer.json'),
                short_profile=read(work/'row-pc.json'),
                scripts={file:sha(HERE/file) for file in SCRIPTS})


def analyze(data):
    check(data['scripts']=={file:sha(HERE/file) for file in SCRIPTS},'changed measurement recipe')
    summary, identities, outputs = {},{},{}
    for label,sizes,n in GROUPS:
        group = data['groups'][label]
        plan,events = group['plan'],iter(group['events'])
        matched = label=='smaller'
        check(plan['revisions']==dict(after=AFTER,before=REVISION if matched else None),'compiler')
        check(plan['name']=='adi' and plan['sizes']==sizes and plan['repeats']==n and
              plan['lanes']==list(LANES) and plan['cache']==CACHE,'scope')
        for key in ('after', 'before') if matched else ('after',):
            build = plan['builds'][key]
            check(all(sum(r['size']==s for r in build['cases'])==1 for s in sizes),'manifest')
            for k,v in [('verifier',plan['verifier']),('clang',build['clang']),('rustc',build['rustc']),
                        ('driver',build['driver']),(key,build['cli'])]:
                check(identities.setdefault(k,v)==v,'toolchain change')
        for size in sizes:
            rows = {k:next(r for r in b['cases'] if r['size']==size) for k,b in plan['builds'].items()}
            current = rows['after']
            check(current['name']=='adi' and '-ffp-contract=off' in current['flags'] and
                  '-fno-fast-math' in current['flags'] and '-O3' in current['flags'],'control')
            if matched:
                for key in ('entry','whole','host','binding','source','config','flags','shapes','cells'):
                    check(rows['before'][key]==current[key],('changed control',key))
                if size=='mini':
                    check(rows['before']['app']==current['app'],'unexpected MINI code change')
            values = {l:[] for l in LANES}
            for j in range(n):
                for lane in LANES if j%2==0 else reversed(LANES):
                    order = ['before','C','after'] if matched else ['C','after']
                    if (j+LANES.index(lane))%2:
                        order.reverse()
                    ident = f'{size}/{j}/{lane}'
                    check(next(events)==dict(id=ident,status='start',order=order),'start order')
                    event = next(events)
                    check(event['id']==ident and event['status']=='ok' and event['order']==order and
                          (event['size'],event['lane'],event['iteration'])==(size,lane,j),'missing actor')
                    times = event['seconds']
                    check(set(times)==set(order)==set(event['outputs']) and
                          all(0<t<math.inf for t in times.values()),'invalid time')
                    check(event['validation']==dict(cells=current['cells'],unequal_bits=0,max_error=0),
                          'non-identical result')
                    check(not matched or event['outputs']['before']==event['outputs']['after'],'Mech changed')
                    identity = (event['input'],event['outputs'])
                    check(outputs.setdefault(size,identity)==identity,'live-out changed')
                    values[lane].append(times)
            summary[size] = {}
            for lane,samples in values.items():
                times = {k:median(item[k] for item in samples) for k in samples[0]}
                summary[size][lane] = {k:t/times['C'] for k,t in times.items() if k!='C'}
        check(next(events,None) is None,'extra measurements')

    p = data['profile']
    for size in ('small','medium'):
        for key in ('before','after'):
            rec = p[size][key]
            build = data['groups']['smaller']['plan']['builds'][key]
            original = next(r for r in build['cases'] if r['size']==size)
            check(rec['app']==original['app'] and rec['output']==outputs[size][1][key],'profile mismatch')
            check(sum(m['bytes']*m['calls'] for m in rec['moves'])==rec['bytes'],'traffic')
            rows,cols = original['shapes'][0]
            check(all(m['bytes']==8*cols*(rows if key=='before' else 1) for m in rec['moves']),'size')
        check(sum(m['calls'] for m in p[size]['before']['moves'])==
              sum(m['calls'] for m in p[size]['after']['moves']),'changed visits')
    offsets = {m['offset'] for m in p['medium']['before']['moves']}
    check(all(m['offset'] in offsets for g in p['mech'] for m in g['moves']),'unattributed copy')
    check(len(data['tests'])==5 and all(t['invalid_shape_rejected'] for t in data['tests']),'transfer')
    return summary


def report(data):
    stats = analyze(data)
    lines = ['# ADI after bounded row staging','',
        f'[Compiler change](https://github.com/mech-lang/mech/commit/{AFTER}) · '
        '[Profile and reproduction](README.md) · [Observations](observations.json.gz) · '
        '[Frozen survey](../full-scale/RATIOS.md)','',
        'Mech relative to strict Clang C. Lower is better. For MINI through MEDIUM each boundary '
        'has four matched triples with alternating actor order. The ratio uses each actor’s median '
        'divided by the same C median. Speedup is the previous ratio divided by the new ratio, minus '
        'one. LARGE and EXTRALARGE have one new Mech/C pair per boundary. The expensive old path '
        'was not rerun there. All cells at both boundaries matched C bit for bit. These observations '
        'are descriptive and carry no confidence claim.','',
        '| Size | Entry before | Entry now | Speedup | Complete before | Complete now | Speedup |',
        '|---|---:|---:|---:|---:|---:|---:|']
    for size,lanes in stats.items():
        parts = [size.upper()]
        for lane in LANES:
            previous,current = lanes[lane].get('before'),lanes[lane]['after']
            parts += [f'{previous:.3f}×' if previous else '—',f'{current:.3f}×',
                      f'{(previous/current-1)*100:+.1f}%' if previous else '—']
        lines.append('| '+' | '.join(parts)+' |')
    p = data['profile']
    total = sum(g['samples'] for g in p['mech'])
    copies = sum(m['samples'] for g in p['mech'] for m in g['moves'])
    lines += ['', 'MINI had identical executable hashes. Its observed difference measures variation '
              'between launches. The earlier LARGE survey recorded 50.414× at entry and 50.222× '
              'for the complete call. The interrupted EXTRALARGE baseline has no ratio.','',
              '## What changed inside the entry','',
              f'In the original MEDIUM executable, {copies} of {total} numerical samples '
              f'({100*copies/total:.1f}%) reached four memmove calls. The trace covers warm-up and '
              'the timed invocation. An independent untimed run recorded each copy length and '
              'caller in that same binary. Counts below are per single invocation.','',
              '| Size | Copies | Bytes per copy before | Bytes per copy now | Total before | Total now |',
              '|---|---:|---:|---:|---:|---:|']
    for size in ('small','medium'):
        a,b = (p[size][k] for k in ('before','after'))
        n = sum(m['calls'] for m in a['moves'])
        lines.append(f"| {size.upper()} | {n:,} | {a['bytes']//n:,} | {b['bytes']//n:,} | "
                     f"{a['bytes']:,} | {b['bytes']:,} |")
    short = data['short_profile']
    check(short['app']==data['groups']['xl']['plan']['builds']['after']['cases'][0]['app'] and
          short['validation'].split()[:2]==['4000000','0'],'different short profile')
    # These are offsets in this particular binary, not compiler selectors.
    inside = sum(count for pc,count in short['pc'] if 21892<=pc<=22164 or 47188<=pc<=47460)
    total = sum(count for pc,count in short['pc'])
    lines += ['', '## Residual cost on the EXTRALARGE grid','',
              f"A separate {short['steps']}-step diagnostic on the same 2,000 × 2,000 executable "
              f"found {inside:,} of {total:,} direct numerical samples ({100*inside/total:.1f}%) "
              'in the two boundary constructors. Each scans 4,000,000 cells to replace 3,996. '
              'The profile omits time in external helpers from this denominator. All 4,000,000 '
              'diagnostic outputs matched the same shorter computation in C. The diagnostic '
              'contributes no measurement to the timing table.']
    return '\n'.join(lines)+'\n'


if __name__=='__main__':
    p = argparse.ArgumentParser()
    p.add_argument('--work',type=Path)
    p.add_argument('--out',type=Path,required=True)
    a = p.parse_args()
    archive,table = a.out/'observations.json.gz',a.out/'RESULTS.md'
    if a.work:
        data = pack(a.work)
        result = report(data)
        a.out.mkdir(exist_ok=True,parents=True)
        archive.write_bytes(gzip.compress(json.dumps(data,sort_keys=True).encode(),mtime=0))
        table.write_text(result)
    check(report(json.loads(gzip.decompress(archive.read_bytes())))==table.read_text(),'table mismatch')
    print('Verified samples, builds, live-outs, copy counts and ratios.')
