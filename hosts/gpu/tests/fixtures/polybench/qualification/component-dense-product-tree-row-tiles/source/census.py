from common import *
from collections import Counter
import runpy
from trials import signatures

counting = runpy.run_path("count-native.py")
accepted, candidate = map(read, (BASE, HERE/"qualified/arm/arm.json"))
protected = {}
for case in ("gemm", "atax", "doitgen"):
    a, b = (signatures(arm,case) for arm in (accepted,candidate))
    assert a == b, case
    protected[case] = a
write(HERE/"protected-workers.json", protected)
fixtures = read(FIXTURE/"cases.json")["cases"]
qualified = read(HERE/"edge/qualification.json")
for group, (name,) in GROUPS.items():
    fixture = fixtures[name] if isinstance(fixtures,dict) else next(c for c in fixtures if c["name"] == name)
    rows, intermediate = fixture["inputs"]["A"]["shape"][0], fixture["inputs"]["B"]["shape"][1]
    expected_retained = 0
    if name == "3mm":
        _, columns = fixture["inputs"]["D"]["shape"]
        expected_retained = intermediate * columns
    variants = {}
    for role, arm in (("A", accepted),("B", candidate)):
        form = valid(arm["inventory"]["cases"][name]["original"]["object"]).parent
        meta = read(form/"entry.metadata.json")["automatic_matrix_storage"]
        arith = meta["arithmetic"]
        obj = form/"entry.o"
        symbol = arith["symbol"]
        start = counting["MACH"]["symbol"](form,str(obj),symbol)
        schedule = meta.get("row_tiled_product_chain")
        assert bool(schedule) == (role == "B")
        sites = {}
        for address, op in counting["disassemble"](obj).items():
            if not start <= address < start+arith["code_bytes"]:
                continue
            tag, args = op["op"], op["args"]
            if tag in ("fmul", "fmul.2d", "fadd", "fadd.2d", "ld1r.2d"):
                sites[address] = tag
            elif tag in ("str", "stur") and args[0] in "dq" and "[x" in args:
                sites[address] = "matrix store"
            elif tag in ("ldr","ldur","str","stur","ldp","stp") and (args.startswith(("q","d")) or "[" in args) and "[sp" in args:
                sites[address] = "direct stack access"
        data = counting["run_counts"](form,HERE/"census"/name/role,symbol,sites)
        totals = Counter()
        for site in data["sites"]:
            totals[site["group"]] += site["hits_per_call"]
        totals["f64_products_including_epilogues"] = totals["fmul"] + 2*totals["fmul.2d"]
        totals["f64_additions_including_epilogues"] = totals["fadd"] + 2*totals["fadd.2d"]
        bound_rows = min(rows, schedule["maximum_producer_rows"]) if schedule else rows
        expected = (bound_rows * intermediate + expected_retained) * 8
        offsets = data["matrix_scratch_store_offsets"]
        assert len(offsets)*8 == expected, (name,role,offsets,expected)
        assert offsets == list(range(0,expected,8)), (name,role)
        variants[role] = {"arithmetic":arith,"row_tiled_schedule":schedule,
            "measured_unique_intermediate_bytes_written":expected, "counts":totals,
            "probe":{"path":str(HERE/"census"/name/role/"counts.json"), "sha256":sha(HERE/"census"/name/role/"counts.json")}}
        print(name,role,expected,dict(totals),flush=True)
    for kind in ("fmul","fmul.2d","fadd","fadd.2d","ld1r.2d"):
        a,b = (variants[r]["counts"][kind] for r in "AB")
        assert a == b, (name,kind,a,b)
    write(HERE/(group+"-physical.json"),{"case":name,
        "work":"Bound the unique initialized intermediate addresses while preserving all ordered products and epilogues.",
        "eligible_for_timing":True, "untimed_original_variants":variants, "protected_original_and_decoded_workers":protected,
        "edge_qualification_sha256":sha(HERE/"edge/qualification.json"),
        "measured_source_sha256":sha(HERE/"measured-source.patch")})
