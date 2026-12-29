"""Build and validate complete-call workers for the exact same MachSuite kernels."""
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import json
import shlex
import shutil
import sys

ROOT=Path(__file__).resolve().parent
PORTS=Path("./scratch/holdout")
sys.path.insert(0,str(PORTS))
from measure import NAMES
from prepare_c import CASES,C_FLAGS,C_HEADER,CLANG
from qualify_mech import compact_module,digest,load,record,save,worker_source

WHOLE = r"""
// Count per-call binding, output/context setup, execution, and reclamation.
// The caller's typed input arrays are already available.
fn whole(label: &str, bindings: &Bindings, timed: bool) {
    if timed {
        flush_cache();
    }
    let start = timed.then(Instant::now);
    #[cfg(compact_borrowed_f64_inputs)]
    let packet = borrowed_packet(bindings);
    #[cfg(not(compact_borrowed_f64_inputs))]
    let packet = {
        let mut input = [0; INPUT_WORDS];
        for &(offset, value) in SCALARS {
            input[offset] = value;
        }
        for (cells, &(offset, rows, columns, _)) in bindings.arrays.iter().zip(MATRICES) {
            let count = rows * columns;
            input[offset..offset + 6].copy_from_slice(&[
                cells.as_ptr() as u64, count, count, rows, columns, 0,
            ]);
        }
        input
    };
    let mut output = [u64::MAX; OUTPUT_WORDS];
    let mut storage = OwnerStorage::default();
    let mut heap = Heap::with_owner_storage(&mut storage);
    let status = unsafe {
        active_entry(
            (&mut heap as *mut Heap<'_>).cast(),
            black_box(packet.as_ptr()),
            black_box(output.as_mut_ptr()),
        )
    };
    let compute = start.map(|clock| clock.elapsed()).unwrap_or_default();
    println!("call {label} {} {}", status.status, status.origin);
    assert_eq!(status.status, 0, "failed at source origin {}", status.origin);
    inspect(&output, EXPECTED);
    println!("storage {} {} {} {} {}", heap.counters.payload_requests,
             heap.counters.requested_payload_bytes, heap.counters.initialized_bytes_copied,
             heap.counters.zeroed_bytes, heap.counters.peak_payload_bytes);
    let cleanup_start = timed.then(Instant::now);
    drop(heap);
    drop(storage);
    if let Some(clock) = cleanup_start {
        println!("sample {:.17e}", (compute + clock.elapsed()).as_secs_f64());
    }
}

fn main() {
    let timed = std::env::args().nth(1).as_deref() == Some("sample");
    let mut bindings = Bindings::new();
    whole("warm", &bindings, false);
    for (array, &(_, _, _, original)) in bindings.arrays.iter_mut().zip(MATRICES) {
        array.copy_from_slice(original);
    }
    whole("actual", &bindings, timed);
}
"""

# The upstream C call's read-only and mutable inputs are public caller storage.
# Allocate the owned results and private scratch at the complete-call boundary.
# Each declaration derives its exact array type and extent from the pinned C header.
CALLS = {
    "spmv": (["out"], [], "spmv(d->val,d->cols,d->rowDelimiters,d->vec,*out)"),
    "fft": ([], [], "fft(d->real,d->img,d->real_twid,d->img_twid)"),
    "md": (["force_x","force_y","force_z"], [],
           "md_kernel(*force_x,*force_y,*force_z,d->position_x,d->position_y,d->position_z,d->NL)"),
    "viterbi": (["path"], [], "viterbi(d->obs,d->init,d->transition,d->emission,*path)"),
    "nw": (["alignedA","alignedB"], [("M",False),("ptr",True)],
           "needwun(d->seqA,d->seqB,*alignedA,*alignedB,*M,*ptr)"),
    "bfs": ([], [], "bfs(d->nodes,d->edges,d->starting_node,d->level,d->level_counts)"),
    "merge": ([], [], "ms_mergesort(d->a)"),
}

MAIN = r"""
int main(int argc, char **argv) {
    if (argc != 4) return 2;
    struct bench_args_t *initial = calloc(1, sizeof(*initial));
    struct bench_args_t *data = malloc(sizeof(*data));
    if (!initial || !data) abort();
    load(argc, argv[2], initial);
    for (int pass = 0; pass < 2; ++pass) {
        memcpy(data, initial, sizeof(*data));
        whole(data, pass && !strcmp(argv[1], "sample"));
    }
    free(data);
    free(initial);
    return 0;
}
"""

def make_c_source(name):
    _,stem,_,outputs = CASES[name]
    visible,scratch,kernel = CALLS[name]
    local = [(field,False) for field in visible]+scratch
    cells = sum(rows*cols for _,rows,cols in outputs)
    lines = [
        f'#include "{stem}.h"', C_HEADER,
        "static void whole(struct bench_args_t *d, int timed) {",
        f"    double observed[{cells}];",
        "    if (timed) wash_cache();",
        "    const uint64_t start = timed ? now() : 0;",
        '    __asm__ volatile("" ::: "memory");',
    ]
    for field, zero in local:
        allocation = f"calloc(1,sizeof *{field})" if zero else f"malloc(sizeof *{field})"
        lines.extend([f"    __typeof__(d->{field}) *{field} = {allocation};", f"    if (!{field}) abort();"])
    lines.extend([f"    {kernel};"])
    for field,_ in reversed(scratch):
        lines.append(f"    free({field});")
    lines.extend([
        '    __asm__ volatile("" ::: "memory");',
        "    const uint64_t computed = timed ? now() - start : 0;",
        "    size_t count = 0;",
    ])
    for field,rows,cols in outputs:
        value=f"(*{field})[i]" if field in visible else f"d->{field}[i]"
        lines.append(f"    for (size_t i = 0; i < {rows*cols}; ++i) observed[count++] = (double){value};")
    if visible:
        lines.extend([
            "    const uint64_t release_start = timed ? now() : 0;",
            '    __asm__ volatile("" ::: "memory");',
        ])
        for field in reversed(visible):
            lines.append(f"    free({field});")
        lines.extend([
            '    __asm__ volatile("" ::: "memory");',
            "    const uint64_t release = timed ? now() - release_start : 0;",
        ])
    else:
        lines.append("    const uint64_t release = 0;")
    lines.extend([
        '    printf("{\\"elapsed_ns\\":%" PRIu64 ",\\"values\\":[",computed + release);',
        '    for (size_t i = 0; i < count; ++i) printf("%s%.17g", i ? "," : "", observed[i]);',
        '    puts("]}");',
        "}", MAIN,
    ])
    return "\n".join(lines)

def require_ok(cmd,cwd,label):
    code,out,err=record(cmd,cwd,label,timeout=120)
    if code:
        raise RuntimeError(f"{cwd} {label}: {err[-2300:]} {out[-500:]}")
    return out

def build_c(out,name,fixture,c_info):
    relative,stem,*_ = CASES[name]
    original=PORTS/"upstream"/relative
    common=PORTS/"upstream/common"
    output=out/name
    output.mkdir()
    (output/"whole.c").write_text(make_c_source(name))
    command=[CLANG,*C_FLAGS,"-I",str(original),"-I",str(common),
             str(original/f"{stem}.c"),str(original/"local_support.c"),str(common/"support.c"),
             "whole.c","-lm"]
    save(output/"build.json",command+["-o","c-whole"])
    require_ok(command+["-o","c-whole"],output,"build")
    require_ok(command+["-fsanitize=address,undefined","-fno-sanitize-recover=all","-o","c-audit"],output,"audit-build")
    for file,label in [("c-whole","check"),("c-audit","audit-check")]:
        results=[json.loads(line) for line in require_ok(["./"+file,"check",*c_info["arguments"]],output,label).splitlines()]
        assert len(results)==2 and all(r==dict(elapsed_ns=0,values=fixture["expected"]) for r in results), (name,label)
    return {"binary_sha256":digest(output/"c-whole"),"arguments":c_info["arguments"],"asan_ubsan":"passed"}

def build_mech(out,source,fixture,eligibility):
    assert eligibility["status"]=="qualified" and digest(source/"entry.o")==eligibility["object_sha256"]
    out.mkdir()
    for file in ["packets.rs","entry.o"]:
        shutil.copyfile(source/file,out/file)
    shutil.copytree(source/"compact_runtime",out/"compact_runtime")
    worker=worker_source()
    start=worker.index("#[cfg(not(any(workspace_graph, automatic_storage)))]\nfn main()")
    stop=worker.index("#[cfg(all(automatic_storage, durbin_controls))]\nfn main()",start)
    (out/"main.rs").write_text(worker[:start]+WHOLE+"\n"+worker[stop:])
    mod=compact_module()
    command=mod.compact_runtime_link(
        ["rustc","--edition=2024","-C","opt-level=3","-C","panic=abort","-C","link-arg=entry.o",
         "main.rs","-o","mech-whole"], out/"entry.o")
    save(out/"build.json",command)
    require_ok(command,out,"build")
    checks=mod.validation(require_ok(["./mech-whole","check"],out,"check"),len(fixture["expected"]),False)
    for check in checks.values():
        assert check["shapes"]==fixture["shapes"]
        assert check["liveout_sha256"]==eligibility["output_sha256"]
    return {"binary_sha256":digest(out/"mech-whole"),"object_sha256":eligibility["object_sha256"],
            "output_sha256":eligibility["output_sha256"]}

def qualify(before):
    old = ROOT/"qualification"/before
    initial = load(old/"qualification.json")
    assert initial["correct_native"]==7
    end = load(PORTS/"mech-qualification.json")
    c = load(PORTS/"c-qualification.json")
    dest = ROOT/"complete"
    dest.mkdir()
    for arm in ("A","B","C"):
        (dest/arm).mkdir()
    def case(name):
        final = PORTS/"cases"/name
        fixture = load(final/"typed-fixture.json")
        a=build_mech(dest/"A"/name,old/name,fixture,initial["cases"][name])
        b=build_mech(dest/"B"/name,final,fixture,end[name])
        c_controls=ROOT/"c-whole-controls"
        if (c_controls/"qualification.json").is_file():
            c_case=load(c_controls/"qualification.json")[name]
            shutil.copytree(c_controls/name,dest/"C"/name)
            assert digest(dest/"C"/name/"c-whole")==c_case["binary_sha256"]
        else:
            c_case=build_c(dest/"C",name,fixture,c[name])
        print(name,"both Mech complete calls and C validated",flush=True)
        return name,{"A":a,"B":b,"C":c_case}
    with ThreadPoolExecutor(max_workers=3) as pool:
        results=dict(pool.map(case,NAMES))
    save(dest/"qualification.json",results)

if __name__=="__main__":
    qualify(sys.argv[1])
