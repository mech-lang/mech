"""Check the exact allocation removed by plain linked and source-work Objects."""
import re
from common import HERE, BASE, read, sha, valid, write

arms = {role: read(valid(ref)) for role, ref in read(HERE/"arms.json").items()}
diagnostics = {
    "A": read(HERE/"baseline-work.json"),
    "B": read(HERE/"candidate-work.json"),
}
qualifications = {role: read(valid(arm["entry_qualification"])) for role, arm in arms.items()}
case = "correlation"
summary = {}
row = re.compile(r"source-work actual Some\((\d+)\) Row \{ (.+) \}")
for form in ("original", "decoded"):
    records = {}
    for role, arm in arms.items():
        actor = arm["inventory"]["cases"][case][form]
        obj = valid(actor["object"])
        meta = read(obj.with_suffix(".metadata.json"))
        work = diagnostics[role][f"{case}/{form}"]
        assert work["full_liveout_transcript_matches"]
        assert work["objects"]["scored"] == sha(obj)
        parsed = {}
        for line in work["trace"]:
            match = row.fullmatch(line)
            if match:
                parsed[match[1]] = {key:int(value) for word in match[2].split(", ")
                                    for key,value in [word.split(": ")]}
        records[role] = {
            "object_sha256": sha(obj),
            "diagnostic_sha256": work["objects"]["observed"],
            "site_work": parsed,
            "storage": qualifications[role]["cases"][case][form]["calls"]["actual"]["storage"],
            "code_bytes": meta["code_bytes"],
            "stack_bytes": meta["stack_bytes"],
            "division_reuse": meta.get("pointwise_division_reuse", []),
        }
    a,b = (records[role] for role in "AB")
    assert not a["division_reuse"] and len(b["division_reuse"]) == 1
    site = str(b["division_reuse"][0]["site"])
    for role, requests, size, peak in [("A",8,21728,14560),("B",7,14560,13440)]:
        stats = records[role]["storage"]
        assert (stats["requests"],stats["requested_bytes"],stats["peak_payload_bytes"]) == (requests,size,peak)
        assert stats["copied_bytes_runtime_counter"] == stats["zeroed_bytes"] == 0
        normal = records[role]["site_work"][site]
        assert normal["materialized_cells"] == 896
        assert (normal["payload_requests"],normal["requested_bytes"]) == ((1,7168) if role=="A" else (0,0))
    assert set(a["site_work"]) == set(b["site_work"])
    for unchanged in set(a["site_work"]) - {site}:
        for count in ("payload_requests","requested_bytes","materialized_cells"):
            assert a["site_work"][unchanged][count] == b["site_work"][unchanged][count]
    summary[form] = records
assert summary["original"] == summary["decoded"]
edge = read(HERE/"edge-B/qualification.json")
checks = sum(test["cases"] for source in edge["sources"].values()
             for art in source.values() for test in art["checks"].values())
write(HERE/"physical.json",{
    "correlation": summary,
    "checked_untimed_invocations": checks,
    "edge_evidence_sha256": sha(HERE/"edge-B/qualification.json"),
    "removed_payload_requests": 1,
    "removed_requested_bytes": 7168,
    "reduced_peak_payload_bytes": 1120,
})
print("Verified the 7,168-byte allocation removal and shared 896-cell traversal at the same source site.")
