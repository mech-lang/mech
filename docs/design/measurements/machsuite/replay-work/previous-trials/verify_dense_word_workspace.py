import json
from pathlib import Path
import shutil
import subprocess
import sys

ROOT=Path(__file__).resolve().parent
OUT=ROOT/(sys.argv[2] if len(sys.argv)>2 else "dense-word-workspace")
CANDIDATE=ROOT/(sys.argv[1] if len(sys.argv)>1 else "dense-word-all")
WORKER=r'''
fn workspace_probe() {
    use compact_runtime::{Workspace, WorkspaceRequirements, WorkspaceSlot};
    use std::mem::MaybeUninit;
    let mut bindings = Bindings::new();
    bindings.restore();
    for limit in [0, 1, 2, 3, 6, 10] {
        let mut required = WorkspaceRequirements::default();
        for growth in 0..limit {
            required.require_allocation(4 << growth, 8, 8).unwrap();
        }
        let mut memory = vec![MaybeUninit::<u64>::uninit(); required.payload_words()];
        let mut slots: Vec<WorkspaceSlot> = std::iter::repeat_with(WorkspaceSlot::default)
            .take(required.owner_slots()).collect();
        let mut workspace = Workspace::new(required, &mut memory, &mut slots).unwrap();
        let mut heap = Heap::with_workspace(&mut workspace).unwrap();
        for _ in 0..2 {
            let mut result = [u64::MAX; OUTPUT_WORDS];
            let requests = heap.counters.payload_requests;
            let copied = heap.counters.initialized_bytes_copied;
            // Input arrays stay borrowed and the workspace cannot escape.
            let status = unsafe {
                active_entry((&mut heap as *mut Heap).cast(), bindings.input.as_ptr(),
                             result.as_mut_ptr())
            };
            let failed = status.status != 0;
            if failed {
                assert_eq!(result, [u64::MAX; OUTPUT_WORDS]);
            } else {
                inspect(&result, EXPECTED);
            }
            println!("limit {limit} status {} {} requests {} copies {}", status.status,
                     status.origin, heap.counters.payload_requests - requests,
                     heap.counters.initialized_bytes_copied - copied);
            heap.discard_private();
            assert_eq!(heap.counters.live_payload_bytes, 0);
            heap.reset_workspace().unwrap();
        }
    }
}
'''

def run(source,target):
    target.mkdir(parents=True)
    shutil.copytree(source/"compact_runtime",target/"compact_runtime")
    for leaf in ("entry.o","packets.rs"):
        shutil.copy2(source/leaf,target/leaf)
    s=(source/"entry.rs").read_text()
    anchor="    let measure = std::env::args()"
    assert s.count(anchor)==1
    source=s.replace(anchor,anchor.replace("let measure","workspace_probe(); return;\n    let measure"))
    # Use a separate function body for the probe driver.
    mark='    workspace_probe(); return;\n'
    source=source.replace(mark,'    if std::env::args().nth(1).as_deref() == Some("workspace-probe") { workspace_probe(); return; }\n')
    (target/"entry.rs").write_text(source+WORKER)
    cmd=["rustc","--edition=2024","-C","opt-level=3","-C","panic=abort","-C","link-arg=entry.o","entry.rs","-o","mech-entry"]
    result=subprocess.run(cmd,cwd=target,text=True,capture_output=True)
    (target/"compile.stderr").write_text(result.stderr)
    result.check_returncode()
    result=subprocess.run(["./mech-entry","workspace-probe"],cwd=target,text=True,capture_output=True)
    (target/"probe.stdout").write_text(result.stdout)
    (target/"probe.stderr").write_text(result.stderr)
    result.check_returncode()
    observations=[line for line in result.stdout.splitlines() if line.startswith("limit ")]
    assert len(observations)==12 and any(s.startswith("limit 10 status 0 0") for s in observations)
    return observations

if __name__=="__main__":
    all_results={}
    for form in ("original","decoded"):
        baseline=run(ROOT/"private-word-all/stencil2d/small"/form,OUT/"baseline"/form)
        candidate=run(CANDIDATE/"stencil2d/small"/form,OUT/"candidate"/form)
        assert baseline==candidate, (baseline,candidate)
        all_results[form]=baseline
    (OUT/"results.json").write_text(json.dumps(all_results,indent=2)+"\n")
    print(json.dumps(all_results,indent=2))
