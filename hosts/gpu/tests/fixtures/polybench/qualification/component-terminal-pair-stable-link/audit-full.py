"""Require byte identity for unaffected programs and the prepared clock."""
from common import *
a,b=(read(HERE/f'full-{arm}/arm/arm.json') for arm in ('baseline','candidate'))
old=read(BASE)
assert a['host']['sha256']==b['host']['sha256']
names=set(a['inventory']['cases']);assert names==set(b['inventory']['cases'])==set(old['inventory']['cases']) and len(names)==30
expected={'bicg','mvt'}
qualified={};scope={}
for name in sorted(names):
    qualified[name]={};scope[name]={}
    for form in ('original','decoded'):
        before,baseline,candidate=(arm['inventory']['cases'][name][form] for arm in (old,a,b))
        for key in ('source_sha256','packets_sha256','qualified'):
            assert before[key]==baseline[key]==candidate[key],(name,form,key)
        assert baseline['runtime_sha256']==candidate['runtime_sha256']
        ow,aw,bw=(arm['boundary_workers']['cases'][name][form]['whole'] for arm in (old,a,b))
        assert ow['actual']==aw['actual']==bw['actual']
        assert (baseline['object']['sha256']!=candidate['object']['sha256'])==(name in expected)
        assert before['object']['sha256']==baseline['object']['sha256']
        assert all(sha(r['argv'][0])==r['sha256'] for r in (ow,aw,bw))
        assert ow['sha256']==aw['sha256'],(name,form,'published baseline exact image', ow['sha256'],aw['sha256'])
        assert (aw['sha256']!=bw['sha256'])==(name in expected),(name,form,'complete-call worker')
        assert sha(valid(baseline['worker']))==sha(valid(candidate['worker']))==sha(valid(before['worker'])),(name,form,'prepared worker')
        assert sha(valid(baseline['object']))==baseline['object']['sha256'] and sha(valid(candidate['object']))==candidate['object']['sha256']
        states=[ow['sha256'],aw['sha256'],bw['sha256']]
        qualified[name][form]={'published_complete':states[0],'baseline_complete':states[1],'candidate_complete':states[2],
                               'prepared':baseline['worker']['sha256'],'liveout':aw['actual']['liveout_sha256']}
        scope[name][form]={'previous_object':baseline['object']['sha256'],'new_object':candidate['object']['sha256'],
            'previous_whole':states[1],'new_whole':states[2],
            'previous_entry':baseline['worker']['sha256'],'new_entry':candidate['worker']['sha256'],
            'liveout':aw['actual']['liveout_sha256']}
record={'tested_forms':60,'changed':sorted(expected),'baseline_relinks':[], 'cases':scope}
for file in ('full-audit.json','focused-scope.json'):write(HERE/file,record)
write(HERE/'worker-identity.json',{'cases':qualified,'changed':sorted(expected)})
write(HERE/'published-baseline-relinks.json',{})
print('Verified 60 forms, all published baseline and prepared executable bytes, and the exact two complete-call changes.')
