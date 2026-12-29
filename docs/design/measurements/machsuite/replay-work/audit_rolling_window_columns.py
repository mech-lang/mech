"""Check the initialized packed-column loop and exact linked helper words."""
from pathlib import Path
import sys

from attribute_window import decode, loops
from audit_deinterleaved_halfword_packs import disassemble, live_words, verify
from audit_staged_packed_magnitude import leaf
from recover_workers import digest, read, write


def body(asm, rolling):
    code = decode(asm)
    found = []
    for first, last, histogram in loops(code):
        products = sum(n for op,n in histogram.items() if op.startswith(("smull", "smlal")))
        if products != 54:
            continue
        extracts = histogram["ext.16b"]
        if bool(extracts) != rolling:
            continue
        reached = [code[pc] for pc in range(first, last+4, 4)]
        loads = sum((2 if op == "ldp" else 1) for op,args in reached
                    if op in ("ldr","ldur","ldp") and args.startswith("q") and "[sp" not in args)
        stack = [(op,args) for op,args in reached if "[sp" in args]
        found.append(dict(first=first,last=last,instructions=len(reached),ops=histogram,
                          loads=loads,load_operand_bytes=loads*16,stack=stack))
    return min(found,key=lambda f:(f["instructions"],f["first"]))


def preflight(stem, parent):
    root = Path(stem+"-proof")
    root.mkdir(exist_ok=True)
    probes = read(Path(stem+"-probe-objects/results.json"))
    cases = {case for case,row in probes.items() if row["changed"]}
    assert cases == {f"stencil2d/{size}" for size in ("small","stock","large")},cases
    result = {}
    geometry = read(Path("stencil2d-horizontal-load-opportunity.json"))
    for case in sorted(cases):
        files = {"A":Path(parent+"-qualified",case,"original","entry.o"),
                 "B":Path(stem+"-probe-objects",case,"entry.o")}
        symbol, prior = leaf(files["A"])
        candidate = disassemble(files["B"],symbol)
        a,b = body(prior,False),body(candidate,True)
        for role,asm in (("A",prior),("B",candidate)):
            (root/(case.replace("/","-")+f"-{role}.asm")).write_text(asm)
        assert digest(files["B"]) == probes[case]["sha256"]
        assert a["loads"] == 15 and b["loads"] == 5,(case,a,b)
        assert b["ops"]["ext.16b"] == 10
        for op in ("smull.4s","smull2.4s","smlal.4s","smlal2.4s"):
            assert a["ops"][op] == b["ops"][op]
        iterations = geometry[case]["full_groups"]-1
        estimate = (a["loads"]-b["loads"])*iterations - b["loads"]
        report = dict(symbol=symbol, objects={k:digest(v) for k,v in files.items()},
                      baseline=a,candidate=b,arithmetic={"A":a,"B":b},
                      loop_loads_saved_after_priming=estimate,
                      leaf_words={"A":live_words(prior)[1],"B":live_words(candidate)[1]})
        result[case] = report
        print(case, f"{a['loads']} → {b['loads']} vector loads per 24 outputs, "
                    f"{a['instructions']} → {b['instructions']} instructions, "
                    f"{len(b['stack'])} stack operands, {estimate} loads saved per row band",
              flush=True)
    write(root/"emitted.json",result)


stem,parent,*options=sys.argv[1:]
if options:
    verify(stem)
else:
    preflight(stem,parent)
