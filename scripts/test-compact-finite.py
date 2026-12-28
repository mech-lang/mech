"""Guard every arithmetic result even when a downstream read selects one cell."""
import json
from pathlib import Path
import runpy
import shutil
import subprocess
import sys
import tempfile

API = runpy.run_path(str(Path(__file__).with_name("qualify-polybench-compact-call.py")))
HOST = """#![allow(dead_code, unused_imports)]
mod compact_runtime;
use compact_runtime::{Heap, NativeStatus, OwnerStorage};
use std::ffi::c_void;
unsafe extern "C" {
    fn mech_compact_closed_v2(heap: *mut c_void, input: *const u64, output: *mut u64) -> NativeStatus;
}
fn run(xs: &[f64], success: bool) {
    let n=xs.len() as u64;
    let input=[xs.as_ptr() as u64,n,n,1,n,0];
    let mut output=u64::MAX;
    let mut storage=OwnerStorage::default();
    let mut heap=Heap::with_owner_storage(&mut storage);
    let result=unsafe {mech_compact_closed_v2((&mut heap as *mut Heap).cast(),input.as_ptr(),&mut output)};
    if success {
        assert_eq!(result.status,0);
        assert_eq!(output,(if REDUCTION { 4.0f64 * n as f64 } else { 4.0f64 }).to_bits());
    } else {
        assert_eq!(result.status,1);
        assert_eq!(output,u64::MAX);
    }
    heap.discard_private();
    assert_eq!(heap.counters.live_payload_bytes,0);
}
fn main() {
    if REDUCTION {
        // Each square fits. Only the final ordered sum overflows.
        let x = f64::from_bits(0x5fe8_0000_0000_0000);
        assert!((x*x).is_finite() && !(x*x+x*x).is_finite());
        run(&[x,x],false);
        // A bounded caller must still see the source row allocation.
        use compact_runtime::{Workspace, WorkspaceRequirements, WorkspaceSlot};
        let data = [2.0f64, 2.0];
        let input = [data.as_ptr() as u64, 2, 2, 1, 2, 0];
        let mut output = u64::MAX;
        let mut storage = [std::mem::MaybeUninit::<u64>::uninit(); 1];
        let mut slots: [WorkspaceSlot; 8] = std::array::from_fn(|_| Default::default());
        let plan = WorkspaceRequirements::from_limits(8, 8, 8).unwrap();
        let mut workspace = Workspace::new(plan, &mut storage, &mut slots).unwrap();
        let mut heap = Heap::with_workspace(&mut workspace).unwrap();
        let status = unsafe { mech_compact_closed_v2(
            (&mut heap as *mut Heap).cast(), input.as_ptr(), &mut output,
        ) };
        assert_eq!(status.status, compact_runtime::ALLOCATION);
        assert_eq!(output, u64::MAX);
        heap.discard_private();
    }
    for count in [1,2,3,4,5,16,17] {
        let mut values=vec![2.;count];
        run(&values,true);
        for i in 0..count {
            for x in [f64::MAX,-f64::MAX,f64::INFINITY,f64::from_bits(0x7ff0000000000001)] {
                values[i]=x;
                run(&values,false);
            }
            values[i]=2.;
        }
        run(&values,true);
    }
}
"""


def qualify(driver, program, *, reduction=False):
    with tempfile.TemporaryDirectory() as folder:
        tmp = Path(folder)
        source, spec = tmp / "select.mec", tmp / "frame.json"
        imports = "+> stats\n" if reduction else ""
        source.write_text(imports + "+> sequence\nx := X<[f64]:1,_>\n" + program)
        spec.write_text(json.dumps(dict(X=dict(shape=[1, 3], values=[2., 3., 4.]))))
        shutil.copytree(API["RUNTIME"], tmp / "compact_runtime")
        (tmp / "main.rs").write_text(HOST.replace("REDUCTION", str(reduction).lower()))
        objects = []
        for mode in ("emit-compact", "emit-compact-decoded"):
            obj = tmp / (mode + ".o")
            out = json.loads(subprocess.check_output([driver, source, spec, "0", f"{mode}={obj}"]))
            assert out["status"] == "ok", out
            meta = json.loads(Path(out["metadata"]).read_text())
            assert meta["input_words"] == 6 and meta["output_words"] == 1
            assert meta["inputs"][0]["type"]["kind"]["array_element"]["kind"]["float"]
            objects.append(obj.read_bytes())
            cmd = ["rustc", "--edition=2024", "-C", "opt-level=2", "-C", "panic=abort",
                   "-C", f"link-arg={obj}", "main.rs", "-o", "run"]
            subprocess.run(API["compact_runtime_link"](cmd, obj), cwd=tmp, check=True)
            subprocess.run([tmp / "run"], cwd=tmp, check=True)
        assert objects[0] == objects[1]


if __name__ == "__main__":
    driver = Path(sys.argv[1]).resolve()
    qualify(driver, "y := x * x\ny[1u64]\n")
    qualify(driver, "y := x * 2.0\nz := y'\nw := z'\nw[1u64]\n")
    # A one-element input has no off-diagonal products. Even if the only
    # cell is replaced by a literal, the original product may overflow.
    qualify(driver, """n := sequence/length(x)
g := x' ** x
patched := [[((i == j)? | true => 4.0 | false => g[i,j]) | i <- 1u64..=n]' | j <- 1u64..=n]
patched[1u64,1u64]
""")
    qualify(driver, "stats/sum/column([x[i] * x[i] | i <- 1u64..=sequence/length(x)])[1u64]\n",
            reduction=True)
