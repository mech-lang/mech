"""Check that the direct loop and controls really carry over to this compiler."""
from pathlib import Path
from recover_workers import read,write,digest
L=('original','decoded')
earlier,wide,now=('register-spans','grouped-neighbor-loads','direct-neighbor-groups')
tables={s:read(Path(s+'-qualified/qualification.json')) for s in (earlier,wide,now)}
assert all(len(t)==30 for t in tables.values())
report={}
for case in tables[now]:
 target=wide if case=='md-grid/small' else earlier
 report[case]={}
 for form in L:
  observed,expected=[tables[s][case][form] for s in (now,target)]
  for field in ['object_sha256','stack_bytes','code_bytes']:
   assert observed[field]==expected[field],(case,form,field)
  for lane in ('entry','whole'):
   for field in ['binary_sha256','output_sha256','storage']:
    assert observed['qualified'][lane][field]==expected['qualified'][lane][field],(case,form,lane,field)
  report[case][form]=dict(compared_to=target,object=observed['object_sha256'],entry=observed['qualified']['entry']['binary_sha256'],whole=observed['qualified']['whole']['binary_sha256'])
write(Path(now+'-proof/restored-binaries.json'),report)
print('All 120 original and decoded binaries match intended comparator.')
