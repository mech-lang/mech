#!/usr/bin/env python3
"""Pin the release build, compiled executable, and committed source for the frozen evaluation."""
import hashlib,json,subprocess
from pathlib import Path
D=Path(__file__).resolve().parent
P=Path('/Users/cim310/.codex/worktrees/polybench-pr1000/mech')
COMMIT='e0216ca1c04eac843ffeeb2fc7b53f9dd3041dc8'
def git(*args):
    return subprocess.check_output(['git','-C',str(P),*args])
def sha(path):
    with path.open('rb') as f:return hashlib.file_digest(f,'sha256').hexdigest()
def read(path):return json.loads(path.read_bytes())
commit=git('rev-parse','--verify',COMMIT+'^{commit}').decode().strip()
assert commit==COMMIT
driver=D.parent/'deriche-qualified-driver'
log=D.parent/'build-bounded.log'
content=log.read_text(); assert 'Finished `release` profile [optimized]' in content and 'error:' not in content
digest=sha(driver)
binding=read(D/'binding.json'); qual=read(D/'all-candidate/qualification.json')
assert binding['arms']['B']['compiler']['sha256']==qual['compiler_sha256']==digest
changed=git('diff-tree','--no-commit-id','--name-only','-r',commit).decode().splitlines()
assert changed
files={}
for name in changed:
    committed=hashlib.sha256(git('show',commit+':'+name)).hexdigest()
    assert sha(P/name)==committed,name
    files[name]=committed
helper='hosts/gpu/src/native_artifact/compact_runtime/mod.rs'
for arm in ('previous','candidate'):
    for form in ('original','decoded'):
        assert sha(D/f'all-{arm}/deriche' / form /'compact_runtime/mod.rs')==files[helper]
annotated={'source_commit':commit,'source_parent':git('rev-parse',commit+'^').decode().strip(),'compiler_sha256':digest,
           'compiler_bytes':driver.stat().st_size,'build_log_sha256':sha(log),'build':content,
           'committed_source_hashes':files,'candidate_qualification_sha256':sha(D/'all-candidate/qualification.json'),
           'linked_runtime_sha256':files[helper],'build_binding':'release compiler file matched the SHA-256 of both the fresh qualification and timing binding; each changed source file matched the committed blob in the checkout'}
with (D/'build.json').open('x') as f:json.dump(annotated,f,indent=2,sort_keys=True);f.write('\n')
print(digest,sha(D/'build.json'))
