"""Instrument complete-call boundaries on frozen ELLPACK variants."""
from pathlib import Path
from random import Random
from statistics import median
from check_sparse_placement import PAGE, entry_address, worker
from profile_radix_hot_paths import OBJDUMP
from recover_workers import ROOT, digest, read, write, expected, outputs, run
import json, re, shutil, subprocess, sys

compiler=sys.argv[1]
measurement=Path(sys.argv[2])
root=Path(compiler+"-ellpack-boundary-profile").resolve()
assert not root.exists()
root.mkdir()
records=read(measurement/"plan.json")["actors"]["whole"]
control=read(ROOT/"recovered-c-frozen/qualification.json")
benchmarks=[f"ellpack/{size}" for size in ('small','stock','large')]
fields=("binding","native","cleanup","total")

def machine_words(binary,symbol):
    text=subprocess.check_output([OBJDUMP,"-d","--disassemble-symbols="+symbol,binary],text=True)
    words=re.findall(r"(?m)^[ \t]*[a-f0-9]+:[ \t]+([a-f0-9]{8})[ \t]+(\S+)",text)
    limit=max(i for i,(_,op) in enumerate(words) if op.startswith("ret"))+1
    return [word for word,_ in words[:limit]]

def instrument(case):
    folder=root/case
    folder.mkdir(parents=True)
    ref=ROOT/"cases"/case
    fixture=expected(case)
    source=Path(compiler+"-qualified",case,"original")
    orig=records[case]["A"]
    original_binary=Path(orig["path"],orig["binary"])
    assert digest(original_binary)==orig["binary_sha256"]
    assert digest(source/"entry.o")==digest(original_binary.parent/"entry.o")
    template=folder/"rust-source"
    for name in ("entry.o","whole.rs","whole-link.json","packets.rs"):
        template.mkdir(exist_ok=True)
        shutil.copyfile(source/name,template/name)
    shutil.copytree(source/"compact_runtime",template/"compact_runtime")
    file=template/"whole.rs"
    text=file.read_text()
    begin='    let status = unsafe {\n        active_entry(\n            (&mut heap as *mut Heap'
    done='        println!("sample {:.17e}", (compute + clock.elapsed()).as_secs_f64());'
    assert text.count(begin)==text.count(done)==1
    text=text.replace(begin,'    let binding = start.map(|clock| clock.elapsed()).unwrap_or_default();\n'+begin)
    text=text.replace(done,'''        let cleanup = clock.elapsed();
        println!("sample {:.17e}", (compute + cleanup).as_secs_f64());
        println!("stages {} {} {}", binding.as_nanos(), (compute - binding).as_nanos(), cleanup.as_nanos());''')
    file.write_text(text)
    mech=worker(template,'Mech','whole',entry_address(original_binary)%PAGE,folder/"mech",fixture,digest(source/"entry.o"))
    assert mech["output_sha256"]==orig["output_sha256"]
    assert machine_words(Path(mech["path"],mech["binary"]),"_.Lfn6")==machine_words(original_binary,"_.Lfn6")

    c=folder/"c"
    c.mkdir()
    text=(ref/"adapter.c").read_text()
    a='    if (whole) work = make_workspace();'
    b='    uint64_t elapsed = timed ? now() - start : 0;'
    f='    if (timed && whole) elapsed += now() - start_release;'
    assert text.count(a)==text.count(b)==text.count(f)==1
    text=text.replace(a,a+'\n    const uint64_t ready = timed ? now() : 0;\n    __asm__ volatile("" ::: "memory");')
    text=text.replace(b,'    const uint64_t done = timed ? now() : 0;\n    uint64_t elapsed = timed ? done - start : 0;')
    text=text.replace(f,'''    if (timed && whole) {
        const uint64_t release = now() - start_release;
        elapsed += release;
        fprintf(stderr,"stages %llu %llu %llu\\n",(unsigned long long)(ready - start),
                (unsigned long long)(done - ready),(unsigned long long)release);
    }''')
    (c/"adapter.c").write_text(text)
    cmd=read(ref/"c-worker-command.json")
    cmd=[str(ref/x) if x in ('spmv.c','local_support.c') else x for x in cmd]
    run(cmd,c,"clang")
    frozen=control[case]
    c_binary=Path(frozen["path"],frozen["binary"])
    assert digest(c_binary)==frozen["binary_sha256"]
    assert machine_words(c/"c-worker","_ellpack")==machine_words(c_binary,"_ellpack")
    return {"M":mech,"C":dict(path=str(c),binary="c-worker",binary_sha256=digest(c/"c-worker"),
        arguments=frozen["arguments"])}

def sample(kind, actor, fixture):
    cmds = ["./"+actor["binary"]]+(['whole',*actor["arguments"]] if kind=="C" else ["sample"])
    proc = subprocess.run(cmds,cwd=actor["path"],capture_output=True,text=True,check=True,timeout=180)
    if kind=="M":
        rows=proc.stdout.splitlines()
        [line]=[item for item in rows if item.startswith("stages ")]
        key,timed=outputs([item for item in rows if item!=line],fixture,timed=True)
        assert key==actor["output_sha256"]
    else:
        warm,measured=map(json.loads,proc.stdout.splitlines())
        assert warm["elapsed_ns"]==0 and warm["values"]==measured["values"]==fixture["expected"]
        timed=measured["elapsed_ns"]
        [line]=[item for item in proc.stderr.splitlines() if item.startswith("stages ")]
    parts=tuple(map(int,line.split()[1:]))
    assert len(parts)==3 and parts[1]>0 and abs(sum(parts)-timed)<1e-4
    return dict(zip(fields,(*parts,sum(parts)),strict=True))

actors={case:instrument(case) for case in benchmarks}
rng=Random(13914)
orders={case:["MC","CM"]*24 for case in actors}
for order in orders.values(): rng.shuffle(order)
path=root/"plan.json"
write(path,dict(comparator=read(measurement/"results.json")["baseline"],actors=actors,orders=orders))
cases={case:[] for case in actors}
fixture={case:expected(case) for case in actors}
with (root/"observations.jsonl").open('x') as out:
    for block in range(48):
        positions=list(actors)
        rng.shuffle(positions)
        for case in positions:
            order=orders[case][block]
            row={a:sample(a,actors[case][a],fixture[case]) for a in order}
            cases[case].append(row)
            print(json.dumps(dict(case=case,block=block,order=order,observations=row)),file=out,flush=True)
estimates={}
for case, samples in cases.items():
    out={}
    medians={role:{term:median(row[role][term] for row in samples) for term in fields} for role in ('M','C')}
    c_total=medians["C"]["total"]
    for term in fields:
        base=medians["C"][term]
        mech=medians["M"][term]
        out[term]=dict(ratio=(mech/base if base>0 else None),
                       excess_over_c_complete=(mech-base)/c_total,
                       within_c_complete=base/c_total)
    print(case,out,flush=True)
    estimates[case]=out
write(root/"results.json",dict(cases=estimates,plan_sha=digest(path),
    observations_sha=digest(root/"observations.jsonl")))
