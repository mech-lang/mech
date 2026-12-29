from pathlib import Path
import re
for kind in ('run','plan','report','select'):
 s=Path(kind+'_invariant_edges.py').read_text().replace('invariant-edges','weighted-halfwords').replace('_invariant_edges.py','_weighted_halfwords.py')
 s=s.replace('1344','2016').replace('1,344','2,016')
 if kind=='run':
  i=s.index('    for test in (');j=s.index('        subprocess.run([runner, test]',i)
  s=s[:i]+'''    extras = re.findall(r"^test (\\S+) \\.\\.\\. ok$", Path(parent+"-proof-test.log").read_text(),re.M)
    assert len(extras)==9 and len(extras)==len(set(extras))
    for test in [*extras,"tighter_input_limits_apply_to_every_packed_group_and_tail"]:
'''+s[j:]
  s=s.replace('==8+int(parent in ("consecutive-origins","ready-high-cursors"))','==10')
 s=s.replace('== 8 + int(Path(stem+"-parent").read_text().strip() in ("consecutive-origins","ready-high-cursors"))','== 10')
 if kind=='plan':
  s=re.sub('hypothesis="[^"]+"','hypothesis="Derive the allowed magnitude of varying inputs from the current absolute coefficients, counting every repeated tap. On passage keep products, sums and copied edges in a single halfword vector and widen only the final output. The immutable i32 schedule handles a miss."',s)
 if kind=='report':
  s=s.replace('Selecting copied cells through loop-invariant coefficient vectors','Checked halfword window results')
  s=re.sub('    "Constant coefficient vectors[^"]+",','    "A compiler-derived sum of absolute coefficient weights bounds each product and final sum for immutable linear windows. The packed input scan checks the tighter magnitude. On success a single eight-cell group computes the whole expression and selects edges before widening for the original output.",',s)
  s=s.replace('Edge lanes handled by fixed coefficients','Copied edge lanes').replace('Path("format_weighted_halfwords.py"),','Path("refine_weighted_halfwords.py"), Path("invariant-edges-profile-zones.json"),')
 if kind=='select':
  s=s.replace('and not row["arithmetic"]["B"]["ops"].get("bsl.16b",0)','and row["counts"]["B"]["ops"].get("mul.8h",0) and not row["counts"]["B"]["ops"].get("smull.4s",0)')
 compile(s,kind,'exec')
 Path(kind+'_weighted_halfwords.py').write_text(s)
