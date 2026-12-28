"""Census of the two reached sections in the untimed ordinary Objects."""
import json
from pathlib import Path
import re
import subprocess

here = Path(__file__).resolve().parent
combined = here / "combined"

def record(case, arm, form, projection):
    origin = combined / arm / "entry" / case / form
    meta = json.loads((origin / "entry.metadata.json").read_bytes())
    if projection:
        phase, = meta["numeric_phases"]
        symbol = "_" + phase["symbol"]
        size = phase["code_bytes"]
    else:
        symbol = "_mech_compact_closed_v2"
        size = meta["code_bytes"]
    assembly = subprocess.check_output(["otool", "-tvV", "-p", symbol, origin/"entry.o"], text=True)
    assembly = assembly.split(f"{symbol}:\n", 1)[1]
    instructions = [line for line in assembly.splitlines() if re.match(r"^[0-9a-f]{16}\t",line)][:size//4]
    assert len(instructions)==size//4
    proof = {"object_sha256": meta["object_sha256"], "symbol": symbol, "code_bytes": size}
    if projection:
        assert phase["projection_seed"]["validates_residual"]
        pairs = [line for line in instructions if "\tldp\tq" in line]
        assert len(pairs) == (40 if arm=="candidate" else 0)
        tiles = sum((30-(pivot+pivot%2))//4 for pivot in range(1,31))
        proof.update({"wide_tiles":tiles, "wide_tile_matrix_vector_loads":80 if arm=="baseline" else 40,
                      "paired_read_sites":pairs, "reached_matrix_load_instructions":tiles*(80 if arm=="baseline" else 40)})
    else:
        generators = meta["closed_row_generators"]
        assert len(generators)==2 and all(g["paired_rows"]["paired_groups"]==32 for g in generators)
        count = [g["scratch_cells"] for g in generators]
        assert count == [896,896]
        groups = []
        for i in range(2,len(instructions)-1):
            store, advance, cmp, branch = instructions[i-2:i+2]
            if ("\tstr\t" in store and "lsl #3]" in store and "\tadd\t" in advance
                and "#0x1" in advance and "\tcmp\t" in cmp and "#0x380" in cmp and "\tb.lo\t" in branch):
                groups.append([store,advance,cmp,branch])
        assert len(groups)==(2 if arm=="baseline" else 0), groups
        proof.update({"scratch_cells_per_pass":count,"scratch_clear_loops":groups,
                      "reached_scratch_clear_stores":sum(count) if groups else 0})
    return proof

for case, folder in (("deriche","deriche-first-write-scratch"),("gramschmidt","projection-paired-loads")):
    proof={arm:{form:record(case,arm,form,case=="gramschmidt") for form in ("original","decoded")}
           for arm in ("baseline","candidate")}
    (here/folder/"physical.json").write_text(json.dumps(proof,indent=2)+"\n")
