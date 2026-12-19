"""Public compact CLI regression tests for simultaneous neighbour reads on a wide row."""
import argparse
from collections import Counter
import hashlib
from pathlib import Path
import struct
import subprocess
import tempfile

from row_profile import check, h, library, sha, trace


def build(cli, folder, r, c, kind):
    folder.mkdir(parents=True)
    shape = f'{r},{c}'
    bank = f'grid<[f64]:{shape}>'
    if kind != 'borrowed':
        bank += ' * factor<f64>'
    # A left-to-right overwrite would read already modified values here.
    program = f"""bank := {bank}
output := [[((row == selected<u64> && col > 2u64)? | true => (bank[row,col - 1u64] + bank[row,col]) / scale<f64> | false => bank[row,col]) | row <- 1u64..={r}u64]' | col <- 1u64..={c}u64]
output{" + bank" if kind=="live" else ""}
"""
    source = folder/'blend.mec'
    source.write_text(program)
    config = folder/'shape.mcfg'
    config.write_text('config := {build: {matrix-shapes: {grid: [%d %d]}}}\n' % (r,c))
    app = folder/'app'
    subprocess.run([cli,'--config',config,'build','--backend','compact','--keep-project',
                    '--name','test-numeric','--profile','release','--out',app,source],
                   cwd=folder,env=h['ENV'],capture_output=True,check=True)
    return app


def one(d,lib,args,r,c,kind):
    folder = d/f'{r}-{c}-{kind}'
    old,new = [build(cli,folder/sub,r,c,kind)
               for cli,sub in ((args.before,'old'),(args.after,'new'))]
    values = folder/'values'
    cells = [-0.0 if i%31 in (0,1) else ((i*11)%43-22)/8 for i in range(r*c)]
    factor = 1.0 if kind=='borrowed' else 1.25
    record = dict(rows=r,columns=c,kind=kind,before=sha(old),after=sha(new),checks=[])
    probes = [(1,2),(r//2,2),(r,2),(0,2),(r+1,2),(r,0)] if kind=='private' else [(2,2)]
    for selected,scale in probes:
        text = f'grid {r} {c} '+' '.join(map(str,cells))+f'\nselected {selected}\nscale {scale}\n'
        if kind!='borrowed':
            text += f'factor {factor}\n'
        values.write_text(text)
        original = subprocess.check_output([old,values])
        output = subprocess.check_output([new,values])
        traced,moves = trace(new,values,lib)
        check(original==output==traced,'changed result or replay')
        if scale:
            initial = [x*factor for x in cells]
            expected = initial.copy()
            if 1<=selected<=r:
                first = (selected-1)*c
                for i in range(first+2,first+c):
                    expected[i] = (initial[i-1]+initial[i])/scale
            if kind=='live':
                expected = [a+b for a,b in zip(expected,initial)]
            tokens = output.split()
            check(list(map(int,tokens[:2]))==[r,c] and len(tokens)==2+r*c,'bad shape')
            for a,b in zip(tokens[2:],expected):
                check(struct.pack('d',float(a))==struct.pack('d',b),'wrong cell or signed zero')
        else:
            check(b'inf' in output,'nonfinite test did not exercise checked retry')
        sizes = Counter()
        for move in moves:
            sizes[move['bytes']] += move['calls']
        staged = kind=='private' and 1<=selected<=r and scale!=0 and c*8<=16384
        check(sizes[8*c]==int(staged),('unexpected row copies',kind,r,c,selected,scale,sizes))
        check(sizes[8*r*c]>=int(not staged) and (not staged or not sizes[8*r*c]),
              ('unexpected matrix copies',kind,r,c,selected,scale,sizes))
        record['checks'].append(dict(selected=selected,scale=scale,moves=moves,
                                     output=hashlib.sha256(output).hexdigest()))
    values.write_text(text.replace(f'grid {r} ',f'grid {r+1} '))
    failures = [subprocess.run([app,values],capture_output=True) for app in (old,new)]
    check(all(cp.returncode!=0 and b'invalid shape' in cp.stderr for cp in failures),'shape accepted')
    record['invalid_shape_rejected'] = True
    return record


if __name__=='__main__':
    p = argparse.ArgumentParser()
    for name in ('before','after','out'):
        p.add_argument('--'+name,type=Path,required=True)
    args = p.parse_args()
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        lib = library(root)
        rows = []
        for r,c,kind in [(9,273,'private'),(37,76,'private'),(2,2049,'private'),
                         (9,273,'live'),(9,273,'borrowed')]:
            rows.append(one(root,lib,args,r,c,kind))
            print(r,c,kind,'passed',flush=True)
        h['write'](args.out,rows)
