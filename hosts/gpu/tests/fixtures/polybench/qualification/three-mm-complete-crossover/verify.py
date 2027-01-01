import hashlib,json,os,subprocess,sys
from pathlib import Path
root=Path(__file__).resolve().parent
pins=json.loads((root/"files.json").read_bytes())
assert all(hashlib.sha256((root/k).read_bytes()).hexdigest()==v for k,v in pins.items())
plan=json.loads((root/"plan.json").read_bytes())
for actor in plan["actors"].values():
    assert hashlib.sha256((root/"actors"/actor["sha256"]).read_bytes()).hexdigest()==actor["sha256"]
subprocess.run([sys.executable,root/"analyze.py","--verify"],check=True,env=dict(os.environ,PYTHONDONTWRITEBYTECODE="1"))
print("Verified historical and fresh samples, actor pins, bootstrap intervals and effect estimates.")
