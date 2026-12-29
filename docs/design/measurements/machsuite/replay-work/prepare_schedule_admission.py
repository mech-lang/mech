from pathlib import Path
import re
for action in ('plan','run','select','report','audit'):
 s=Path(action+'_decisive_origin_pairs.py').read_text()
 s=s.replace('stem = "decisive-origin-pairs"', 'stem = "schedule-admission"').replace('_decisive_origin_pairs.py','_schedule_admission.py')
 s=s.replace('continuous-ranges-md-grid-profile/active-costs.json','decisive-origin-pairs-md-grid-profile/admission.json')
 if action=='plan':
  s=re.sub(r'hypothesis="[^"]+",','hypothesis="Keep immutable shape, stream bound and borrowing predicates at call entry during code generation. Verify that the repeated origin loop no longer recomputes the descriptor checks and that all ordinary failure points are retained.",',s)
  s=s.replace("schedule=digest(Path('consecutive-origins-overlap-census.json'))","schedule=digest(Path(s+'-proof/compiler.patch'))")
 if action=='run':
  s=s.replace('assert len(new) in (1,2)','assert not new')
 if action=='audit':
  s=s.replace('from census_mixed_origins import count','from census_mixed_origins import count\nfrom count_schedule_admission import inspect as admission')
  s=s.replace("digest(Path('continuous-ranges-qualified'","digest(Path('decisive-origin-pairs-qualified'")
  s=s.replace("==(2 if role=='B' else 0),ops_cold","==2,ops_cold").replace("-(2*n if role=='B' else 0)","-2*n").replace("=n if role=='B' else 0","=n")
  s=s.replace('            edge=item[role]["continuation"]','''            region=admission(code,case)
            item[role]['descriptor_checks']=region
            if role=='A':
                assert region['proof_in_origin_loop']
                assert region['proof_visits']==read(Path('decisive-origin-pairs-md-grid-profile/admission.json'))[case]['proof_visits']
            else:
                assert not region['proof_in_origin_loop'] and region['end'] < region['origin_loop'][0]
                assert all(pc<region['origin_loop'][0] or pc>region['origin_loop'][1] for pc in region['limit_sites'])
            item[role]['words'].update({pc:words[pc] for pc in range(region['start'],region['end']+4,4)})
            print(case,role,"descriptor checks",region['proof_visits'],hex(region['start']),hex(region['end']),"origin loop",hex(region['origin_loop'][0]))
            edge=item[role]["continuation"]''')
  s=s.replace('==row["A"]["scalar_mixed_updates"] for row in facts.values()', '==row["mixed"]["old_scalar_updates"] for row in facts.values()')
 if action in ('select','report'):
  s=re.sub(r'\+2-int\("record_cursor[^\n]+','',s)
 if action=='select':
  s=s.replace('row["B"]["scalar_mixed_updates"]<row["A"]["scalar_mixed_updates"] and row["B"]["vector_mixed_updates"]>0','row["B"]["descriptor_checks"]["proof_visits"]==1 < row["A"]["descriptor_checks"]["proof_visits"]')
 if action=='report':
  i=s.index('notes = [');j=s.index('    "The original and decoded',i)
  s=s[:i]+'''notes = [
    "The source already restricts schedule reuse to immutable input descriptors. Anchor their existing predicates before the outer loop so instruction selection does not rebuild the checks for each active origin. Loads from input payloads and failure branches still execute at the original points.",
'''+s[j:]
  i=s.index('lines += ["", "## Arithmetic in mixed groups');j=s.index('lines += ["","## Common range transitions',i)
  s=s[:i]+'''lines += ["", "## Descriptor admission", "", "Visits on the frozen inputs follow the active-origin count and the verified location of the complete descriptor checks. Entry computes the predicates unconditionally without reading any element.",
          "", "| Case | Predicate evaluations | Old 95th-percentile bound comparison offset | New offset |",
          "| --- | ---: | ---: | ---: |"]
for case in cases:
    a,b=(census[case][role]["descriptor_checks"] for role in "AB")
    lines.append(f"| {case} | {a['proof_visits']} → {b['proof_visits']} | {a['end']:#x} | {b['end']:#x} |")
'''.replace('Old 95th-percentile bound comparison offset','Old stream bound comparison offset')+s[j:]
  s=s.replace('    Path(stem + "-arithmetic.log"),','''    Path(stem + "-arithmetic.log"), Path("count_schedule_admission.py"), Path("schedule-admission-schedule.rs"),
    *(Path("decisive-origin-pairs-md-grid-profile")/x for x in ("results.json","active-costs.json","timed-word-audit.json")),''')
  s=re.sub('^        "# [^"]+", "",','        "# Keep immutable descriptor predicates at entry", "",',s, flags=re.M)
 compile(s,action,'exec')
 Path(action+'_schedule_admission.py').write_text(s)
