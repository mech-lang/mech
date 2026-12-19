#!/usr/bin/env python3
"""Sample the linked, unobserved Object from the qualified Mech entry."""
import argparse
from pathlib import Path
import re
import runpy
import shutil
import subprocess

h = runpy.run_path(str(Path(__file__).resolve().parents[1]/"qualify-polybench-proofs.py"))
check, run, read, write = (h[k] for k in ("check","run","read","write"))
link = h["module"](h["ROOT"]/"scripts/qualify-polybench-compact-call.py").compact_runtime_link
loop = """
fn main() {
    let mut bindings = Bindings::new();
    println!("ready");
    loop {
        bindings.restore();
        let input = prepared_packet(&bindings);
        let mut storage = OwnerStorage::default();
        let mut heap = Heap::with_owner_storage(&mut storage);
        let mut output = [u64::MAX; OUTPUT_WORDS];
        let status = unsafe { active_entry(
            (&mut heap as *mut Heap<'_>).cast(), black_box(input.as_ptr()), black_box(output.as_mut_ptr())
        ) };
        assert_eq!(status.status, 0);
        black_box(output);
        heap.discard_private();
        assert_eq!(heap.counters.live_payload_bytes, 0);
    }
}
"""


def profile(args):
    records = {}
    args.out.mkdir(parents=True,exist_ok=True)
    for name in args.case:
        rec = read(args.objects/name/"receipt.json")["enabled"]["original"]
        src = args.objects/rec["worker"]
        folder = args.out/name
        folder.mkdir(exist_ok=True)
        for item in ["compact_runtime","entry.o","packets.rs"]:
            if not (folder/item).exists():
                (folder/item).symlink_to(src/item)
        check(h["digest"](folder/"entry.o")==rec["object"],name)
        source = (src/"main.rs").read_text()
        start = source.index("fn main() {",source.index("#[cfg(not(any(workspace_graph, automatic_storage)))]"))
        end = source.index("\n}",start)+2
        (folder/"main.rs").write_text(source[:start]+loop+source[end:])
        command = ["rustc","--edition=2024","-C","opt-level=3","-C","panic=abort",
                   "-C","link-arg=entry.o","main.rs","-o","hot"]
        run(link(command,folder/"entry.o"),folder)
        child = subprocess.Popen([folder/"hot"],cwd=folder,stdout=subprocess.PIPE,text=True)
        try:
            check(child.stdout.readline().strip()=="ready",name+" failed at startup")
            subprocess.run(["sample",str(child.pid),"2","1","-file","sample.txt"],
                           cwd=folder,check=True,timeout=40,capture_output=True)
            check(child.poll() is None,name)
        finally:
            child.terminate()
            child.wait()
        dump = (folder/"sample.txt").read_text()
        section = dump.split("Sort by top of stack, same collapsed (when >= 5):")[-1].split("Binary Images:")[0]
        counts = {}
        for line in section.splitlines():
            row = re.match(r"^\s*(.+?)\s+\(in [^)]+\)\s+(\d+)\s*$",line)
            if row:
                counts[row[1]] = int(row[2])
        check(len(counts)>0, "no collapsed stack records")
        records[name] = dict(object=rec["object"],host=h["digest"](folder/"hot"),top=counts)
        write(args.out/"profiles.json",records)
        print(name,sorted(counts.items(),key=lambda e:-e[1])[:3],flush=True)


if __name__ == "__main__":
    p=argparse.ArgumentParser()
    p.add_argument("--objects",type=Path,required=True)
    p.add_argument("--out",type=Path,required=True)
    p.add_argument("case",nargs="+")
    profile(p.parse_args())
