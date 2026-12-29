from pathlib import Path
import sys,re,subprocess
base=sys.argv[1]
key='resident-range-literals'
def read(f):return Path(f).read_text()
def copy(f,g):Path(g).write_bytes(Path(f).read_bytes())
def sub(s,a,b):return s[s.index(a):s.index(b,s.index(a))]
f=read('continuous-ranges-origins.rs')
o=read('local-vector-immediates-origins.rs')
x,y='        b.seal_block(update);','            for (&sum, &(op, term))'
patch=sub(o,x,y)
assert 'evaluate_with_literals' in patch and 'groups.len() > 1' in patch
f=f.replace(sub(f,x,y),patch)
Path(key+'-origins.rs').write_text(f)
for name in ('records','memo'):copy('continuous-ranges-'+name+'.rs',key+'-'+name+'.rs')
copy('local-vector-immediates-paired.rs',key+'-paired.rs')
for k in ('run','audit','plan','select','report'):
 s=read(k+'_continuous_ranges.py')
 for word in ('run','plan','report','audit','select'):
  s=s.replace(word+'_continuous_ranges.py',word+'_resident_range_literals.py')
 s=s.replace('stem = "continuous-ranges"','stem = "resident-range-literals"')
 if k=='audit':
  i=s.index("                assert len(pointers)");j=s.index("                assert ops['dup.2d']",i)
  s=s[:i]+'''                assert len(pointers)<=1 and len(stream)+len(extra)+len(pointers)==len(touched)==ops['ldr']
                if role=='B':
                    assert all('lsl #3' in a for a in stream)
                    if width==2:
                        imms=sorted(float(code[i][1].split('#')[-1]) for i in range(lo,hi+4,4) if code[i][0]=='fmov.2d')
                        assert imms==[1.,1.5,2.] and len(extra)<len(item["A"]["reloads"])
                if width==1: assert not extra
'''+s[j:]
  s=s.replace("    assert all(row['B']['continuation']['instructions'] < row['A']['continuation']['instructions'] for row in facts.values())", """    assert all(len(row['A']['reloads'])==8 for row in facts.values())
    assert all(len(row['B']['reloads'])<len(row['A']['reloads']) and row['B']['continuation']['instructions']<34 for row in facts.values())""")
 if k=='run':
  i=s.index('    assert len(extras)');j=s.index('        subprocess.run([runner, test]',i)
  s=s[:i]+'''    assert len(extras)>=9 and len(extras)==len(set(extras))
    names=['record_cursor_visits_disjoint_overlapping_and_single_ranges_in_order','local_splats_require_an_exact_vector_immediate']
    new=[name for name in names if not any(t.endswith('::'+name) for t in extras)]
    assert len(new) in (1,2)
    for test in [*extras,*new]:
'''+s[j:]
  s=s.replace('==len(extras)+1','==len(extras)+len(new)')
 if k in ('select','report'):
  s=re.sub(r'assert Path\(stem \+ "-proof-test.log"\)[^\n]+','''ext=Path(stem+"-proof-test.log").read_text()
prev=Path(Path(stem+"-parent").read_text().strip()+"-proof-test.log").read_text()
for name in ("record_cursor_visits_disjoint_overlapping_and_single_ranges_in_order","local_splats_require_an_exact_vector_immediate"):
    assert name+" ... ok" in ext
assert ext.count("1 passed; 0 failed;")==prev.count("1 passed; 0 failed;")+2-int("record_cursor_visits_disjoint_overlapping_and_single_ranges_in_order" in prev)''',s)
 if k=='plan':
  s=re.sub('hypothesis="[^"]+"','hypothesis="Combine a continuous one-based range traversal with update-local exact SIMD constants. Remove both per-record work and duplicated stack reloads witnessed inside the continuous loop, preserving strict member order."',s)
 if k=='select':
  s=s.replace('row["B"]["continuation"]["instructions"] < row["A"]["continuation"]["instructions"]','len(row["B"]["reloads"])<len(row["A"]["reloads"]) and row["B"]["continuation"]["instructions"]<34')
 if k=='report':
  s=re.sub('    "The previous entry sampled[^"]+",\n','',s)
  s=s.replace('Path("equal-copy-spans-md-grid-profile/active-costs.json")','Path("continuous-ranges-md-grid-profile/active-costs.json")')
  s=s.replace('Continuous ordered range traversal','Ordered range traversal with local vector immediates')
  s=re.sub('    "Wide vector stack reads increase[^"]+"','    "On the preceding range traversal experiment six vector reloads fetched three exact constants twice. The new wide loop encodes each constant once in the update block. The continuation table accounts for separate range-boundary work."',s)
  s=s.replace('Path("prepare_continuous_ranges.py")','Path("prepare_resident_range_literals.py"), Path("continuous-ranges-proof/emitted.json"), Path("edit_local_vector_immediates.py"), Path("refine_local_vector_immediates.py")')
 Path(k+'_resident_range_literals.py').write_text(s)
 compile(s,k,'exec')
subprocess.run(['rustfmt','--edition','2024','--check','--config','skip_children=true',*map(str,Path().glob(key+'-*.rs'))],check=True)
