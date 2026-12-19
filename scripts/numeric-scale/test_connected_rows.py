"""Public compact product chains with distinct dimensions, input types and side uses."""
import argparse
import hashlib
from pathlib import Path
import struct
import subprocess
import tempfile

from scale_build import ports
from scale_run import check, h, read, sha
from test_dense_stages import project
from test_staged_reductions import build


def trial(args, directory, dims, declared, extra):
    directory.mkdir()
    m, k, n, p = dims
    shapes = dict(sensors=(m,k), filters=(k,n), decoder=(n,p), target=(m,p))
    if extra:
        shapes['shift'] = (m,n)
    config = [f'{name}: [{r} {c}]' for name,(r,c) in shapes.items()]
    def operand(key):
        r,c = shapes[key]
        return key + (f'<[f64]:{r},{c}>' if declared else '<[f64]>')
    terms = (f"encoded := ({operand('sensors')} ** {operand('filters')}) * gain<f64>"
             + (f" - {operand('shift')}" if extra else ''))
    code = terms + f"\n{operand('target')} - (encoded ** {operand('decoder')})\n"
    apps = [build(cli,directory/tag,code,[] if declared else config)
            for tag,cli in [('old',args.before),('new',args.after)]]
    metas = [read(app.parent/'app.project/entry.metadata.json') for app in apps]
    layouts = [m.get('automatic_matrix_storage',{}).get('specialized_matrix_shapes')
               for m in metas]
    result = dict(dims=dims,declared=declared,extra=extra,source=sha(directory/'new/experiment.mec'),
                  apps=list(map(sha,apps)),layouts=layouts,checks=[])
    path = directory/'values'
    for mode in ('regular','signed','cancel','overflow','wrong-inner','other-shape'):
        data = {}
        def encode(key):
            if key == 'gain':
                return 'gain -0.375\n'
            r,c = shapes[key]
            if mode == 'wrong-inner' and key == 'filters':
                r += 1
            if mode == 'other-shape':
                r,c = r+1,c+1
            values = [((i*17 + 37*len(key)) % 137 - 68) / 31 for i in range(r*c)]
            if mode == 'signed':
                values = [0.0 if i%3 else -0.0 for i in range(r*c)]
            if mode == 'cancel' and key=='sensors':
                values = [(1e18,1.,-1e18,0.25)[i%4] for i in range(r*c)]
            if mode == 'overflow':
                values[0] = 2.0**1023
            data[key] = [values[i:i+c] for i in range(0,r*c,c)]
            return f'{key} {r} {c} ' + ' '.join(map(str,values)) + '\n'
        path.write_text(''.join(map(encode, ports(metas[1]))))
        def run(app,lane):
            return subprocess.run([app,path,lane,'0'],env=h['ENV'],capture_output=True)
        old = run(apps[0],'entry')
        for lane in ('entry','whole'):
            new = run(apps[1],lane)
            check((old.returncode,old.stdout)==(new.returncode,new.stdout),
                  (dims,mode,lane,old.stderr[-220:],new.stderr[-220:]))
        if mode == 'wrong-inner':
            check(old.returncode != 0, 'wrong inner extent accepted')
        if mode in ('regular','signed','cancel') or (mode=='other-shape' and old.returncode==0):
            check(old.returncode==0, (dims,mode,old.stderr[-220:]))
            a = project((0,1), [data['sensors'],data['filters']])
            for i,row in enumerate(a):
                for j,x in enumerate(row):
                    row[j] = x * -0.375
                    if extra:
                        row[j] -= data['shift'][i][j]
            predicted = project((0,1), [a,data['decoder']])
            words = iter(old.stdout.split())
            check([int(next(words)),int(next(words))]==[len(predicted),len(predicted[0])], 'shape')
            for i,row in enumerate(predicted):
                for j,x in enumerate(row):
                    expected = data['target'][i][j] - x
                    check(struct.pack('d',float(next(words)))==struct.pack('d',expected),
                          (dims,mode,i,j,'wrong ordered product'))
            check(next(words,None) is None, 'unexpected cells')
        result['checks'].append(dict(mode=mode,status=old.returncode,input=sha(path),
                                     output=hashlib.sha256(old.stdout).hexdigest()))
    print(dims,declared,extra,[r and r['scratch_bytes'] for r in layouts],
          result['apps'][0]!=result['apps'][1],flush=True)
    return result


if __name__=='__main__':
    p = argparse.ArgumentParser()
    p.add_argument('--hints', action='store_true')
    for name in ('before','after','out'):
        p.add_argument('--'+name,required=True,type=Path)
    args = p.parse_args()
    # For each specialization provide a negative case with an incompatible
    # row count, a matrix side use, a column tail or excessive code growth.
    cases = [((8,9,12,16),False), ((12,14,16,20),False), ((20,21,20,12),False),
             ((4,17,20,24),False), ((6,9,12,16),False), ((8,9,12,16),True),
             ((12,14,16,14),False), ((8,17,24,16),False)]
    if args.hints:
        # Include a partial end line, more than one page of inputs and
        # chains outside the fixed row schedule.
        cases += [((14,23,17,20),False), ((30,47,18,22),False),
                  ((11,12,16,14),True), ((14,21,20,10),False)]
    with tempfile.TemporaryDirectory() as tmp:
        rows = [trial(args, Path(tmp)/f'{i}-{declared}', dims, declared, extra)
                for i,(dims,extra) in enumerate(cases) for declared in (False,True)]
    for row in rows:
        old,new = row['layouts']
        changed = row['apps'][0]!=row['apps'][1]
        if args.hints:
            check(old==new and changed==(new is not None),
                  ('hint selection',row['dims'],row['declared'],changed))
            continue
        expected = (tuple(row['dims']),row['extra']) in cases[:4] and old is not None
        check(changed == expected, ('selection',row['dims'],row['declared'],changed))
        if changed:
            check(new['scratch_bytes']==2*old['scratch_bytes']<=8*row['dims'][0]*row['dims'][2],
                  'invalid private extent')
    check(any(r['apps'][0]!=r['apps'][1] for r in rows), 'unreached row groups')
    if args.hints:
        check(any(r['apps'][0]==r['apps'][1] for r in rows), 'missing control')
    h['write'](args.out,rows)
