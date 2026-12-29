"""Attribute strict C Backprop's weight-update loops by their exact PCs."""
from collections import Counter
import json
from pathlib import Path
import sys

from attribute_window import decode, loops
from audit_deinterleaved_halfword_packs import disassemble
from recover_workers import digest, expected, read, run, write

[profile_name] = sys.argv[1:]
profile = Path(profile_name).resolve()
result = {}
for size, repeats in (("small", 4400), ("stock", 1200), ("large", 650)):
    case = "backprop/" + size
    c = Path("cases", case).resolve()
    folder = profile / case / "profile"
    before = (folder / "profile-c.c").read_text()
    cast = "profile_start((void *)backprop, width, period);"
    assert before.count(cast) == 1
    declaration = "extern void update_weights(TYPE *, TYPE *, TYPE *, TYPE *, TYPE *, TYPE *, TYPE *, TYPE *, TYPE *, TYPE *, TYPE *, TYPE *);"
    updated = before.replace('void profile_start(void *, size_t, unsigned);',
                             declaration + '\nvoid profile_start(void *, size_t, unsigned);')
    (folder / "profile-c-update.c").write_text(updated.replace(cast, cast.replace("backprop", "update_weights")))
    command = read(c / "c-worker-command.json")
    mapping = {"backprop.c": str(c / "backprop.c"), "local_support.c": str(c / "local_support.c"),
               "adapter.c": "profile-c-update.c", "c-worker": "c-profile-update"}
    run([*(mapping.get(arg,arg) for arg in command), "sampler.o"], folder, "c-update-link")
    reference = disassemble(c / "c-worker", "_update_weights")
    profiled = disassemble(folder / "c-profile-update", "_update_weights")
    a, b = decode(reference), decode(profiled)
    assert [(pc, op) for pc, (op,_) in a.items()] == [(pc, op) for pc, (op,_) in b.items()]
    relocations = {pc:(op,args,b[pc][1]) for pc,(op,args) in a.items() if args != b[pc][1]}
    assert all(op in ("adrp","adr","add","b","bl","cbnz","cbz","tbnz","tbz","ldr")
               or op.startswith("b.") for op,_,_ in relocations.values())
    (folder / "c-weight-update.asm").write_text(profiled)
    stdout = run(["./c-profile-update", str(c/"input.data"), str(repeats),
                  str(max(b)+4), "173"], folder, "c-update-sample")
    (folder / "c-update-samples.txt").write_text(stdout)
    [data] = [line for line in stdout.splitlines() if line.startswith("{")]
    assert json.loads(data)["values"] == expected(case)["expected"]
    counts, total, update = Counter(), 0, 0
    for row in stdout.splitlines():
        if row.startswith("1 "):
            _, count, pc, _, symbol = row.split(" ", 4)
            total += int(count)
            if symbol == "update_weights":
                update += int(count)
            if int(pc) in b:
                counts[int(pc)] += int(count)
    assert total > 100 and sum(counts.values()) >= update
    groups = []
    for lo, hi, ops in loops(b):
        visits = sum(counts[pc] for pc in range(lo,hi+4,4))
        if visits >= 10:
            groups.append(dict(first=lo,last=hi,samples=visits,ops=ops))
    ranked = sorted(groups, key=lambda v:-v["samples"])
    print(case, total, f"{update/total:.1%} weight update",
          [(hex(v["first"]),v["samples"],sum(v["ops"].values())) for v in ranked[:4]],flush=True)
    result[size] = dict(samples=total, update_samples=update, loops=ranked, relocations=relocations,
                        reference_sha256=digest(c/"c-worker"))
write(profile / "c-update-profile.json",result)
