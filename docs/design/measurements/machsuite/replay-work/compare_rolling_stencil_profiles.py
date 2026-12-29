"""Compare the byte-verified numerical and packing scopes at both periods."""
from pathlib import Path
import sys

from attribute_window import decode
from audit_staged_packed_magnitude import classify
from recover_workers import digest, read, write

stem,parent = sys.argv[1:]
directory = Path(stem+"-proof")
proof = read(directory/"emitted.json")
sets = {role:read(Path(name+"-window-profile/results.json"))
        for role,name in (("A",parent),("B",stem))}
result = {}
for case,fact in proof.items():
    result[case] = {}
    for role, suite in sets.items():
        assert suite[case]["meta"]["sha"] == fact["objects"][role]
        label = case.replace("/", "-")
        asm = (directory/f"{label}-{role}.asm").read_text()
        machine = decode(asm)
        group = fact["arithmetic"][role]
        [pack] = classify(asm,False,2)
        per_period = {}
        for period in (173,277):
            profile = suite[case]["results"][f"mech-{period}"]
            hits = {int(pc):n for pc,n in profile["leaf_samples"].items()}
            numerical = [pc for pc in hits if group["first"] <= pc <= group["last"]]
            extraction = [pc for pc in numerical if machine[pc][0] == "ext.16b"]
            pack_sites = [pc for pc in hits if pack["first"] <= pc <= pack["last"]]
            n = sum(profile["symbols"].values())
            assert sum(hits[pc] for pc in numerical) > 0
            per_period[period] = dict(
                samples=n,
                leaf_pct=100*sum(hits.values())/n,
                main_pct=100*sum(hits[pc] for pc in numerical)/n,
                extract_pct=100*sum(hits[pc] for pc in extraction)/n,
                pack_pct=100*sum(hits[pc] for pc in pack_sites)/n,
            )
        result[case][role] = per_period
    print(case,{role:{period:{k:round(v,2) for k,v in m.items()}
                         for period,m in profiles.items()}
                for role,profiles in result[case].items()},flush=True)
write(directory/"profile-shares.json",{"scopes":result,"candidate_profile_sha256":digest(
    Path(stem+"-window-profile/results.json"))})
