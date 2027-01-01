"""Exercise the same private projection shape proof with an odd factor count."""
import sys
from common import REPO
sys.path.insert(0,str(REPO/"scripts"))
qualify=__import__("qualify-polybench-compact-call")
import re
import shutil
import struct
from common import *

m, n = (int(part) for part in sys.argv[1].split("x"))
mode = sys.argv[2] if len(sys.argv) > 2 else ""
arithmetic_copy = mode == "arithmetic"
scaled_norm = mode == "scaled-norm"
root = HERE / (f"projection-{m}x{n}" + (f"-{mode}" if mode else ""))
root.mkdir()
source = (FIXTURE/"gramschmidt.mec").read_text().replace("Orthogonalize", "UpdateColumns")
for before,after in ((":20,30",f":{m},{n}"),(":30,30",f":{n},{n}"),
                     ("=20u64",f"={m}u64"),("=30u64",f"={n}u64")):
    assert before in source
    source = source.replace(before,after)
if arithmetic_copy:
    copy = "| true => column[i] | false => q[i,j]"
    assert source.count(copy)==1
    source=source.replace(copy,"| true => column[i] + 1.0 | false => q[i,j]")
if scaled_norm:
    original = next(line for line in source.splitlines() if "norm := math/sqrt(" in line)
    source = source.replace(original, original + " * 0.25")
src = root/"gram.mec"
src.write_text(source)
ident = lambda row,col: (2.0 if row==col else (-1)**(row+col) * (1+row+col) / 64)
seed = [ident(row,col) for row in range(m) for col in range(n)]
up, q = [-0.0]*(n*n), [-0.0]*(m*n)
args = {"m":{"u64":m},"n":{"u64":n},"A":{"shape":[m,n],"values":seed},
        "R":{"shape":[n,n],"values":up},"Q":{"shape":[m,n],"values":q}}
input_path = root/"inputs.json"
write(input_path,args)
def words(values):
    return ["-1",*(struct.pack(">d",v).hex() for v in values)]
scenarios = []
for label,data,steps in (
    ("empty",seed,0), ("one",seed,1), ("all",seed,n),
    ("zero-norm",[-0.0]*(m*n),1), ("too-many",seed,n+1), ("retry",seed,n),
):
    scenarios.append(" ".join([label,*words(data),*words(up),*words(q),f"{steps:x}"]))
input_bytes = ("\n".join(scenarios)+"\n").encode()
(root/"scenarios.in").write_bytes(input_bytes)
canonical = {}
reports = {}
archive_tool = SCRATCH / "projection-triangular-seed-loop/compiler-copy.py"
for role, compiler in (("A", BASE_DRIVER), ("B", HERE / "compiler")):
    subprocess.run([sys.executable, archive_tool, "restore", compiler.parent.name], cwd=SCRATCH, check=True)
    try:
        expected = (compiler.parent / "compiler.sha256").read_text().split()[0]
        assert sha(compiler) == expected
        for form in ("original","decoded"):
            output = root/role/form
            output.mkdir(parents=True)
            obj = output/"entry.o"
            mode = "emit-compact" if form=="original" else "emit-compact-decoded"
            with (output/"emit.log").open("wb") as log:
                subprocess.run([compiler,src,input_path,"0",mode+"="+str(obj)],stdout=log,stderr=subprocess.STDOUT,check=True)
            meta = read(output/"entry.metadata.json")
            ports = [(bytes.fromhex(p["name"].split("-")[-1]).decode(),p["input_offset"]) for p in meta["inputs"]]
            assert ports==[("A",0),("R",6),("Q",12),("n",18)]
            assert len(meta["numeric_phases"])==1
            phase = meta["numeric_phases"][0]
            assert phase["private_map_phase"]["register_projection"]
            selected = {item["placement"] for item in phase["direct_private_maps"]}
            if role == "B":
                proof = phase.get("projection_seed")
                if arithmetic_copy:
                    assert proof is None
                else:
                    assert proof["complete"][2] == n and proof["validates_residual"], proof
                expected = "column-division" if arithmetic_copy else "register-column-division"
                assert expected in selected, (role,form,expected,selected)
            shutil.copytree(RUNTIME,output/"compact_runtime")
            (output/"main.rs").write_bytes((HERE/"host.rs").read_bytes())
            (output/"layout.rs").write_text(
                f'const INPUT_WORDS:usize={meta["input_words"]};\n'
                f'const OUTPUT_WORDS:usize={meta["output_words"]};\n'
                f'const INPUTS:&[(usize,usize,usize)]=&[(0,{m},{n}),(6,{n},{n}),(12,{m},{n}),(18,0,0)];\n'
                f'const OUTPUTS:&[(usize,usize,usize)]=&[(0,{m},{n}),(6,{n},{n}),(12,{m},{n})];\n')
            cmd=["rustc","--edition=2024","-C","opt-level=3","-C","panic=abort","-C","link-arg=entry.o","main.rs","-o","worker"]
            subprocess.run(qualify.compact_runtime_link(cmd,obj),cwd=output,check=True)
            assembly = subprocess.check_output(["otool","-tvV","-p","_"+phase["symbol"],obj],text=True)
            (output/"phase.asm").write_text(assembly)
            if role=="B":
                assert any("fmul.2d" in l and "[1]" in l for l in assembly.splitlines())
            upper = phase["projection_seed"]["upper"]
            assert phase["private_map_phase"]["carriers"][upper]["shape"] == [n,n] if (
                "carriers" in phase["private_map_phase"]
            ) else isinstance(upper,int)
            report = {"Object_sha256":sha(obj),"phase":phase["symbol"],"upper_seed":upper,"statuses":{}}

            for kind, limits in (("ordinary",[]),("bounded",["1048576","64"]),("denied",["0","0"])):
                observed = subprocess.check_output([output/"worker",*limits],input=input_bytes).decode()
                (output/(kind+".stdout")).write_text(observed)
                observable = [row for row in observed.splitlines() if not row.startswith("storage ")]
                assert observable == canonical.setdefault(kind, observable), (role,form,kind)
                statuses=[line for line in observable if line.startswith('status ')]
                assert len(statuses)==len(scenarios)
                if kind!="denied":
                    for label in ("empty","one","all","zero-norm","retry"):
                        assert f"status {label} 0 0" in statuses
                report["statuses"][kind] = statuses
            reports[f"{role}/{form}"] = report
    finally:
        subprocess.run([sys.executable, archive_tool, "archive", compiler.parent.name], cwd=SCRATCH, check=True)

if scaled_norm:
    for form in ("original", "decoded"):
        assert reports[f"A/{form}"]["Object_sha256"] == reports[f"B/{form}"]["Object_sha256"]
write(root/"receipt.json",reports)
print(f"Verified {m}x{n} exact projection results in both artifact forms and all heap modes.")
