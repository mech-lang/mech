"""Exercise proved constant rectangles without a stencil, sweep or recurrence."""
import argparse
import hashlib
from pathlib import Path
import struct
import subprocess
import tempfile

from row_profile import check, h, library, sha, trace


def trial(folder,lib,cli,old,shape,limits,computed=False):
    rows,cols = shape
    first,last,left,right = limits
    condition = f'row >= {first}u64 && row <= {last}u64 && col >= {left}u64 && col <= {right}u64'
    expression = 'matrix[row,col] + 3.25' if computed else '3.25'
    program = f"""matrix := grid<[f64]:{rows},{cols}>
[[(({condition})? | true => {expression} | false => matrix[row,col]) | row <- 1u64..={rows}u64]' | col <- 1u64..={cols}u64]
"""
    folder.mkdir()
    source,config,values = (folder/name for name in ('patch.mec','dims.mcfg','input'))
    source.write_text(program)
    config.write_text('config := {build: {matrix-shapes: {grid: [%d %d]}}}\n' % (rows,cols))
    data = [-0.0 if i%23==0 else (i%37-11)/8 for i in range(rows*cols)]
    values.write_text(f'grid {rows} {cols} '+' '.join(map(str,data))+'\n')
    expected = data.copy()
    for y in range(first-1,last):
        for x in range(left-1,right):
            i=y*cols+x
            expected[i] = data[i]+3.25 if computed else 3.25
    rec = dict(shape=shape,limits=limits,computed=computed,source=sha(source),input=sha(values))
    for key,compiler in [('before',old),('after',cli)]:
        app = folder/key
        result = subprocess.run([compiler,'--config',config,'build','--backend','compact','--keep-project',
                                 '--name','test-numeric','--profile','release','--out',app,source],
                                cwd=folder,env=h['ENV'],capture_output=True,text=True)
        check(result.returncode==0,result.stderr[-500:])
        out = subprocess.check_output([app,values])
        traced,moves = trace(app,values,lib)
        check(out==traced,'trace changed output')
        fields = out.split()
        check([int(v) for v in fields[:2]]==list(shape) and len(fields)==2+len(data),'bad shape')
        for value,reference in zip(fields[2:],expected):
            check(struct.pack('d',float(value))==struct.pack('d',reference),'changed bits')
        rec[key] = dict(app=sha(app),output=hashlib.sha256(out).hexdigest(),moves=moves)
    check(rec['before']['output']==rec['after']['output'],'different outputs')
    if not computed:
        check(not rec['before']['moves'] and
              [(m['calls'],m['bytes']) for m in rec['after']['moves']]==[(1,8*rows*cols)],
              ('literal copy path',rec))
    else:
        check(rec['before']['app']==rec['after']['app'],'computed patch changed')
    return rec


if __name__=='__main__':
    p=argparse.ArgumentParser()
    for k in ('before','after','out'):
        p.add_argument('--'+k,type=Path,required=True)
    a=p.parse_args()
    with tempfile.TemporaryDirectory() as directory:
        d=Path(directory)
        lib=library(d)
        records=[]
        for i,case in enumerate([((13,97),(2,10,5,89)),((7,41),(3,6,1,41)),
                                 ((73,9),(2,72,3,3)),((11,83),(6,6,4,82)),
                                 ((13,97),(2,10,5,89),True)]):
            records.append(trial(d/str(i),lib,a.after,a.before,*case))
            print(case,'verified',flush=True)
        h['write'](a.out,records)
