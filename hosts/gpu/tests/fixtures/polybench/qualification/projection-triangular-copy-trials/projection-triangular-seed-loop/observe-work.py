import json,os
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import shutil,subprocess,sys
from common import BASE,FIXTURE,REPO,read,sha,valid,write
sys.path.insert(0,str(REPO/"scripts"))
qualify=__import__("qualify-polybench-compact-call")

root=Path.cwd()
role=sys.argv[1]
arm=read(BASE if role=="A" else root/"qualified/arm/arm.json")
runtime=REPO/"hosts/gpu/src/native_artifact/compact_runtime"
def extract(job):
    name,form=job
    answer=arm
    actor=answer["inventory"]["cases"][name][form]
    source=FIXTURE/(name+".mec")
    files=valid(actor["object"]).parent
    driver=valid(answer["inventory"]["compiler"])
    folder=root/(role+"-work")/name/form
    folder.mkdir(parents=True)
    mode = "emit-compact-work" if form == "original" else "emit-compact-work-decoded"
    obj=folder/"entry.o"
    env={k:v for k,v in os.environ.items() if not k.startswith(("MECH_","LD_","DYLD_"))}
    env["MECH_COMPACT_SOURCE_WORK"]="1"
    run=subprocess.run([driver,source,files/"inputs.json","0",mode+"="+str(obj)],
                       env=env,cwd=REPO,capture_output=True,check=True)
    assert json.loads(run.stdout)["status"]=="ok"
    (folder/"emit.log").write_bytes(run.stderr)
    main=(files/"main.rs").read_text()
    old="let status = unsafe { mech_compact_closed_v2(context, input, destination) };"
    assert main.count(old)==1
    main=main.replace("let context = (heap as *mut Heap).cast();","let context: *mut c_void = (heap as *mut Heap).cast();").replace("mod compact_runtime;",
        'mod compact_runtime;\n#[path = "compact_runtime/work_diagnostic.rs"]\nmod work_diagnostic;').replace(old,'''
    let (status, work) = work_diagnostic::collect(heap, |heap| {
        let context = (heap as *mut Heap).cast();
        unsafe { mech_compact_closed_v2(context, input, destination) }
    });
    for (site, row) in work {
        eprintln!("source-work {label} {site:?} {row:?}");
    }
    ''')
    (folder/"main.rs").write_text(main)
    shutil.copy2(files/"packets.rs",folder/"packets.rs")
    shutil.copytree(runtime,folder/"compact_runtime")
    cmd=["rustc","--edition=2024","-C","opt-level=3","-C","panic=abort",
         "-C","link-arg=entry.o","main.rs","-o","worker"]
    subprocess.run(qualify.compact_runtime_link(cmd,obj),cwd=folder,check=True)
    run=subprocess.run([folder/"worker"],cwd=folder,capture_output=True,check=True)
    stdout=run.stdout.decode()
    assert not any(row.startswith("sample ") for row in stdout.splitlines())
    (folder/"run.stdout").write_bytes(run.stdout)
    (folder/"run.stderr").write_bytes(run.stderr)
    result={k:[row for row in stdout.splitlines() if row.startswith(k)] for k in ("call","verified","storage")}
    assert result["call"]==["call warm 0 0","call actual 0 0"] and len(result["verified"])==2
    value_rows=[row for row in stdout.splitlines() if row.startswith(("word ","shape "))]
    actual=[row for row in (files/"call.stdout").read_text().splitlines()
                 if row.startswith(("word ","shape "))]
    assert value_rows==actual,len(value_rows)
    record={"objects":{"observed":sha(obj),"scored":actor["object"]["sha256"]},
            "full_liveout_transcript_matches":True,"run":result,
            "trace":run.stderr.decode().splitlines(),"timing_observations":0}
    print(name,form,result["storage"],flush=True)
    return name+"/"+form,record

jobs=[(name,form) for name in ['gramschmidt'] for form in ("original","decoded")]
with ThreadPoolExecutor(max_workers=2) as executor:
    output=dict(executor.map(extract,jobs))
write(root/(role+"-work.json"),output)
