"""Count instructions from the exact qualified Objects in an untimed witness."""
from collections import Counter
import re
import runpy

from common import BASE, HERE, read, sha, valid, write

counting = runpy.run_path(str(HERE / "count-native.py"))
arms = {role: read(path) for role,path in (("A",BASE),("B",HERE / "qualified/arm/arm.json"))}
case = "2mm"
forms = ("original", "decoded")


def signatures(arm, name, form):
    entry = arm["inventory"]["cases"][name][form]
    whole = arm["boundary_workers"]["cases"][name][form]["whole"]
    assert sha(whole["argv"][0]) == whole["sha256"]
    return {
        "object": sha(valid(entry["object"])),
        "entry": sha(valid(entry["worker"])),
        "whole": whole["sha256"],
        "arguments": whole["argv"][1:],
        "inputs": entry["packets_sha256"],
        "source": entry["source_sha256"],
    }


protected = {}
for name in ("3mm", "gemm", "doitgen", "atax"):
    protected[name] = {}
    for form in forms:
        previous,current = (signatures(arm,name,form) for arm in arms.values())
        assert previous == current, (name, form)
        protected[name][form] = current

report = {}
for form in forms:
    report[form] = {}
    for role, arm in arms.items():
        signature = signatures(arm,case,form)
        obj = valid(arm["inventory"]["cases"][case][form]["object"])
        meta = read(obj.parent / "entry.metadata.json")["automatic_matrix_storage"]
        arithmetic = meta["arithmetic"]
        schedule = meta["row_tiled_product_chain"]
        assert ("intermediate_full_band_layout" in schedule) == (role == "B")
        symbol = arithmetic["symbol"]
        start = counting["MACH"]["symbol"](obj.parent, str(obj), symbol)
        sites = {}
        for addr, op in counting["disassemble"](obj).items():
            if not start <= addr < start + arithmetic["code_bytes"]:
                continue
            tag, args = op["op"], op["args"]
            if tag == "fmul.2d" and "[" in args:
                sites[addr] = "fmul.2d lane"
            elif tag in {"fmul","fmul.2d","fadd","fadd.2d","ld1r.2d","uzp1.2d","uzp2.2d"}:
                sites[addr] = tag
            elif tag in {"ldr","ldur","str","stur","ldp","stp"} and "[sp" in args:
                sites[addr] = "direct stack access"
            elif tag in {"str", "stur"} and re.fullmatch(r"[dq]\d+, \[x\d+(?:, x\d+(?:, lsl #\d+)?)?\]", args):
                sites[addr] = "matrix store"
            elif tag in {"ldr","ldur","ldp"} and args.startswith("q"):
                sites[addr] = "pair of vector loads" if tag == "ldp" else "vector load"
        out = HERE / "census" / form / role
        data = counting["run_counts"](obj.parent, out, symbol, sites)
        totals = Counter()
        for site in data["sites"]:
            totals[site["group"]] += site["hits_per_call"]
        totals["f64_products_including_epilogues"] = totals["fmul"] + 2*(totals["fmul.2d"] + totals["fmul.2d lane"])
        totals["f64_additions_including_epilogues"] = totals["fadd"] + 2*totals["fadd.2d"]
        offsets = data["matrix_scratch_store_offsets"]
        assert offsets == list(range(0, 576, 8)), (role, form, offsets)
        report[form][role] = {
            "arithmetic": arithmetic,
            "schedule": schedule,
            "work": totals,
            "intermediate_bytes_written": 8 * len(offsets),
            "actors": signature,
            "probe": {"path": str(out / "counts.json"), "sha256": sha(out / "counts.json")},
        }
        print(form, role, dict(totals), flush=True)
    before,after = (report[form][r]["work"] for r in "AB")
    for key in ("f64_products_including_epilogues","f64_additions_including_epilogues", "matrix store"):
        assert before[key] == after[key], (form,key)
    assert 0 < after["ld1r.2d"] < before["ld1r.2d"], form
    assert after["fmul.2d lane"] > 0, form
    assert after["vector load"] + 2*after["pair of vector loads"] > before["vector load"] + 2*before["pair of vector loads"], form

write(HERE / "packed-producer-two-columns-physical.json", {
    "case": case,
    "eligible_for_timing": True,
    "work": "Store the same band bytes in term-major order. Reduce broadcast loads while preserving ordered arithmetic.",
    "variants": report,
    "protected_original_and_decoded_workers": protected,
    "edge_qualification_sha256": sha(HERE/"edge/qualification.json"),
    "measured_source_sha256": sha(HERE/"source.patch"),
})
