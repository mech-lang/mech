"""Attribute ordered unit increments in the exact sampled Radix workers."""
from pathlib import Path
from recover_workers import read,write,digest
from attribute_score_row import instructions
from attribute_segmented_prefix import observations


def analyze(size):
    before = Path("segmented-prefix-radix-profile")
    after = Path("counter-fold-radix-profile")
    metadata = []
    for qualified, profile in (("segmented-prefix-qualified",before),("counter-fold-qualified",after)):
        folder = Path(qualified,"radix",size,"original")
        info = read(folder/"entry.metadata.json")
        assert info["object_sha256"] == digest(folder/"entry.o") == digest(profile/size/"entry.o")
        metadata.append(info)
    first, last = metadata
    assert "indexed_histogram_runs" not in first
    for key in ("segmented_prefix_runs","stable_scatter_runs","grouped_add_runs"):
        assert first[key] == last[key]
    run, = last["indexed_histogram_runs"]
    values = read(Path("cases/radix",size,"typed-inputs.json"))["items"]["values"]
    assert len(values) == run["last"] and min(values) >= 0
    assert run["last_bucket"] == len(values)+1
    old_origin,old = instructions(before/size/"mech-entry.asm")
    origin,current = instructions(after/size/"mech-entry.asm")
    # Ordinary checked owner path on the qualified, nonnegative fixture.
    branches = {0x390:0x3ac, 0x40c:0x418, 0x42c:0x460, 0x478:0x488, 0x498:0x4c0, 0x4cc:0x36c}
    previous = []
    pc = 0x36c
    while pc not in previous:
        previous.append(pc)
        if pc in branches:
            assert int(old[pc][1].split(" <")[0].split()[-1],16)-old_origin == branches[pc]
            pc = branches[pc]
        else:
            pc += 4
    assert pc == 0x36c
    accepted = []
    for end,(op,args) in current.items():
        if op != "b.lo": continue
        start = int(args.split()[0],16)-origin
        if end-start != 108: continue
        ops = [current[at][0] for at in range(start,end+4,4)]
        if ops[:7] == ["ldr","mov","add","cmp","csel","cmp","b.ge"] and ops[19]=="b.ne":
            accepted.append((start,end))
    (start,end),=accepted
    for index in (6,19):
        branch = start+index*4
        assert int(current[branch][1].split()[0],16)-origin == branch+12
    success = [start+4*i for i in range(28) if i not in (7,8,20,21)]
    assert len(success)==24 and all(current[pc][0]!='blr' for pc in success)
    stats = {}
    for label,asm,pcs in (("before",old,previous),("after",current,success)):
        stats[label] = dict(instructions=len(pcs), stack=sum("[sp" in asm[pc][1] for pc in pcs),
                            payload_reads=sum(asm[pc][0]=="ldr" and "lsl #3]" in asm[pc][1] for pc in pcs),
                            payload_writes=sum(asm[pc][0]=="str" and "lsl #3]" in asm[pc][1] for pc in pcs))
    samples={}
    for period in (173,277):
        a = observations(before,size,period,old)
        b = observations(after,size,period,current)
        hits = sum(b.get(pc,0) for pc in success)
        assert hits
        samples[period] = dict(previous_entry=sum(a.values()),current_entry=sum(b.values()),
                               previous_histogram=sum(a.get(pc,0) for pc in previous),
                               current_histogram=hits)
    return dict(baseline_object=first['object_sha256'],candidate_object=last['object_sha256'],
                admitted=run,code_bytes=[first['code_bytes'],last['code_bytes']],
                stack_bytes=[first['stack_bytes'],last['stack_bytes']],
                before_path=previous,after_path=success,per_item=stats,
                source_updates=run['last']*16,samples=samples)


if __name__ == "__main__":
    evidence = {size:analyze(size) for size in ('small','stock','large')}
    write(Path("counter-fold-work.json"),evidence)
    for size, row in evidence.items():
        print(size,row['per_item'],[round(100*x['current_histogram']/x['current_entry'],1)
                                    for x in row['samples'].values()])
