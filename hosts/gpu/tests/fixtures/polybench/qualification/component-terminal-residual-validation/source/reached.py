"""Count only on untimed workers and verify full output before accepting a count."""
from pathlib import Path
import re
import shutil
from common import *

api_path = SCRATCH / "row-run-projection-suite/count-native.py"
code = api_path.read_text()
code = code.replace("def invoke(cwd,*args):", "def invoke(cwd,*args,input_data=None):")
code = code.replace("cwd=cwd,capture_output=True)", "cwd=cwd,capture_output=True,input=input_data)")
code = code.replace('"ldp","stp","orr","mov","and.16b","cmeq.2d"', '"ldp","stp","orr","mov","and","and.16b","cmeq.2d"')
code = code.replace(
    'control=invoke(out,out/"linked"); actual=invoke(out,counted)',
    '''packet = form / "call.stdin"
    input_data = packet.read_bytes() if packet.exists() else None
    control = invoke(out, out/"linked", input_data=input_data)
    actual = invoke(out, counted, input_data=input_data)''',
)
api = {}
exec(compile(code, str(api_path), 'exec'), api)
run = api["run_counts"]
subject = "mech_compact_numeric_5"
before = read(BASE)
after = read(HERE/"qualified/arm/arm.json")
a = valid(before["inventory"]["cases"]["gramschmidt"]["original"]["object"])
b = valid(after["inventory"]["cases"]["gramschmidt"]["original"]["object"])
points = {
    "A": {0x15b0:"paired_coefficient",0x17b0:"paired_residual_exponent",0x11d4:"scalar_residual_exponent"},
    "B": {0x1480:"paired_coefficient",0x1494:"paired_residual_load",0x1090:"scalar_residual_store",
          0x00ac:"publication_scan"},
}
exact = {}
for role, obj in (("A",a),("B",b)):
    receipt = run(obj.parent, HERE/"probes"/role, subject, points[role])
    exact[role] = {site["group"]:site["hits_per_call"] for site in receipt["sites"]}
assert exact["A"] == {"paired_coefficient":210,"paired_residual_exponent":210,"scalar_residual_exponent":15}
assert exact["B"] == {"paired_coefficient":210,"paired_residual_load":210,"scalar_residual_store":15,"publication_scan":300}

# The same candidate Object reaches the terminal scan with one requested pivot
# and an exceptional residual in the first scanned pair. The complete call
# returns the original source's nonfinite result after replay.
orig = HERE/"gram-replay/B/original"
directed = HERE/"terminal-witness"
directed.mkdir()
for name in ("entry.o","main.rs","layout.rs","worker"):
    shutil.copy2(orig/name,directed/name)
shutil.copytree(orig/"compact_runtime",directed/"compact_runtime")
assert sha(directed/"entry.o")==sha(b)
rows = (orig/"ordinary.stdin").read_text().splitlines(keepends=True)
row = next(line for line in rows if line.startswith("terminal-overflow "))
(directed/"call.stdin").write_text(row*2)
result = subprocess.check_output([directed/"worker"],input=(row*2).encode())
(directed/"call.stdout").write_bytes(result)
witness = run(directed,HERE/"probes/terminal-witness",subject,{0x00ac:"scan",0x00d0:"handoff"})
counts = {site["group"]:site["hits_per_call"] for site in witness["sites"]}
assert counts == {"scan":1,"handoff":0}, counts
objects = {}
for arm in (before,after):
    entry = arm["inventory"]["cases"]["gramschmidt"]
    assert entry["original"]["object"]["sha256"] == entry["decoded"]["object"]["sha256"]
    obj = valid(entry["original"]["object"])
    ops = api["disassemble"](obj)
    objects[sha(obj)] = f"0x{max(at for at in ops if at < (0x1a80 if obj==a else 0x1880)):x}"
assert len([1 for at,ins in api["disassemble"](a).items()
            if 0x17b0<=at<=0x1898 and ins["op"]=="cmeq.2d"]) == 20
assert len([1 for at,ins in api["disassemble"](a).items()
            if 0x11d4<=at<=0x1398 and ins["op"]=="and" and "0x7ff0000000000000" in ins["args"]]) == 20
receipt = {
    "reached":exact,"terminal_overflow":counts,"objects":objects,
    "previous_residual_exponent_checks":210*20+15*20,
    "current_residual_exponent_checks":300,
    "previous_residual_cells_checked":8700,
    "current_residual_cells_checked":600,
}
write(HERE/"physical.json",receipt)
print(json.dumps(receipt,indent=2))
