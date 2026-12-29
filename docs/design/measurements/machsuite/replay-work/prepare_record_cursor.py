from pathlib import Path
import re
for action in ('plan','run','select','report','audit'):
 s=Path(action+'_schedule_admission.py').read_text()
 s=s.replace('stem = "schedule-admission"', 'stem = "record-cursor"').replace('_schedule_admission.py','_record_cursor.py').replace('count_record_cursor.py','count_schedule_admission.py')
 s=s.replace('decisive-origin-pairs-md-grid-profile/admission.json','schedule-admission-md-grid-profile/clipped-record-costs.json')
 if action=='plan':
  s=re.sub(r'hypothesis="[^"]+",','hypothesis="Use the checked output cursor to replace two indexed stores and the per-record emptiness branch. Test empty, overlapping and failing schedules independently. Check both ordered SIMD loops before selection.",',s)
  s=s.replace('write(Path(s+', 'assert sum(read(Path(s+"-unused/results.json")).values())==570\nwrite(Path(s+')
 if action=='audit':
  s=s.replace("digest(Path('decisive-origin-pairs-qualified'","digest(Path('schedule-admission-qualified'")
  start=s.index("            if role=='A':",s.index('region=admission'))
  end=s.index("            item[role]['words']",start)
  s=s[:start]+'''            assert not region['proof_in_origin_loop'] and region['end'] < region['origin_loop'][0]
            assert all(pc<region['origin_loop'][0] or pc>region['origin_loop'][1] for pc in region['limit_sites'])
            before=read(Path('schedule-admission-md-grid-profile/clipped-record-costs.json'))[case.split('/')[1]]
            assert before['sha']==item['objects']['A'] and before["distinct_counts"]==before["nonempty_counts"]
            grid=[(x,y,ops) for x,y,ops in loops(code) if ops['msub'] and ops['madd'] and y-x<300]
            assert len(grid)==3 and len(set(x for x,y,z in grid))==1,grid
            x,y,op=min(grid)
            assert op['b.ls'] and op['b.lo']
            if role=='A':
                assert op['b.eq']==1 and op['lsl']==1
                assert before['record_loop']==list(max(grid)[:2])
            else:
                assert op['b.eq']==0 and op['lsl']==0 and op['csel']==1,op
            item[role]["record_loop"]=dict(start=x,end=y,ops=op,visits=before['schedule_count_accesses'])
            item[role]['words'].update({pc:words[pc] for pc in range(x,y+4,4)})
            print(case,role,"counted record operations",op)
'''+s[end:]
 if action=='select':
  s=s.replace('==1 < row["A"]["descriptor_checks"]["proof_visits"]','==1 == row["A"]["descriptor_checks"]["proof_visits"] and row["A"]["record_loop"]["ops"]["b.eq"]==1 and row["B"]["record_loop"]["ops"].get("b.eq",0)==0')
 if action=='report':
  s=s.replace('Report two ordered members per guard','Report compaction of admitted records').replace('Keep immutable descriptor predicates at entry','Write admitted ranges directly to a private cursor')
  i=s.index('notes = [');j=s.index('    "The original and decoded',i)
  s=s[:i]+'''notes = [
    "The checked ranges are written at the current private pointer. Only nonempty ranges advance it. The maximum clipped volume bounds every store, including the last empty range. Only the initialized nonempty prefix is published after all checked visits succeed.",
'''+s[j:]
  i=s.index('lines += ["", "## Descriptor admission');j=s.index('lines += ["","## Common range transitions',i)
  s=s[:i]+'''lines += ["", "## Counted range preparation", "", "Each frozen fixture has nonempty ranges throughout. The old loop checks each range for emptiness and shifts its index for two stores. Direct writes advance the pointer conditionally. The count bounds check is unchanged. Empty ranges on other inputs can incur two extra private stores.",
          "", "| Case | Empty range branches | Scaled store indices |",
          "| --- | ---: | ---: |"]
for case in cases:
    a,b=(census[case][role]["record_loop"] for role in "AB")
    assert a["visits"]==b["visits"]
    lines.append(f"| {case} | {a['visits']:,} → 0 | {a['visits']:,} → 0 |")
'''+s[j:]
  s=s.replace('Path("schedule-admission-schedule.rs")','Path("record-cursor-schedule.rs"), Path("census_admitted_count_reuse.py")').replace('Path("decisive-origin-pairs-md-grid-profile")','Path("schedule-admission-md-grid-profile")')
 compile(s,action,'exec')
 Path(action+'_record_cursor.py').write_text(s)
