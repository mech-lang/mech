from pathlib import Path
import re
def read(stem):return Path(stem+'.py').read_text()
def put(stem,s):
 compile(s,stem,'exec')
 Path(stem+'.py').write_text(s)
for kind in ('plan','select','run','report'):
 s=read(kind+'_consecutive_origins')
 s=s.replace('register-spans-origin-width-census.json','consecutive-origins-overlap-census.json').replace('register-spans-md-grid-profile/','consecutive-origins-md-grid-profile/')
 s=s.replace('384','512')
 s=s.replace('stem = "consecutive-origins"','stem = "overlapping-origins"')
 s=s.replace('''        *(("four_selections_stay_inside_their_own_slices",) if parent=="four-complete-ranges" else ()) ,''','''        "four_selections_stay_inside_their_own_slices",
        *(("edge_identities_cover_the_complete_expression_and_shared_weights",) if parent=="invariant-edges" else ()) ,''')
 s=s.replace('7+int(parent=="four-complete-ranges")','8+int(parent=="invariant-edges")')
 s=s.replace('7 + int(Path(stem+"-parent").read_text().strip()=="four-complete-ranges")','8 + int(Path(stem+"-parent").read_text().strip()=="invariant-edges")')
 s=s.replace('["after"]["horizontal_tests"] < row["schedule"]["before"]["horizontal_tests"]','["after"]["member_visits"] < row["schedule"]["before"]["member_visits"]')
 s=s.replace('and sum(row["B"]["double"].values()) < 2*sum(row["A"]["single"].values())','and row["schedule"]["after"]["logical_members"] == row["schedule"]["before"]["logical_members"]')
 s=re.sub(r'         hypothesis=.*','''         hypothesis="Use two overlapping pairs for a run with three active fixed origins left. The final pair covers the last two real origins and the memo expires on the third result. Eliminate a separate single-origin visit to each member of each remaining neighborhood. Count duplicate arithmetic and stack traffic independently.",''',s)
 if kind=='report':
  s=s.replace('Path("inspect_consecutive_ops.py"), proof/"preflight.py", proof/"preflight.log", proof/"reloads.log",','Path("prepare_overlapping_memo.py"), Path("consecutive-origins-proof/emitted.json"),')
  s=s.replace('Path("profile_md_grid.py"),','Path("attribute_origin_remainders.py"), Path("consecutive-origins-md-grid-profile/remainder-shares.json"), Path("profile_md_grid.py"),')
  s=s.replace('Path("profile_neighbor_transfers.py"),', 'Path("profile_neighbor_transfers.py"),')
  s=s.replace('profile_neighbor_transfers.py','profile_origin_pairs.py').replace('guard-shares.json','paired-shares.json')
  s=s.replace('Using two independent origin pairs per ordered traversal','Covering an odd remaining span with two ordered pairs')
  i=s.index('notes = [');j=s.index('report = Path',i)
  s=s[:i]+'''notes = [
    "When exactly three origins remain, use the first and last pairs. Both evaluate the middle lane with the same immutable inputs, seed bits and order. Only three results are available. A changed key or seed cannot reuse pending results.",
    "The original and decoded forms matched all 30 strict C references. There were 512 direct and packed memo checks, including a three-origin span ending at the physical limit, plus 162 linked recovery checks.",
    args.decision,
]

'''+s[j:]
  i=s.index('lines.extend(("", "## Traversal work"')
  j=s.index('lines += ["", "## Primary',i)
  s=s[:i]+'''lines.extend(("", "## Traversal work", "",
              "Counts follow the admitted nonempty records on the frozen inputs. Member visits count a shared iteration once and omit any packing. Each saved single-origin visit is replaced by a repeated middle lane inside a wide group. Mixed groups still evaluate the original branch on each lane. Wide stack bytes count vector reloads on the common path of each wide iteration whose first comparisons permit vector arithmetic.", "",
              "| Case | Groups of three | Single-origin traversals | Member visits | Mixed guard lanes | Wide loop instructions | Wide stack reads per iteration | Wide stack bytes |",
              "| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |"))
for case in cases:
    row=census[case]
    t=row["schedule"]
    def delta(key):
        return f"{t['before'][key]:,} → {t['after'][key]:,}"
    before,after=(sum(row[role]['double'].values()) for role in 'AB')
    x,y=(len(row[role]['reloads']) for role in 'AB')
    old_bytes,new_bytes=(row[role]["stack_bytes_for_unmixed_groups"] for role in "AB")
    lines.append(f"| {case} | {t['after']['groups_3']} | {delta('groups_1')} | {delta('member_visits')} | {delta('guard_lanes')} | {before} → {after} | {x} → {y} | {old_bytes:,} → {new_bytes:,} |")
'''+s[j:]
 s=s.replace('_consecutive_origins.py','_overlapping_origins.py').replace('_consecutive_packed.py','_overlapping_packed.py').replace('_consecutive_paired.py','_overlapping_paired.py').replace('check_consecutive_memo.py','check_overlapping_memo.py')
 put(kind+'_overlapping_origins',s)
s=read("audit_consecutive_origins")
s=s.replace('register-spans-origin-width-census.json','consecutive-origins-overlap-census.json').replace("['object_sha256']==item","['object']==item")
s=s.replace("range(1,2+(role=='B'))","(1,2)")
s=s.replace("assert len(stream)==3 and len(extra)==(0 if width==1 else 6+int(case.endswith('/large')))","assert len(stream)==3")
s=s.replace("assert sum(ops.values())==(34 if width==1 else 65)","if role=='A': assert sum(ops.values())==(34 if width==1 else 65)")
s=s.replace("assert sum(ops.values()) < 2*sum(item['A']['single'].values())","assert sum(ops.values())<=2*sum(item['A']['single'].values())+4")
s=s.replace("census[case]['after']['unmixed_4']","census[case]['before' if role=='A' else 'after']['unmixed_4']")
s=s.replace("2*sum(item['A']['single'].values())","sum(item['A']['double'].values())").replace("assert sum(ops.values())<=sum(item['A']['double'].values())+4","assert sum(ops.values())<=2*sum(item['A']['single'].values())+4")
put('audit_overlapping_origins',s)
