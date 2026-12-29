"""Validate all checked loads, live packed bytes, result writes and timed worker instructions."""
from pathlib import Path
from hashlib import sha256
import sys
from attribute_window import decode,loops
import audit_deinterleaved_halfword_packs as shared
from audit_deinterleaved_halfword_packs import live_words,verify
from verify_window_masks import disassemble,literals,checked_leaf
from audit_padded_halfword_stencil_rows import OutputPackedTrace
from audit_staged_packed_magnitude import classify,leaf
from recover_workers import read,write,digest
shared.checked_leaf=checked_leaf

def inspect(stem,parent):
    case='stencil2d/stock'
    probes=read(Path(stem+'-probe-objects/results.json'))
    assert len(probes)==30 and {k for k,v in probes.items() if v['changed']}=={case}
    out=Path(stem+'-proof')
    paths = {"A": Path(parent + "-qualified", case, "original", "entry.o"),
             "B": Path(stem + "-probe-objects", case, "entry.o")}
    symbol, _ = leaf(paths["A"])
    assert digest(paths["B"]) == probes[case]["sha256"]
    assert digest(paths["A"])==digest(Path("complete-span-progress-window-profile",case,"entry.o"))
    fixture = Path("cases", case)
    values = read(fixture / "typed-inputs.json")
    grid = values["source-grid"]["values"]
    factors = values["filter"]["values"]
    output = read(fixture / "typed-fixture.json")["expected"]
    reference = b"".join(int(v).to_bytes(8, "little", signed=True) for v in output)
    assert len(grid)==len(output)==8192
    words,bodies,pack,counts,writes,masks,widenings = {},{},{},{},{},{},{}
    for role,path in paths.items():
        asm = disassemble(path, symbol)
        (out / f"stencil2d-stock-{role}.asm").write_text(asm)
        words[role] = live_words(asm)[1]
        masks[role]=literals(asm)
        code = decode(asm)
        lo, hi, ops = min((part for part in loops(code)
                          if part[2]["smlal.4s"] == 24 and part[2]["smull.4s"] == 3),
                         key=lambda part: part[1] - part[0])
        bodies[role] = dict(first=lo, last=hi, instructions=sum(ops.values()), ops=ops,
                            stack_operands=sum("[sp" in code[pc][1] for pc in range(lo, hi+4, 4)))
        [pack[role]] = classify(asm, False, 2)
        assert not bodies[role]["stack_operands"]
        trace = OutputPackedTrace(asm, grid, factors)
        counts[role] = trace.run()
        assert trace.regions["output"][1] == reference
        assert len(trace.result_writes) == len(grid)
        writes[role] = sum(trace.result_writes.values())
        widenings[role]=counts[role]['ops']['sshll2.2d']
        repeated={i for i,n in trace.result_writes.items() if n>1}
        assert all(n<=2 for n in trace.result_writes.values())
        assert repeated=={r*64+x for r in range(0 if role=='A' else 123,126) for x in (54,55)}
        print(case,role,'instructions',counts[role]['instructions'],'write cells',writes[role],'widenings',widenings[role],flush=True)
    a,b=(counts[r] for r in 'AB')
    assert writes["A"]-writes["B"]==246
    assert widenings['A']-widenings['B']==123
    for k in ('packed_read_bytes','packed_write_bytes'):assert a[k]==b[k]
    for op in ("smull.4s", "smull2.4s", "smlal.4s", "smlal2.4s"):
        assert a["ops"][op] == b["ops"][op]
    write(out/'emitted.json',{case:dict(symbol=symbol,objects={k:digest(v) for k,v in paths.items()},leaf_words=words,
            mask_words=masks,baseline=pack['A'],candidate=pack['B'],arithmetic=bodies,counts=counts,
            writes=writes,widenings=widenings,output_sha256=sha256(reference).hexdigest())})

stem,parent,*opts=sys.argv[1:]
if opts: verify(stem)
else: inspect(stem,parent)
