"""Verify the carry is declined when the next source cutoff advances by two."""
import runpy
from common import *

root = HERE / "cutoff-transfer"
root.mkdir()
source = root / "reflected-step-two.mec"
text = (FIXTURE / "durbin.mec").read_text()
assert text.count("k + 1u64") == 1
source.write_text(text.replace("40","16").replace("k + 1u64","k + 2u64").replace("Durbin","PairedSteps"))
original = next(row for row in read(FIXTURE / "cases.json")["cases"] if row["name"] == "durbin")
inputs = {"n": {"u64": 16}}
for name in ("r", "y"):
    inputs[name] = {"shape": [16, 1], "values": original["inputs"][name]["values"][:16]}
qualify = runpy.run_path(HERE / "qualify-reflections.py")["qualify"]
base = Path(sys.argv[1])
assert sha(base) == BASE_SHA
candidate = HERE / "selected/compiler"
assert sha(candidate) == (candidate.parent / "compiler.sha256").read_text().split()[0]
qualify(base, root / "baseline", None, source, inputs)
qualify(candidate, root / "candidate", root / "baseline", source, inputs)
before, after = (read(root / role / "receipt.json") for role in ("baseline", "candidate"))
for form in ("original", "decoded"):
    a, b = before[form], after[form]
    assert a["object_sha256"] != b["object_sha256"]
    assert a["results"] == b["results"]
    assert any(p.get("reflected_prefix_dot", {}).get("maximum") == 16 for p in b["phase_plans"])
print("The renamed 16-element source with a two-step cutoff matched both reference workers.", flush=True)
