from common import *

plan = read(HERE/"studies/private-bank-map-placement/plan.json")
records = {}
for role in "AB":
    arm = read(valid(plan["arms"][role]))
    case = arm["inventory"]["cases"]["gramschmidt"]["original"]
    obj = valid(case["object"])
    phase, = read(valid(case["metadata"]))["numeric_phases"]
    assert phase["symbol"]=="mech_compact_numeric_5"
    lines = subprocess.check_output(["otool","-tvV","-p","_"+phase["symbol"],obj],text=True).splitlines()
    start = next(i for i,s in enumerate(lines) if s.rstrip()==f'_{phase["symbol"]}:')
    instructions = {}
    for line in lines[start+1:]:
        parts = line.split(maxsplit=1)
        if len(parts)!=2 or len(parts[0])!=16:
            break
        at = int(parts[0],16)
        if at >= phase["code_bytes"]:
            break
        instructions[at] = line
    assert len(instructions)*4 == phase["code_bytes"]
    (HERE/(role+"-phase.asm")).write_text("\n".join(instructions.values())+"\n")
    source_work = read(HERE/(role+"-work.json"))
    for form in ("original","decoded"):
        work = source_work["gramschmidt/"+form]
        assert work["full_liveout_transcript_matches"]
        assert work["run"]["storage"] == ["storage 3 16800 0 0 16800"]*2
        assert sum("source-work actual Some(5)" in s and "phase_calls: 1" in s for s in work["trace"])==1
    records[role] = {"object_sha256":sha(obj),
        "private_code_bytes":phase["code_bytes"],"private_stack_bytes":phase["stack_bytes"],
        "direct_placements":phase.get("direct_private_maps",[]),"disassembly_sha256":sha(HERE/(role+"-phase.asm"))}
    if role=="A":
        assert all(op in instructions[address] for address,op in [
            (0x8c8,"ldr"),(0x8cc,"str"),(0x8d4,"#0xa0"),(0x8d8,"b.lo"),
            (0xe20,"b.lo"),(0x1ba8,"ldr"),(0x1bac,"str"),
        ])
    else:
        assert [(item["placement"],item["cells"]) for item in records[role]["direct_placements"]]==[("complete",20),("same-cell",600)]
fixture=(FIXTURE/"gramschmidt.mec").read_text()
assert '[a[i,k] / norm | i <- 1u64..=20u64]' in fixture
assert '((j == k)? | true => column[i] | false => q[i,j])' in fixture
assert '| j <- 1u64..=30u64]' in fixture
assert 'k + 1u64' in fixture and 'k <= columns' in fixture
case_input=valid(read(valid(plan["arms"]["A"]))["inventory"]["cases"]["gramschmidt"]["original"]["object"]).parent/"inputs.json"
assert read(case_input)["n"]=={"u64":30}
records["source_derived_copy_counts"]={"verified_successful_pivots":30,
    "old_f64_cells_copied_at_each_pivot":{"normalized_column":20,"selected_q_column":20},
    "total_old_scratch_to_bank_copy_bytes":2*20*30*8,
    "current_scratch_to_bank_copy_bytes_for_these_maps":0,
    "qualifier":"Counts cover the two scratch publication loops and exclude ordinary bank initialization and final results."}
write(HERE/"physical.json",records)
print(records["source_derived_copy_counts"])
