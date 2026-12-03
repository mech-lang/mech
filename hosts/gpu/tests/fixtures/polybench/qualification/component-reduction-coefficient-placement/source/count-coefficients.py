from pathlib import Path
import runpy

from common import BASE, FIXTURE, HERE, read, sha, valid, write

native = runpy.run_path(str(HERE / "count-native.py"))
# Exact instructions from the original and decoded artifacts. Names describe
# the operands confirmed in the surrounding disassembly.
correlation_sites = {
    "A": {
        "mean_division": (0xC9C, "fdiv.2d"),
        "variance_division": (0xC3C, "fdiv.2d"),
        "variance_sqrt": (0xC40, "fsqrt.2d"),
        "count_sqrt": (0xC30, "fsqrt"),
        "threshold_comparison": (0xC5C, "fcmge.2d"),
        "threshold_selection": (0xC6C, "bsl.16b"),
        "scale_multiplication": (0xC70, "fmul.2d"),
        "cell_division": (0xC74, "fdiv.2d"),
    },
    "B": {
        "mean_division": (0xC10, "fdiv.2d"),
        "variance_division": (0xC28, "fdiv.2d"),
        "variance_sqrt": (0xC2C, "fsqrt.2d"),
        "count_sqrt": (0xA2C, "fsqrt"),
        "threshold_comparison": (0xC48, "fcmge.2d"),
        "threshold_selection": (0xC58, "bsl.16b"),
        "scale_multiplication": (0xC5C, "fmul.2d"),
        "cell_division": (0xC90, "fdiv.2d"),
    },
}
results = {}
fixtures = {case["name"]: case for case in read(FIXTURE / "cases.json")["cases"]}
arms = {"A": read(BASE), "B": read(HERE / "qualified/arm/arm.json")}
for name in ("correlation", "covariance"):
    rows, columns = fixtures[name]["inputs"]["data"]["shape"]
    assert columns % 2 == 0
    pairs = columns // 2
    results[name] = {}
    for form in ("original", "decoded"):
        results[name][form] = {}
        for role, arm in arms.items():
            case = arm["inventory"]["cases"][name][form]
            obj = valid(case["object"])
            meta = read(valid(case["metadata"]))
            codes = native["disassemble"](obj)
            if name == "covariance":
                assert arms["A"]["inventory"]["cases"][name][form]["object"]["sha256"] == sha(obj)
                sites = {"mean_division": (0x344, "fdiv.2d")}
                if role == "B":
                    results[name][form][role] = results[name][form]["A"]
                    continue
            else:
                sites = correlation_sites[role]
            assert all(codes[at]["op"] == opcode for at, opcode in sites.values())
            point = HERE / "counted" / name / form / role
            raw = native["run_counts"](
                obj.parent, point, "mech_compact_closed_v2",
                {at: label for label, (at, _) in sites.items()},
            )
            counts = {p["group"]: p["hits_per_call"] for p in raw["sites"]}
            if name == "covariance":
                assert counts == {"mean_division": pairs}, counts
            else:
                cells = rows * pairs
                expected = {label: cells if role == "A" or label == "cell_division" else
                            1 if label == "count_sqrt" else pairs for label in sites}
                assert counts == expected, (name, form, role, counts)
            report = {
                "counts_per_call": counts,
                "object_sha256": sha(obj),
                "code_bytes": meta["code_bytes"],
                "stack_bytes": meta["stack_bytes"],
                "trace_sha256": sha(point / "counts.json"),
            }
            results[name][form][role] = report
            print(name, form, role, report, flush=True)
write(HERE / "physical.json", results)
