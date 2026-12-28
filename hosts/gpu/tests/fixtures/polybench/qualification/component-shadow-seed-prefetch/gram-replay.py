"""Check private-phase publication and exact replay on the scored Objects."""
import shutil
import struct
from runpy import run_path
from common import *

out = HERE / "gram-replay"
out.mkdir()
arms = {"A": BASE, "B": HERE/"candidate/arm/arm.json"}
link_runtime=run_path(str(TOOLS/"qualify-polybench-compact-call.py"))["compact_runtime_link"]
dimensions = [(20,30),(30,30),(20,30), (0,0)]
scenarios = [line.split() for line in (SCRATCH/"gram-next/arithmetic-rollback/scenarios.input").read_text().splitlines()]
assert [row[0] for row in scenarios] == ["finite", "late-overflow", "zero-norm", "retry"]
finite = scenarios[0]
pivots = [[f"pivots-{n}",*finite[1:-1],f"{n:x}"] for n in (0,1,29,30,31)]
source_alias = ["shared-input",*finite[1:1503],"0",finite[-1]]
# One pivot forms a finite coefficient, then overflows a residual cell.
# No following pivot can inspect that cell before the terminal sees it.
def bits(value):
    return struct.pack(">d", value).hex()

overflow = ["terminal-overflow", *finite[1:-1], "1"]
overflow[2:602] = ["0"] * 600
overflow[2] = bits(1.0)
overflow[2 + 30] = bits(2.414213562373095)
overflow[3] = bits(float.fromhex("0x1.fffffffffffffp1023"))
overflow[3 + 30] = bits(-float.fromhex("0x1.fffffffffffffp1023"))
nan = ["trailing-nan", *finite[1:-1], "1"]
nan[3] = "7ff800000000cafe"
signed = ["signed-zero", *finite[1:-1], "1"]
signed[2:602] = [bits(-0.0)] * 600
signed[2] = bits(1.0)
signed[3 + 30] = bits(0.0)
tiny = ["subnormal-square", *finite[1:-1], "1"]
tiny[2:602] = [bits(-0.0)] * 600
tiny[2] = bits(float.fromhex("0x1p-537"))
early_nan = ["pivot-nan", *finite[1:-1], "1"]
early_nan[2] = "7ff800000000d07a"
early_overflow = ["square-overflow", *finite[1:-1], "1"]
early_overflow[2] = bits(float.fromhex("0x1p+1023"))
inherited_q = ["nan-in-inherited-q", *finite[1:-1], "1"]
inherited_q[1505] = "7ff800000000cafe"
inherited_q[1506] = bits(-0.0)
# These errors occur during the complete range, so they exercise the
# candidate's native shadow phase before the root chooses checked replay.
full_errors = [
    ["complete-trailing-nan",*nan[1:-1],"1e"],
    ["complete-pivot-overflow",*early_overflow[1:-1],"1e"],
    ["complete-first-update-overflow",*overflow[1:-1],"1e"],
    ["complete-signed-zero",*signed[1:-1],"1e"],
    ["complete-subnormal-square",*tiny[1:-1],"1e"],
]
retained_lower = ["complete-distinct-upper-seed", *finite[1:-1], "1e"]
for row in range(30):
    for column in range(30):
        part = 603 + row * 30 + column
        retained_lower[part] = bits(-(row * 32 + column + 1) / 2 if column < row else (row + column + 1) / 4)
inherited_bits = ["complete-lower-opaque-bits", *retained_lower[1:]]
for row, column, raw in ((2,0,"8000000000000000"), (16,6,"7ff80000000052e1"), (29,28,"fff800000000cc83")):
    inherited_bits[603+row*30+column] = raw
rows = [*scenarios[:-1],*full_errors,inherited_bits,overflow,nan,signed,tiny,early_nan,early_overflow,inherited_q,retained_lower,
        *pivots,source_alias,["bad-shape",*finite[1:]],scenarios[-1]]
denials = [["deny-1",*finite[1:]]]
preexisting = [["live-registry", *finite[1:]], ["owned-input", *finite[1:]]]
host = (HERE/"host.rs").read_text().replace("let (start, owned)", "let (_start, owned)")
start = "        let mut input = [0; INPUT_WORDS];"
assert host.count(start) == 1
host = host.replace(start, """        let denial = label.strip_prefix("deny-").map(|n| n.parse::<usize>().unwrap());
        if let Some(n) = denial { compact_runtime::deny_diagnostic_allocation(n); }
""" + start)
status = '        println!("status {label}'
assert host.count(status) == 1
persistent = '''
        let mut occupied_owner = [0u64; 6];
        let [(first, rows, cols), ..] = INPUTS else { unreachable!() };
        let was_owned = label == "owned-input";
        if label == "live-registry" || was_owned {
            let capacity = if was_owned { *rows * *cols } else { 1 };
            let status = unsafe {
                compact_runtime::mech_compact_allocate(
                    &mut heap, capacity as u64, 8, 8, 0, occupied_owner.as_mut_ptr(),
                )
            };
            assert_eq!(status, 0);
            unsafe {
                let owner = occupied_owner[5] as *mut compact_runtime::Owner;
                (*owner).references = 1;
                if was_owned {
                    std::ptr::copy_nonoverlapping(input[*first] as *const u64, occupied_owner[0] as *mut u64, capacity);
                    input[*first..*first + 6].copy_from_slice(&[
                        occupied_owner[0], capacity as u64, capacity as u64,
                        *rows as u64, *cols as u64, occupied_owner[5],
                    ]);
                } else {
                    (occupied_owner[0] as *mut u64).write(0x8021_febb_821a_ab55);
                }
            }
        }
'''
point = '        const CANARY:u64='
assert host.count(point) == 1
host = host.replace(point, persistent + point)
persistent_check = '''
        if label == "live-registry" || was_owned {
            unsafe {
                let owner = occupied_owner[5] as *mut compact_runtime::Owner;
                assert_eq!((*owner).references, 1);
                if was_owned {
                    let values = std::slice::from_raw_parts(occupied_owner[0] as *const u64, *rows * *cols);
                    assert_eq!(values, original[0]);
                } else {
                    assert_eq!((occupied_owner[0] as *const u64).read(), 0x8021_febb_821a_ab55);
                }
                assert_eq!(compact_runtime::mech_compact_release_owner(&mut heap, owner), 0);
            }
        }
'''
point = '        println!("storage {label}'
assert host.count(point) == 1
host = host.replace(point, persistent_check + point)
host = host.replace(status,"""        if denial.is_some() { assert!(compact_runtime::denied_diagnostic_allocation()); }
""" + status)
diagnostic = '''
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
inject = '''    if take_diagnostic_denial() { return ALLOCATION; }
'''
diagnostic += '''
fn take_diagnostic_denial() -> bool {
    DIAGNOSTIC_DENIAL.with(|next| {
        let remaining = next.get();
        next.set(remaining.saturating_sub(1));
        remaining == 1
    })
}
'''

reports = {}
canonical = {}
for role in "AB":
    arm = read(arms[role])
    for form in ("original", "decoded"):
        case = arm["inventory"]["cases"]["gramschmidt"][form]
        meta = read(valid(case["metadata"]))
        ports = [(bytes.fromhex(p["name"].split("-")[-1]).decode(),p["input_offset"]) for p in meta["inputs"]]
        assert ports == [("A",0),("R",6),("Q",12),("n",18)]
        layout = [(offset,*dims) for (_,offset),dims in zip(ports,dimensions)]
        folder = out/role/form
        folder.mkdir(parents=True)
        (folder/"layout.rs").write_text(
            f'const INPUT_WORDS:usize={meta["input_words"]};\nconst OUTPUT_WORDS:usize={meta["output_words"]};\n'
            f'const INPUTS:&[(usize,usize,usize)]=&{layout};\n'
            "const OUTPUTS:&[(usize,usize,usize)]=&[(0,20,30),(6,30,30),(12,20,30)];\n")
        shutil.copy2(valid(case["object"]),folder/"entry.o")
        shutil.copytree(RUNTIME,folder/"compact_runtime")
        runtime_path = folder/"compact_runtime/mod.rs"
        runtime = runtime_path.read_text()
        at = runtime.index(anchor,runtime.index('pub unsafe extern "C" fn mech_compact_allocate('))
        runtime_path.write_text(runtime[:at] + inject + runtime[at:] + diagnostic)
        grouping = folder/"compact_runtime/f64_output_group.rs"
        source = grouping.read_text()
        point = "        if heap.workspace().is_some()"
        assert source.count(point)==1
        grouping.write_text(source.replace(point,
            "        if super::take_diagnostic_denial() { return Err(ALLOCATION); }\n" + point))
        (folder/"main.rs").write_text(host)
        link=["rustc","--edition=2024","-C","opt-level=3","-C","panic=abort",
              "-C","link-arg=entry.o","main.rs","-o","worker"]
        subprocess.run(link_runtime(link,folder/"entry.o"),cwd=folder,check=True)
        for storage,limits in (("ordinary",[]),("bounded",["1048576","256"]),("denied",["0","0"])):
            trial_rows = [*rows[:-1],*denials,*preexisting,rows[-1]] if storage=="ordinary" else rows
            script = ("\n".join(" ".join(row) for row in trial_rows)+"\n").encode()
            (folder/(storage+".stdin")).write_bytes(script)
            output = subprocess.check_output([folder/"worker",*limits],input=script)
            (folder/(storage+".stdout")).write_bytes(output)
            calls = {}
            for line in output.decode().splitlines():
                tag,label,*fields = line.split()
                calls.setdefault(label,[]).append([tag,*fields])
            assert list(calls) == [row[0] for row in trial_rows]
            for label,lines in calls.items():
                assert lines[0][0] == "status"
                assert lines[-1][0] == "before-cleanup"
                success = lines[0][1]=="0"
                assert len([line for line in lines if line[0]=="out"])==3*success
                if success:
                    assert lines[-1]==["before-cleanup","0"]
                if label in ("finite","retry","late-overflow","zero-norm","pivots-1","pivots-29","pivots-30","shared-input") and storage!="denied":
                    assert success, (role,form,storage,label,lines[0])
                if label=="terminal-overflow" and storage!="denied":
                    assert success
                    residual = next(line for line in lines if line[:3]==["out","20","30"])
                    assert residual[4]=="7ff0000000000000", (role,form,residual[4])
                if label=="subnormal-square" and storage!="denied":
                    assert success
                    upper = next(line for line in lines if line[:3] == ["out", "30", "30"])
                    assert upper[3] == bits(float.fromhex("0x1p-537")), (role,form,upper[3])
                if label=="bad-shape":
                    assert not success
            comparable = {label:[line for line in lines if line[0]!="storage" or not label.startswith("deny-")]
                          for label,lines in calls.items()}
            assert [line for line in comparable["finite"] if line[0]!="storage"] == [
                line for line in comparable["retry"] if line[0]!="storage"]
            if storage=="ordinary":
                finite_out = [line for line in comparable["finite"] if line[0]!="storage"]
                assert all(comparable[row[0]] == finite_out for row in denials)
            key = (form,storage)
            expected = canonical.setdefault(key,comparable)
            assert expected == comparable, (role,form,storage,
                [label for label in calls if expected[label]!=comparable[label]])
            reports[f"{role}/{form}/{storage}"] = {
                "exact_object_sha256":case["object"]["sha256"],
                "stdout_sha256":sha(folder/(storage+".stdout")),
                "case_status":{label:lines[0][1:] for label,lines in calls.items()},
                "observable_sha256":hashlib.sha256(json.dumps(comparable,sort_keys=True).encode()).hexdigest(),
            }
for storage in ("ordinary","bounded","denied"):
    assert canonical["original",storage] == canonical["decoded",storage]
write(out/"receipt.json",reports)
print("Verified exact original/decoded outputs and errors for",len(reports),"Object/boundary pairs.")
