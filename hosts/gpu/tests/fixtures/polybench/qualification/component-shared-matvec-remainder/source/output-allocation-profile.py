from collections import Counter
from pathlib import Path
import hashlib
import json
import shutil
import subprocess

here=Path(__file__).resolve().parent
source=here.parent/'shared-streamed-producer-input/qualified/entry'
def digest(p):
    with p.open('rb') as file:
        return hashlib.file_digest(file,'sha256').hexdigest()

summary={}
for name in ('bicg','mvt'):
    folder=here/name
    folder.mkdir(exist_ok=True)
    for file in ('entry.o','entry.metadata.json','packets.rs'):
        shutil.copyfile(source/name/'original'/file,folder/file)
    shutil.copytree(source/name/'original'/'compact_runtime',folder/'compact_runtime',dirs_exist_ok=True)
    shutil.copyfile(here/'profile-worker.rs',folder/'main.rs')
    subprocess.run(['clang','-O2','-c',here/'sampler.c','-o','sampler.o'],cwd=folder,check=True)
    meta=json.loads((folder/'entry.metadata.json').read_bytes())
    assert meta['object_sha256']==digest(folder/'entry.o')
    profiles={}
    for counts in (True,False):
        binary='allocation' if counts else 'profile'
        options=['--cfg','allocation_census'] if counts else []
        subprocess.run(['rustc','--edition=2024','-C','opt-level=3','-C','panic=abort','-C','link-arg=sampler.o',
          '-C','link-arg=entry.o',*options,'main.rs','-o',binary],cwd=folder,check=True)
        for period in ([1] if counts else [127,223]):
            result=subprocess.check_output([folder/binary, '0' if counts else '500000',str(meta['code_bytes']),str(period)],cwd=folder,text=True)
            (folder/f'{binary}-{period}.txt').write_text(result)
            if counts:
                rows=[line.split() for line in result.splitlines()]
                allocation={tag:[int(row[1]) for row in rows if row[0]==tag] for tag in ('allocation','release')}
                allocation['logical']=[int(v) for v in rows[0][1:]]
                assert sorted(allocation['allocation'])==sorted(allocation['release'])
                continue
            stages={k:Counter() for k in range(3)}
            for line in result.splitlines()[1:]:
                stage,count,pc,lr,symbol=line.split(' ',4)
                if stage.isdecimal():
                    stages[int(stage)]['generated entry' if int(pc)>=0 else symbol]+=int(count)
            profiles[period]={stage:{"samples":sum(counts.values()),"symbols":counts.most_common(16)}
                for stage,counts in stages.items()}
    summary[name]={'object':meta['object_sha256'],'allocation':allocation,'profiles':profiles}
    print(name,allocation,profiles[127][1],profiles[223][1],flush=True)
(here/'summary.json').write_text(json.dumps(summary,indent=2)+'\n')
