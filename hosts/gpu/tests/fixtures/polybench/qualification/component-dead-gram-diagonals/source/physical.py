from common import *
import re

study = HERE/"studies/dead-gram-diagonals"
plans = (read(study/"plan.json"), read(HERE/"studies/dead-gram-diagonals-recheck/plan.json"))
assert plans[0]["arms"]==plans[1]["arms"]
trace={role:read(HERE/f"{role}-work.json") for role in "AB"}
program=next(case for case in read(FIXTURE/"cases.json")["cases"] if case["name"]=="correlation")
terms,columns=program["inputs"]["data"]["shape"]
forms={}
for form in ("original","decoded"):
    actors={}
    counts={}
    for role in "AB":
        arm=read(valid(plans[0]["arms"][role]))
        item=arm["inventory"]["cases"]["correlation"][form]
        obj=valid(item["object"])
        meta=read(obj.with_suffix(".metadata.json"))
        [view]=meta["transpose_product_views"]
        assert view["selected"] and view["symmetric_product"]
        site=view["consumer"]
        admitted=meta.get("dead_gram_diagonals",[])
        assert admitted==([{"site":site,"fill_bits":"3ff0000000000000"}] if role=="B" else [])
        work=trace[role]["correlation/"+form]
        assert work["objects"]["scored"]==sha(obj) and work["full_liveout_transcript_matches"]
        assert any(line.startswith(f"source-work actual Some({site}) ")
                   and f"materialized_cells: {columns*columns}," in line for line in work["trace"])
        asm=subprocess.check_output(["otool","-tvV","-p","_mech_compact_closed_v2",obj],text=True)
        main=asm.split("\n_mech_compact_closed_v2:\n",1)[-1].splitlines()
        start=int(next(line for line in main if re.match(r"^[0-9a-f]{16}\t",line)).split()[0],16)
        lines="\n".join(line for line in main if re.match(r"^[0-9a-f]{16}\t",line) and
                        int(line.split()[0],16)<start+meta["code_bytes"])
        counts[role]={op:len(re.findall(r"\t"+re.escape(op)+r"\t",lines))
                      for op in ("fmul","fadd","fmul.2d","fadd.2d")}
        actors[role]={"object":sha(obj),"code_bytes":meta["code_bytes"],"stack_bytes":meta["stack_bytes"],
                      "machine_arithmetic_sites":counts[role],"storage":work["run"]["storage"],
                      "diagonal_literal_proof":admitted}
    assert counts["A"]["fmul"]-counts["B"]["fmul"]==3
    assert counts["A"]["fadd"]-counts["B"]["fadd"]==3
    assert all(counts["A"][k]==counts["B"][k] for k in ("fmul.2d","fadd.2d"))
    assert trace["A"]["correlation/"+form]["trace"]==trace["B"]["correlation/"+form]["trace"]
    assert trace["A"]["correlation/"+form]["run"]==trace["B"]["correlation/"+form]["run"]
    forms[form]=actors
assert forms["original"]==forms["decoded"]
edges=HERE/"edge/B/receipt.json"
check=read(edges)
assert len(check)==10
assert sum(sum(policy["calls"] for policy in e["passes"].values()) for e in check.values())==360
write(HERE/"physical.json",{"forms":forms,"reached_dot_terms":terms,"output_columns":columns,
      "scalar_diagonal_dots_removed":columns//2,"removed_f64_multiplications":terms*(columns//2),
      "removed_f64_additions":terms*(columns//2),"edge_qualification_sha256":sha(edges),
      "qualified_calls":360,"heap_and_source_work_identical":True,"timing_observations":0})
print(f"Removed {columns//2} scalar diagonal dots and {terms*(columns//2)} terms in both artifact forms.")
