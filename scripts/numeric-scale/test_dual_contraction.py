"""Rectangular bidirectional linear maps with independently computed outputs."""
import argparse
import hashlib
from pathlib import Path
import struct
import subprocess
import tempfile

from scale_build import ports
from scale_run import check, h, read, sha
from test_staged_reductions import build


def check_pair(args, folder, m, n, bias, flip, banded):
    folder.mkdir()
    shapes = {'mapping':(m,n), 'state':(n,1), 'prices':(m,1)}
    forward, reverse = 'a ** state<[f64]>', "a' ** prices<[f64]>"
    if bias:
        shapes.update(correction=(m,1), tax=(n,1))
        forward = 'correction<[f64]> + '+forward
        reverse += ' + tax<[f64]>'
    outputs = [forward,reverse][::(-1 if flip else 1)]
    text = 'a := mapping<[f64]>\n(' + ', '.join(outputs) + ')\n'
    dims = [f'{name}: [{r} {c}]' for name,(r,c) in shapes.items()]
    apps = [build(cli,folder/tag,text,dims)
            for tag,cli in [('old',args.before),('new',args.after)]]
    metas = [read(app.parent/'app.project/entry.metadata.json') for app in apps]
    def placement(meta):
        if isinstance(meta,dict):
            if 'shared_product_band' in meta:
                return meta['shared_product_band']
            return next((v for part in meta.values() if (v:=placement(part))),None)
        if isinstance(meta,list):
            return next((v for part in meta if (v:=placement(part))),None)
    check(all(meta.get('shared_matrix_vector_products') for meta in metas),'shared product')
    old_plan,new_plan = map(placement,metas)
    print(m,n,bias,flip,banded,new_plan,flush=True)
    check(not old_plan and bool(new_plan)==banded, 'schedule')
    hashes = list(map(sha,apps))
    check((hashes[0]!=hashes[1])==banded, 'unexpected executable identity')
    rec = dict(shape=[m,n],bias=bias,flip=flip,band=new_plan,apps=hashes,checks=[],
               source=sha(folder/'new/experiment.mec'))
    path = folder/'input'
    for mode in ('regular','signed','malformed','overflow'):
        values = {}
        def encode(name):
            r,c = shapes[name]
            a = [((i*97+len(name)*13)%73-35)/29 for i in range(r*c)]
            if mode=='signed':
                a = [-0.0 if i%2 else 0.0 for i in range(r*c)]
            if mode=='overflow':
                a[0] = 2.0**1023
            if mode=='malformed' and name=='mapping':
                r -= 1
                a = a[:r*c]
            values[name] = a
            return f'{name} {r} {c} ' + ' '.join(map(str,a))+'\n'
        path.write_text(''.join(map(encode,ports(metas[1]))))
        def invoke(app,lane):
            return subprocess.run([app,path,lane,'0'],env=h['ENV'],capture_output=True)
        old = invoke(apps[0],'entry')
        for lane in ('entry','whole'):
            new = invoke(apps[1],lane)
            check((old.returncode,old.stdout)==(new.returncode,new.stdout),
                  (mode,lane,old.stderr[-250:],new.stderr[-250:]))
        if mode=='malformed':
            check(old.returncode!=0,'accepted invalid shape')
        if mode in ('regular','signed'):
            check(old.returncode==0,old.stderr[-300:])
            f, r = [0.0]*m, [0.0]*n
            for i in range(m):
                for j in range(n):
                    a = values['mapping'][i*n+j]
                    f[i] += a*values['state'][j]
                    r[j] += a*values['prices'][i]
            if bias:
                f = [b+x for b,x in zip(values['correction'],f)]
                r = [x+b for x,b in zip(r,values['tax'])]
            words = iter(old.stdout.split())
            for row in ([r,f] if flip else [f,r]):
                check([int(next(words)),int(next(words))]==[len(row),1],'vector shape')
                for i,x in enumerate(row):
                    check(struct.pack('d',float(next(words)))==struct.pack('d',x),
                          (mode,i,'ordered contraction'))
            check(next(words,None) is None,'trailing outputs')
        rec['checks'].append(dict(mode=mode,input=sha(path),status=old.returncode,
                                  output=hashlib.sha256(old.stdout).hexdigest()))
    return rec


if __name__ == '__main__':
    p = argparse.ArgumentParser()
    for key in ('before','after','out'):
        p.add_argument('--'+key,type=Path,required=True)
    args = p.parse_args()
    cases = [(362,70,False,False,True), (678,88,True,True,True),
             (512,120,True,False,True), (452,56,False,True,True),
             (13,90,False,False,False), (517,110,True,False,False),
             (470,71,False,True,False), (36,24,True,True,False)]
    with tempfile.TemporaryDirectory() as tmp:
        result = [check_pair(args,Path(tmp)/str(i),*case) for i,case in enumerate(cases)]
    h['write'](args.out,result)
