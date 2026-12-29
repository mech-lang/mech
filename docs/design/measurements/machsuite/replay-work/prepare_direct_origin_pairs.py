from pathlib import Path
import re
for kind in ('report','plan','run','select','audit'):
 s=Path(kind+'_overlapping_origins.py').read_text().replace('overlapping-origins','direct-origin-pairs').replace('_overlapping_origins.py','_direct_origin_pairs.py').replace('count_direct_origin_pairs.py','count_overlapping_origins.py')
 s=s.replace('summarize_neighbor_guard_groups.py','summarize_direct_origin_pairs.py')
 s=s.replace('("small", "stock", "large")','("small",)').replace("('small','stock','large')","('small',)")
 s=s.replace('("md-grid/small", "md-grid/stock", "md-grid/large")','("md-grid/small",)')
 s=s.replace('== 8 + int(Path(stem+"-parent").read_text().strip()=="invariant-edges")','== Path(Path(stem+"-parent").read_text().strip()+"-proof-test.log").read_text().count("1 passed; 0 failed;")')
 if kind=='run':
  i=s.index('    for test in (');j=s.index('        subprocess.run([runner, test]',i)
  s=s[:i]+'''    extras = re.findall(r"^test (\\S+) \\.\\.\\. ok$", Path(parent+"-proof-test.log").read_text(),re.M)
    assert len(extras) in (8,9) and len(extras)==len(set(extras))
    for test in extras:
'''+s[j:]
  s=s.replace('==8+int(parent=="invariant-edges")','==len(extras)')
 if kind=='plan':
  s=s.replace('consecutive-origins-md-grid-profile/results.json','overlapping-origins-all-layouts.json')
  s=re.sub('hypothesis="[^"]+"','hypothesis="On direct streams eliminate the duplicate middle lane and calculate the second address with a fixed offset. Preserve overlapping tails only where they can avoid staging a reused neighborhood. Recover the old direct worker and retain the two packed workers exactly."',s)
 if kind=='select':
  s=s.replace('==6','==2').replace('["after"]["member_visits"] < row["schedule"]["before"]["member_visits"]','["after"]["guard_lanes"] < row["schedule"]["before"]["guard_lanes"]')
 if kind=='audit':
  s=s.replace("    facts={}","""    prev=read(Path('overlapping-origins-proof/emitted.json'))
    for k, p in prev.items():
        assert p['objects']['B']==digest(Path(previous+'-qualified',k,'original/entry.o'))
        assert changes[k]['sha256']==p['objects']['A' if k in cases else 'B']
        d=read(Path(previous+'-qualified',k,'original/entry.metadata.json'))
        def packed(x):
            if isinstance(x,dict):
                for name, arg in x.items():
                    if name=='packed_neighbor_span_bytes': yield arg
                    else:yield from packed(arg)
            elif isinstance(x,list):
                for v in x: yield from packed(v)
        [span]=list(packed(d))
        assert (span is None)==(k in cases)
    for item in census.values():
        item['before'],item['after']=item['after'],item['before']
        item['after']['groups_3']=0
        item['before']['groups_3']=int(item['before']['groups_3'])
    facts={}""")
  s=s.replace("assert census[case]['object']==item['objects']['A']","assert census[case]['object']==item['objects']['B']")
 if kind=='report':
  s=s.replace('len(census) == 3 and len(layouts) == 6','len(census) == 1 and len(layouts) == 2').replace('["primary"]) == 6','["primary"]) == 2').replace('["alternate"]) == 12','["alternate"]) == 4')
  s=s.replace('alignment.json"))==6','alignment.json"))==2')
  s=re.sub('"When exactly three origins remain,[^"]+"','"A direct schedule cannot avoid packing costs by computing a duplicate middle lane. Recover two disjoint pairs there and keep overlapping tails where a lone origin could require staging a neighborhood. The direct object exactly matches its earlier version. The two packed objects match the immediately preceding compiler byte for byte."',s)
  s=s.replace("Covering an odd remaining span with two ordered pairs","Use disjoint origin pairs for directly borrowed ranges")
  s=s.replace('Each saved single-origin visit is replaced by a repeated middle lane inside a wide group.','Each eliminated duplicate lane restores a single-origin walk on direct records.')
  s=s.replace("{t['after']['groups_3']}","{delta('groups_3')}")
  s=s.replace('Path("consecutive-origins-proof/emitted.json"),','Path("consecutive-origins-proof/emitted.json"), Path("overlapping-origins-proof/emitted.json"), Path("overlapping-origins-all-layouts.json"),')
 compile(s,kind,'exec')
 Path(kind+'_direct_origin_pairs.py').write_text(s)
Path('summarize_direct_origin_pairs.py').write_text(Path('summarize_neighbor_guard_groups.py').read_text().replace('("small", "stock", "large")','("small",)'))
