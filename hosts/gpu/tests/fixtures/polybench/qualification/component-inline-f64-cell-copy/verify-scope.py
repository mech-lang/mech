"""Verify both artifacts, ownership counters, and ordinary timing scope."""
from common import *

published=read(BASE)
old,new=(read(HERE / arm / 'arm/arm.json') for arm in ('baseline','candidate'))
assert old['host']['sha256']==new['host']['sha256']
report={}
changed=set()
rebuilt=set()
for name in old['inventory']['cases']:
    report[name]={}
    for form in ('original','decoded'):
        a,z,p=(side['inventory']['cases'][name][form] for side in (old,new,published))
        for key in ('source_sha256','packets_sha256','runtime_sha256','qualified'):
            assert a[key]==z[key],(name,form,key)
        assert p['object']['sha256']==a['object']['sha256']
        aw,zw,pw=(side['boundary_workers']['cases'][name][form]['whole'] for side in (old,new,published))
        assert aw['actual']==zw['actual']==pw['actual'],(name,form)
        row={'baseline_object':a['object']['sha256'],'candidate_object':z['object']['sha256'],
             'baseline_entry':a['worker']['sha256'],'candidate_entry':z['worker']['sha256'],
             'baseline_whole':aw['sha256'],'candidate_whole':zw['sha256'],
             'published_baseline_identity':a['worker']['sha256']==p['worker']['sha256'] and aw['sha256']==pw['sha256'],
             'output':aw['actual']['liveout_sha256']}
        report[name][form]=row
        if row['baseline_object']!=row['candidate_object']:
            changed.add(name)
        else:
            assert row['baseline_entry']==row['candidate_entry'] and row['baseline_whole']==row['candidate_whole']
        if not row['published_baseline_identity']:
            rebuilt.add(name)
write(HERE/'focused-scope.json',{'actors':report,'changed':sorted(changed),'relinked':sorted(rebuilt)})
print('Changed',sorted(changed),'baseline relinks',sorted(rebuilt),flush=True)
assert changed=={'durbin'}
