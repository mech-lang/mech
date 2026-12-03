"""Count MVT product-bank traffic and bias instructions on both linked forms."""
from pathlib import Path
import runpy
import sys

from common import HERE, SCRATCH, read, sha, write

probe_directory = SCRATCH / "row-run-projection-suite"
sys.path.insert(0, str(probe_directory))
probe_tools = runpy.run_path(str(probe_directory / "count-native.py"))
measure = probe_tools["run_counts"]
arms = {
    "A": SCRATCH / "matvec-register-seed/qualified/entry",
    "B": HERE / "training/entry",
}
# The qualified MINI call reaches only eight-column tiles. The general
# narrow and odd shapes are covered separately by the raw output witnesses.
sites = {
    "A": {
        "partial_load": [0x8f8],
        "product_write": [0x620, 0x94c, 0x65c, 0x660, 0x664, 0x668, 0x988, 0x990, 0x998, 0x9a0],
        "bias_result_load": [0x818, 0x7f0, 0x708, 0x73c],
        "bias_result_write": [0x820, 0x7f8, 0x710, 0x744],
        "bias_input_load": [0x814, 0x7ec, 0x704, 0x738],
        "bias_add": [0x81c, 0x7f4, 0x70c, 0x740],
    },
    "B": {
        "partial_load": [0xd38, 0xaec],
        "product_write": [
            0x8a8, 0xd8c, 0xb48, 0x8f0, 0x900, 0x910, 0x91c,
            0xdd4, 0xde8, 0xe00, 0xe18, 0xb90, 0xba4, 0xbbc, 0xbd4,
        ],
        "bias_input_load": [
            0xb00, 0x8e8, 0x8f8, 0x908, 0x914, 0xdcc, 0xddc, 0xdf4, 0xe0c, 0xb88, 0xb98, 0xbb0, 0xbc8,
        ],
        "bias_add": [
            0xb44, 0x8ec, 0x8fc, 0x90c, 0x918, 0xdd0, 0xde0, 0xdf8, 0xe10, 0xb8c, 0xb9c, 0xbb4, 0xbcc,
        ],
    },
}
groups = sorted({group for arm in sites.values() for group in arm})
report = {}
for arm, entries in arms.items():
    report[arm] = {}
    qualifications = read(entries / "qualification.json")["cases"]["mvt"]
    for form in ("original", "decoded"):
        directory = entries / "mvt" / form
        if arm == "B":
            op = probe_tools["disassemble"](directory / "entry.o")
            assert op[0xad0]["op"] == "sub" and op[0xb00]["args"] == "d21, [x5, x3]"
            assert op[0xb80]["op"] == "cbnz" and "0xae8" in op[0xb80]["args"]
            assert all("[sp" not in op[at]["args"] for at in range(0xae8, 0xb81, 4))
        receipt = measure(
            directory, HERE / "probes" / arm / form, "mech_compact_closed_v2",
            {addr: group for group, addresses in sites[arm].items() for addr in addresses},
        )
        counts = dict.fromkeys(groups, 0)
        add_instructions = 0
        for site in receipt["sites"]:
            group, opcode, first = site["group"], site["op"], site["args"].split(",")[0]
            if "add" in group:
                assert opcode in ("fadd", "fadd.2d"), site
                add_instructions += site["hits_per_call"]
            elif group.endswith(("load", "reload")):
                assert opcode in ("ldr", "ldur"), site
            else:
                assert opcode in ("str", "stur"), site
            lanes = 2 if first.startswith("q") or opcode == "fadd.2d" else 1
            counts[group] += site["hits_per_call"] * lanes
        report[arm][form] = {
            "site_counts": counts,
            "bias_add_instructions": add_instructions,
            "result_bank_loads": counts["partial_load"] + counts["bias_result_load"],
            "result_bank_stores": counts["product_write"] + counts["bias_result_write"],
            "storage": qualifications[form]["calls"]["actual"]["storage"],
            "object_sha256": receipt["object_sha256"],
        }
    assert report[arm]["original"] == report[arm]["decoded"]
a, b = (report[role]["original"] for role in arms)
assert [a["result_bank_loads"], b["result_bank_loads"]] == [240, 160], report
assert [a["result_bank_stores"], b["result_bank_stores"]] == [320, 240], report
assert a["site_counts"]["bias_add"] == b["site_counts"]["bias_add"] == 80
assert a["site_counts"]["bias_input_load"] == b["site_counts"]["bias_input_load"] == 80
assert a["storage"] == b["storage"]
write(HERE / "physical.json", {
    "case": "mvt",
    "forms": report,
    "removed_result_word_loads": 80,
    "removed_result_word_stores": 80,
    "final_forward_inner_loop_stack_accesses": 0,
    "previous_fusion_bias_cursor_reload_spill": 80,
    "change_in_bias_add_instructions": b["bias_add_instructions"] - a["bias_add_instructions"],
})
print(a["result_bank_loads"], b["result_bank_loads"], a["result_bank_stores"], b["result_bank_stores"])
