"""Bind the candidate to each original fixture, C reference and emitted object."""
from pathlib import Path
from recover_workers import read,write,digest
import sys
s=sys.argv[1]; parent=Path(s+'-parent').read_text().strip()
data=read(Path("fixtures.json")); current=read(Path(s+"-qualified/qualification.json"))
previous=read(Path(parent+"-qualified/qualification.json"))
assert len(current)==30 and set(current)==set(previous)
facts={}
for k in current:
    entry=data['fixtures'][k]
    source=entry['c_proof']
    p=Path('cases',k)
    [kernel]=[q for q in p.glob('*.c') if q.name not in ('adapter.c','local_support.c')]
    files={k:digest(q) for k,q in [('kernel_sha256',kernel),('header_sha256',kernel.with_suffix('.h')),('input_data_sha256',p/'input.data'),('mech_sha256',p/'main.mec'),('binary_sha256',p/'c-worker')]}
    for label,h in files.items(): assert h==source[label],(k,label)
    assert digest(p/'typed-fixture.json')==entry['typed_fixture_sha256']
    files['typed_fixture_sha256']=entry['typed_fixture_sha256']
    files['bindings']=digest(p/'typed-inputs.json')
    assert read(p/'typed-inputs.json')==read(p/'typed-fixture.json')['inputs']
    for form in ('original','decoded'):
        a=previous[k][form];b=current[k][form]
        assert b['object_sha256']==digest(Path(s+'-qualified',k,form,'entry.o'))
        for lane in ('entry','whole'):
            x,y=[v['qualified'][lane]for v in (a,b)]
            assert x['output_sha256']==y['output_sha256'] and x['storage']==y['storage']
    facts[k]=files
write(Path(s+'-proof/frozen-source-audit.json'),facts)
print(len(facts),'frozen sources, inputs, Clang binaries and typed fixtures validated')
