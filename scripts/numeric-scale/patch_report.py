"""Check the fixed order and identical live-outs in the ADI component comparison."""
import argparse
import gzip
import hashlib
import json
import math
from pathlib import Path
from statistics import median
import subprocess
import tempfile

from patch_compare import CACHE, LANES, REVISION, ROWS, check, read, roster, schedule, sha
from row_profile import library, trace

PATCHES = '5db31300da1c6c09984cf7c4a58fdc979d9a6718'
GROUPS = {'initial':['mini','small','medium','large'],'xl':['extralarge']}
SCRIPTS = ['patch_compare.py','scale_run.py','scale_build.py','test_literal_runs.py',
           'row_profile.py','row_moves.c','row_pc.c','row_pc.py','check_stream.rs']


def recipes():
    return {name:sha(Path(__file__).with_name(name)) for name in SCRIPTS}


def pack(work):
    data = dict(scripts=recipes(),tests=read(work/'literal-tests.json'),
                short_profile=read(work/'patch-pc.json'),copies={},groups={})
    for name in GROUPS:
        folder = work/('patch-'+name)
        data['groups'][name] = dict(plan=read(folder/'plan.json'),
            events=list(map(json.loads,(folder/'events.jsonl').read_text().splitlines())))
    with tempfile.TemporaryDirectory() as tmp:
        d = Path(tmp)
        lib = library(d)
        for size in ('small','medium'):
            folder = work/'row-v2'/size/'adi'
            inputs = d/'inputs'
            inputs.write_bytes(subprocess.check_output([folder/'entry','inputs']))
            output,moves = trace(folder/'app',inputs,lib)
            data['copies'][size] = dict(app=sha(folder/'app'),input=sha(inputs),moves=moves,
                                        output=hashlib.sha256(output).hexdigest())
    return data


def analyze(data):
    check(data['scripts']==recipes(),'different recipes')
    original = data['groups']['initial']['plan']
    stats = {}
    for name,sizes in GROUPS.items():
        group = data['groups'][name]
        plan = group['plan']
        check(plan['revisions']==dict(original=REVISION,rows=ROWS,patches=PATCHES),'revisions')
        check(plan['builds']==original['builds'] and plan['verifier']==original['verifier'] and
              plan['cache']==CACHE and plan['name']=='adi' and plan['sizes']==sizes,'different builds')
        it = iter(group['events'])
        for size in sizes:
            actors = roster(size)[0]
            recs = {a:next(r for r in plan['builds'][a]['cases'] if r['size']==size)
                    for a in actors if a!='C'}
            r = recs['patches']
            check(r['name']=='adi' and {'-ffp-contract=off','-fno-fast-math','-O3'}<=set(r['flags']),
                  'strict reference')
            for rec in recs.values():
                for k in ('source','config','host','binding','entry','whole','flags','cells','shapes'):
                    check(r[k]==rec[k],('changed control',k))
            if size=='mini':
                check(len({rec['app'] for rec in recs.values()})==1,'different MINI binaries')
            samples = {lane:[] for lane in LANES}
            identity = None
            for ident,lane,order in schedule(size):
                check(next(it)==dict(id=ident,order=order,status='start'),'missing launch')
                e = next(it)
                check((e['id'],e['status'],e['lane'],e['size'],e['order'])==
                      (ident,'ok',lane,size,order),'incorrect event')
                check(set(e['seconds'])==set(order)==set(e['outputs']) and
                      all(0<t<math.inf for t in e['seconds'].values()),'invalid sample')
                check(e['validation']==dict(cells=r['cells'],unequal_bits=0,max_error=0) and
                      len({e['outputs'][a] for a in recs})==1,'different outputs')
                current = (e['input'],e['outputs'])
                check(identity is None or current==identity,'inputs or outputs changed')
                identity = current
                samples[lane].append(e['seconds'])
            if size in ('small','medium'):
                diag = data['copies'][size]
                check((diag['app'],diag['input'],diag['output'])==
                      (r['app'],identity[0],identity[1]['patches']),'different trace')
                n = r['shapes'][0][0]
                full = [m['calls'] for m in diag['moves'] if m['bytes']==8*n*n]
                rows = [m['calls'] for m in diag['moves'] if m['bytes']==8*n]
                check(len(full)==2 and len(set(full))==1 and rows==[full[0]*(n-2)]*4,'copy counts')
            if size=='extralarge':
                pc = data['short_profile']
                check(pc['app']==r['app'] and pc['validation'].split()[:2]==['4000000','0'],
                      'different follow-up profile')
            stats[size] = {}
            for lane in LANES:
                v = {a:median(s[a] for s in samples[lane]) for a in actors}
                stats[size][lane] = {a:v[a]/v['C'] for a in recs}
        check(next(it,None) is None,'unexpected extra launches')
    for test in data['tests']:
        if test['computed']:
            check(test['before']['app']==test['after']['app'],'computed path changed')
        else:
            rows,cols = test['shape']
            check(not test['before']['moves'] and
                  [(m['calls'],m['bytes']) for m in test['after']['moves']]==[(1,8*rows*cols)],
                  'literal path not reached')
    check(len(data['tests'])==5 and all(t['before']['output']==t['after']['output']
                                      for t in data['tests']),'transfer cases')
    return stats


def render(data):
    stats = analyze(data)
    out = ['# ADI after both compiler changes','',
           f'[Counted literal fills](https://github.com/mech-lang/mech/commit/{PATCHES}) · '
           '[First experiment](../selected-rows-scale/RESULTS.md) · [Profile and methods](README.md) · '
           '[Raw observations](observations.json.gz)','',
           'Each row compares the same source, shape, host and strict Clang C executable within a boundary. '
           'Lower ratios are better. MINI through MEDIUM use four observations per actor and boundary. '
           'LARGE and EXTRALARGE use one. A dash means the older compiler was omitted to avoid a costly '
           'rerun. The speedup column uses the earliest compiler actually measured in that row. '
           'All live-outs matched bit for bit. These are descriptive measurements with no confidence claim.']
    for lane,title in zip(LANES,['Compiled entry','Complete call']):
        out += ['',f'## {title} relative to C','',
                '| Size | Original | Row staging | Both changes | Matched speedup |',
                '|---|---:|---:|---:|---:|']
        for size,lanes in stats.items():
            ratios = lanes[lane]
            cells = [f'{ratios[k]:.3f}×' if k in ratios else '—' for k in ('original','rows','patches')]
            base = ratios.get('original',ratios.get('rows'))
            gain = f"{100*(base/ratios['patches']-1):+.1f}%" if base and size!='mini' else '—'
            out.append('| '+' | '.join([size.upper(),*cells,gain])+' |')
    out += ['', 'The MINI executable has the same SHA-256 digest in all three builds. Its measured '
            'differences reflect variation between launches. The LARGE speedup isolates the second change. '
            'The [previous EXTRALARGE measurements](../selected-rows-scale/RESULTS.md) are preserved '
            'separately and are excluded from matched speedups.']
    return '\n'.join(out)+'\n'


if __name__=='__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('--work',type=Path)
    parser.add_argument('--out',type=Path,required=True)
    args = parser.parse_args()
    archive = args.out/'observations.json.gz'
    table = args.out/'RESULTS.md'
    if args.work:
        args.out.mkdir(exist_ok=True,parents=True)
        data = pack(args.work)
        result = render(data)
        archive.write_bytes(gzip.compress(json.dumps(data,sort_keys=True).encode(),mtime=0))
        table.write_text(result)
    check(render(json.loads(gzip.decompress(archive.read_bytes())))==table.read_text(),'report changed')
    print('Verified the complete schedule, controls, bitwise results, copy counts and timing table.')
