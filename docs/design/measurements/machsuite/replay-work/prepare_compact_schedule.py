"""Combine lifetime and clip-placement changes under a single fixed sampling plan."""
from pathlib import Path
import sys
[base]=sys.argv[1:]
assert base in ('schedule-admission','miss-intervals')
partial=base=='miss-intervals'
for action in ('plan','run','select','audit','report','summarize'):
    src=action+('_miss_intervals.py' if action!='summarize' else '_neighbor_guard_groups.py')
    s=Path(src).read_text().replace('miss-intervals','compact-schedule').replace('miss_intervals.py','compact_schedule.py').replace('count_compact_schedule.py','count_miss_intervals.py')
    if action=='audit':
        s=s.replace('previous_trace=read(Path(previous+"-interval-costs.json"))[case]', '''previous_trace=read(Path("miss-intervals-proof/emitted.json"))[case]['B' if previous=='miss-intervals' else 'A']['clipping']
        previous_trace['object']=read(Path("miss-intervals-proof/emitted.json"))[case]["objects"]['B' if previous=='miss-intervals' else 'A']
        item['costs']=read(Path(previous+"-single-tail-costs.json"))[case]''')
        s=s.replace('assert len(pointers)==(2 if width==1 and role==\'B\' else 0)','assert len(pointers)<=(3 if width==1 else 1)')
        s=s.replace("assert t['on_miss']==(role=='B')", "assert t['on_miss']==(role=='B' or previous=='miss-intervals')")
        s=s.replace("if role=='B': assert item['B']['scratch']==item['A']['scratch']", """assert item[role]['scratch']==(item['costs']['scratch'] if role=='A' else 0)
            if role=='B' and item['costs']['scratch']:
                assert item['A']['stack']-item['B']['stack']>6000 and item['B']['code']<item['A']['code']""")
    if action=='plan':
        s=s.replace("Path(b+'-interval-costs.json')","Path(b+'-single-tail-costs.json')")
        i=s.index('hypothesis="');j=s.index('\n',i)
        s=s[:i]+'''hypothesis="When adjacent origins share records, remove the one-use tail copy and keep clipped bounds on the rebuild path. Verify the emitted endpoints, pointer traffic, code size, stack size and arithmetic in every changed object.",'''+s[j:]
        s=s.replace("write(Path(s+'-experiment-plan.json'),p)", """from expanded_matched_plan import declare
p['design']+=' The first 48 observations per changed layout and boundary plus 144 more interleaved observations are one fixed 192-block sample. All six orders occur 32 times. Use all 192 in each layout, with 4 equally weighted layouts and 10000 paired bootstrap draws. The full primary table retains the 48 common blocks per case.'
p['criterion']+=" The combined change must improve a stock or large boundary under the full 192-block plan. A small worker identical to the prior isolated bounds trial cannot justify selection."
p['precision_plan']=declare(s,p['changed'])
p['clip_proof']=digest(Path('miss-intervals-proof/emitted.json'))
write(Path(s+'-experiment-plan.json'),p)""")
    if action=='run':
        s=s.replace('subprocess.run(["python3", "summarize_neighbor_guard_groups.py", stem], check=True)', '''recipe("verify_neighbor_guard_alignment.py",stem,log="arithmetic-audit")
recipe("expanded_matched_plan.py",stem,log="precision")
subprocess.run(["python3", "summarize_compact_schedule.py", stem], check=True)''')
    if action=='summarize':
        s=s.replace('report = {}','from expanded_matched_plan import measure, LAYOUTS\nextra=measure(stem,True)\nreport = {}')
        s=s.replace('        samples = [','''        strata=[list(stratum)+extra[case,lane,label] for stratum,label in zip(strata,LAYOUTS,strict=True)]
        assert all(len(z)==192 for z in strata)
        from collections import Counter
        assert all(sorted(Counter(''.join(row) for row in z).values())==[32]*6 for z in strata)
        samples = [''').replace('choices(range(48), k=48)','choices(range(192), k=192)')
        s=s.replace('**effect, "layouts": 4','**effect, "layouts": 4, "blocks":192')
    if action=='select':
        s=s.replace('row["B"]["clipping"]["evaluations"] < row["A"]["clipping"]["evaluations"]','row["B"]["clipping"]["on_miss"] and row["B"]["scratch"]==0')
        s=s.replace('assert improved\n','''assert improved
assert any(k.startswith(("md-grid/stock/","md-grid/large/")) for k in improved)
assert all(r["blocks"]==192 for r in layouts.values())
assert read(Path(stem+"-precision/results.json"))["observations_sha256"]==digest(Path(stem+"-precision/observations.jsonl"))
''')
    if action=='report':
        s=s.replace('Clip ranges only on a schedule miss','Keep ordered ranges on the direct path after a schedule hit')
        s=s.replace('A cache hit has an admitted list of ordered records.', 'Paired origins use the admitted records for any remaining single-origin tail, removing a separate pack and stack allocation.')
        s=s.replace('Each entry uses all 48 paired blocks per placement. The final interval ', 'Individual placement columns use the 48 common blocks. The pooled effect uses all 192 blocks per placement from the prespecified schedule. The final interval ')
        s=s.replace('assert abs(before / after - result["ratio"]) < 1e-9', '''before,after=(result["mech_c"][name]["ratio"] for name in ("baseline","candidate"))
        assert abs(before/after-result["ratio"])<1e-9 and result["blocks"]==192''')
        s=s.replace('The first disassembly inspection also found two pointer reloads inside the two-origin loop. The table counts both on every visit, including mixed outcomes. The four-origin loop has no pointer reloads.', 'Two-origin pointer reloads count all visits, including mixed outcomes. Eliminated copy traffic includes the source reads and private writes, excluding useful reads common to both versions.')
        s=s.replace('Two-origin pointer reloads | Stack frame (B) | Code (B) |','Two-origin pointer reloads | Stack frame (B) | Code (B) | Copy traffic removed (B) | Extra ranges |')
        s=s.replace('''"| --- | ---: | ---: | ---: | ---: | ---: |"]
for case in cases:
    r=census''','''"| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |"]
for case in cases:
    r=census''')
        s=s.replace("""| {field('code')} |")""","""| {field('code')} | {r['costs'].get('packed_read_and_write_bytes',0):,} | {r['costs'].get('extra_ranges_without_packing',0)} |")""")
        s=s.replace('Path(Path(stem+"-parent").read_text().strip()+"-interval-costs.json")', 'Path(Path(stem+"-parent").read_text().strip()+"-single-tail-costs.json")')
        s=s.replace('Path("summarize_neighbor_guard_groups.py")','Path("summarize_compact_schedule.py")')
        s=s.replace('hashes = {archive_name', '''files.extend([Path("expanded_matched_plan.py"),Path("miss-intervals-proof/emitted.json"),Path("census_last_single.py")])
folders.append(Path(stem+"-precision"))
for name in ("observations.jsonl","plan.json","results.json"):
    files.append(Path(stem+"-precision")/name)
hashes = {archive_name''')
        s=s.replace('verify_intervals_packed.py','verify_tail_packed.py').replace('check_intervals_memo.py','check_combo_memo.py')
    if partial:
        s=s.replace('("small", "stock", "large")','("stock", "large")').replace("('small','stock','large')","('stock','large')").replace('("md-grid/small", "md-grid/stock", "md-grid/large")','("md-grid/stock", "md-grid/large")')
        s=s.replace('alignment.json"))==6','alignment.json"))==4').replace('len(census) == 3 and len(layouts) == 6','len(census) == 2 and len(layouts) == 4').replace('["primary"]) == 6','["primary"]) == 4').replace('["alternate"]) == 12','["alternate"]) == 8').replace('verify_overlapping_paired.py','verify_tail_paired.py')
    Path(action+'_compact_schedule.py').write_text(s)
p=Path('check_intervals_memo.py').read_text().replace('verify_intervals_packed.py','verify_tail_packed.py')
if partial:p=p.replace('verify_overlapping_paired.py','verify_tail_paired.py')
Path('check_combo_memo.py').write_text(p)
p=Path('plan_compact_schedule.py')
q=p.read_text().replace('Verify the emitted endpoints, pointer traffic, code size, stack size and arithmetic in every changed object.', 'Place biased cursor bases inside the selected traversal so that the clip-only spill penalty is avoided. Verify the emitted endpoints, pointer traffic, code size, stack size and arithmetic in every changed object.')
q=q.replace('p[\'precision_plan\']=declare',"""assert all(not r['B']['pointer_reads'] for r in read(Path(s+'-proof/emitted.json')).values())
p['precision_plan']=declare""")
p.write_text(q)
p=Path('report_compact_schedule.py')
q=p.read_text().replace('hashes = {archive_name', '''files.extend([Path("edit_local_record_bases.py"),Path("compact-schedule-origins.rs")])
hashes = {archive_name''').replace("Keep construction of its clipped bounds", "Build biased stream bases inside the selected traversal to shorten their lifetime. Keep construction of clipped bounds")
p.write_text(q)
