from pathlib import Path
from recover_workers import read
import re,sys
assert read(Path(sys.argv[1]+'-probe-objects/results.json'))["stencil3d/small"]["sha256"]==read(Path("carried-window-rows-probe-objects/results.json"))["stencil3d/small"]["sha256"]
for action in ('audit','plan','run','select','report','verify','summarize'):
 s=Path(action+'_single_strip_rows.py').read_text()
 s=s.replace('single-strip-rows-reuse.rs','shared-strip-origin-reuse.rs').replace('stem = "single-strip-rows"','stem = "shared-strip-origin"').replace('_single_strip_rows.py','_shared_strip_origin.py')
 s=s.replace('row_pairing_requires_multiple_vectors_within_the_trip_budget','shared_strip_address_requires_aligned_same_input_displacements')
 if action=='verify':
  s=s.replace(' or (bounds[1][1]-bounds[1][0])%2','')
  s=s.replace('    ((8, 8, 5),','''    ((8, 7, 7), ((1,7),(1,6),(1,6))),
    ((8, 7, 8, 8), ((1,7),(1,6),(1,7),(1,7))),
    ((8, 8, 5),''')
  s=s.replace('for geometry in ("8x8x5",):','''# 120 interior cells out of 896 fail the 1/4 window occupancy proof.
assert all(not row["changed"] for k,row in evidence.items() if k.startswith("8x7x4x4/"))
for geometry in ("8x8x5","8x7x7","8x7x8x8"):''')
  s=s.replace('    cells = prod(dimensions)','''    if (directory/'probe').exists():
        result = run(['./probe'],directory,'rechecked')
        assert len(result.splitlines()) == 12
        return result, digest(directory/'entry.o')
    cells = prod(dimensions)''')
 s=s.replace('==1008','==1152').replace('== 1008','== 1152').replace('1,008 independent','1,152 independent').replace('1,008 cases','1,152 cases')
 if action=='audit':
  a=s.index('    earlier=');z=s.index('    directory=',a)
  s=s[:a]+'''    old=read(Path(parent+'-probe-objects/results.json'))
    for key,row in probes.items():
        assert (row['sha256']!=old[key]['sha256'])==(key in changed),key
    assert old['stencil3d/small']['sha256']==read(Path("carried-window-rows-probe-objects/results.json"))['stencil3d/small']['sha256']
'''+s[z:]
  s=s.replace("and 2*a['row_iterations']==b['row_iterations']","and a['row_iterations']==b['row_iterations']")
  s=s.replace('        result[case]=dict(','''        assert b["instructions"] < a["instructions"]
        assert b["ops"]["ldr"] == a["ops"]["ldr"]
        result[case]=dict(''')
 if action=='select':
  a=s.index('prior=');z=s.index('assert len(read(proof/',a)
  s=s[:a]+'''assert any(row["ci95"][0] > 1 for row in layouts.values())
'''+s[z:]
  s=s.replace('== 2*row["counts"]["A"]["row_iterations"]','== row["counts"]["A"]["row_iterations"] and row["counts"]["B"]["instructions"] < row["counts"]["A"]["instructions"]')
  s=s.replace('assert improved or not regressed','assert improved')
  s=s.replace('Restore the single-vector object with the previously established advantage. Supported improvements in this new comparison include','Across four matched placements, supported improvements in')
 if action=='plan':
  s=re.sub(r'hypothesis="[^"]+",','hypothesis="Address a single arriving row and its additional same-input taps from one biased base when their displacements fit scaled vector loads. Eliminate repeated address calculations while preserving all vector reads, border behavior and result stores.",',s)
  s=s.replace("profile=digest(Path(s+'-proof/signed-bounds.json'))","profile=digest(Path('carried-window-rows-window-profile/zones.json'))")
 if action=='report':
  s=s.replace("Compact one-vector rows in signed integer windows","Share packed addresses within a complete vector row")
  s=s.replace("Rows that fit one packed vector retain their original single-row loop. The restored object matches the pre-pairing compiler and the other 29 objects match the paired compiler.", "For a one-vector row, address the arriving vector and uncached taps of the same input relative to their minimum displacement when all offsets fit scaled vector loads. The other 29 objects are unchanged.")
  s=s.replace('Path("paired-window-rows-all-layouts.json"),Path("carried-window-rows-probe-objects/results.json"),Path("paired-window-rows-probe-objects/results.json")','Path("carried-window-rows-window-profile/zones.json"),Path("carried-window-rows-probe-objects/results.json"),Path(Path(stem+"-parent").read_text().strip()+"-probe-objects/results.json")')
 compile(s,action,'exec')
 Path(action+'_shared_strip_origin.py').write_text(s)
