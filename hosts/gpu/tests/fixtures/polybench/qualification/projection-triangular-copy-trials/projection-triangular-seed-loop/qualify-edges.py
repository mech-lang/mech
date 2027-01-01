"""Check private-phase publication and exact replay on the scored Objects."""
import shutil
import struct
from common import *

out = HERE / "replay"
out.mkdir()
arms = {"A": BASE, "B": HERE/"qualified/arm/arm.json"}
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
inputs = next(case["inputs"] for case in read(FIXTURE/"cases.json")["cases"] if case["name"]=="gramschmidt")
overwritten = ["full-overwrite", *finite[1:-1], "1e"]
overwritten[2:602] = [bits(value) for value in inputs["A"]["values"]]
assert overwritten[1503]=="-1"
overwritten[1504:2104] = [bits(-0.0) if i%3==0 else ("7ff800000000cafe" if i%3==1
    else bits(-float(i)/16)) for i in range(600)]
partial = ["keep-suffix",*overwritten[1:-1],"7"]
upper_poison = ["keep-lower",*overwritten[1:]]
for row in range(30):
    for col in range(row):
        upper_poison[603+row*30+col]=bits(-(row*30+col)/32 if col else -0.0)
# Preserve raw lower-triangular payloads and overwrite the other NaNs.
triangle = ["bitwise-triangle", *overwritten[1:]]
for row in range(30):
    for column in range(30):
        triangle[603 + row * 30 + column] = (
            f"{0x7ff8000000007000 + row * 30 + column:x}"
            if (row + column) % 2 else bits(-0.0)
        )
partial_triangle = ["bitwise-partial-triangle", *triangle[1:-1], "4"]
full_failure = [["full-"+row[0],*row[1:-1],"1e"] for row in (early_nan,early_overflow,nan,overflow)]
full_failure += [["full-late",*scenarios[1][1:-1],"1e"]]
rows = [overwritten,partial,upper_poison,triangle,partial_triangle,*full_failure,*scenarios[:-1],overflow,nan,signed,tiny,early_nan,early_overflow,inherited_q,
        *pivots,source_alias,["bad-shape",*finite[1:]],scenarios[-1]]
denials = [["deny-1",*finite[1:]],["deny-1-full",*overwritten[1:]]]
host = (HERE/"host.rs").read_text()
start = "        let mut input = [0; INPUT_WORDS];"
assert host.count(start) == 1
host = host.replace(start, """        let denial = label.strip_prefix("deny-").map(|n| n.split('-').next().unwrap().parse::<usize>().unwrap());
        if let Some(n) = denial { compact_runtime::deny_diagnostic_allocation(n); }
""" + start)
status = '        println!("status {label}'
assert host.count(status) == 1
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
        point = "    match OutputGroup::allocate(unsafe { heap.as_mut() }, [left, center, right]) {"
        assert source.count(point)==1
        grouping.write_text(source.replace(point,
            "    if super::take_diagnostic_denial() { return ALLOCATION; }\n" + point))
        (folder/"main.rs").write_text(host)
        imports=subprocess.check_output(["nm","-u",folder/"entry.o"],text=True)
        features=[]
        if "mech_compact_allocate_f64_output_group" in imports:
            features=["--cfg",'feature="compact-native-paired-outputs"',
                      "--cfg",'feature="compact-native-grouped-outputs"']
        subprocess.run(["rustc",*features,"--edition=2024","-C","opt-level=3","-C","panic=abort",
                        "-C","link-arg=entry.o","main.rs","-o","worker"],cwd=folder,check=True)
        for storage,limits in (("ordinary",[]),("bounded",["1048576","256"]),("denied",["0","0"])):
            trial_rows = [*rows[:-1],*denials,rows[-1]] if storage=="ordinary" else rows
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
            comparable = {label:[line for line in lines if line[0]!="storage"] for label,lines in calls.items()}
            assert comparable["finite"] == comparable["retry"]
            if storage=="ordinary":
                assert comparable["deny-1"] == comparable["finite"]
                assert comparable["deny-1-full"] == comparable["full-overwrite"]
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
