"""Compare the exact register kernel across natural and page-aligned placement."""
from common import C_INDEX, HERE, SCRATCH, read, sha, trial

source = SCRATCH / "carried-broadcast-product-chain"
physical = HERE / "placement.json"
proof = read(physical)["cases"]
assert all(placement["natural"]["arithmetic_sha256"] == placement["aligned"]["arithmetic_sha256"]
           for placement in proof.values())
output = HERE / "layout-only"
reason = (
    "Compare the same complete kernel bytes after changing the alignment of the register-row routine. "
    "Both compilers use the same graph, resource admission, arithmetic and strict C controls."
)
if not (output/"plan.json").is_file():
    trial("declare",output,"--name","page-alignment-only","--reason",reason,"--case","2mm",
          "--evidence",physical)
    trial("plan-component",output,"--a",source/"qualified/arm/arm.json",
          "--b",HERE/"qualified/arm/arm.json","--c",C_INDEX)
for stage in ("screen-whole","screen-entry","confirm-whole","confirm-entry"):
    if not (output/stage/"result.json").is_file():
        trial("run",output,"--stage",stage,"--sha256",sha(output/"plan.json"))
