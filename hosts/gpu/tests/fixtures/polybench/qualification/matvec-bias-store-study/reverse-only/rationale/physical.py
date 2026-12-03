"""Count MVT product-bank traffic and bias instructions on both linked forms."""
from pathlib import Path
import runpy
import sys

from common import HERE, SCRATCH, read, sha, write

probe_directory = SCRATCH / "row-run-projection-suite"
sys.path.insert(0, str(probe_directory))
measure = runpy.run_path(str(probe_directory / "count-native.py"))["run_counts"]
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
        "partial_load": [0x900],
        "product_write": [
            0x63c, 0x954, 0x684, 0x690, 0x69c, 0x6ac, 0x99c, 0x9b0, 0x9c8, 0x9e0,
        ],
        "bias_result_load": [0x814, 0x760],
        "bias_result_write": [0x81c, 0x768],
        "bias_input_load": [0x810, 0x75c, 0x67c, 0x688, 0x694, 0x6a4, 0x994, 0x9a4, 0x9bc, 0x9d4],
        "bias_add": [0x818, 0x764, 0x680, 0x68c, 0x698, 0x6a8, 0x998, 0x9a8, 0x9c0, 0x9d8],
    },
}
groups = sorted({group for arm in sites.values() for group in arm})
report = {}
for arm, entries in arms.items():
    report[arm] = {}
    qualifications = read(entries / "qualification.json")["cases"]["mvt"]
    for form in ("original", "decoded"):
        directory = entries / "mvt" / form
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
assert [a["result_bank_loads"], b["result_bank_loads"]] == [240, 200], report
assert [a["result_bank_stores"], b["result_bank_stores"]] == [320, 280], report
assert a["site_counts"]["bias_add"] == b["site_counts"]["bias_add"] == 80
assert a["site_counts"]["bias_input_load"] == b["site_counts"]["bias_input_load"] == 80
assert a["bias_add_instructions"] == b["bias_add_instructions"] == 40
assert a["storage"] == b["storage"]
write(HERE / "physical.json", {
    "case": "mvt",
    "forms": report,
    "removed_result_word_loads": 40,
    "removed_result_word_stores": 40,
    "change_in_bias_add_instructions": b["bias_add_instructions"] - a["bias_add_instructions"],
})
print(a["result_bank_loads"], b["result_bank_loads"], a["result_bank_stores"], b["result_bank_stores"])
