from pathlib import Path
import re
for action in ('plan','run','report','select','summarize'):
 s=Path(action+'_shared_strip_origin.py').read_text()
 s=s.replace('_shared_strip_origin.py','_border_store_pair.py').replace('stem = "shared-strip-origin"','stem = "border-store-pair"')
 s=s.replace('shared_strip_address_requires_aligned_same_input_displacements','border_pair_leaves_the_next_checked_row_and_covers_every_column')
 s=s.replace('shared-strip-origin-reuse.rs','border-store-pair-kernel.rs')
 s=s.replace('stencil3d','stencil2d').replace('Stencil 3D','Stencil 2D').replace('("small",)','("stock",)').replace("('small',)","('stock',)").replace('stencil2d/small','stencil2d/stock')
 s=s.replace('1152','1008').replace('1,152','1,008')
 s=s.replace('carried-window-rows-window-profile/zones.json','complete-span-progress-window-profile/results.json')
 if action=='plan':
  s=s.replace("s+'-proof/signed-bounds.json'","s+'-proof/emitted.json'")
  s=re.sub(r'hypothesis="[^"]+",','hypothesis="For batches with another valid row, combine a literal two-cell border with the final row stores. Require fewer output writes and result widenings without any extra input traffic or reassociation.",',s)
 if action=='select':
  a=s.index('assert all(row["counts"]');z=s.index('assert sum(read(replay)',a)
  s=s[:a]+'''assert all(row["writes"]["B"] < row["writes"]["A"] and row["widenings"]["B"] < row["widenings"]["A"]
           for row in read(proof / "emitted.json").values())
'''+s[z:]
 if action=='report':
  s=s.replace('Share packed addresses within a complete vector row','Store literal borders with the last vector of a batched row')
  a=s.index('notes = [');z=s.index('    "The fallback',a)
  s=s[:a]+'''notes = [
    "A later valid row proves that the input scans already cover the right border of the current batch. Private stores use the literal value for the last pair. Single rows and unproved batches keep the earlier addressing and checks.",
'''+s[z:]
  a=s.index('lines.extend(("", "## Complete rows');z=s.index('lines += ["", "## Primary ',a)
  s=s[:a]+'''lines.extend(("", "## Batched rows", "",
              "| Case | Reached instructions | Result writes in cells | Upper pair widenings | Packed bytes read |",
              "| --- | ---: | ---: | ---: | ---: |"))
for case in cases:
    rec=census[case]
    def delta(field):
        a,b=(rec["counts"][r][field] for r in "AB")
        return f"{a:,} → {b:,}"
    def pair(field):
        a,b=(rec[field][r] for r in "AB")
        return f"{a:,} → {b:,}"
    lines.append(f"| {case} | {delta('instructions')} | {pair('writes')} | {pair('widenings')} | {delta('packed_read_bytes')} |")
'''+s[z:]
  s=s.replace('Path("carried-window-rows-probe-objects/results.json")','Path("complete-span-progress-probe-objects/results.json")')
 compile(s,action,'exec')
 Path(action+'_border_store_pair.py').write_text(s)

s=Path("verify_rolling_window_columns.py").read_text()
s=s.replace("Exercise exact rolling column boundaries and checked signed fallback","Compare border stores against direct signed window evaluation")
s=re.sub(r'geometries = \[.+\]', 'geometries = [(80,40,9),(132,64,9),(182,51,9),(206,47,9),(174,49,9),(174,50,9),(162,56,9)]',s)
s=s.replace('(TAPS-1)/4','(TAPS-1)/3').replace('tap/4','tap/3').replace('tap%4','tap%3').replace('idx%COLS+3','idx%COLS+2').replace('tap//4','tap//3').replace('(taps-1)//4','(taps-1)//3').replace('{cols-3}','{cols-2}')
s=s.replace('let mut expected = 0;', 'let mut expected = if EXTRA {-12345} else {0};')
s=s.replace('    if mixed:\n        term += " + coeff[1u64]"','    edge = "-12345i64" if mixed else "0i64"').replace('false => 0i64','false => {edge}').replace('                if EXTRA {expected += filter[0];}','')
s=s[:s.index("assert all(row['changed']")] + '''for name,row in results.items():
    rows,cols,taps=map(int,name.split('/')[0].split('-'))
    reaches=(rows*cols>8192 and (cols-2)%8 in range(1,7))
    assert row['changed']==reaches,(name,row)
write(out/'results.json',results)
'''
compile(s,'verify','exec'); Path('verify_border_store_pair.py').write_text(s)
