"""Trace short-window packing and verify the separated wide native fallback."""
from collections import Counter
from hashlib import sha256
from pathlib import Path
import re
import subprocess
import sys

from attribute_window import decode
from audit_deinterleaved_halfword_packs import disassemble, live_words, verify
from audit_narrow_stencil_sums import arithmetic
from audit_padded_halfword_stencil_rows import OutputPackedTrace
from audit_paired_stencil_edges import GEOMETRY, expected_result, inputs
from audit_staged_packed_magnitude import classify, leaf
from profile_radix_hot_paths import OBJDUMP
from recover_workers import digest, read, write

CASE = "stencil3d/small"


def preflight(stem, baseline):
    probes = read(Path(stem + "-probe-objects/results.json"))
    assert len(probes) == 30 and {k for k, v in probes.items() if v["changed"]} == {CASE}
    out = Path(stem + "-proof")
    out.mkdir(exist_ok=True)
    paths = {
        "A": Path(baseline + "-qualified", CASE, "original", "entry.o"),
        "B": Path(stem + "-probe-objects", CASE, "entry.o"),
    }
    symbol, aa = leaf(paths["A"])
    bb = disassemble(paths["B"], symbol)
    start, b_words = live_words(bb)
    a_words = live_words(aa)[1]
    assert probes[CASE]["sha256"] == digest(paths["B"])
    relocs = subprocess.check_output([OBJDUMP, "-r", paths["B"]], text=True)
    [(where, wide)] = [
        (int(pos, 16) - start, target) for pos, target in re.findall(
            r"(?m)^([0-9a-f]+)\s+ARM64_RELOC_BRANCH26\s+(_\.Lfn\d+)$", relocs)
        if start <= int(pos, 16) < start + len(b_words) * 4
    ]
    cc = disassemble(paths["B"], wide)
    c_words = live_words(cc)[1]
    assert c_words == a_words, "the cold leaf must retain the original checked word schedule"
    assert decode(bb)[where][0] == "bl"
    before_root, after_root = (
        live_words(disassemble(paths[role], "_mech_compact_closed_v2"))[1] for role in "AB"
    )
    assert before_root == after_root
    for suffix, asm in (("A", aa), ("B", bb), ("wide", cc)):
        (out / f"stencil3d-small-{suffix}.asm").write_text(asm)
    loop_a, loop_b = arithmetic(aa, False), arithmetic(bb, True)
    assert loop_a["stack_operands"] == loop_b["stack_operands"] == 0
    [pack_a] = classify(aa, False, 4)
    [pack_b] = classify(bb, False, 2)

    grid, factors = inputs(CASE)
    boundaries = {}
    work = {}
    for key, data in [("fixture", grid), *[(str(x), [x] * len(grid))
                     for x in (-5462, -5461, 5461, 5462)]]:
        ref, expected_edges = expected_result(data, factors, GEOMETRY["small"])
        values = {}

        def simulate_call(trace, pc):
            assert pc == where and not trace.result_writes
            assert [trace.value("x" + str(i)) for i in range(3)] == [
                trace.regions[name][0] for name in ("output", "grid", "coefficients")
            ]
            # The exact word routine checks and repacks the original loan. Its
            # initialized-byte certificate starts empty despite the earlier writes.
            original = OutputPackedTrace(cc, data, factors)
            original.regions["output"][1][:] = trace.regions["output"][1]
            original.run()
            trace.regions["output"][1][:] = original.regions["output"][1]
            trace.packed_reads += original.packed_reads
            trace.packed_writes += original.packed_writes
            trace.scan_bytes += original.scan_bytes
            trace.counts.update(original.counts)
            trace.copy_read.update(original.copy_read)
            trace.result_writes.update(original.result_writes)
            trace.assign("x0", original.value("x0"))

        for role, asm in (("A", aa), ("B", bb)):
            trace = OutputPackedTrace(asm, data, factors)
            result = trace.run(on_call=simulate_call if role == "B" else None)
            assert trace.regions["output"][1] == ref and trace.copy_read == expected_edges
            assert trace.result_writes == Counter(dict.fromkeys(range(len(data)), 1))
            narrowed = role == "B" and key not in ("-5462", "5462")
            cold = result["ops"].get("bl", 0)
            assert cold == (role == "B" and not narrowed)
            assert bool(result["ops"]["add.8h"]) == narrowed
            if narrowed:
                rows = (GEOMETRY["small"][1] - 2) * (GEOMETRY["small"][2] - 2)
                assert result["ops"]["add.8h"] == rows * 5
                assert result["ops"]["smull.4s"] == result["ops"]["smull2.4s"] == rows
                assert result["packed_read_bytes"] == rows * 7 * 16
                pads = [len(data) * 8 - 4, len(data) * 8 - 2]
                assert all(trace.padding_writes[at] == 0 for at in pads)
                assert all(trace.read_packed_locations[at] and trace.read_packed_locations[at+1] for at in pads)
            values[role] = dict(**result, scans=trace.scan_bytes, outlined_calls=cold,
                                padding=trace.padding_writes, final_stores=sum(trace.result_writes.values()))
        if key == "fixture":
            work = values
        else:
            boundaries[key] = values
    a, b = work["A"], work["B"]
    assert a["scans"] == b["scans"] and b["packed_write_bytes"] == a["packed_write_bytes"] // 2 + 4
    assert b["packed_read_bytes"] * 3 == a["packed_read_bytes"] * 2
    assert b["instructions"] < a["instructions"]
    inline = read(Path("padded-halfword-stencil-rows-proof/emitted.json"))[CASE]
    size = dict(baseline=len(a_words)*4, padded_inline=len(inline["leaf_words"]["B"])*4,
                padded_hot=len(b_words)*4, wide=len(c_words)*4, root=len(before_root)*4)
    assert size["padded_hot"] < size["padded_inline"]
    write(out / "signed-bounds.json", boundaries)
    write(out / "emitted.json", {CASE: dict(
        symbol=symbol, objects={role: digest(path) for role, path in paths.items()},
        leaf_words={"A": a_words, "B": b_words}, baseline=pack_a, candidate=pack_b,
        arithmetic={"A": loop_a, "B": loop_b}, counts=work, bytes=size,
        outlined_fallback=dict(symbol=wide, words=c_words, call_pc=where),
        output_sha256=sha256(expected_result(grid, factors, GEOMETRY["small"])[0]).hexdigest(),
    )})
    print("leaf bytes", size, flush=True)
    print("reached instructions", a["instructions"], "→", b["instructions"],
          "per row", loop_a["instructions"], "→", loop_b["instructions"], flush=True)


if __name__ == "__main__":
    stem, baseline, *options = sys.argv[1:]
    if options == ["--timed"]:
        verify(stem)
    else:
        assert not options
        preflight(stem, baseline)
