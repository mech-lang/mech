from pathlib import Path
for action in ("audit","plan","select","run","report"):
    s=Path(action+'_schedule_admission.py').read_text()
    s=s.replace('stem = "schedule-admission"', 'stem = "miss-intervals"').replace('_schedule_admission.py','_miss_intervals.py').replace('count_miss_intervals.py','count_schedule_admission.py')
    if action=='audit':
        s='from count_miss_intervals import trace\n'+s
        s=s.replace('assert item["objects"]["A"]==digest(Path(\'decisive-origin-pairs-qualified\',case,\'original/entry.o\'))','''previous_trace=read(Path(previous+"-interval-costs.json"))[case]
        assert item["objects"]["A"]==previous_trace["object"]''')
        i=s.index("            if role=='A':",s.index("region=admission"));j=s.index("            item[role]['words']",i)
        s=s[:i]+'''            assert not region['proof_in_origin_loop'] and region['end'] < region['origin_loop'][0]
            assert all(pc<region['origin_loop'][0] or pc>region['origin_loop'][1] for pc in region['limit_sites'])
            data=read(f.parent/"entry.metadata.json")
            [p]=[t for t in data['ordered_float_range_folds'] if t['clipped_rank']==3]
            assert p['ordered_range_schedule_capacity']==27 and p['streams']==3
            item[role].update(scratch=p['packed_neighbor_span_bytes'] or 0,stack=data['stack_bytes'],code=data['code_bytes'])
            t=trace(code,case)
            assert t['on_miss']==(role=='B') and t['starts']==previous_trace['starts'] and t['builds']==previous_trace['builds']
            item[role]['clipping']=t
            if role=='B': assert item['B']['scratch']==item['A']['scratch']
            print(case,role,'clipping',t['evaluations'],hex(t['hit_test']),hex(t['miss']),[hex(q)for q in t['picks']])
            item[role]['words'].update({pc:words[pc] for pc in range(min(*t['picks'],t['hit_test'])-4,t['ready'],4)})
'''+s[j:]
    if action=='plan':
        s=s.replace("Path('decisive-origin-pairs-md-grid-profile/admission.json')","Path(b+'-interval-costs.json')")
        i=s.index('hypothesis="');j=s.index('\n',i)
        s=s[:i]+'''hypothesis="A valid schedule hit reuses the ordered records. Keep clipping on the cache miss edge during instruction selection and verify every endpoint selection moves after the hit branch. Arithmetic and failure paths retain their source order.",'''+s[j:]
        s=s.replace('write(Path(s+', '''assert sum(read(Path(s+'-unused/results.json')).values())==570
assert sum(r['cases'] for r in read(Path(s+'-proof/sparse-counts.json')).values())==596
write(Path(s+''')
    if action=='select':
        s=s.replace('==1 < row["A"]["descriptor_checks"]["proof_visits"]','==1 == row["A"]["descriptor_checks"]["proof_visits"] and row["B"]["clipping"]["evaluations"] < row["A"]["clipping"]["evaluations"]')
    if action=='report':
        s=s.replace('Keep immutable descriptor predicates at entry','Clip ranges only on a schedule miss')
        i=s.index('    "The source already');j=s.index('\n',i)
        s=s[:i]+'''    "A cache hit has an admitted list of ordered records. Keep construction of its clipped bounds on the miss path through code generation. Every hit still tests ownership, key equality, validity and the required fixed input bounds.",
    "Another 596 checks cover sparse and malformed inputs and recovery on the next valid call.",'''+s[j:]
        i=s.index('lines += ["", "## Descriptor admission');j=s.index('lines += ["","## Common range transitions',i)
        s=s[:i]+'''lines += ["", "## Schedule construction", "", "Counts use the checked origin and occupancy order in each frozen fixture and the location of the unsigned lower and upper selects relative to the schedule hit branch. These counts exclude address scaling and spill traffic.", "",
          "| Case | Clipped boxes | Endpoint selects saved | Stack frame (B) | Code (B) |",
          "| --- | ---: | ---: | ---: | ---: |"]
for case in cases:
    r=census[case]; a,b=(r[role]['clipping']['evaluations'] for role in 'AB')
    def field(key):
        return f"{r['A'][key]:,} → {r['B'][key]:,}"
    lines.append(f"| {case} | {a} → {b} | {6*(a-b):,} | {field('stack')} | {field('code')} |")
'''+s[j:]
        s=s.replace('verify_overlapping_packed.py','verify_intervals_packed.py').replace('check_overlapping_memo.py','check_intervals_memo.py').replace('Path("schedule-admission-schedule.rs")','*(Path("miss-intervals-"+name+".rs") for name in ("ranges","clipped","schedule"))')
        s=s.replace('hashes = {archive_name', '''files.extend([Path("count_miss_intervals.py"), Path(Path(stem+"-parent").read_text().strip()+"-interval-costs.json"), Path("verify_sparse_counts.py"), Path(stem+"-sparse-counts/results.json"), Path(stem+"-sparse-counts.log")])
hashes = {archive_name''')
    Path(action+'_miss_intervals.py').write_text(s)
s=Path('verify_overlapping_packed.py').read_text()
s=s.replace("assert grid['packed_neighbor_span_bytes']==6496","assert grid['packed_neighbor_span_bytes']==read(Path(base+'-qualified/md-grid/stock/original/entry.metadata.json'))['ordered_float_range_folds'][0]['packed_neighbor_span_bytes']")
Path('verify_intervals_packed.py').write_text(s)
s=Path('check_overlapping_memo.py').read_text().replace("'verify_overlapping_'+kind+'.py'", "('verify_intervals_packed.py' if kind=='packed' else 'verify_overlapping_paired.py')")
Path('check_intervals_memo.py').write_text(s)
