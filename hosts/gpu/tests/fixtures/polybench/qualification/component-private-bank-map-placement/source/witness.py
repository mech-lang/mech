"""Check a second fixed tagged recurrence with reordered and repeated outputs."""
from pathlib import Path
import hashlib
import json
import os
import shutil
import struct
import subprocess
import sys

here = Path(__file__).resolve().parent
repo = Path(sys.argv[1]).resolve()
work = here / sys.argv[2]
driver = Path(sys.argv[3]).resolve()
work.mkdir()
source = work / "source.mec"
neighbor = "j" if "cross-cell" not in sys.argv[2] else "1u64"
source.write_text("""#Advance(left<[f64]:3,4>, right<[f64]:3,4>, size<u64>) => <([f64]:3,4, [f64]:3,4, [f64]:3,4)>
  | :Pivot(a<[f64]:3,4>, b<[f64]:3,4>, k<u64>)
  | :Done(a<[f64]:3,4>, b<[f64]:3,4>).
#Advance(left, right, size) -> :Pivot(left, right, 1u64)
  :Pivot(a, b, k)
    | k <= size -> {
        x := [[b[i,j] + b[i,k] | i <- 1u64..=3u64]' | j <- 1u64..=4u64]
        y := [[((j == k)? | true => x[i,j] - b[i,NEIGHBOR] | false => b[i,j]) | i <- 1u64..=3u64]' | j <- 1u64..=4u64]
      } -> :Pivot(x, y, k + 1u64)
    | * -> :Done(a, b)
  :Done(a, b) => (b, a, b).
#Advance(A<[f64]:3,4>, B<[f64]:3,4>, n<u64>)
""".replace("NEIGHBOR",neighbor))
baseline_a = [i/4 for i in range(12)]
baseline_b = [(i+1)/2 for i in range(12)]
def bits(number):
    return struct.unpack(">Q", struct.pack(">d", number))[0]
def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

inputs = work / "inputs.json"
inputs.write_text(json.dumps({"A":{"shape":[3,4],"values":baseline_a},
                              "B":{"shape":[3,4],"values":baseline_b},"n":{"u64":3}}))
normal_a = list(map(bits,baseline_a))
normal_b = list(map(bits,baseline_b))
special = normal_b.copy()
special[0], special[3], special[-1] = bits(-0.0), 0x7ff8000000000042, bits(float("inf"))
trials = [
    ("empty", 0, normal_a, normal_b), ("one", 1, normal_a, normal_b),
    ("three", 3, normal_a, normal_b), ("four", 4, normal_a, normal_b),
    ("shared", 2, normal_a, None), ("late", 5, normal_a, normal_b),
    ("nonfinite", 4, normal_a, special), ("retry", 3, normal_a, normal_b),
]
def exact(a, b, pivots):
    a, b = a.copy(), b.copy()
    for k in range(pivots):
        a = [b[i*4+j]+b[i*4+k] for i in range(3) for j in range(4)]
        b = [a[i*4+j] - b[i*4+(j if neighbor=="j" else 0)] if j==k else b[i*4+j]
             for i in range(3) for j in range(4)]
    return [list(map(bits,b)),list(map(bits,a)),list(map(bits,b))]

env = {k:v for k,v in os.environ.items() if not k.startswith(("MECH_","DYLD_","LD_"))}
results = {}
for form in ("original", "decoded"):
    folder = work / form
    folder.mkdir()
    obj = folder / "entry.o"
    mode = "emit-compact" if form == "original" else "emit-compact-decoded"
    proc = subprocess.run([driver,source,inputs,"0",f"{mode}={obj}"],
        cwd=repo,env=env,capture_output=True,text=True,check=True)
    (folder/"emit.log").write_text(proc.stdout+proc.stderr)
    meta = json.loads((folder/"entry.metadata.json").read_text())
    ports = [(bytes.fromhex(x["name"].split("-")[-1]).decode(), x["input_offset"]) for x in meta["inputs"]]
    assert [n for n,_ in ports if n in ("A","B")] == ["A","B"]
    layout = [(at, 3 if n in ("A","B") else 0, 4 if n in ("A","B") else 0) for n,at in ports]
    (folder/"layout.rs").write_text(
        f'const INPUT_WORDS:usize={meta["input_words"]};\nconst OUTPUT_WORDS:usize={meta["output_words"]};\n'
        f'const INPUTS:&[(usize,usize,usize)]=&{layout};\nconst OUTPUTS:&[(usize,usize,usize)]=&[(0,3,4),(6,3,4),(12,3,4)];\n'
    )
    shutil.copy(here/"host.rs",folder/"main.rs")
    shutil.copytree(repo/"hosts/gpu/src/native_artifact/compact_runtime",folder/"compact_runtime")
    subprocess.run(["rustc","--edition=2024","-C","opt-level=3","-C","panic=abort",
        "-C","link-arg=entry.o","main.rs","-o","worker"],cwd=folder,check=True)
    records = []
    for label,n,a,b in trials:
        fields = {"n":format(n,"x"), "A":"-1 "+" ".join(format(x,"x") for x in a)}
        fields["B"] = "0" if b is None else "-1 " + " ".join(format(x,"x") for x in b)
        records.append(" ".join((label,*(fields[name] for name,_ in ports))))
    packets = ("\n".join(records)+"\n").encode()
    (folder/"trials.stdin").write_bytes(packets)
    canonical = {}
    for storage,limits in (("ordinary",[]),("bounded",["1048576","256"]),("denied",["0","0"])):
        stdout = subprocess.check_output([folder/"worker",*limits],input=packets).decode()
        (folder/(storage+".stdout")).write_text(stdout)
        payload = [line for line in stdout.splitlines() if not line.startswith("storage ")]
        canonical[storage] = payload
        counts = {}
        for line in payload:
            cells = line.split()
            if cells[0]=="out":
                counts.setdefault(cells[1],[]).append([int(w,16) for w in cells[4:]])
        if storage != "denied":
            for label,n,a,b in trials:
                if label in {"late","nonfinite"}:
                    continue
                expected = exact(baseline_a,baseline_a if b is None else baseline_b,n)
                assert counts[label] == expected, (label,n,counts.get(label))
            assert "late" not in counts
    summary = {"direct_private_maps":meta["numeric_phases"][0].get("direct_private_maps", []), "object":sha(obj), "phases": meta.get("numeric_phases"), "canonical":canonical}
    results[form]=summary
assert results["original"]["canonical"] == results["decoded"]["canonical"]
assert results["original"]["object"] == results["decoded"]["object"]
(work/"witness.json").write_text(json.dumps(results,indent=2)+"\n")
for form, summary in results.items():
    print(form, summary["object"], summary["direct_private_maps"])
