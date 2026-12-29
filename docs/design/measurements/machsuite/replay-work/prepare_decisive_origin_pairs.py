"""Bind the transfer counts and fallback CFG to the actual changed binaries."""
from pathlib import Path
import re
def read(f):return Path(f).read_text()
def save(f,s):
 compile(s,f,'exec')
 Path(f).write_text(s)
new='first_comparison_must_settle_both_origin_lanes'
for k in ('run','plan','audit','report','select'):
 s=read(k+'_resident_range_literals.py')
 s=s.replace('resident_range_literals.py','decisive_origin_pairs.py').replace('resident-range-literals','decisive-origin-pairs')
 s=s.replace('local_splats_require_an_exact_vector_immediate',new)
 if k=='plan':
  s=s.replace("Path(b+'-md-grid-profile/paired-shares.json')","Path('continuous-ranges-md-grid-profile/active-costs.json')")
  s=re.sub('hypothesis="[^"]+"','hypothesis="A decisive first comparison in an independent pair bypasses scalar fallback when another pair is unresolved. Count vector versus scalar divisions and check both forms of each guard and all original sums."',s)
 if k=='audit':
  i=s.index('def inspect(')
  checks=read('attribute_active_range_costs.py').split('def target(args):')[1].split('s=sys.argv[1]')[0]
  s=s[:i]+"from census_mixed_origins import count\nimport re\nfrom collections import Counter\ndef target(args):"+checks+'''
def cold_only(code,lo,hi):
 [(q,dst)]=[(p,target(code[p][1])) for p in range(lo,hi,4) if code[p][0] in ('cbz','cbnz','tbz','tbnz')]
 assert code[q][0]=='cbnz'
 return reach(code,dst,{lo})-reach(code,q+4,{lo})
'''+s[i:]
  s=s.replace('        for role,f in files.items():','''        assert item["objects"]["A"]==digest(Path('continuous-ranges-qualified',case,'original/entry.o'))
        item["mixed"]=count(case)
        c=item["mixed"];n=c["first_decides_both"]
        assert n==c["pairs_with_2"]>0 and c["pairs_with_0"]==0
        assert c["old_scalar_updates"]-2*n==c["pairs_with_1"]>0
        for role,f in files.items():''')
  i=s.index('                if role==\'B\':');j=s.index("                assert ops['dup.2d']",i)
  s=s[:i]+'''                assert all('lsl #3' in a for a in stream)
                if width==1: assert not extra
'''+s[j:]
  i=s.index("            first=next")
  s=s[:i]+'''            cold=cold_only(code,lo,hi)
            ops_cold=Counter(code[p][0] for p in cold)
            assert ops_cold["fdiv"]==4
            assert ops_cold["fdiv.2d"]==(2 if role=='B' else 0),ops_cold
            if role=='B':
                assert ops_cold["fmul.2d"]==22 and ops_cold["fadd.2d"]==10
                assert ops_cold["umaxp.4s"]==2
            item[role]['mixed_ops']=ops_cold
            item[role]['scalar_mixed_updates']=c['old_scalar_updates']-(2*n if role=='B' else 0)
            item[role]['vector_mixed_updates']=n if role=='B' else 0
            print(case,role,'scalar updates',item[role]['scalar_mixed_updates'],'packed updates',item[role]['vector_mixed_updates'])
'''+s[i:]
  s=s.replace('            edge=item[role]["continuation"]','            item[role]["words"].update({pc:words[pc] for pc in cold})\n            edge=item[role]["continuation"]')
  i=s.index("    assert all(len(row['A']['reloads'])");j=s.index("    write(proof/'emitted.json'",i)
  s=s[:i]+'''    assert all(row["B"]["scalar_mixed_updates"]+2*row["B"]["vector_mixed_updates"]==row["A"]["scalar_mixed_updates"] for row in facts.values())
'''+s[j:]
 if k=='select':
  s=s.replace('len(row["B"]["reloads"])<len(row["A"]["reloads"]) and row["B"]["continuation"]["instructions"]<34','row["B"]["scalar_mixed_updates"]<row["A"]["scalar_mixed_updates"] and row["B"]["vector_mixed_updates"]>0')
 if k=='report':
  s=s.replace('Ordered range traversal with local vector immediates','Independent guard decisions for pairs of origins')
  s=re.sub('"On the preceding range traversal[^"]+"','"When one pair needs the full guard chain, an independently admitted pair can keep its SIMD arithmetic. Each unresolved pair still tests its original scalar comparisons before division."',s)
  s=s.replace('Member order, mixed-guard work and all logical visits agree. Mixed groups still evaluate the original branch on each lane.','Member order and all logical visits agree. Mixed guard lanes count all lanes of a group requiring further tests.')
  i=s.index('lines += ["","## Common range transitions"')
  s=s[:i]+'''lines += ["", "## Arithmetic in mixed groups", "", "Each updated lane has one division. A successful check replaces two scalar divisions with a single two-lane division. Counts come from the exact input traversal with both branches checked in each timed worker.", "",
          "| Case | Scalar divisions | Two-lane divisions |",
          "| --- | ---: | ---: |"]
for case in cases:
    a,b=(census[case][role] for role in "AB")
    lines.append(f"| {case} | {a['scalar_mixed_updates']} → {b['scalar_mixed_updates']} | {a['vector_mixed_updates']} → {b['vector_mixed_updates']} |")
'''+s[i:]
  s=s.replace('Path(Path(stem+"-parent").read_text().strip()+"-md-grid-profile")','Path("continuous-ranges-md-grid-profile")')
  s=s.replace('Path("edit_local_vector_immediates.py"), Path("refine_local_vector_immediates.py")','Path("edit_decisive_origin_pairs.py"), Path("census_mixed_origins.py")')
 save(k+'_decisive_origin_pairs.py',s)
