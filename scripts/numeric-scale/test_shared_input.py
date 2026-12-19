"""Exercise shared column loads with scalar epilogues and partial row groups."""
import argparse
import hashlib
from pathlib import Path
import struct
import subprocess
import tempfile

from scale_build import ports
from scale_run import check, h, read, sha
from test_staged_reductions import build


def trial(args, root, rows, inner, op, separate, declared):
    root.mkdir()
    shapes = {'wet': (rows, inner), 'dry': (rows, inner), 'cost': (inner, 1)}
    if separate:
        shapes['other'] = (inner, 1)

    def typed(name):
        m, n = shapes[name]
        return name + (f'<[f64]:{m},{n}>' if declared else '<[f64]>')

    rhs = typed('other') if separate else 'cost'
    source = (f'net := {typed("wet")} ** {typed("cost")}\n'
              f'base := {typed("dry")} ** {rhs}\n'
              f'(net {op} base) / weight<f64>\n')
    dims = [] if declared else [f'{name}: [{m} {n}]' for name, (m, n) in shapes.items()]
    apps = [build(cli,root/tag,source,dims)
            for tag,cli in [('old',args.before),('new',args.after)]]
    meta = read(apps[1].parent/'app.project/entry.metadata.json')
    selected = bool(meta.get('automatic_matrix_storage',{}).get('combined_vector_products'))
    check(selected != separate, ('shared operand', source))
    digests = list(map(sha,apps))
    check((digests[0] != digests[1]) == selected, 'unrelated code changed')
    record = dict(rows=rows, inner=inner, op=op, selected=selected, declared=declared,
                  apps=digests, source=sha(root/'new/experiment.mec'), variants=[])
    print(rows,inner,op,separate,declared,selected,flush=True)
    for mode in ('ordinary','zero','malformed','overflow'):
        numbers = {}
        def encode(name):
            if name == 'weight':
                return 'weight -0.875\n'
            m,n = shapes[name]
            if mode == 'malformed' and name == 'wet':
                n += 1
            seed = list(shapes).index(name)
            values = [(i*29 % 61 - 26 - 3*seed)/17 for i in range(m*n)]
            if mode == 'zero':
                values = [-0.0 if (i+seed)%3 else 0.0 for i in range(m*n)]
            if mode == 'overflow':
                values[0] = 2.0**1023
            numbers[name] = values
            return f'{name} {m} {n} '+' '.join(map(str,values))+'\n'
        data = root/'input'
        data.write_text(''.join(map(encode,ports(meta))))
        def invoke(app, lane):
            return subprocess.run([app,data,lane,'0'],capture_output=True,env=h['ENV'])
        old = invoke(apps[0],'entry')
        for lane in ('entry','whole'):
            new = invoke(apps[1],lane)
            check((new.returncode,new.stdout) == (old.returncode,old.stdout), (lane, mode))
        if mode == 'malformed':
            check(old.returncode != 0, 'wrong matrix pitch accepted')
        if mode in ('ordinary','zero'):
            check(old.returncode == 0, old.stderr[-300:])
            words = iter(old.stdout.split())
            check([int(next(words)),int(next(words))] == [rows,1], 'shape')
            for i in range(rows):
                a,b = 0.0,0.0
                for k in range(inner):
                    a += numbers['wet'][i*inner+k] * numbers['cost'][k]
                    b += numbers['dry'][i*inner+k] * numbers['other' if separate else 'cost'][k]
                x = (a-b if op == '-' else a*b) / -0.875
                check(struct.pack('d',x) == struct.pack('d',float(next(words))), ('sum', i))
            check(next(words,None) is None,'extra values')
        record['variants'].append(dict(mode=mode, input=sha(data), status=old.returncode,
                                     output=hashlib.sha256(old.stdout).hexdigest()))
    return record


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    for arg in ('before','after','out'):
        parser.add_argument('--'+arg,type=Path,required=True)
    args = parser.parse_args()
    cases = [(12,3,'-',False,False),(17,16,'*',False,True),(26,9,'-',False,True),
             (7,51,'*',False,False),(3,1,'-',False,False),(41,71,'-',False,False),
             (17,8,'-',True,True),(49,15,'*',True,False)]
    with tempfile.TemporaryDirectory() as d:
        h['write'](args.out,[trial(args,Path(d)/str(i),*case) for i,case in enumerate(cases)])
