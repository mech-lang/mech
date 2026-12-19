"""Public compact tests for ordered product panels and incomplete rectangles."""
import argparse
import hashlib
from pathlib import Path
import struct
import subprocess
import tempfile

from scale_build import ports
from scale_run import check, h, read, sha
from test_staged_reductions import build


def trial(args, folder, m, k, n, formula, fixed, expected):
    folder.mkdir()
    def ty(r,c):
        return f'<[f64]:{r},{c}>' if fixed else '<[f64]>'
    text = f"""basis := sensors{ty(m,k)}
transform := channels{ty(k,n)}
response := basis ** transform
"""
    if formula == 'difference':
        text += f"baseline{ty(m,n)} - response * gain<f64>\n"
    elif formula == 'normalize':
        text += f"(response + baseline{ty(m,n)}) / gain<f64>\n"
    else:
        text += "gain<f64> * response\n"
    shapes = {'sensors':[m,k], 'channels':[k,n], 'baseline':[m,n]}
    dims = [f'{key}: [{r} {c}]' for key,(r,c) in shapes.items() if key in text]
    apps = [build(cli,folder/tag,text,[] if fixed else dims)
            for cli,tag in [(args.before,'old'),(args.after,'new')]]
    metas = [read(app.parent/'app.project/entry.metadata.json') for app in apps]
    def schedule(meta):
        return meta.get('automatic_matrix_storage',{}).get('ordered_epilogue_panels')
    plans = list(map(schedule,metas))
    print(m,k,n,formula,fixed,expected,plans,flush=True)
    check(not plans[0] and bool(plans[1])==expected, 'selection')
    if expected:
        check(len(plans[1]['steps'])==1,'multiple panels')
    rec = dict(apps=list(map(sha,apps)),shape=[m,k,n],formula=formula,declared=fixed,
               plans=plans,source=sha(folder/'new/experiment.mec'),checks=[])
    path = folder/'input'
    for mode in ('regular','negative-zero','overflow','wrong-inner'):
        inputs = {}
        gain = 0.625
        def encode(key):
            if key == 'gain':
                return f'{key} {gain}\n'
            r,c = shapes[key]
            if key=='channels' and mode=='wrong-inner':
                r += 1
            a = [((i*41+len(key)*7)%127-63)/31 for i in range(r*c)]
            if mode=='negative-zero':
                a = [(-0.0 if i%2 else 0.0) for i in range(r*c)]
            if mode=='overflow':
                a[0] = 2.0**1023
            inputs[key] = a
            return f'{key} {r} {c} ' + ' '.join(map(str,a))+'\n'
        path.write_text(''.join(map(encode, ports(metas[1]))))
        def run(app,lane):
            return subprocess.run([app,path,lane,'0'],env=h['ENV'],capture_output=True)
        old = run(apps[0],'entry')
        for lane in ('entry','whole'):
            new = run(apps[1],lane)
            check((old.returncode,old.stdout)==(new.returncode,new.stdout),
                  (mode,lane,old.stderr[-250:],new.stderr[-250:]))
        if mode=='wrong-inner':
            check(old.returncode!=0,'wrong reduction length')
        if mode in ('regular','negative-zero'):
            check(old.returncode==0,old.stderr[-300:])
            words = iter(old.stdout.split())
            check([int(next(words)),int(next(words))]==[m,n], 'result shape')
            for i in range(m):
                for j in range(n):
                    value = 0.0
                    for t in range(k):
                        value += inputs['sensors'][i*k+t]*inputs['channels'][t*n+j]
                    if formula == 'difference':
                        value = inputs['baseline'][i*n+j]-value*gain
                    elif formula == 'normalize':
                        value = (value+inputs['baseline'][i*n+j])/gain
                    else:
                        value = gain*value
                    check(struct.pack('d',float(next(words)))==struct.pack('d',value),
                          (mode,'ordered dot',i,j))
            check(next(words,None) is None,'trailing cells')
        rec['checks'].append(dict(mode=mode,input=sha(path),status=old.returncode,
                                  output=hashlib.sha256(old.stdout).hexdigest()))
    return rec


if __name__ == '__main__':
    p = argparse.ArgumentParser()
    for key in ('before','after','out'):
        p.add_argument('--'+key,type=Path,required=True)
    args = p.parse_args()
    cases = [(5,9,11,'difference',False,True), (9,13,16,'scale',True,True),
             (8,1,8,'normalize',False,True), (29,39,45,'difference',True,True),
             (47,33,14,'scale',False,True), (7,5,9,'normalize',True,True),
             (3,71,34,'scale',False,False), (30,53,7,'difference',True,False)]
    with tempfile.TemporaryDirectory() as tmp:
        records = [trial(args,Path(tmp)/str(i),*case) for i,case in enumerate(cases)]
    h['write'](args.out,records)
