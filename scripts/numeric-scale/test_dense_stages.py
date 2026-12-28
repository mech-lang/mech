"""Exercise shape propagation through ordinary public compact matrix products."""
import argparse
import hashlib
from pathlib import Path
import struct
import subprocess
import tempfile

from scale_build import ports
from scale_run import check, h, read, sha
from test_staged_reductions import build


def project(tree, data):
    """Independent, ordered scalar reference. Retain the indicated parenthesization."""
    if isinstance(tree, int):
        return data[tree]
    left = project(tree[0],data)
    right = project(tree[1],data)
    def dot(row,column):
        total = 0.0
        for i, scalar in enumerate(row):
            total += scalar * right[i][column]
        return total
    return [[dot(row,j) for j in range(len(right[0]))] for row in left]


def trial(args, folder, dims, tree, declared, expected):
    folder.mkdir()
    names = ['observations','rotation','basis','response','calibration'][:len(dims)-1]
    shapes = dict(zip(names,zip(dims,dims[1:])))
    config = [f'{key}: [{m} {n}]' for key,(m,n) in shapes.items()]
    def expr(t):
        if isinstance(t,int):
            key = names[t]
            m,n = shapes[key]
            return key + (f'<[f64]:{m},{n}>' if declared else '<[f64]>')
        return '('+expr(t[0])+' ** '+expr(t[1])+')'
    code = expr(tree)[1:-1]+'\n'
    apps = [build(cli,folder/tag,code,[] if declared else config)
            for cli,tag in [(args.before,'old'),(args.after,'new')]]
    metas = [read(app.parent/'app.project/entry.metadata.json') for app in apps]
    stages = [m.get('automatic_matrix_storage',{}).get('fixed_dense_stages',[]) for m in metas]
    print(dims,tree,declared,stages,flush=True)
    if args.prefetch:
        check(stages[0]==stages[1], 'changed mathematical schedule')
        selected = [m.get('automatic_matrix_storage',{}).get('prefetch_borrowed_operands',False)
                    for m in metas]
        check(not selected[0] and selected[1]==(sha(apps[0])!=sha(apps[1])), 'hint selection')
    else:
        check(not stages[0], 'unexpected preexisting specialization')
    check(len(stages[1])==expected, 'selection')
    rec = dict(apps=list(map(sha,apps)),dimensions=dims,tree=tree,declared=declared,
               stages=stages,source=sha(folder/'new/experiment.mec'),checks=[])
    if args.prefetch:
        rec['hints'] = selected
    path = folder/'input'
    for mode in ('regular','negative-zero','overflow','wrong-inner','other-rectangle'):
        data = {}
        def encode(key):
            k = names.index(key)
            r,c = shapes[key]
            if k==1 and mode=='wrong-inner':
                r += 1
            if mode=='other-rectangle':
                r,c = r+1,c+1
            a = [((i*41+13*k+17)%127-63)/31 for i in range(r*c)]
            if mode=='negative-zero':
                a = [(-0.0 if i%2 else 0.0) for i in range(r*c)]
            if mode=='overflow':
                a[0] = 2.0**1023
            data[k] = [a[i:i+c] for i in range(0,r*c,c)]
            return f'{key} {r} {c} ' + ' '.join(map(str,a))+'\n'
        path.write_text(''.join(map(encode, ports(metas[1]))))
        def run(app,lane):
            return subprocess.run([app,path,lane,'0'],env=h['ENV'],capture_output=True)
        old = run(apps[0],'entry')
        for lane in ('entry','whole'):
            new = run(apps[1],lane)
            check((old.returncode,old.stdout)==(new.returncode,new.stdout),
                  (mode,lane,old.stderr[-300:],new.stderr[-300:]))
        if mode=='wrong-inner':
            check(old.returncode!=0,'malformed span admitted')
        if mode in ('regular','negative-zero') or (mode=='other-rectangle' and old.returncode==0):
            check(old.returncode==0,old.stderr[-300:])
            words = iter(old.stdout.split())
            reference = project(tree,data)
            check([int(next(words)),int(next(words))]==[len(reference),len(reference[0])],'shape')
            for row in reference:
                for value in row:
                    check(struct.pack('d',float(next(words)))==struct.pack('d',value),
                          (mode,'ordered dot'))
            check(next(words,None) is None,'trailing cells')
        rec['checks'].append(dict(mode=mode,input=sha(path),status=old.returncode,
                                  output=hashlib.sha256(old.stdout).hexdigest()))
    return rec


if __name__ == '__main__':
    p = argparse.ArgumentParser()
    for key in ('before','after','out'):
        p.add_argument('--'+key,type=Path,required=True)
    p.add_argument('--prefetch',action='store_true')
    args = p.parse_args()
    cases = [
        ([10,9,8,10], ((0,1),2), False, 2),
        ([14,12,5,8], (0,(1,2)), True, 2),
        ([12,13,14,11,16], ((0,1),(2,3)), False, 3),
        ([8,7,9,12], ((0,1),2), True, 1),
        ([6,7,8,6,12], (((0,1),2),3), False, 3),
        ([12,3,8,13,10,6], (((0,1),2),(3,4)), True, 2),
        ([5,9,10,16], ((0,1),2), False, 0),
        ([12,11,9,15], ((0,1),2), True, 0),
    ]
    with tempfile.TemporaryDirectory() as tmp:
        records = [trial(args,Path(tmp)/str(i),*case) for i,case in enumerate(cases)]
    if args.prefetch:
        check({r['hints'][1] for r in records}=={True,False}, 'require hinted and unhinted programs')
    h['write'](args.out,records)
