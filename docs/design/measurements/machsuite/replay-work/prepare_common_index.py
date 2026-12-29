from pathlib import Path
import sys,re
base=sys.argv[1]
assert base in ('full-domain-schedule','compact-schedule')
test='fixed_index_requires_the_complete_cursor_set'
Path("verify_common_packed.py").write_text(Path("verify_repair_packed.py").read_text().replace("a['object']==b['object']", "a['object']!=b['object']"))
Path("check_common_memo.py").write_text(Path("check_combo_memo.py").read_text().replace("verify_tail_packed.py","verify_common_packed.py"))
for kind in ('plan','run','select','report','summarize','audit'):
    s=Path(kind+'_compact_schedule.py').read_text().replace('stem = "compact-schedule"','stem = "common-index"').replace('_compact_schedule.py','_common_index.py')
    if kind=='plan':
        s=s.replace('single-tail-costs.json','matched/results.json')
        s=re.sub('hypothesis=.*?,\\n','''hypothesis="Replace equivalent fixed reads of a shared one-based index with one test against the admitted minimum length. Fold this into the existing schedule admission and remove the repeated guard branches. Preserve the checked fallback for every failure.",\n''',s)
        s=re.sub("p\\['criterion'\\]\\+=.*",'''p['criterion']+=" Require a supported matched gain on at least one affected boundary. Diagnose any supported regressions with machine evidence. Distinguish the two full programs from the four controlled placements. Verify the common predicate and all ordinary failure paths."''',s)
        s=s.replace("Path('miss-intervals-proof/emitted.json')","Path(b+'-proof/emitted.json')")
        s=s.replace("assert all(not r['B']['pointer_reads'] for r in read(Path(s+'-proof/emitted.json')).values())","""assert len(read(Path(s+'-proof/frozen-source-audit.json')))==30
assert all(r['A']['fixed_branches']==3 and r['B']['fixed_branches']==0 for r in read(Path(s+'-proof/emitted.json')).values())""")
    if kind=='run':
        s=s.replace('    assert not new','    assert not new\n    new=[%r]'%test)
        s=s.replace('recipe("expanded_matched_plan.py"', 'recipe("census_common_index.py",stem,log="hits")\nrecipe("expanded_matched_plan.py"')
    if kind in ('select','report'):
        s=s.replace('==prev.count(', '==1+prev.count(').replace('for name in ("record_cursor_visits','for name in ("'+test+'","record_cursor_visits')
    if kind=='select':
        s=s.replace('and row["B"]["clipping"]["on_miss"]','and row["A"]["clipping"]["on_miss"]==row["B"]["clipping"]["on_miss"]')
        s=s.replace('assert any(k.startswith(("md-grid/stock/","md-grid/large/")) for k in improved)','assert read(proof/"independent-ratios.json")["checked"]==4608')
    if kind=='report':
        s=re.sub('    "Paired origins .*', '''    "For a common fixed index and the same set of fixed and cursor streams, the compiler compares the zero-based offset with their minimum length once. It combines that result with the existing admission branch. Other accesses retain the independent checks. No matrix data are read before the descriptor, offset and reached-range checks pass.",''',s)
        s=s.replace('# Keep ordered ranges on the direct path after a schedule hit','# Use one admission predicate for a shared fixed index')
        s=s.replace('Path(Path(stem+"-parent").read_text().strip()+"-single-tail-costs.json")','Path(Path(stem+"-parent").read_text().strip()+"-matched/results.json")').replace('Path("miss-intervals-proof/emitted.json")','Path(Path(stem+"-parent").read_text().strip()+"-proof/emitted.json")').replace('verify_tail_packed.py','verify_common_packed.py').replace('check_combo_memo.py','check_common_memo.py').replace('*(Path("compact-schedule-"+name+".rs") for name in ("ranges","clipped","schedule"))','Path("common-index-schedule.rs")').replace('Path("edit_local_record_bases.py"),Path("compact-schedule-origins.rs")','Path("census_common_index.py"),Path("before-common-index-schedule.rs")')
        s=s.replace('lines += ["", "## Schedule construction"', '''lines += ["", "## Common fixed index", "", "The same three lengths used for the cursor bound also admit every fixed read. The new predicate is part of the existing entry branch. Counts cover active queries only.", "", "| Case | Queries | Bounds comparisons | Separate branches removed |", "| --- | ---: | ---: | ---: |"]
for case in cases:
    q=census[case]["B"]["clipping"]["starts"]
    lines.append(f"| {case} | {q:,} | {3*q:,} → {q:,} | {3*q:,} |")
lines += ["", "## Schedule construction"''')
    if kind=='audit':
        a=s.index('        previous_trace=');b=s.index('        item["mixed"]',a)
        s=s[:a]+'''        previous_trace=trace(decode(disassemble(files["A"])),case)
        item["costs"]=dict(scratch=0)
'''+s[b:]
        s=s.replace("t['on_miss']==(role=='B' or previous=='miss-intervals')","t['on_miss']==previous_trace['on_miss']")
        s=s.replace("            item[role]['clipping']=t","""            item[role]['clipping']=t
            start=region['origin_loop'][0]
            checks=[i for i in range(start,t['hit_test'],4) if code[i][0]=='b.lo']
            item[role]['fixed_branches']=len(checks)
            print(case,role,'fixed index guards',len(checks),[hex(pc)for pc in checks],flush=True)
            assert len(checks)==(3 if role=='A' else 0)
            item[role]['words'].update({pc:words[pc] for pc in range(start,t['hit_test']+4,4)})""")
    Path(kind+'_common_index.py').write_text(s)
p=Path('census_hit_path.py').read_text().replace("    branches=[]","    if not any(code[i][0]=='b.lo' for i in range(origin,t['hit_test'],4)): expected=[x for x in expected if x!='b.lo']\n    branches=[]")
Path('census_common_index.py').write_text(p)
p=Path('plan_common_index.py')
p.write_text(p.read_text().replace('from expanded_matched_plan import declare',"""limits=read(Path(s+'-index-limits/results.json'))
assert len(limits)==2 and all(x['after']['cases']==396 and x['after']['outcomes']==x['before']['outcomes'] for x in limits.values())
p['fixed_limits']=digest(Path(s+'-index-limits/results.json'))
from expanded_matched_plan import declare"""))
p=Path('report_common_index.py')
p.write_text(p.read_text().replace('    args.decision,','''    "An independent reference checks 792 queries with one stream shortened in turn, every final position in the admitted range, one-past-end and invalid indices. Empty folds must remain successful. Failed calls preserve their exact origin, leave output untouched and clean up.",
    args.decision,''').replace('files.append(Path("audit_pooled_schedule.py"))','''files.extend([Path("audit_pooled_schedule.py"),Path("prepare_index_limits.py"),Path("verify_index_limits.py"),Path(stem+"-index-limits/results.json"),Path(stem+"-limits.log")])
assert digest(Path(stem+"-index-limits/results.json"))==read(Path(stem+"-experiment-plan.json"))['fixed_limits']'''))
