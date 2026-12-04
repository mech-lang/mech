"""Check archived worker identities, qualified outputs and measured ratios."""
import hashlib
import json
from pathlib import Path
import subprocess
import sys
import tarfile
from tempfile import TemporaryDirectory

HERE = Path(__file__).resolve().parent

with TemporaryDirectory() as work:
    root = Path(work)
    with tarfile.open(HERE / "evidence.tar.gz", "r:gz") as bundle:
        bundle.extractall(root, filter="data")
    files = json.loads((root / "files.json").read_bytes())
    for filename, expected in files.items():
        assert hashlib.sha256((root / filename).read_bytes()).hexdigest() == expected, filename
    for trial in sorted(root.glob("paired-product-row-terms*")):
        for comparison in ("first", "recheck"):
            subprocess.run([sys.executable, str(trial / comparison / "verify.py")], check=True)
