from pathlib import Path
import re
for k in ['audit','plan','run','select','report']:
 s=Path(k+'_local_vector_immediates.py').read_text().replace('local-vector-immediates','continuous-ranges').replace('_local_vector_immediates.py','_continuous_ranges.py')
 if k=='audit':
  s=s.replace('from pathlib import Path','from pathlib import Path\nfrom census_origin_transitions import fixture, path')
  s=s.replace('prior=read(Path("overlapping-origins-proof/emitted.json"))','prior=read(Path(previous+"-probe-objects/results.json"))')
  a=s.index("        ref=prior[k]");b=s.index("        item['object']=old",a)
  s=s[:a]+'''        assert old==prior[k]["sha256"]
        item["before"]=item["after"]
'''+s[b:]
  s=s.replace('                if role==\'A\': assert sum(ops.values()) in ((34,) if width==1 else (64,65))','                if role=="A": assert sum(ops.values()) in ((34,) if width==1 else (64,65))')
  a=s.index("                    if role=='B':");b=s.index("                    item[role]['double']",a)
  s=s[:a]+'''                    item[role]["continuation"]=path(code)
                    item[role]["visits"]=fixture(case)["common_continuations"]
                    assert sum(ops.values())<=2*sum(item["A"]["single"].values())+4
'''+s[b:]
  s=s.replace('        print(case,\'per two origin pairs\'', '''            edge=item[role]["continuation"]
            item[role]["words"].update({pc:words[pc] for pc in edge["steps"]})
            print(case,role,"range transitions",item[role]["visits"],"instructions",edge["instructions"],"stack bytes",edge["vector_stack_bytes"],"body stack loads",len(extra))
        print(case,'per two origin pairs' ''')
  s=s.replace("    write(proof/'emitted.json',facts)", """    assert all(row['B']['continuation']['instructions'] < row['A']['continuation']['instructions'] for row in facts.values())
    write(proof/'emitted.json',facts)""")
 if k=='plan':
  s=re.sub('hypothesis="[^"]+"','hypothesis="Carry one-based records, bounds and ordered sums through a single loop. Avoid per-range register transfers and endpoint conversions without changing the comparisons, scalar exits or member order."',s)
 if k=='run':
  s=s.replace('local_splats_require_an_exact_vector_immediate','record_cursor_visits_disjoint_overlapping_and_single_ranges_in_order')
 if k=='select':
  s=s.replace('len(row["B"]["reloads"]) < len(row["A"]["reloads"])','row["B"]["continuation"]["instructions"] < row["A"]["continuation"]["instructions"]')
 if k=='report':
  s=s.replace('Local vector immediates in wide reductions','Continuous ordered range traversal')
  a=s.index('    "The disassembly confirms');b=s.index('    "The original and decoded',a)
  s=s[:a]+'''    "A single loop keeps the current range, cursor and sums across consecutive nonempty records. Only an admitted successor loads a new pair of limits. The loop uses the one-based ordinal and a biased base, so both full and mixed groups use the original byte addresses.",
'''+s[b:]
  a=s.index('lines += ["", "## Primary')
  s=s[:a]+'''lines += ["","## Common range transitions","", "The census includes only a wide group ending in a uniform update with another nonempty record following it. Counts exclude final exits and mixed guard continuations. Disassembly and timed words agree on the transition paths as well as the arithmetic loops.", "",
          "| Case | Transitions | Instructions per transition | Total vector stack traffic in transitions (B) |",
          "| --- | ---: | ---: | ---: |"]
for case in cases:
    row=census[case]
    n=row["A"]["visits"]
    x,y=(row[role]["continuation"] for role in "AB")
    lines.append(f"| {case} | {n:,} | {x['instructions']} → {y['instructions']} | {n*x['vector_stack_bytes']:,} → {n*y['vector_stack_bytes']:,} |")
''' +s[a:]
  s=s.replace('Path("refine_continuous_ranges.py")','Path("continuous-ranges-records.rs"), Path("census_origin_transitions.py"), Path(Path(stem+"-parent").read_text().strip()+"-probe-objects/results.json")')
 Path(k+'_continuous_ranges.py').write_text(s)
