"""Run the focused test for the newly grouped intermediates."""
from pathlib import Path
import json
import subprocess
import sys

stem = sys.argv[1]
records = [json.loads(row) for row in Path(stem + "-tests-build.jsonl").read_text().splitlines()]
assert records[-1]["success"]
[binary] = [row["executable"] for row in records
            if row.get("target", {}).get("name") == "mech_gpu" and row.get("executable")]
[name] = [name.split(": test")[0] for name in subprocess.check_output([binary, "--list"], text=True).splitlines()
          if name.endswith("::split_product_sums_require_safe_new_intermediates: test")]
subprocess.run([binary, "--exact", name], check=True)
