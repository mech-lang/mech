"""Public builds of rectangular calibration chains with independently checked live-outs."""
import argparse
import hashlib
from pathlib import Path
import struct
import subprocess
import tempfile

from scale_run import check, h, read, sha
from scale_build import ports
from test_generator_storage import denied_reservations
from test_staged_reductions import build


def calibration(m, n, corrections, stages, escape):
    # Start from measurements, apply signed offsets then alternate between
    # sensor space and channel space. No fixture text, dimensions or inputs.
    ports = {}
    def data(key, r, c):
        value = [((19*i + 11*len(ports)) % 29 - 14)/64 for i in range(r*c)]
        ports[key] = (r, c, value)
        return value
    weights = data("weights", m, n).copy()
    formula = "weights<[f64]>"
    for a in range(corrections):
        l, r = f"gain{a}", f"bias{a}"
        left, right = data(l, m, 1), data(r, n, 1)
        sign = "-" if a % 2 else "+"
        formula += f" {sign} {l}<[f64]> ** {r}<[f64]>'"
        for i in range(m):
            for j in range(n):
                product = 0.0 + left[i]*right[j]
                at = i*n+j
                weights[at] = weights[at]+product if sign == "+" else weights[at]-product
    lines = ["calibrated := "+formula]
    x = data("sample", m, 1)
    src = "sample<[f64]>"
    live = []
    for k in range(stages):
        adjoint = k % 2 == 0
        dim = n if adjoint else m
        prior = data(f"prior{k}", dim, 1)
        op = "calibrated'" if adjoint else "calibrated"
        lines.append(f"step{k} := scale<f64> * ({op} ** {src}) - prior{k}<[f64]>")
        src = f"step{k}"
        def dot(j):
            acc = 0.0
            for i, y in enumerate(x):
                acc += (weights[i*n+j] if adjoint else weights[j*n+i])*y
            return acc
        x = [0.125*dot(j)-prior[j] for j in range(dim)]
        live.append(x)
    lines.append(f"(step0, {src})" if escape else src)
    return '\n'.join(lines)+'\n', ports, [live[0], live[-1]] if escape else [live[-1]]


def run(args, folder, m, n, corrections, stages, escape=False):
    folder.mkdir()
    text, inputs, expected = calibration(m, n, corrections, stages, escape)
    dims = [f'{k}: [{r} {c}]' for k,(r,c,_) in inputs.items()]
    apps = [build(cli, folder/key, text, dims) for key,cli in [('old',args.before),('new',args.after)]]
    before, after = [read(app.parent/'app.project/entry.metadata.json') for app in apps]
    plans = after.get('connected_outer_products', [])
    print(m, n, corrections, stages, escape, plans, flush=True)
    check(bool(plans) != escape, 'escape selection')
    rec = dict(source=sha(folder/'new/experiment.mec'), apps=list(map(sha, apps)),
               previous=before.get('connected_outer_products', []),
               shape=[m,n], corrections=corrections, stages=stages, escape=escape, plans=plans, checks=[])
    if plans:
        plan, = plans
        check(plan['product_stages'] == stages, 'truncated consumer chain')
        count = m*n+(n if stages>1 else 0)+(m if stages>2 else 0)
        if 'streamed_panel_columns' in plan:
            width = plan['streamed_panel_columns']
            check(stages == 2 and 0 < width < n and width%2 == 0, 'invalid panel consumer')
            check('contraction_band_rows' not in plan, 'incomplete column stream')
            count = m*width
            check(count*8 <= 32768, 'panel exceeds the private stack budget')
        check(plan['private_numeric_bytes'] == count*8, 'span capacity')
        check(plan['intermediate_heap_allocations'] == int(count*8 > 32768), 'placement')
    path = folder/'input'
    for mode in ('regular', 'signed', 'positive', 'shape-miss', 'overflow'):
        def encode(key):
            if key == 'scale':
                return 'scale 0.125\n'
            r,c,v = inputs[key]
            if mode == 'signed':
                v = [-0.0 if i%2 else 0.0 for i in range(len(v))]
            if mode == 'positive':
                v = list(map(abs,v))
            if mode == 'overflow':
                v = [2.0**1023]+v[1:]
            return f"{key} {r+int(mode=='shape-miss' and key=='weights')} {c} " + ' '.join(map(str,v))+'\n'
        path.write_text(''.join(map(encode, ports(after))))
        def invoke(app,lane):
            return subprocess.run([app,path,lane,'0'],env=h['ENV'],capture_output=True)
        old = invoke(apps[0], 'entry')
        for lane in ('entry','whole'):
            cp = invoke(apps[1],lane)
            check((old.returncode,old.stdout)==(cp.returncode,cp.stdout),
                  (mode,lane,old.stderr[-350:],cp.stderr[-350:]))
        check((old.returncode != 0) if mode=='shape-miss' else
              (mode=='overflow' or old.returncode==0), (mode,old.stderr[-500:]))
        if mode == 'regular':
            words = iter(old.stdout.split())
            for vector in expected:
                check([int(next(words)),int(next(words))] == [len(vector),1], 'shape')
                for i,y in enumerate(vector):
                    check(struct.pack('d',float(next(words)))==struct.pack('d',y),('cell',i))
            check(next(words,None) is None,'extra result')
            if plans and plan['intermediate_heap_allocations']:
                rec['denials'] = denied_reservations(apps[1],path,old.stdout,[len(vector),count])
            elif plans and 'streamed_panel_columns' in plan:
                rec['denials'] = denied_reservations(apps[1],path,old.stdout,[len(vector)],checked_output=True)
        rec['checks'].append(dict(mode=mode,status=old.returncode,input=sha(path),
                                  output=hashlib.sha256(old.stdout).hexdigest()))
    return rec


if __name__ == '__main__':
    p = argparse.ArgumentParser()
    for key in ('before','after','out'):
        p.add_argument('--'+key,type=Path,required=True)
    schedule = p.add_mutually_exclusive_group()
    schedule.add_argument('--bands',action='store_true')
    schedule.add_argument('--stream',action='store_true')
    schedule.add_argument('--finish-strip', action='store_true')
    schedule.add_argument('--load-pairs', action='store_true')
    args = p.parse_args()
    cases = [(15,19,3,1), (65,67,3,1), (88,61,1,3), (89,108,2,5),
             (197,179,3,2), (75,113,2,3,True)]
    if args.bands:
        # Rectangular, odd/even, multiple bands, and tails smaller than a
        # panel. The same inputs exercise both signs and both product orders.
        cases += [(347,43,4,2), (308,81,1,4), (326,68,2,3), (291,4,3,2)]
    if args.stream or args.finish_strip or args.load_pairs:
        cases += [(3,25,1,2), (6,34,1,2), (35,37,2,2), (44,48,2,2),
                  (216,53,3,2), (273,87,4,2), (51,7,1,2), (713,29,1,2),
                  (64,41,3,2,True), (63,47,3,4)]
    with tempfile.TemporaryDirectory() as tmp:
        results = [run(args,Path(tmp)/str(i),*case) for i,case in enumerate(cases)]
    if args.load_pairs:
        coverage = set()
        for record in results:
            check(record['plans'] == record['previous'], 'different storage schedule')
            plan = record['plans'][0] if record['plans'] else {}
            width = plan.get('streamed_panel_columns')
            m, n = record['shape']
            changed = record['apps'][0] != record['apps'][1]
            check(changed == bool(width and width >= 4), 'paired loads outside a full strip')
            if changed:
                coverage.add('odd' if m % 2 else 'even')
                coverage.add('scalar' if n % 2 else 'partial' if n % width else 'exact')
            else:
                coverage.add('unstreamed')
        check(len(coverage) == 6, ('load coverage', coverage))
    if args.finish_strip:
        coverage = set()
        for record in results:
            check(record['plans'] == record['previous'], 'different storage schedule')
            plan = record['plans'][0] if record['plans'] else {}
            width = plan.get('streamed_panel_columns')
            m, n = record['shape']
            changed = record['apps'][0] != record['apps'][1]
            check(changed == bool(width and n % width), 'final strip selection')
            if changed:
                coverage.add('odd' if m % 2 else 'even')
                coverage.add('scalar' if n % 2 else 'vector')
            elif width:
                coverage.add('exact')
            else:
                coverage.add('unstreamed')
        check(len(coverage) == 6, ('strip coverage', coverage))
    if args.stream:
        coverage = set()
        for record in results:
            plan = record['plans'][0] if record['plans'] else {}
            width = plan.get('streamed_panel_columns')
            m,n = record['shape']
            check(bool(width) == (record['apps'][0] != record['apps'][1]), 'selection scope')
            if width:
                check(record['previous'][0]['private_numeric_bytes'] > plan['private_numeric_bytes'],
                      'unchanged scratch')
                coverage.add('odd' if m%2 else 'even')
                coverage.add('scalar' if n%2 else 'partial' if n%width else 'exact')
                if record['previous'][0]['intermediate_heap_allocations']:
                    coverage.add('removed allocation')
            elif record['escape'] or record['stages'] > 2:
                coverage.add('live after panel')
            elif record['stages'] == 2 and plan.get('intermediate_heap_allocations'):
                coverage.add('over budget')
        check(len(coverage) == 8, ('panel coverage', coverage))
    if args.bands:
        selected = set()
        for record in results:
            if not record['plans']:
                continue
            plan, = record['plans']
            m,n = record['shape']
            band = plan.get('contraction_band_rows')
            if band is None:
                check(record['apps'][0] == record['apps'][1], 'unchanged traversal')
                selected.add('single')
            else:
                check(0 < band < m and band%2 == 0, 'ordered row bands')
                check(record['apps'][0] != record['apps'][1], 'missing banded kernel')
                selected.add('odd' if m%2 else 'even')
                if m > 2*band:
                    selected.add('multiple')
        check(selected == {'single','odd','even','multiple'}, ('coverage',selected))
    h['write'](args.out,results)
