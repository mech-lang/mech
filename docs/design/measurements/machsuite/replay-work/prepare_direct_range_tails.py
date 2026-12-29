from pathlib import Path
for name in ('plan','audit','select','run','report','summarize'):
    old=name+('_schedule_admission.py' if name!='summarize' else '_neighbor_guard_groups.py')
    s=Path(old).read_text().replace('stem = "schedule-admission"', 'stem = "direct-range-tails"').replace('_schedule_admission.py','_direct_range_tails.py').replace('count_direct_range_tails.py','count_schedule_admission.py').replace('("small", "stock", "large")','("stock", "large")').replace("('small','stock','large')","('stock','large')").replace('("md-grid/small", "md-grid/stock", "md-grid/large")','("md-grid/stock", "md-grid/large")').replace('summarize_neighbor_guard_groups.py','summarize_direct_range_tails.py')
    if name=='audit':
        s=s.replace('assert item["objects"]["A"]==digest(Path(\'decisive-origin-pairs-qualified\',case,\'original/entry.o\'))','''item["costs"]=read(Path(previous+"-single-tail-costs.json"))[case]
        assert item["objects"]["A"]==item["costs"]["obj"] and item["costs"]["copied_cells"]>0''')
        i=s.index("            if role=='A':",s.index("region=admission"));j=s.index("            item[role]['words']",i)
        s=s[:i]+'''            assert not region['proof_in_origin_loop'] and region['end'] < region['origin_loop'][0]
            assert all(pc<region['origin_loop'][0] or pc>region['origin_loop'][1] for pc in region['limit_sites'])
            meta=f.parent/"entry.metadata.json"
            data=read(meta)
            [p]=[t for t in data['ordered_float_range_folds'] if t['clipped_rank']==3]
            assert p['ordered_range_schedule_capacity']==27 and p['streams']==3
            assert p['packed_neighbor_span_bytes']==(item['costs']['scratch'] if role=='A' else None)
            if role=='A': assert digest(meta)==item['costs']['meta']
            item[role].update(scratch=p['packed_neighbor_span_bytes'] or 0,stack=data['stack_bytes'],code=data['code_bytes'])
            if role=='B': assert item['A']['stack']>item['B']['stack'] and item['A']['code']>item['B']['code']
            print(case,role,'stack',data['stack_bytes'],'code',data['code_bytes'],'packing',item[role]['scratch'])
'''+s[j:]
    if name=='plan':
        s=s.replace("Path('decisive-origin-pairs-md-grid-profile/admission.json')","Path(b+'-single-tail-costs.json')")
        i=s.index('hypothesis="');j=s.index('\n',i)
        s=s[:i]+'''hypothesis="Read directly from the admitted records for single-origin tails after shared traversal. Avoid packing a neighbor span and reserving the associated stack storage. Price the added disjoint transitions in the same timed call.",'''+s[j:]
        s=s.replace('write(Path(s+', '''assert sum(read(Path(s+'-unused/results.json')).values())==570
assert sum(r['cases'] for r in read(Path(s+'-proof/sparse-counts.json')).values())==596
write(Path(s+''')
    if name=='select':
        s=s.replace('==1 < row["A"]["descriptor_checks"]["proof_visits"]','==1 == row["A"]["descriptor_checks"]["proof_visits"] and row["A"]["scratch"]>0==row["B"]["scratch"]')
    if name=='report':
        s=s.replace('len(census) == 3 and len(layouts) == 6','len(census) == 2 and len(layouts) == 4').replace('["primary"]) == 6','["primary"]) == 4').replace('["alternate"]) == 12','["alternate"]) == 8')
        s=s.replace('Keep immutable descriptor predicates at entry','Avoid one-use neighbor copies after shared traversal')
        i=s.index('    "The source already');j=s.index('\n',i)
        s=s[:i]+'''    "Paired origins already read the admitted records. Continue to use those records for single-origin tails, removing the optional packed span. The tail still processes every term in order and pays for more range transitions.",
    "Another 596 checks cover sparse and malformed inputs and recovery on the next valid call.",'''+s[j:]
        i=s.index('lines += ["", "## Descriptor admission');j=s.index('lines += ["","## Common range transitions',i)
        s=s[:i]+'''lines += ["", "## Single-origin tail copies", "", "The fixture census counts the input reads and scratch writes that only built the private copy. It excludes the useful reads required by both versions. Both binaries evaluate immutable admission predicates once.", "",
          "| Case | Copies removed | Copy traffic removed (B) | Extra record transitions | Scratch (B) | Stack frame (B) | Code (B) |",
          "| --- | ---: | ---: | ---: | ---: | ---: | ---: |"]
for case in cases:
    r=census[case]; c=r['costs']
    def field(key):
        return f"{r['A'][key]:,} → {r['B'][key]:,}"
    lines.append(f"| {case} | {c['lone_tails']} | {c['packed_read_and_write_bytes']:,} | {c['extra_ranges_without_packing']} | {field('scratch')} | {field('stack')} | {field('code')} |")
'''+s[j:]
        s=s.replace('verify_overlapping_', 'verify_tail_').replace('check_overlapping_memo.py','check_tail_memo.py').replace('schedule-admission-schedule.rs','direct-range-tails-schedule.rs')
        s=s.replace('hashes = {archive_name', '''files.extend([Path("census_last_single.py"), Path(Path(stem+"-parent").read_text().strip()+"-single-tail-costs.json"), Path("verify_sparse_counts.py"), Path(stem+"-sparse-counts/results.json"), Path(stem+"-sparse-counts.log")])
hashes = {archive_name''')
    s=s.replace('alignment.json"))==6','alignment.json"))==4')
    Path(name+'_direct_range_tails.py').write_text(s)
for shape in ['paired','packed']:
    s=Path('verify_overlapping_'+shape+'.py').read_text()
    if shape=='paired':s=s.replace("a['object']!=b['object']", "a['object']==b['object']")
    else:s=s.replace("assert grid['packed_neighbor_span_bytes']==6496","assert grid['packed_neighbor_span_bytes']==(6496 if label==base else None)")
    Path('verify_tail_'+shape+'.py').write_text(s)
Path('check_tail_memo.py').write_text(Path('check_overlapping_memo.py').read_text().replace("'verify_overlapping_'+kind","'verify_tail_'+kind"))
