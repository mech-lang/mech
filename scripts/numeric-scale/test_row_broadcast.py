"""Check source-driven row lifetimes against simultaneous scalar replacement."""
import argparse
import hashlib
from pathlib import Path
import struct
import subprocess
import tempfile

from scale_build import ports
from scale_run import check, h, read, sha
from test_staged_reductions import build


def source(m, n, expression):
    mat = f'[f64]:{m},{n}'
    return f"""#Balance(initial<{mat}>, passes<u64>, anchor<u64>, channel<u64>) => <{mat}>
  | :Visit(bank<{mat}>, step<u64>)
  | :Done(bank<{mat}>).
#Balance(initial, passes, anchor, channel) -> :Visit(initial, 1u64)
  :Visit(bank, step)
    | step <= passes -> {{
        next := [[{expression} | i <- 1u64..={m}u64]' | j <- 1u64..={n}u64]
      }} -> :Visit(next, step + 1u64)
    | * -> :Done(bank)
  :Done(bank) => bank.
#Balance(readings<{mat}>, count<u64>, ref-row<u64>, ref-column<u64>)
"""


def trials():
    # A row-varying coefficient, a different shared row, and a full scalar
    # recurrence. In particular, the reference row does change on every pass.
    for m, n in [(13, 17), (86, 103), (103, 86), (96, 104)]:
        yield ('offsets', m, n, 'bank[i,j] - bank[i,channel] + bank[anchor,j]',
               lambda a,i,j,r,c,k: a[i][j] - a[i][c] + a[r][j], True)
    yield ('moving', 109, 89, 'bank[step,j] - bank[i,j] * bank[i,channel]',
           lambda a,i,j,r,c,k: a[k][j] - a[i][j]*a[i][c], True)
    yield ('scale', 105, 97, 'bank[i,channel] * bank[i,j]',
           lambda a,i,j,r,c,k: a[i][c]*a[i][j], True)
    yield ('copy', 83, 115, 'bank[anchor,j]',
           lambda a,i,j,r,c,k: a[r][j], True)
    yield ('scalar', 92, 101, 'bank[anchor,channel] + bank[i,j]',
           lambda a,i,j,r,c,k: a[r][c]+a[i][j], True)
    # Two independent rows require a snapshot or a different schedule.
    yield ('two-rows', 89, 102, 'bank[anchor,j] - bank[step,j] + bank[i,j]',
           lambda a,i,j,r,c,k: a[r][j]-a[k][j]+a[i][j], False)
    # A row permutation would destroy a later read.
    yield ('reflected', 83, 111, 'bank[84u64 - i,j] + bank[i,channel]',
           lambda a,i,j,r,c,k: a[-i-1][j]+a[i][c], False)
    # The row is legal but the columns are not read at their own positions.
    yield ('reverse', 105, 92, 'bank[anchor,j] - bank[i,93u64 - j]',
           lambda a,i,j,r,c,k: a[r][j]-a[i][-j-1], False)


def run(args, folder, label, m, n, expression, cell, allowed):
    folder.mkdir()
    text = source(m,n,expression)
    apps = [build(cli,folder/tag,text,[f'readings: [{m} {n}]'])
            for cli,tag in [(args.before,'old'),(args.after,'new')]]
    metas = [read(app.parent/'app.project/entry.metadata.json') for app in apps]
    plans = [[d['placement'] for phase in meta['numeric_phases']
              for d in phase['direct_private_maps']] for meta in metas]
    print(label,m,n,plans,allowed,flush=True)
    check(('row-broadcast' in plans[1]) == allowed and 'row-broadcast' not in plans[0],
          ('selection',label))
    record = dict(placements=plans, apps=list(map(sha,apps)), shape=[m,n],
                  source=sha(folder/'new/experiment.mec'),checks=[])
    path = folder/'input'
    for mode,passes,r,c in [('first',3,1,1), ('middle',2,m//2,n//2),
                            ('last',3,m,n), ('skip',0,m+1,n+1), ('signed',2,2,3),
                            ('span',1,m+1,n+1), ('overflow',2,2,3), ('shape',1,1,1)]:
        values = [((i*19+i//7)%43-21)/32 for i in range(m*n)]
        if mode == 'signed':
            values = [0.0 if i%3 == 0 else -0.0 for i in range(m*n)]
        if mode == 'overflow':
            values[0], values[n+2] = 2.0**1023, -(2.0**1023)
        scalars = {'count':passes, 'ref-row':r, 'ref-column':c}
        def encode(name):
            if name in scalars:
                return f'{name} {scalars[name]}\n'
            check(name == 'readings', name)
            return f"{name} {m+int(mode=='shape')} {n} " + ' '.join(map(str,values))+'\n'
        path.write_text(''.join(map(encode, ports(metas[1]))))
        def invoke(app, lane):
            return subprocess.run([app,path,lane,'0'],env=h['ENV'],capture_output=True)
        old = invoke(apps[0],'entry')
        for lane in ('entry','whole'):
            new = invoke(apps[1],lane)
            check((old.returncode,old.stdout)==(new.returncode,new.stdout),
                  (mode,lane,old.stderr[-300:],new.stderr[-300:]))
        if mode == 'shape':
            check(old.returncode != 0, 'wrong geometry accepted')
        if mode == 'span' and ('anchor' in expression or 'channel' in expression):
            check(old.returncode != 0, 'invalid captured offset accepted')
        if mode not in ('span','shape','overflow'):
            check(old.returncode==0,(mode,old.stderr[-300:]))
            a = [values[i*n:(i+1)*n] for i in range(m)]
            for k in range(passes):
                a = [[cell(a,i,j,r-1,c-1,k) for j in range(n)] for i in range(m)]
            words = iter(old.stdout.split())
            check([int(next(words)),int(next(words))]==[m,n],'shape')
            for i,row in enumerate(a):
                for j,x in enumerate(row):
                    check(struct.pack('d',float(next(words))) == struct.pack('d',x),
                          ('simultaneous update',mode,i,j))
            check(next(words,None) is None,'length')
        record['checks'].append(dict(mode=mode,status=old.returncode,input=sha(path),
                                     output=hashlib.sha256(old.stdout).hexdigest()))
    return record


if __name__ == '__main__':
    p = argparse.ArgumentParser()
    for key in ('before','after','out'):
        p.add_argument('--'+key,type=Path,required=True)
    args = p.parse_args()
    with tempfile.TemporaryDirectory() as tmp:
        result = [run(args,Path(tmp)/str(i),*case) for i,case in enumerate(trials())]
    h['write'](args.out,result)
