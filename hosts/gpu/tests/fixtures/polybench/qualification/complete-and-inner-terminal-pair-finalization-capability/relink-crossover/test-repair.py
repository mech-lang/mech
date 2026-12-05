"""Relink the unchanged workers while retaining their original cold source locations."""
from pathlib import Path
import hashlib
import json
import shutil
import subprocess

here=Path(__file__).resolve().parent
plan=json.loads((here/'plan.json').read_bytes())


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def repair(text):
    start=text.index('fn whole(')
    stop=text.index('#[cfg(direct_output)]\nfn raw',start)
    whole=text[start:stop]
    for old,new in [
        ('if let Output::Matrix(offset, _, _) = *leaf {',
         'if let Output::Matrix(offset, _, _) = *leaf && RELEASE_RESULTS_INDIVIDUALLY {'),
        ('        heap.discard_private();', '        if RELEASE_RESULTS_INDIVIDUALLY { heap.discard_private(); }'),
    ]:
        assert whole.count(old)==1,old
        whole=whole.replace(old,new)
    assert len(whole.splitlines())==len(text[start:stop].splitlines())
    return text[:start]+whole+text[stop:]+'''\n// A caller that consumes a terminal inline pair can reclaim both owners at heap drop.
const RELEASE_RESULTS_INDIVIDUALLY: bool = !cfg!(feature = "compact-native-terminal-pair");
'''


old_source=Path(plan['actors']['3mm']['A']['argv'][0]).parent/'automatic.rs'
repaired=here/'automatic-repaired.rs'
repaired.write_text(repair(old_source.read_text()))
for name,roles in plan['actors'].items():
    old=Path(roles['A']['argv'][0]); new=Path(roles['B']['argv'][0]); dest=here/f'repaired-{name}'
    assert sha(old)==roles['A']['sha256'] and sha(new)==roles['B']['sha256']
    assert (old.parent/'automatic.rs').read_bytes()==old_source.read_bytes()
    shutil.copytree(new.parent,dest)
    shutil.copy2(repaired,dest/'automatic.rs')
    commands=json.loads((dest/'qualification.json').read_text())
    subprocess.run(commands['link'],cwd=dest,check=True)
    after=sha(dest/'worker')
    print(name,sha(old),after,flush=True)
    assert after==sha(old),name
