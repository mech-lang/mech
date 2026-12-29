"""Exercise guarded ordered Metal folds against independent CPU traversals."""
import json
import runpy
import struct
import subprocess
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
PROGRAMS = runpy.run_path(str(HERE / "test-array-aot.py"))
HOST = HERE.parent / "hosts/gpu/src/array_aot/metal/MetalStream.swift"


def check(driver, folder, code, n, expect_pairs):
    source = folder / "recurrence.mec"
    source.write_text(code)
    shapes = json.dumps(dict(points=[n, 2], weights=[n, 1]))
    # Non-multiple of eight prevents the CPU triangular schedule.
    assert n % 8
    meta = json.loads(subprocess.check_output([driver, source, folder, "array", shapes, "1"]))
    layout = meta["layout"]
    cmd = ["rustc", "--edition=2024", "-O", folder/"runner.rs", "-o", folder/"cpu"]
    for obj in meta["objects"]:
        cmd.extend(["-C", f"link-arg={folder/(obj+'.o')}"])
    subprocess.run(cmd, check=True)
    plan = json.loads(subprocess.check_output([driver, source, folder, "metal-f64", shapes]))
    assert plan["layout"]["inputs"] == layout["inputs"]
    assert (plan["pair_block"] > 0) == expect_pairs
    assert plan["layout"]["scratch_bytes"] <= 4*layout["output_bytes"] + 4 + (128 << 20)
    vec = [((i*17)%73-36)/16 for i in range(n*2)]
    vec[:6] = [0., -0., -0., 0., 5e-324, -5e-324]

    def run(retry=False, reject=None, **changes):
        values = dict(points=vec, weights=[-0.7]*n, length=[n], runs=[4], rate=[0.003])
        values.update(changes)
        buf = bytearray(layout["input_bytes"])
        for port in layout["inputs"]:
            data = values[port["name"]]
            fmt = "Q" if port["element"] == "u64" else "d"
            struct.pack_into(f"<{len(data)}{fmt}", buf, port["offset"], *data)
        report = folder/"stats.json"
        report.unlink(missing_ok=True)
        r = subprocess.run([folder/"metal", folder/"plan.json", report],
                           input=buf, capture_output=True, timeout=45)
        if reject:
            assert r.returncode == 1 and r.stderr.decode().strip() == f"Mech stream failed {reject}", r.stderr
            assert not r.stdout and not report.exists()
            return
        assert r.returncode == 0, r.stderr
        stats = json.loads(report.read_text())
        assert stats["paired"] == (expect_pairs and not retry), stats
        ref = subprocess.check_output([folder/"cpu", str(layout["output_bytes"]),
                                       str(layout["scratch_bytes"]), "1", "0"], input=buf, timeout=45)
        assert r.stdout == ref[8:], (n, changes.keys())

    run()
    if expect_pairs:
        run(runs=[0])
        run(weights=[0.]*n)
        run(weights=[1.]*(n-1)+[0.5], retry=True)
        run(points=[1e31]+vec[1:], retry=True)
        run(rate=[1e31], runs=[3], retry=True)
        run(length=[n+1], reject="invalidFrame")
        run(runs=[2**64-1], reject="invalidFrame")
        run(points=[1e300]+vec[1:], reject="arithmetic")
        run(points=[float("nan")]+vec[1:], reject="arithmetic")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions for stream checks")
    with tempfile.TemporaryDirectory() as tmp:
        folder = Path(tmp)
        subprocess.run(["swiftc", "-O", "-parse-as-library", HOST, "-o", folder/"metal"], check=True)
        check(sys.argv[1], folder, PROGRAMS["PAIRS"], 523, True)
        check(sys.argv[1], folder, PROGRAMS["PAIRS"], 17, False)
        check(sys.argv[1], folder, PROGRAMS["STREAM"].replace("x - x[j,:]", "x + x[j,:]"), 65, False)
        print("Metal ordered sums, guard fallback and checked failures passed")
