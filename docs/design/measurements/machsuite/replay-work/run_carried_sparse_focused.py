"""Run the existing targeted native coverage with the new carried-tail check."""
import json
from pathlib import Path
import re
import subprocess
import sys

stem, *options = sys.argv[1:]
assert options in ([], ['--legacy-hints'])
rows = [json.loads(row) for row in Path(stem + "-tests-build.jsonl").read_text().splitlines()]
assert rows[-1] == {"reason": "build-finished", "success": True}
[exe] = [row["executable"] for row in rows if row.get("executable") and row["profile"]["test"]]
old = Path("outlined-column-products-tests.log").read_text()
names = re.findall(r"^test (\S+) \.\.\. ok$", old, re.M)
assert len(names) == len(set(names)) == 630
removed = "native_artifact::program::compact::gather_folds::tests::fixed_fold_read_ahead_stays_inside_both_linear_spans"
added = removed.rsplit("::", 1)[0] + "::carried_keys_keep_the_exact_tail_and_fail_at_their_own_row"
assert removed in names
if options:
    names.append(added)
else:
    names = [added if name == removed else name for name in names]
subprocess.run([exe, "--exact", "--test-threads=1", *names], check=True)
