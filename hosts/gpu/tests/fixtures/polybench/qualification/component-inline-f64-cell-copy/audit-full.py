"""Compare the full qualified Objects and workers before any holdout timing."""
from common import BASE, FIXTURE, HERE, read, valid, write
from runpy import run_path

compare = run_path(str(HERE/'verify-baseline-relink.py'))['compare']
base,cand=(read(HERE / name/'arm/arm.json') for name in ('full-baseline','full-candidate'))
published=read(BASE)
split=read(FIXTURE/'optimization-protocol.json')
assert base['host']['sha256']==cand['host']['sha256']
assert set(base['inventory']['cases'])==set(cand['inventory']['cases'])==set(split['optimization']+split['holdout'])
assert len(base['inventory']['cases'])==30
cases={}
relinks={}
changed=set()
for name,forms in base['inventory']['cases'].items():
    cases[name]={}
    for form,old in forms.items():
        new=cand['inventory']['cases'][name][form]
        prior=published['inventory']['cases'][name][form]
        for key in ('source_sha256','runtime_sha256','packets_sha256'):
            assert old[key]==new[key],(name,form,key)
        a,b=old['object']['sha256'],new['object']['sha256']
        assert a==prior['object']['sha256'],(name,form,'Object differs from published')
        assert old['qualified']==new['qualified']==prior['qualified'],(name,form,'entry output')
        pw,aw,bw=(arm['boundary_workers']['cases'][name][form]['whole'] for arm in (published,base,cand))
        assert aw['actual']==bw['actual']==pw['actual'],(name,form,'whole output')
        for lane,refs in [('entry',(prior['worker'],old['worker'])),('whole',(pw,aw))]:
            first,second=refs
            if first['sha256']==second['sha256']:
                continue
            assert name=='atax', (name,form,lane,'baseline relink')
            paths=[valid(r) if lane=='entry' else r['argv'][0] for r in refs]
            record=compare(*paths)
            assert record['previous']['file']==first['sha256'] and record['current']['file']==second['sha256']
            assert not record['changed'], (name,form,lane,record['changed'])
            relinks.setdefault(name,{}).setdefault(form,{})[lane]=record
        if a==b:
            assert aw['sha256']==bw['sha256'] and old['worker']['sha256']==new['worker']['sha256'],(name,form)
        else:
            changed.add(name)
        cases[name][form]={'previous_object':a,'new_object':b,
                           'previous_whole':aw['sha256'],'new_whole':bw['sha256'],
                           'previous_entry':old['worker']['sha256'],'new_entry':new['worker']['sha256'],
                           'liveout':aw['actual']['liveout_sha256']}
assert changed & set(split['optimization'])=={'deriche','durbin'}
assert all(cases[case][form]['previous_object']!=cases[case][form]['new_object']
           for case in changed for form in ('original','decoded'))
write(HERE/'full-audit.json',{'tested_forms':60,'changed':sorted(changed),'cases':cases,
                             'published_baseline_link_differences':relinks})
write(HERE/'published-baseline-relinks.json', relinks)
print('Verified both forms of all 30 programs. Changed workers:',sorted(changed),flush=True)
print('Rebuilt baseline relinks with identical loaded sections:',sorted(relinks),flush=True)
