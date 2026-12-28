"""Qualify the ordinary production candidate and the covered edge shapes."""
from common import *

cases = ('2mm', '3mm', 'atax', 'bicg', 'doitgen', 'durbin', 'gemm', 'gramschmidt', 'mvt')
folder = HERE/'candidate'
arm(folder, HERE/'compiler', cases)
base = read(BASE)
candidate = read(folder/'arm/arm.json')
assert base['host']['sha256']==candidate['host']['sha256']
changed = set()
scoped = {}
for case, forms in candidate['inventory']['cases'].items():
    scoped[case]={}
    for form, new in forms.items():
        old=base['inventory']['cases'][case][form]
        for key in ('qualified','source_sha256','packets_sha256','runtime_sha256'):
            assert new[key] == old[key], (case, form, key)
        a,b=(arm['boundary_workers']['cases'][case][form] for arm in (base,candidate))
        for lane in ('whole','inner'):
            assert (a[lane] is None)==(b[lane] is None), (case, form, lane)
            if a[lane] is not None:
                assert a[lane]['actual']==b[lane]['actual']
        summary={'previous_object':old['object']['sha256'], 'new_object':new['object']['sha256'],
                 'previous_whole':a['whole']['sha256'], 'new_whole':b['whole']['sha256'],
                 'previous_entry':old['worker']['sha256'], 'new_entry':new['worker']['sha256'],
                 'liveout':b['whole']['actual']['liveout_sha256']}
        scoped[case][form] = summary
        if old['object']['sha256']!=new['object']['sha256']:
            changed.add(case)
        else:
            assert old['worker']['sha256']==new['worker']['sha256'] and a['whole']['sha256']==b['whole']['sha256'], (case,form)
assert changed=={'2mm'}, changed
write(HERE/'focused-scope.json',{'cases':scoped,'changed': sorted(changed)})
print('Exact output and identity verified for both forms of',len(scoped),'programs. Changed',sorted(changed),flush=True)
