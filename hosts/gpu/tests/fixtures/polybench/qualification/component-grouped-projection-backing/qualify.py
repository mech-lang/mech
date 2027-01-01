"""Measure the exact existing Object's allocator events in unmeasured host invocations."""
import argparse
import hashlib
import json
from pathlib import Path
import re
import shutil
import subprocess

HERE = Path(__file__).resolve().parent

def digest(path):
    with path.open("rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()

p = argparse.ArgumentParser()
p.add_argument("arm", type=Path)
p.add_argument("output", type=Path)
a = p.parse_args()
a.output.mkdir()
arm = json.loads(a.arm.read_text())
summary = {}
for form in ("original", "decoded"):
    meta = arm["inventory"]["cases"]["gramschmidt"][form]
    obj = Path(meta["object"]["path"])
    assert digest(obj) == meta["object"]["sha256"]
    root = a.output / form
    root.mkdir()
    shutil.copyfile(obj, root / "entry.o")
    shutil.copyfile(obj.with_name("packets.rs"), root / "packets.rs")
    shutil.copytree(obj.parent / "compact_runtime", root / "compact_runtime")
    worker = obj.with_name("main.rs").read_text()
    copy_prefix = worker.split("\nfn invoke(", 1)[0]
    assert len(copy_prefix) != len(worker)
    (root / "probe.rs").write_text(copy_prefix + "\n" + (HERE / "probe-tail.rs").read_text())
    shutil.copyfile(HERE / "allocation-events.rs", root / "allocation_events.rs")
    imports = subprocess.check_output(["nm", "-u", obj], text=True)
    flags = ["--cfg", 'feature="compact-native-paired-outputs"'] if re.search(r"allocate_f64_output_pair|allocate_f64_output_group", imports) else []
    if "mech_compact_allocate_f64_output_group" in imports:
        flags.extend(["--cfg", 'feature="compact-native-grouped-outputs"'])
    cmd = ["rustc", *flags, "--edition=2024", "-C", "opt-level=3", "-C", "panic=abort",
           "-C", "link-arg=entry.o", "probe.rs", "-o", "probe"]
    with (root / "link.log").open("wb") as f:
        subprocess.run(cmd, cwd=root, stdout=f, stderr=f, check=True)
    stdout = root / "probe.stdout"
    with stdout.open("wb") as f, (root / "probe.stderr").open("wb") as err:
        subprocess.run([str((root / "probe").resolve())], cwd=root, stdout=f, stderr=err, check=True)
    groups = stdout.read_text().strip().split("finished")
    assert len(groups) == 7 and not groups[6].strip()
    expected = meta["qualified"]["actual"]["liveout_sha256"]
    rows = []
    for group in groups[:6]:
        words = re.findall(r"(?m)^word ([0-9a-f]{16})$", group)
        assert len(words) == 2100
        assert hashlib.sha256(b"".join(bytes.fromhex(bits) for bits in words)).hexdigest() == expected
        events = [line for line in group.splitlines() if not line.startswith(("word ", "shape ", "verified "))]
        rows.append(events)
    summary[form] = {"object_sha256": meta["object"]["sha256"], "liveout_sha256": expected,
                     "untimed_probes": len(rows), "events_by_release_order": rows}
assert summary["original"]["events_by_release_order"] == summary["decoded"]["events_by_release_order"]
(a.output / "receipt.json").write_text(json.dumps(summary, indent=2) + "\n")
print("\n".join(summary["original"]["events_by_release_order"][0]))
