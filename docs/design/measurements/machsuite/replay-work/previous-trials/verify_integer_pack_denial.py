from pathlib import Path
import json
import shutil
import subprocess
import sys

ROOT=Path(__file__).resolve().parent
CANDIDATE=ROOT/sys.argv[1]
OUT=ROOT/sys.argv[2]
WORKER=r'''
static DENY_NEXT_NARROW_BANK: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

fn check_narrow_bank_denial() {
    use std::sync::atomic::Ordering;
    let mut heap = Heap::new();
    let bindings = Bindings::new();
    for deny in [true,false] {
        let mut output = [u64::MAX; OUTPUT_WORDS];
        DENY_NEXT_NARROW_BANK.store(deny, Ordering::SeqCst);
        let requests = heap.counters.payload_requests;
        // The input and result packets stay disjoint for the owned call.
        let status = unsafe {
            active_entry((&mut heap as *mut Heap).cast(), bindings.input.as_ptr(), output.as_mut_ptr())
        };
        assert_eq!((status.status,status.origin),(0,0));
        assert!(!DENY_NEXT_NARROW_BANK.load(Ordering::SeqCst), "denial site was not reached");
        inspect(&output,EXPECTED);
        assert_eq!(heap.counters.live_payload_bytes, EXPECTED.len() as u64 * 8);
        println!("case denied={deny} requests={}", heap.counters.payload_requests-requests);
        heap.discard_private();
        assert_eq!(heap.counters.live_payload_bytes,0);
    }
}
'''

def check(name,form):
    source=CANDIDATE/name/"stock"/form
    target=OUT/name/form
    target.mkdir(parents=True)
    for leaf in ("entry.o","packets.rs"):
        shutil.copy2(source/leaf,target)
    shutil.copytree(source/"compact_runtime",target/"compact_runtime")
    runtime=target/"compact_runtime/mod.rs"
    original=runtime.read_text()
    anchor='''        if stride == 0 || alignment == 0 || !alignment.is_power_of_two() {
'''
    pos=original.index(anchor,original.index('fn allocate_numeric_scratch<'))
    edit='''        if alignment == 16 && crate::DENY_NEXT_NARROW_BANK.swap(false, std::sync::atomic::Ordering::SeqCst) {
            return Err(ALLOCATION);
        }
'''
    runtime.write_text(original[:pos]+edit+original[pos:])
    worker=(source/"entry.rs").read_text()
    marker="    let measure = std::env::args()"
    assert worker.count(marker)==1
    worker=worker.replace(marker,'    if std::env::args().nth(1).as_deref() == Some("denial") { check_narrow_bank_denial(); return; }\n'+marker)
    (target/"entry.rs").write_text(worker+"\n"+WORKER)
    link=json.loads((source/"entry-link.json").read_bytes())
    build=subprocess.run(link,cwd=target,capture_output=True,text=True)
    (target/"compile.stderr").write_text(build.stderr)
    build.check_returncode()
    run=subprocess.run(["./mech-entry","denial"],cwd=target,capture_output=True,text=True)
    (target/"run.stderr").write_text(run.stderr)
    (target/"run.stdout").write_text(run.stdout)
    run.check_returncode()
    observed=[line for line in run.stdout.splitlines() if line.startswith("case ")]
    assert len(observed)==2 and observed[1]=="case denied=false requests=2"
    return observed

records={}
for name in ("stencil2d","stencil3d"):
    for form in ("original","decoded"):
        records[f"{name}/{form}"]=check(name,form)
        print(name,form,records[f"{name}/{form}"],flush=True)
(OUT/"results.json").write_text(json.dumps(records,indent=2)+"\n")
