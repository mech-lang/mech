from pathlib import Path
p=Path('audit_miss_intervals.py')
s=p.read_text().replace("assert len(pointers)<=1 and len(stream)+len(extra)+len(pointers)==len(touched)==ops['ldr']",'''assert len(pointers)==(2 if width==1 and role=='B' else 0)
                assert len(stream)+len(extra)+len(pointers)==len(touched)==ops['ldr']
                for load in pointers:
                    reg=load.split(',')[0]
                    assert any('['+reg+', ' in a for a in stream),load''')
s=s.replace("item[role]['clipping']=t",'''item[role]['clipping']=t
            visits=census[case]['after']['unmixed_2']+2*census[case]['after']['groups_2']
            assert c['mixed']*4-c['guard_lanes']==4*census[case]['after']['groups_2']
            item[role]['short_visits']=visits
            item[role]['pointer_reads']=len(item[role]['short_pointer_reloads'])*visits''')
p.write_text(s)
p=Path("report_miss_intervals.py")
s=p.read_text().replace('Endpoint selects saved | Stack frame (B) | Code (B) |','Endpoint selects saved | Two-origin pointer reloads | Stack frame (B) | Code (B) |').replace('''"| --- | ---: | ---: | ---: | ---: |"]
for case in cases:
    r=census''','''"| --- | ---: | ---: | ---: | ---: | ---: |"]
for case in cases:
    r=census''').replace('''| {6*(a-b):,} | {field('stack')}''','''| {6*(a-b):,} | {field('pointer_reads')} | {field('stack')}''')
s=s.replace("These counts exclude address scaling and spill traffic.", "The first disassembly inspection also found two pointer reloads inside the two-origin loop. The table counts both on every visit, including mixed outcomes. The four-origin loop has no pointer reloads.")
p.write_text(s)
