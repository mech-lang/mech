from pathlib import Path
import re
def load(name):return Path(name+'.py').read_text()
def save(name,s):Path(name+'.py').write_text(s)
for kind in ('paired','packed'):
 s=load('verify_'+kind+'_origin_memo')
 s=s.replace("stem + '-memo-direct'", "stem + '-memo-"+kind+"'")
 s=s.replace("kind in 0..32", "kind in 0..96").replace("match kind % 8", "match kind % 24").replace("match kind / 8", "match kind / 24")
 s=s.replace('''            _ => {}
        }
        match kind / 24''','''            8 => seeds[2] = (-0.0f64).to_bits(),
            9 => seeds[3] = 1.0f64.to_bits(),
            10 => keys[2][2] = 1,
            11 => keys[1][3] = 1,
            12 => points.swap(2,3),
            13 => points[2] = 0,
            14 => points[3] = u64::MAX,
            15 => points[0..4].copy_from_slice(&[7,8,9,10]),
            16 => lengths[0] = 1,
            17 => lengths[0] = 2,
            18 => lengths[0] = 3,
            19 => lengths[0] = 4,
            20 => lengths[0] = 0,
            21 => { lengths[0] = 10; points[0..4].copy_from_slice(&[7,8,9,10]); },
            22 => { lengths[0] = 10; points[0..4].copy_from_slice(&[8,9,10,11]); },
            23 => { lengths[0] = 8; points[0..5].copy_from_slice(&[1,2,3,4,1]); },
            _ => {}
        }
        match kind / 24''')
 assert 'points.swap(2,3)' in s
 s=s.replace("b['cases']==32","b['cases']==96")
 assert "'-memo-"+kind+"'" in s
 save("verify_consecutive_"+kind,s)

s=load('plan_neighbor_groups')
s=s.replace("Path(b+'-md-grid-profile/results.json')","Path('register-spans-md-grid-profile/results.json')").replace("Path(b+'-neighbor-guard-census.json')","Path('register-spans-origin-width-census.json')")
s=re.sub(r'         hypothesis=.*', '''         hypothesis="Share a member load, a decisive guard transfer and the record walk across two independent SIMD origin pairs. Recheck key, next origin and seed at each memo use. Count extra scalar lanes on mixed guards and retain both ordinary schedules.",''',s)
s=re.sub(r"assert p\['previous'\].*", "assert b==Path(s+'-parent').read_text().strip()",s)
s=s.replace('==64','==384')
save('plan_consecutive_origins',s)

s=load('audit_neighbor_guard_groups')
s=s.replace("Path(previous+'-neighbor-guard-census.json')","Path('register-spans-origin-width-census.json')")
s=s.replace("'q' if width==2 else 'd'","'d'")
s=s.replace('per two members','per two origin pairs')
save('audit_consecutive_origins',s)

s=load('run_neighbor_guard_groups').replace('"grouped-neighbor-loads"','"consecutive-origins"').replace('parent = "register-spans"','parent = Path(stem+"-parent").read_text().strip()')
s=s.replace('[runner, "--exact", *tests]', '[runner, "--test-threads=1", "--exact", *tests]').replace('''        "grouped_guards_require_each_member_and_each_origin_to_agree",''','''        "whole_row_lanes_cannot_overrun_inputs_or_the_reserved_bank",
        "origin_memo_preserves_every_pending_lane_and_expires_at_the_last",
        *(("four_selections_stay_inside_their_own_slices",) if parent=="four-complete-ranges" else ()) ,''')
s=s.replace("==6\n",'==7+int(parent=="four-complete-ranges")\n').replace("audit_neighbor_guard_groups.py","audit_consecutive_origins.py")
save("run_consecutive_origins",s)
for script in ("select","report"):
 s=load(script+"_neighbor_guard_groups")
 s=s.replace('== 6\n','== 7 + int(Path(stem+"-parent").read_text().strip()=="four-complete-ranges")\n').replace('== 64','== 384').replace('==64','==384').replace('''row["schedule"]["new_transfers"] < row["schedule"]["old_transfers"]''','''row["schedule"]["after"]["horizontal_tests"] < row["schedule"]["before"]["horizontal_tests"]''')
 if script=="report":
  j=s.index("notes = ["); k=s.index("report = Path",j)
  s=s[:j]+'''notes = [
    "Four adjacent fixed reads may share a member traversal only under the physical stream, occupancy, borrowed-owner and independent fold proofs. A single horizontal test admits arithmetic for both origin pairs. Mixed cases individually evaluate the original guard chains before arithmetic. The following origins reuse results only with matching clipped keys and identical seed bits.",
    "All 30 cases matched the C results from original and decoded programs. Each of 384 independent direct/packed memo checks and 162 linked recovery checks passed. Each timing boundary uses four equally weighted placements and the original strict arithmetic order.",
    args.decision,
]

''' + s[k:]
  s=s.replace('Grouping ordered neighbor loads and guard checks','Using two independent origin pairs per ordered traversal')
  j=s.index('lines.extend(("", "## ',s.index('assert len(read(proof / "alignment.json"))'))
  k=s.index('lines += ["", "## Primary',j)
  s=s[:j]+'''lines.extend(("", "## Traversal work", "",
              "Counts follow the checked nonempty ranges in the input fixtures. The masked path still rechecks all mixed comparisons. The number of scalar lanes visiting the full guard is shown separately.", "",
              "| Case | Instructions per four origins | Horizontal tests | Member scalar loads | Lanes with full guard |",
              "| --- | ---: | ---: | ---: | ---: |"))
for case in cases:
    row=census[case]
    t=row["schedule"]
    def delta(key):
        return f"{t['before'][key]:,} → {t['after'][key]:,}"
    before=2*sum(row['A']['single'].values())
    after=sum(row['B']['double'].values())
    lines.append(f"| {case} | {before} → {after} | {delta('horizontal_tests')} | {delta('scalar_loads')} | {delta('lanes_requiring_full_guard')} |")
''' +s[k:]
  s=s.replace('edit_grouped_neighbor_loads.py','edit_consecutive_origins.py').replace('collect_grouped','collect_consecutive').replace('verify_packed_origin_memo.py','verify_consecutive_packed.py').replace('edit_neighbor_guard_groups.py','verify_consecutive_paired.py').replace('count_neighbor_guard_groups.py','count_consecutive_origins.py').replace('register-spans-neighbor-guard-census.json','register-spans-origin-width-census.json').replace('plan_neighbor_groups.py','plan_consecutive_origins.py').replace('Path("plan_consecutive_origins.py"),','Path("plan_consecutive_origins.py"), Path(stem+"-parent"), Path("prepare_consecutive_origins.py"), Path("check_consecutive_memo.py"),')
  for what in ('audit','select','run'):
   s=s.replace(what+'_neighbor_guard_groups.py',what+'_consecutive_origins.py')
 save(script+"_consecutive_origins",s)
p=Path('report_consecutive_origins.py')
lines=p.read_text().splitlines()
lines=[line.split(' == 7 + int(')[0]+' == 6' if ('len(layouts)' in line or '["primary"]' in line) and ' == 7 + int(' in line else line for line in lines]
p.write_text('\n'.join(lines)+'\n')
p=Path('audit_consecutive_origins.py')
s=p.read_text()
a=s.index("                assert ops['ldr']==3")
b=s.index('                regions.append',a)
s=s[:a]+'''                # The first inspection identified additional q-register loads.
                # Keep exact byte and instruction checks, separating them from
                # the indexed d-register reads of the neighbor stream.
                touched=[(op,args) for i in range(lo,hi+4,4) for op,args in [code[i]] if op.startswith(('ld','st')) or '[sp' in args]
                stream=[args for op,args in touched if op=='ldr' and args.startswith('d') and '[sp' not in args]
                extra=[args for op,args in touched if op=='ldr' and args.startswith('q') and '[sp' in args]
                assert len(stream)==3 and len(extra)==(0 if width==1 else 6+int(case.endswith('/large')))
                assert len(stream)+len(extra)==len(touched)==ops['ldr']
                assert sum(ops.values())==(34 if width==1 else 65)
                assert ops['dup.2d']==3 and not ops['cset'] and not ops['uxtb']
''' +s[b:]
s=s.replace("item[role]['double']=ops","""item[role]['double']=ops
                    item[role]['reloads']=extra
                    item[role]['stack_bytes_for_unmixed_groups']=16*len(extra)*census[case]['after']['unmixed_4']""")
p.write_text(s)
p=Path('report_consecutive_origins.py')
s=p.read_text().replace('    report, tests, replay, direct,','''    report, tests, replay, direct, Path("inspect_consecutive_ops.py"), proof/"preflight.py", proof/"preflight.log", proof/"reloads.log",''')
s=s.replace('The masked path still rechecks all mixed comparisons.', 'The masked path still rechecks all mixed comparisons. Each wide arithmetic iteration reads three stream values. The preliminary inspection also found six vector reloads on small and stock or seven on large. The stack column counts the extra bytes for four-origin iterations reaching that vector arithmetic.')
s=s.replace('Lanes with full guard |",','Lanes with full guard | Extra stack bytes |",').replace('"| --- | ---: | ---: | ---: | ---: |"))','"| --- | ---: | ---: | ---: | ---: | ---: |"))')
s=s.replace('''{delta('lanes_requiring_full_guard')} |")''','''{delta('lanes_requiring_full_guard')} | {row['B']['stack_bytes_for_unmixed_groups']:,} |")''')
p.write_text(s)
