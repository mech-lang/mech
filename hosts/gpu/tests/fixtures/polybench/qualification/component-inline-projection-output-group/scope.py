"""Check the new result reservation against the same linked runtime."""
from runpy import run_path
from common import *

qualified_relink=run_path(str(HERE/"gram-panic-locations.py"))["qualified_relink"]
published=read(BASE)
a,b=(read(HERE/name/'arm/arm.json') for name in ('baseline','candidate'))
assert a['host']['sha256']==b['host']['sha256']
names=set(a['inventory']['cases'])
assert names==set(b['inventory']['cases'])
actors={}
changed=set()
relinked={}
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
        for lane,before,after in [('entry',pinned['worker'],base['worker']),('whole',pw,aw)]:
            if before['sha256']==after['sha256']:
                continue
            paths=[valid(ref) if lane=='entry' else ref['argv'][0] for ref in (before,after)]
            record=qualified_relink(case,*paths)
            assert record['previous']['file']==before['sha256'] and record['current']['file']==after['sha256']
            relinked.setdefault(case,{}).setdefault(form,{})[lane]=record
assert changed=={'gramschmidt'},changed
write(HERE/'focused-scope.json',{'cases':actors,'changed':sorted(changed),'baseline_relinks':sorted(relinked)})
write(HERE/'focused-baseline-relinks.json',relinked)
print('Qualified both forms for',len(names),'programs. Changed',sorted(changed),'relinked',sorted(relinked),flush=True)
