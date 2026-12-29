"""Independent host attribution. Keeps the qualified object, normal wash, bindings and checks."""
from pathlib import Path
import json,sys,shutil,subprocess
from statistics import median
from recover_workers import digest,read,write,run
root=Path('register-spans-qualified/merge/small/original').resolve()
out=Path('register-spans-merge-call-parts').resolve()
obj=read(root/'entry.metadata.json')['object_sha256']
assert digest(root/'entry.o')==obj
if sys.argv[1]=='build':
 out.mkdir()
 for f in ['entry.o','packets.rs']:shutil.copyfile(root/f,out/f)
 shutil.copytree(root/'compact_runtime',out/'compact_runtime')
 src=(root/'whole.rs').read_text()
 start=src.index('fn whole(label:')
 head,main=src[:start],src[start:]
 main=main.replace('    let status = unsafe {','    let entered = Instant::now();\n    let status = unsafe {',1).replace('    let compute = start.map(|clock| clock.elapsed()).unwrap_or_default();','    let returned = Instant::now();',1)
 main=main.replace('        println!("sample {:.17e}", (compute + clock.elapsed()).as_secs_f64());','''        let cleaned = clock.elapsed();
        let a = entered.duration_since(start.unwrap()).as_nanos();
        let b = returned.duration_since(entered).as_nanos();
        println!("parts {} {} {}",a,b,cleaned.as_nanos());''')
 a=main.index('    for (array,');e=main.index('    whole("actual", &bindings, timed);',a)+len('    whole("actual", &bindings, timed);')
 main=main[:a]+'''    for _ in 0..96 {
        bindings.restore();
        whole("actual", &bindings, timed);
    }'''+main[e:]
 assert 'let returned = Instant::now()' in main and 'println!("parts' in main
 (out/'whole.rs').write_text(head+main)
 run(read(root/'whole-link.json'),out,'link')
else:
 assert digest(out/'entry.o')==obj
 lines=run(['./mech-whole','sample'],out,'profile').splitlines()
 assert len([s for s in lines if s.startswith("storage 2 8192 4096 0 8192")])==97
 rows=[list(map(int,s.split()[1:])) for s in lines if s.startswith("parts ")]
 assert len(rows)==96 and all(len(r)==3 and sum(r)>0 for r in rows)
 report=dict(object_sha256=obj,worker=digest(out/'mech-whole'),count=len(rows),samples=rows,
    medians={k:median(r[i]/sum(r) for r in rows) for i,k in enumerate(('setup','entry','cleanup'))},
    median_outer_share=median((r[0]+r[2])/sum(r) for r in rows))
 write(out/'profile.json', report)
 print(report["medians"],report["median_outer_share"])
