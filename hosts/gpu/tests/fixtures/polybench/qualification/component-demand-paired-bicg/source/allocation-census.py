"""Verify balanced physical allocator traffic and exact expected outputs."""
import shutil
import runpy
from common import *

resources = SCRATCH/'shared-matvec-current-cost'
report = {}
runtime_link = runpy.run_path(str(TOOLS/"qualify-polybench-compact-call.py"))["compact_runtime_link"]
for role, lane in (('A','rebound'),('B','qualified')):
    report[role]={}
    for case in ('bicg','mvt'):
        source = HERE/lane/'entry'/case/'original'
        folder = HERE/'allocation-census'/role/case
        folder.mkdir(parents=True)
        for f in ('entry.o','entry.metadata.json','packets.rs'):
            shutil.copyfile(source/f,folder/f)
        shutil.copytree(source/'compact_runtime',folder/'compact_runtime')
        shutil.copyfile(resources/'profile-worker.rs',folder/'main.rs')
        subprocess.run(['clang','-O2','-c',resources/'sampler.c','-o','sampler.o'],cwd=folder,check=True)
        subprocess.run(runtime_link(['rustc','--edition=2024','-C','opt-level=3','-C','panic=abort','-C','link-arg=sampler.o',
          '-C','link-arg=entry.o','--cfg','allocation_census','main.rs','-o','worker'],folder/'entry.o'),cwd=folder,check=True)
        meta=read(folder/'entry.metadata.json')
        output=subprocess.check_output([folder/'worker', '0',str(meta['code_bytes']),'1'],cwd=folder,text=True)
        (folder/'counts.txt').write_text(output)
        rows=[line.split() for line in output.splitlines()]
        allocations, releases = ([int(row[1]) for row in rows if row[0]==tag] for tag in ('allocation','release'))
        logical=[int(v) for v in rows[0][1:]]
        assert sorted(allocations)==sorted(releases)
        assert logical==[2,640,640]
        assert len(allocations)==(4 if role=='A' else 2)
        assert sha(folder/'entry.o')==meta['object_sha256']
        report[role][case]={'physical_allocation_bytes':allocations,'physical_release_bytes':releases,
            'logical':logical,'object_sha256':meta['object_sha256']}
        print(role,case,report[role][case],flush=True)
write(HERE/'physical.json',report)
