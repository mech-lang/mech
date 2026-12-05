"""Compare the reached wide projection tile and guard in the linked Objects."""
from collections import Counter
import re
from common import *

proof = {}
for label, path in (("A", BASE), ("B", HERE/"candidate/arm/arm.json")):
    proof[label] = {}
    cases = read(path)["inventory"]["cases"]["gramschmidt"]
    for form in ("original","decoded"):
        item = cases[form]
        phase, = read(valid(item["metadata"]))["numeric_phases"]
        assert phase["projection_seed"]["validates_residual"]
        symbol = "_" + phase["symbol"]
        text = subprocess.check_output(["otool","-tvV","-p",symbol,str(valid(item["object"]))],text=True)
        body = text.split(symbol+":\n",1)[1].splitlines()[:phase["code_bytes"]//4]
        ops = {int(at,16):(op, "\t".join(operands)) for at,op,*operands in (line.split("\t") for line in body)}
        guards = [address for address,(op,args) in ops.items() if op=="cmp" and args.endswith(", #0x1b")]
        assert len(guards)==(1 if label=="A" else 2)
        guard = guards[0]
        if label=="A":
            assert ops[guard+4][0]=="b.lo" and ops[guard-4][0].startswith("movi.")
            enter = int(ops[guard+4][1],16)
            end, = [i for i in range(enter,max(ops),4) if ops[i] == ("b",hex(guard-4))]
        else:
            assert ops[guard+4][0]=="b.hs"
            enter = guard+8
            end = guards[1]+4
            assert ops[end]==("b.lo",hex(enter))
            assert int(ops[guard+4][1],16)==end+4
        count = Counter(ops[i][0] for i in range(enter,end+4,4))
        tiles = sum((30-(pivot+pivot%2))//4 for pivot in range(1,31))
        proof[label][form] = {"object_sha256":item["object"]["sha256"], "body_counts":dict(count),
                              "wide_tiles":tiles,"guard":body[(guard-min(ops))//4:(guard-min(ops))//4+2],
                              "backedge":body[(end-min(ops))//4],
                              "post_tile_extra_unconditional_branches":tiles if label=="A" else 0,
                              "post_tile_extra_zero_vector_initializations":tiles if label=="A" else 0}
for form in ("original","decoded"):
    a,b = (proof[role][form]["body_counts"] for role in ("A","B"))
    for op in ("ldr","str","fmul.2d","fadd.2d","fsub.2d"):
        assert a[op]==b[op], (form,op,a,b)
write(HERE/"physical.json",proof)
