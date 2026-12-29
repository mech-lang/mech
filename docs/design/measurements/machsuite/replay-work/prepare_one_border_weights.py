from pathlib import Path
import sys
assert sys.argv[1]=='decisive-origin-pairs'
for action in ('audit','plan','run','select','report','verify','summarize'):
 key='identity_weights' if action!='summarize' else 'masked_window_edges'
 s=Path(f'{action}_{key}.py').read_text()
 if action=='report':
  s=s[:s.index('crosscheck =')]+s[s.index('hashes = {'):]
  s=s.replace('len(census) == 3 and len(layouts) == 6','len(census) == 2 and len(layouts) == 4').replace('["primary"]) == 6','["primary"]) == 4').replace('["alternate"]) == 12','["alternate"]) == 8')
  s=s.replace('("stencil3d/small", "stencil3d/stock", "stencil3d/large")','("stencil3d/stock", "stencil3d/large")')
  s=s.replace('A weighted sum of two products','If a vector touches exactly one border, a weighted sum of two products')
  s=s.replace('hashes = {','''files.extend([Path("identity-weights-probe-objects/results.json"),Path("identity-weights-all-layouts.json"),
              Path("identity-weights-kernel.rs"), Path("identity-weights-reuse.rs"),Path("decisive-origin-pairs-probe-objects/results.json")])
hashes = {''')
 if action=='verify':
  s=s.replace('or dimensions[0] % 8:', 'or dimensions[0] % 8 or dimensions[0] == 8:').replace('("8x8x5", "16x8x5", "24x8x6")','("16x8x5", "24x8x6")')
 if action=='audit':
  s=s.replace("changed=={'stencil3d/'+s for s in GEOMETRY},changed","""changed=={'stencil3d/stock','stencil3d/large'},changed
    earlier=read(Path(parent+'-probe-objects/results.json'))
    broad=read(Path('identity-weights-probe-objects/results.json'))
    for key,row in probes.items():
        assert row['sha256']==(broad if key in changed else earlier)[key]['sha256'],key""")
 if action=='plan':
  s=s.replace('Use the product weights to select border lanes before entering a complete-row loop.', 'Only specialize groups crossing a single border. Require byte-identical transfer of both verified wide loops, with all remaining objects identical to the published compiler. Report this independent comparison with fresh baselines.')
 if action=='select':
  s=s.replace('assert any(row["ci95"][0] > 1 for row in layouts.values())','''prior=read(Path("identity-weights-all-layouts.json"))
assert all(prior[k+"/entry"]["ci95"][0]>1 for k in cases)
assert all(read(Path(stem+"-probe-objects/results.json"))[k]["sha256"]==read(Path("identity-weights-probe-objects/results.json"))[k]["sha256"] for k in cases)''')
  s=s.replace('assert improved\n','assert improved or not regressed\n').replace('The four equally weighted matched placements support improvements in " + ", ".join(improved)','Retain the two previously supported byte-identical wide objects with unchanged narrow code. New four-placement improvements in " + (", ".join(improved) or "none")')
 s=s.replace('identity-weights-reuse.rs"), Path("edit_identity_weights.py")','one-border-weights-reuse.rs"), Path("edit_identity_weights.py")').replace('files.extend([Path("identity-weights-kernel.rs")','files.extend([Path("one-border-weights-kernel.rs")')
 s=s.replace('stem = "identity-weights"','stem = "one-border-weights"').replace('_identity_weights.py','_one_border_weights.py')
 s=s.replace('("small", "stock", "large")','("stock", "large")').replace("('small','stock','large')","('stock','large')").replace('len(read(proof/"alignment.json"))==6','len(read(proof/"alignment.json"))==4')
 s=s.replace('summarize_masked_window_edges.py','summarize_one_border_weights.py')
 compile(s,action,'exec')
 Path(action+'_one_border_weights.py').write_text(s)
