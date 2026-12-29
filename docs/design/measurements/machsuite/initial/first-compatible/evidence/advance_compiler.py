"""Move only the scratch compiler source to the next exact Git snapshot."""
from pathlib import Path
import subprocess
import sys

ROOT=Path(__file__).resolve().parent
REPO=Path("./mech")
PREVIOUS,NEXT=sys.argv[1:3]
SOURCE=ROOT/"source"
git=lambda *args: subprocess.check_output(["git","-C",str(REPO),*args])
patch=git("diff","--binary",PREVIOUS,NEXT)
subprocess.run(["git","apply","--binary","-"],cwd=SOURCE,input=patch,check=True)
relative=Path("hosts/gpu/examples/polybench_qualification.rs")
upstream=git("show",f"{NEXT}:{relative}").decode()
assert (SOURCE/relative).read_text()==upstream
old=".map(|v| Data::F64(F64Bits::from_f64(v.as_f64().unwrap())))\n                        .collect(),"
loader=Path("./scratch/holdout/driver.rs").read_text()
start=loader.index(".map(|v| {")
end=loader.index(".collect::<Result<Box<[_]>, String>>()?,",start)+len(".collect::<Result<Box<[_]>, String>>()?,")
assert upstream.count(old)==1
new=upstream.replace(old,loader[start:end])
(SOURCE/relative.with_name("historical_machsuite.rs")).write_text(new)
(ROOT/"source-commit.txt").write_bytes(git("rev-parse",NEXT))
