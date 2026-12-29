from concurrent.futures import ThreadPoolExecutor
from hashlib import sha256
import json
import re
from pathlib import Path
import shutil
import subprocess
import sys

ROOT = Path(__file__).resolve().parent
BASE = ROOT/(sys.argv[3] if len(sys.argv)>3 else "dense-word-restricted-all")
CANDIDATE = ROOT/sys.argv[1]
OUT = ROOT/sys.argv[2]
SIZE = sys.argv[4]
SUCCESS_REQUESTS = 1 if SIZE == "small" else 2

WORKER = r'''
fn integer_window_probe() {
    let mut bindings = Bindings::new();
    let mut heap = Heap::new();
    let center = CENTER;
    for label in ["signed", "wide", "positive-overflow", "negative-overflow", "short-grid", "stock-recovery"] {
        bindings.restore();
        match label {
            "signed" => {
                for (i, word) in bindings.arrays[0].iter_mut().enumerate() {
                    if i % 2 == 0 { *word = (-( *word as i64)) as u64; }
                }
                for word in &mut bindings.arrays[1] {
                    *word = (-(*word as i64)) as u64;
                }
            }
            "wide" => {
                bindings.arrays[0][center] = (1i64 << 43) as u64;
                bindings.arrays[1][0] = 5;
            }
            "positive-overflow" => {
                bindings.arrays[0][center] = i64::MAX as u64;
                bindings.arrays[1][0] = 2;
            }
            "negative-overflow" => {
                bindings.arrays[0][center] = i64::MIN as u64;
                bindings.arrays[1][0] = (-1i64) as u64;
            }
            "short-grid" => {
                // Shrink the logical span while keeping all backing initialized.
                bindings.input[MATRICES[0].0 + 1] = center as u64;
            }
            "stock-recovery" => {},
            _ => unreachable!(),
        }
        let mut output = [u64::MAX; OUTPUT_WORDS];
        let requests = heap.counters.payload_requests;
        // The typed input spans, live owner heap and full result stay disjoint.
        let status = unsafe {
            active_entry((&mut heap as *mut Heap).cast(), bindings.input.as_ptr(), output.as_mut_ptr())
        };
        let fail = label.contains("overflow") || label == "short-grid";
        assert_eq!(status.status != 0, fail, "{label} {} {}", status.status, status.origin);
        println!("case {label}: {} {} {}", status.status, status.origin, heap.counters.payload_requests - requests);
        if fail {
            assert_eq!(output, [u64::MAX; OUTPUT_WORDS], "{label} published a result");
        } else {
            let [data, length, capacity, rows, columns, _] = output;
            assert_eq!(rows.checked_mul(columns), Some(length));
            assert_eq!(length as usize, EXPECTED.len());
            assert!(length <= capacity);
            // A successful result is an owned initialized I64 matrix.
            let values = unsafe { slice::from_raw_parts(data as *const u64, length as usize) };
            for word in values {
                println!("result {word:016x}");
            }
        }
        heap.discard_private();
        assert_eq!(heap.counters.live_payload_bytes, 0);
    }
}
'''

def actor(path, key, form, role):
    source=path/key/SIZE/form
    target=OUT/key/form/role
    target.mkdir(parents=True)
    shutil.copytree(source/"compact_runtime",target/"compact_runtime")
    for leaf in ("packets.rs","entry.o"):
        shutil.copy2(source/leaf,target/leaf)
    worker=(source/"entry.rs").read_text()
    marker="    let measure = std::env::args()"
    assert worker.count(marker)==1
    worker=worker.replace(marker,'    if std::env::args().nth(1).as_deref() == Some("window") { integer_window_probe(); return; }\n'+marker)
    center=0
    if key == "stencil3d":
        header=(ROOT/"cases"/key/SIZE/"stencil.h").read_text()
        row, col = (int(re.search(r"^#define " + axis + r"_size (\d+)$", header, re.M)[1]) for axis in ("row", "col"))
        center = row * col + row + 1
    (target/"entry.rs").write_text(worker+"\n"+WORKER.replace("CENTER",str(center)))
    link=json.loads((source/"entry-link.json").read_bytes())
    build=subprocess.run(link,cwd=target,capture_output=True,text=True)
    (target/"compile.stderr").write_text(build.stderr)
    build.check_returncode()
    run=subprocess.run(["./mech-entry","window"],cwd=target,capture_output=True,text=True)
    (target/"run.stderr").write_text(run.stderr)
    (target/"run.stdout").write_text(run.stdout)
    run.check_returncode()
    records={}
    for line in run.stdout.splitlines():
        if line.startswith("case "):
            label, observed=line[5:].split(": ")
            status,origin,alloc=map(int,observed.split())
            records[label]={"status":status,"origin":origin,"requests":alloc,"hash":sha256()}
        elif line.startswith("result "):
            records[label]["hash"].update(bytes.fromhex(line[7:]))
    for record in records.values():
        record["hash"]=record["hash"].hexdigest()
    assert len(records)==6
    return records

def check(key, form):
    a=actor(BASE,key,form,"base")
    b=actor(CANDIDATE,key,form,"packed")
    for case in a:
        for field in ("status","origin","hash"):
            assert a[case][field]==b[case][field], (key,form,case,a[case],b[case])
    assert b["signed"]["requests"]==b["stock-recovery"]["requests"]==SUCCESS_REQUESTS
    assert b["wide"]["requests"]>1
    print(key,form,"6 exact word/status comparisons",flush=True)
    return key+"/"+form,{"base":a,"packed":b}

with ThreadPoolExecutor(max_workers=2) as pool:
    records=dict(pool.map(lambda key:check(*key),
                         ((key,form) for key in ("stencil2d","stencil3d") for form in ("original","decoded"))))
(OUT/"results.json").write_text(json.dumps(records,indent=2)+"\n")
