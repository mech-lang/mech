"""Untimed replay and allocation-denial checks of the exact Gram–Schmidt Objects."""
from pathlib import Path
import hashlib
import json
import shutil
import subprocess
import sys

here = Path(__file__).resolve().parent
repo = Path(sys.argv[1]).resolve()
base = here.parent / "rolling-row-carries/qualified/entry/gramschmidt"
candidate = Path(sys.argv[2]).resolve() / "gramschmidt"
out = here / "gram-replay"
out.mkdir()
cases = (here.parent / "gram-next/arithmetic-rollback/scenarios.input").read_text().splitlines()
assert [line.split(" ",1)[0] for line in cases] == ["finite","late-overflow","zero-norm","retry"]
shutil.copy2(here.parent / "gram-next/arithmetic-rollback/scenarios.input",out/"scenarios.input")
cases = cases[:-1] + [f"deny-{i} "+cases[0].split(" ",1)[1] for i in (1,2,3)] + cases[-1:]

def sha(p):
    return hashlib.sha256(p.read_bytes()).hexdigest()

def backup_layout(meta):
    dims = {"A":(20,30), "R":(30,30), "Q":(20,30), "n":(0,0)}
    inputs = [(bytes.fromhex(p["name"].split("-")[-1]).decode(),p["input_offset"]) for p in meta["inputs"]]
    assert [name for name,_ in inputs] == ["A","R","Q","n"]
    layout = [(offset,*dims[name]) for name,offset in inputs]
    return (f'const INPUT_WORDS:usize={meta["input_words"]};\nconst OUTPUT_WORDS:usize={meta["output_words"]};\n'
            f'const INPUTS:&[(usize,usize,usize)]=&{layout};\n'
            "const OUTPUTS:&[(usize,usize,usize)]=&[(0,20,30),(6,30,30),(12,20,30)];\n")

# Inject a single allocation denial before registration in the diagnostic
# runtime. The Object, input packet and production allocation body are intact.
fault = '''
std::thread_local! {
    static DIAGNOSTIC_DENIAL: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}
pub fn deny_diagnostic_allocation(at: usize) {
    DIAGNOSTIC_DENIAL.with(|next| next.set(at));
}
pub fn denied_diagnostic_allocation() -> bool {
    DIAGNOSTIC_DENIAL.with(|next| next.get() == 0)
}
'''
anchor = "    let result = unsafe { &mut *context }.allocate("
results = {}
for role, tree in (("A",base),("B",candidate)):
    for form in ("original","decoded"):
        original = tree/form
        obj = original/"entry.o"
        folder = out/role/form
        folder.mkdir(parents=True)
        meta=json.loads((original/"entry.metadata.json").read_text())
        (folder/"layout.rs").write_text(backup_layout(meta))
        (folder/"entry.o").write_bytes(obj.read_bytes())
        shutil.copytree(repo/"hosts/gpu/src/native_artifact/compact_runtime",folder/"compact_runtime")
        rt = folder/"compact_runtime/mod.rs"
        runtime = rt.read_text()
        begin = runtime.index("pub unsafe extern \"C\" fn mech_compact_allocate(")
        at = runtime.index(anchor,begin)
        runtime = runtime[:at] + '''    let deny = DIAGNOSTIC_DENIAL.with(|next| {
        let remaining = next.get();
        next.set(remaining.saturating_sub(1));
        remaining == 1
    });
    if deny { return ALLOCATION; }
''' + runtime[at:]
        rt.write_text(runtime+fault)
        host=(here/"host.rs").read_text().replace("        let mut input = [0; INPUT_WORDS];",'''        let denial = label.strip_prefix("deny-").map(|n| n.parse::<usize>().unwrap());
        if let Some(n) = denial { compact_runtime::deny_diagnostic_allocation(n); }
        let mut input = [0; INPUT_WORDS];''').replace("        println!(\"status {label}","""        if denial.is_some() { assert!(compact_runtime::denied_diagnostic_allocation()); }
        println!("status {label}""")
        (folder/"main.rs").write_text(host)
        subprocess.run(["rustc","--edition=2024","-C","opt-level=3","-C","panic=abort",
                        "-C","link-arg=entry.o","main.rs","-o","worker"],cwd=folder,check=True)
        selected = cases if role=="B" else [line for line in cases if not line.startswith("deny-")]
        packets = ("\n".join(selected)+"\n").encode()
        (folder/"trials.stdin").write_bytes(packets)
        run=subprocess.check_output([folder/"worker"],input=packets)
        (folder/"run.stdout").write_bytes(run)
        rows={}
        for line in run.decode().splitlines():
            key,label,*body=line.split()
            rows.setdefault(label,[]).append((key,body))
        for label,values in rows.items():
            assert values[0]==("status",["0","0"]), (role,form,label,values[0])
            payload=[fields[2:] for name,fields in values if name=="out"]
            assert list(map(len,payload))==[600,900,600]
            assert [(name,fields) for name,fields in values if name=="before-cleanup"]==[("before-cleanup",["0"])]
        output=lambda label:[v for k,v in rows[label] if k=="out"]
        assert output("finite")==output("retry")
        for label in rows:
            if label.startswith("deny-"):
                assert output(label)==output("finite")
        results[f"{role}/{form}"]={"object_sha256":sha(obj),"stdout_sha256":sha(folder/"run.stdout"),
            "bits":{label:hashlib.sha256(bytes.fromhex("".join(w for p in output(label) for w in p))).hexdigest()
                    for label in rows}}
for form in ("original","decoded"):
    a,b=(results[f"{role}/{form}"]["bits"] for role in ("A","B"))
    assert all(a[label]==b[label] for label in a)
assert results["B/original"]["bits"]==results["B/decoded"]["bits"]
(out/"receipt.json").write_text(json.dumps(results,indent=2)+"\n")
print("Verified both forms for late overflow, zero norm, allocation denials 1–3, precise outputs, owner release, and retry")
