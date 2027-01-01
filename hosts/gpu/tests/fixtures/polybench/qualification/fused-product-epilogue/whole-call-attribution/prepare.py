from pathlib import Path
import subprocess,json,hashlib,shutil,os
D=Path(__file__).resolve().parent
M=D.parent/"automatic-product-epilogues/measurement/uniform"
C=D.parent/"automatic-matrix-storage/gemm-control/qualified"
def hash(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def write(p,s):p.write_text(s)
def run(cmd,p):subprocess.run(cmd,cwd=p,check=True,stdout=subprocess.DEVNULL)
csrc=C/"upstream/linear-algebra/blas/gemm"
flags=json.loads((C/"qualification.json").read_text())["compiler_flags"]
run(["clang",*flags,"-I",str(csrc),"-I",str(C/"upstream/utilities"),"-c","bridge.c","-o","bridge.o"],D)
for arm in ('previous','candidate'):
    src=M/('gemm-'+arm)/'original'
    for typ in ('split','batch'):
        out=D/(arm+'-'+typ);out.mkdir()
        for n in ['main.rs','entry.o','packets.rs','allocation_probe.rs']:
            shutil.copyfile(src/n,out/n)
        (out/'compact_runtime').symlink_to(src/'compact_runtime',target_is_directory=True)
        s=(src/'automatic.rs').read_text()
        if typ=='split':
            s=s.replace('let status = allocations.track(|| unsafe {','let entered = timed.then(Instant::now);\n    let status = allocations.track(|| unsafe {',1)
            s=s.replace('let compute = seconds(start);','let finished = timed.then(Instant::now);\n    let compute = finished.zip(start).map(|(end,start)| end-start).unwrap_or_default();',1)
            s=s.replace('println!("sample {:.17e}", (compute + cleanup).as_secs_f64());',
            'println!("stages {} {} {}", (entered.unwrap()-start.unwrap()).as_nanos(),(finished.unwrap()-entered.unwrap()).as_nanos(),cleanup.as_nanos());\n        println!("sample {:.17e}", (compute + cleanup).as_secs_f64());')
            assert 'println!("stages' in s
        else:
            meta=json.loads((src/'entry.metadata.json').read_text())
            mats=[bytes.fromhex(r['name'].split('-')[-1]).decode() for r in meta['inputs'] if 'array_element' in r['type']['kind']]
            inp=json.loads((src/'inputs.json').read_text())
            assert {mats.index(n) for n in 'ABC'}=={0,1,2}
            write(out/'diag_ports.rs','\n'.join([f'const PORT_{n}:usize={mats.index(n)};' for n in 'ABC']+[f'const {n.upper()}:f64={inp[n]};' for n in ('alpha','beta')]))
            s+='\n'+(D/'batch.rs').read_text()
            s=s.replace('let args: Vec<_> = std::env::args().skip(1).collect();',
            'let args: Vec<_> = std::env::args().skip(1).collect();\n  if args[0]=="batch" {batch(&args[1]);return;}')
        write(out/'automatic.rs',s)
        args=json.loads((src.parent/'qualification.json').read_text())['forms']['original']['score_link'][:]
        assert args[-1]=='score'
        args[-1]='worker'
        if typ=='batch': args[1:1]=['-C',f'link-arg={D}/bridge.o']
        if typ=='batch' and arm=='candidate':
            args[1:1]=['--cfg','direct_output']
        run(args,out)
        write(out/'build.json',json.dumps({'link':args,'object':hash(out/'entry.o'),'binary':hash(out/'worker'),'automatic':hash(out/'automatic.rs'),'packets':hash(out/'packets.rs'),'original_host':hash(src/'automatic.rs')}))
