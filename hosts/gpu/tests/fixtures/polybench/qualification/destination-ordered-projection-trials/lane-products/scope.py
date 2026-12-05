"""Check the new result reservation against the same linked runtime."""
from common import *

published=read(BASE)
a,b=published,read(HERE/'candidate/arm/arm.json')
assert a['host']['sha256']==b['host']['sha256']
names=set(a['inventory']['cases'])
names=set(b['inventory']['cases'])
assert names <= set(a['inventory']['cases'])
actors={}
changed=set()
for case in sorted(names):
    actors[case]={}
    for form in ('original','decoded'):
        pinned,base,new=(arm['inventory']['cases'][case][form] for arm in (published,a,b))
        for key in ('qualified','source_sha256','packets_sha256'):
            assert base[key]==new[key]==pinned[key],(case,form,key)
        assert base['runtime_sha256']==new['runtime_sha256']
        assert pinned['object']['sha256']==base['object']['sha256']
        pw,aw,bw=(arm['boundary_workers']['cases'][case][form]['whole'] for arm in (published,a,b))
        assert pw['actual']==aw['actual']==bw['actual']
        for key in ('object','worker'):
            valid(base[key]);valid(new[key])
        row={'previous_object':base['object']['sha256'],'new_object':new['object']['sha256'],
             'previous_whole':aw['sha256'],'new_whole':bw['sha256'],
             'previous_entry':base['worker']['sha256'],'new_entry':new['worker']['sha256'],
             'liveout':bw['actual']['liveout_sha256']}
        actors[case][form]=row
        if row['previous_object']!=row['new_object']:
            changed.add(case)
        else:
            assert row['previous_entry']==row['new_entry'] and row['previous_whole']==row['new_whole']
        for lane, baseline, candidate in [('entry',base['worker'],new['worker']),('whole',aw,bw)]:
            for actor in (baseline,candidate):
                path=actor.get('path') if lane=='entry' else actor['argv'][0]
                assert sha(path)==actor['sha256']
        if case=='gramschmidt':
            phase,=read(valid(new['metadata']))['numeric_phases']
            assert phase['destination_ordered_projection']=={
                'rows':20,'columns':30,'simd_columns':2,'normalized_scratch_bytes':4800
            }, phase.get('destination_ordered_projection')
assert changed=={'gramschmidt'},changed
write(HERE/'focused-scope.json',{'cases':actors,'changed':sorted(changed),'baseline_relinks':[]})
print('Qualified both forms for',len(names),'programs. Changed',sorted(changed),flush=True)
