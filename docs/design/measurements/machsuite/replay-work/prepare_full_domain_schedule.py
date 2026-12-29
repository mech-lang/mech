from pathlib import Path
import re
test='only_strict_counted_subspans_use_local_placement'
for kind in ('plan','run','select','report','summarize'):
    f=Path(kind+'_compact_schedule.py')
    s=f.read_text().replace('stem = "compact-schedule"', 'stem = "full-domain-schedule"').replace('_compact_schedule.py','_full_domain_schedule.py').replace("('small','stock','large')","('small',)").replace('("small", "stock", "large")','("small",)').replace('("md-grid/small", "md-grid/stock", "md-grid/large")','("md-grid/small",)')
    if kind=='plan':
        s=s.replace('single-tail-costs.json','all-layouts.json')
        s=re.sub('hypothesis=.*?,\\n', '''hypothesis="Keep shared interval bounds and stream addresses when the counted schedule can cover the full domain. Recover the former small object and both linked executables while retaining every strict subspan gain, with unchanged programs and outputs.",\n''',s)
        s=s.replace("for case in a:", """history=read(Path('schedule-admission-qualified/qualification.json'))
assert b=='compact-schedule' and p['changed']==['md-grid/small']
expected={}
for case in a:
 expected[case]={}
 expected_root=history if case in p['changed'] else a""")
        s=s.replace("  for lane in ('whole','entry'):", """  target=expected_root[case][form]
  assert q[case][form]['object_sha256']==target['object_sha256']
  expected[case][form]={'object':target['object_sha256']}
  for lane in ('whole','entry'):
   key='binary_sha256'
   assert q[case][form]['qualified'][lane][key]==target['qualified'][lane][key],(case,form,lane)
   expected[case][form][lane]=target['qualified'][lane][key]""")
        s=s.replace('from expanded_matched_plan import declare',"""write(Path(s+'-proof/expected.json'),expected)
p['expected']=digest(Path(s+'-proof/expected.json'))
from expanded_matched_plan import declare""")
        s=re.sub("p\\['criterion'\\]\\+=.*", '''p['criterion']+=" The prior matched complete-call interval supported a loss. Select only if the previous full-domain object is restored, both strict-subspan objects are unchanged and no loss is supported in the prespecified 192-block four-layout comparison. Credit a speed gain only if its paired lower bound exceeds one."''',s)
        s=s.replace('miss-intervals-proof/emitted.json','compact-schedule-proof/emitted.json')
    if kind=='run':
        s=s.replace('    assert not new','    assert not new\n    new=[%r]'%test)
        s=s.replace('recipe("expanded_matched_plan.py"', 'recipe("census_hit_path.py",stem,log="hits")\nrecipe("expanded_matched_plan.py"')
    if kind in ('select','report'):
        s=s.replace('==prev.count(', '==1+prev.count(').replace('for name in ("record_cursor_visits','for name in ("'+test+'","record_cursor_visits')
        s=s.replace('"alignment.json"))==6','"alignment.json"))==2')
    if kind=='select':
        s=s.replace('assert any(row["ci95"][0] > 1 for row in layouts.values())', '''plan=read(Path(stem+'-experiment-plan.json'))
assert plan['expected']==digest(proof/'expected.json')
expect=read(proof/'expected.json')
q=read(qualification)
assert len(expect)==len(q)==30
for case,forms in q.items():
    for form in ('original','decoded'):
        assert forms[form]['object_sha256']==expect[case][form]['object']
        for lane in ('entry','whole'):
            assert forms[form]['qualified'][lane]['binary_sha256']==expect[case][form][lane]
assert read(proof/'independent-ratios.json')['checked']==1536''')
        s=s.replace('and row["B"]["clipping"]["on_miss"]','and row["A"]["clipping"]["on_miss"] and not row["B"]["clipping"]["on_miss"]')
        s=s.replace('assert improved\nassert any(k.startswith(("md-grid/stock/","md-grid/large/")) for k in improved)','assert not regressed')
        s=s.replace('The four equally weighted matched placements support improvements in " + ", ".join(improved)', 'Restored the historical full-domain object and preserved the other 29 objects exactly. Supported gains across four placements in " + (", ".join(improved) or "neither boundary")')
    if kind=='report':
        s=s.replace('len(census) == 3 and len(layouts) == 6','len(census) == 1 and len(layouts) == 2').replace('["primary"]) == 6','["primary"]) == 2').replace('["alternate"]) == 12','["alternate"]) == 4')
        s=re.sub('    "Paired origins .*', '''    "A counted range that can cover the entire domain retains shared bounds and stream addresses. This restores the pre-change small worker exactly. All other cases retain both original and decoded objects and complete-call and entry executables, including both strict subspans. Bounds checks, scratch requirements, arithmetic order and publication are unchanged.",''',s)
        s=s.replace('Endpoint selects saved','Endpoint select change').replace('6*(a-b)','6*(b-a)')
        s=s.replace('Path(Path(stem+"-parent").read_text().strip()+"-single-tail-costs.json")','Path("compact-schedule-all-layouts.json")').replace('miss-intervals-proof/emitted.json','compact-schedule-proof/emitted.json').replace('verify_tail_packed.py','verify_repair_packed.py').replace('check_combo_memo.py','check_repair_memo.py').replace('"compact-schedule-"+name','"full-domain-schedule-"+name').replace('"compact-schedule-origins.rs"','"full-domain-schedule-origins.rs"').replace('"edit_local_record_bases.py"','"prepare_repair_memo.py"')
        s=s.replace('files.append(Path("audit_pooled_schedule.py"))','files.extend([Path("audit_pooled_schedule.py"),Path("schedule-admission-qualified/qualification.json"),Path("compact-schedule-qualified/qualification.json")])')
    Path(kind+'_full_domain_schedule.py').write_text(s)
