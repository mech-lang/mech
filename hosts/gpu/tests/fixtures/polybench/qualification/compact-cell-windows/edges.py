"""Exercise the linked compact compiler on a generic rectangular sweep. No timed calls."""
from pathlib import Path
import hashlib, json, os, shutil, struct, subprocess, sys, tarfile
root = Path.cwd()
work = Path(__file__).resolve().parent
out = work / sys.argv[1]
out.mkdir()
driver = Path(sys.argv[2]).resolve()
with tarfile.open(work/"native-edges.tar.gz") as archive:
    host = archive.extractfile("edge-joined/original/main.rs").read()
rows, cols = 5, 7
source = """#Walk(a<[f64]:5,7>, row<u64>, start<u64>, last<u64>, divisor<f64>) => <[f64]:5,7>
  | :Sweep(a<[f64]:5,7>, i<u64>, j<u64>)
  | :Done(a<[f64]:5,7>).
#Walk(a,row,start,last,divisor) -> :Sweep(a,row,start)
  :Sweep(a,i,j)
    | j >= last -> :Done(a)
    | * -> {
        value := ((a[i - 1u64,j] + a[i,j - 1u64]) - a[i + 1u64,j + 1u64]) / divisor
        ~next := a
        next[i,j] = value
      } -> :Sweep(next,i,j + 1u64)
  :Done(a) => a.
#Walk(A<[f64]:5,7>, row<u64>, start<u64>, last<u64>, divisor<f64>)
"""
src=out/'walk.mec'
src.write_text(source)
u = lambda x: struct.unpack(">Q",struct.pack(">d",x))[0]
f = lambda x: struct.unpack(">d",struct.pack(">Q",x))[0]
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
standard=[u((i%8-3.75)*(i+1)) for i in range(rows*cols)]
special=[0x7ff8000000000005,0x7ff8000000000067,u(-0.),u(0.),u(float('inf')),u(-float('inf')),1]*5
trials=[("normal",3,2,7,0.75,standard),("early",1,2,4,0.75,standard),("underflow",0,2,4,0.75,standard),
        ("column-zero",3,0,3,0.75,standard),("late",3,2,8,0.75,standard),("last-row",5,3,4,0.75,standard),
        ("max",2**64-1,2,4,0.75,standard),("empty",0,7,7,0.75,standard),("nan",2,2,7,1.,special),
        ("infinity",3,2,7,0.,standard),("retry",4,2,6,-1.5,standard)]
report={}
env={k:v for k,v in os.environ.items() if not k.startswith(("MECH_","LD_","DYLD_"))}
for form in ['original','decoded']:
    folder=out/form;folder.mkdir()
    inputs=folder/"inputs.json"
    args={"A":{"shape":[rows,cols],"values":[f(i) for i in standard]},"row":{"u64":3},"start":{"u64":2},"last":{"u64":7},"divisor":0.75}
    inputs.write_text(json.dumps(args))
    mode='emit-compact'+('-decoded' if form=='decoded' else '')
    obj=folder/'entry.o'
    with (folder/'emit.log').open('w') as log:
        subprocess.run([driver,src,inputs,'0',mode+'='+str(obj)],cwd=root,stdout=log,stderr=log,env=env,check=True)
    meta=json.loads((folder/'entry.metadata.json').read_bytes())
    ports=[(bytes.fromhex(x['name'].split('-')[-1]).decode(),x['input_offset']) for x in meta['inputs']]
    layout=[(at,rows if n=='A' else 0,cols if n=='A' else 0) for n,at in ports]
    (folder/'layout.rs').write_text(f'const INPUT_WORDS:usize={meta["input_words"]};\nconst OUTPUT_WORDS:usize={meta["output_words"]};\nconst INPUTS:&[(usize,usize,usize)]=&{layout};\nconst OUTPUTS:&[(usize,usize,usize)]=&[(0,{rows},{cols})];\n')
    (folder/'main.rs').write_bytes(host);shutil.copytree(root/'hosts/gpu/src/native_artifact/compact_runtime',folder/'compact_runtime')
    with (folder/'link.log').open('w') as log:
        subprocess.run(['rustc','--edition=2024','-C','opt-level=3','-C','panic=abort','-C','link-arg=entry.o','main.rs','-o','worker'],cwd=folder,stdout=log,stderr=log,check=True)
    lines=[]
    for name,row,first,last,div,words in trials:
        vals={'row':row,'start':first,'last':last,'divisor':u(div)}
        lines.append(' '.join([name,*(' '.join(['-1',*(f'{x:x}' for x in words)]) if n=='A' else f'{vals[n]:x}' for n,_ in ports)]))
    (folder/'trials.stdin').write_text('\n'.join(lines)+'\n')
    for tag,limits in [('ordinary',[]),('bounded',['0','0']),('sufficient',[str(rows*cols*8),'1'])]:
        proc=subprocess.run([folder/'worker',*limits],input=(folder/'trials.stdin').read_bytes(),capture_output=True,check=True)
        (folder/(tag+'.stdout')).write_bytes(proc.stdout)
        outputs={l.split()[1]:l.split()[4:] for l in proc.stdout.decode().splitlines() if l.startswith('out ')}
        if tag=='ordinary':
            for name,row,first,last,div,words in trials:
                if name not in ['normal','empty','retry']:
                    continue
                expected=[f(w) for w in words]
                for j in range(first,last):
                    get=lambda r,c:expected[(r-1)*cols+c-1]
                    expected[(row-1)*cols+j-1]=((get(row-1,j)+get(row,j-1))-get(row+1,j+1))/div
                assert list(map(u,expected))==[int(v,16) for v in outputs[name]],name
            assert set(outputs)=={'empty','normal','retry','nan','infinity'},list(outputs)
    report[form]={'object':sha(obj),'trial_hashes':{g:sha(folder/(g+'.stdout')) for g in ['ordinary','bounded','sufficient']}, 'cell_windows':[z.get('cell_windows',[]) for z in meta['numeric_phases']]}
assert report['original']['trial_hashes']==report['decoded']['trial_hashes']
(out/'report.json').write_text(json.dumps(report,indent=2)+'\n')
print(report)
