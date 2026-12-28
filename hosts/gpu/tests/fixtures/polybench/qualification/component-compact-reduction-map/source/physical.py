"""Bind the eliminated stores and backing requests to normal qualified actors."""
import re
from common import HERE, read, sha, valid, write

arms = {role:read(valid(ref)) for role,ref in read(HERE/"arms.json").items()}
qualification = {
    role: read(valid(arm["entry_qualification"])) for role,arm in arms.items()
}
diagnostics = {
    "A": read(HERE/"baseline-work.json"),
    "B": read(HERE/"candidate-work.json"),
}
row = re.compile(r"source-work actual Some\((\d+)\) Row \{ (.+) \}")
forms = {}
for form in ("original","decoded"):
    pair = {}
    for role, arm in arms.items():
        obj = valid(arm["inventory"]["cases"]["correlation"][form]["object"])
        metadata = read(obj.with_suffix(".metadata.json"))
        work = diagnostics[role]["correlation/"+form]
        assert work["full_liveout_transcript_matches"] and work["objects"]["scored"] == sha(obj)
        sites = {}
        for line in work["trace"]:
            if match:=row.fullmatch(line):
                sites[match[1]] = {key:int(value) for field in match[2].split(", ")
                                  for key,value in [field.split(": ")]}
        stats = qualification[role]["cases"]["correlation"][form]["calls"]["actual"]["storage"]
        expected = (5,14112,13440) if role=="A" else (3,13664,13440)
        assert (stats["requests"],stats["requested_bytes"],stats["peak_payload_bytes"])==expected
        assert stats["copied_bytes_runtime_counter"]==stats["zeroed_bytes"]==0
        pair[role] = {
            "object_sha256":sha(obj),
            "diagnostic_sha256":work["objects"]["observed"],
            "text_bytes":metadata["code_bytes"],
            "stack_bytes":metadata["stack_bytes"],
            "storage":stats,
            "source_work":sites,
            "ordered_sums":metadata["fused_ordered_sums"],
        }
    a,b = (pair[role]["source_work"] for role in "AB")
    suffixes = [recipe["scalar_map_broadcast"] for recipe in pair["B"]["ordered_sums"]
                if "scalar_map_broadcast" in recipe]
    assert len(suffixes)==1
    store = str(suffixes[0]["store"])
    fields = ("payload_requests","requested_bytes","materialized_cells")
    assert set(a)-set(b)=={"8","13"}
    assert not set(b)-set(a)
    for eliminated in ("8","13"):
        assert tuple(a[eliminated][field] for field in fields)==(1,224,28)
    for site in b:
        assert tuple(a[site][field] for field in fields)==tuple(b[site][field] for field in fields)
    assert tuple(b[store][field] for field in fields)==(1,224,28)
    assert b["30"]["materialized_cells"]==896
    forms[form]=pair
assert forms["original"]==forms["decoded"]
witness=read(HERE/"edge-B/qualification.json")
count=sum(run["calls"] for source in witness["qualifications"].values()
          for form in source.values() for run in form["runs"].values())
write(HERE/"physical.json",{
    "forms":forms,
    "removed_payload_requests":2,
    "removed_requested_bytes":448,
    "removed_intermediate_stores":56,
    "checked_untimed_invocations":count,
    "source_witness_sha256":sha(HERE/"edge-B/qualification.json"),
})
print("Verified completed scaling uses its original 28-cell bank and drops two input banks in both linked forms.")
