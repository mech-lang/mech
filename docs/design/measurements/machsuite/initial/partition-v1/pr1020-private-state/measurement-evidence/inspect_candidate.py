from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from subprocess import run
from os import environ
import re
ROOT=Path("./scratch/loop-opt")
BASE=Path("./scratch/partition/cases")
def check(case):
    dest=ROOT/'diagnostics'/'candidate'/case
    dest.mkdir(parents=True,exist_ok=True)
    env={**environ, 'MECH_COMPACT_ROUTE_DUMP':str(dest)}
    with (dest/'stderr').open('wb') as err, (dest/'stdout').open('wb') as out:
        run([str(ROOT/'candidate-driver'),str(BASE/case/'main.mec'),str(BASE/case/'typed-inputs.json'),'0','emit-compact=entry.o'],env=env,cwd=dest,stderr=err,stdout=out,check=True)
    def largest(directory):
        ir=(directory/'after-cleanup.clif').read_text()
        return sorted((l.count(',')+1,l.split('(')[0]) for l in ir.splitlines() if re.match(r'block\d+\(.*:',l))[-5:]
    print(case, largest(ROOT/'diagnostics'/'baseline'/case), largest(dest), flush=True)
with ThreadPoolExecutor(max_workers=3) as executor:
    list(executor.map(check,['radix','merge','md']))
