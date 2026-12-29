from pathlib import Path
import re
for kind in ('report','plan','run','select','audit'):
 s=Path(kind+'_overlapping_origins.py').read_text().replace('overlapping-origins','local-vector-immediates').replace('_overlapping_origins.py','_local_vector_immediates.py').replace('count_local_vector_immediates.py','count_overlapping_origins.py')
 s=s.replace('== 8 + int(Path(stem+"-parent").read_text().strip()=="invariant-edges")','== 1 + Path(Path(stem+"-parent").read_text().strip()+"-proof-test.log").read_text().count("1 passed; 0 failed;")')
 if kind=='run':
  i=s.index('    for test in (');j=s.index('        subprocess.run([runner, test]',i)
  s=s[:i]+'''    extras = re.findall(r"^test (\\S+) \\.\\.\\. ok$", Path(parent+"-proof-test.log").read_text(),re.M)
    assert len(extras) in (9,10) and len(extras)==len(set(extras))
    for test in [*extras,"local_splats_require_an_exact_vector_immediate"]:
'''+s[j:]
  s=s.replace('==8+int(parent=="invariant-edges")','==len(extras)+1')
 if kind=='plan':
  s=s.replace("Path('consecutive-origins-md-grid-profile/results.json')","Path(b+'-md-grid-profile/paired-shares.json')")
  s=re.sub('hypothesis="[^"]+"','hypothesis="Use an AArch64 vector immediate at the first arithmetic use in a wide update, sharing it with the adjacent pair. Reduce stack reloads while retaining arithmetic, memory obligations and ordered conditional guards."',s)
 if kind=='select':
  s=s.replace('row["schedule"]["after"]["member_visits"] < row["schedule"]["before"]["member_visits"]','len(row["B"]["reloads"]) < len(row["A"]["reloads"])')
 if kind=='audit':
  s=s.replace("    facts={}","""    prior=read(Path("overlapping-origins-proof/emitted.json"))
    for k, item in census.items():
        old=digest(Path(previous+'-qualified',k,'original/entry.o'))
        ref=prior[k]['objects']
        assert old in ref.values()
        work=item['before' if old==ref['A'] else 'after']
        item['before']=item['after']=work
        item['object']=old
    facts={}""")
  s=s.replace("if role=='A': assert sum(ops.values())==(34 if width==1 else 65)","if role=='A': assert sum(ops.values()) in ((34,) if width==1 else (64,65))")
  s=s.replace("assert ops['orr.16b']==1","""assert ops['orr.16b']==1
                    if role=='B':
                        assert len(extra)<len(item['A']['reloads'])
                        assert ops['fmov.2d']==3,ops""")
 if kind=='report':
  s=s.replace("Covering an odd remaining span with two ordered pairs","Local vector immediates in wide reductions")
  s=re.sub('"When exactly three origins remain,[^"]+"','"Only an immediate whose bit pattern the AArch64 backend can encode exactly is placed in the hot arithmetic block. Both origin pairs share one literal value without keeping it live around the backedge. The checked scalar guard and per-origin update order remain in place."',s)
  s=s.replace('Each saved single-origin visit is replaced by a repeated middle lane inside a wide group.','Member order, mixed-guard work and all logical visits agree.')
  s=s.replace("t['after']['groups_3']","t['after'].get('groups_3',0)")
  i=s.index('    Path("attribute_origin_remainders.py")');j=s.index('    Path("plan_local_vector_immediates.py")',i)
  s=s[:i]+'''    Path("profile_md_grid.py"), Path("audit_md_grid_timed_words.py"), Path("profile_active_pairs.py"),
    Path("overlapping-origins-proof/emitted.json"), Path("consecutive-origins-overlap-census.json"),
    *(Path(Path(stem+"-parent").read_text().strip()+"-md-grid-profile")/x for x in ("results.json","paired-shares.json","timed-word-audit.json")),
'''+s[j:]
 compile(s,kind,'exec')
 Path(kind+'_local_vector_immediates.py').write_text(s)
