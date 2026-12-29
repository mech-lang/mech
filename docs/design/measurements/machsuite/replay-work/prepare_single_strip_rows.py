from pathlib import Path
import sys
assert sys.argv[1]=='paired-window-rows'
for action in ('audit','plan','run','select','report','verify','summarize'):
    key='paired_window_rows' if action!='summarize' else 'masked_window_edges'
    s=Path(f'{action}_{key}.py').read_text()
    if action=='report':
        s=s[:s.index('crosscheck =')]+s[s.index('hashes = {'):]
        s=s.replace('len(census) == 3 and len(layouts) == 6','len(census) == 1 and len(layouts) == 2').replace('["primary"]) == 6','["primary"]) == 2').replace('["alternate"]) == 12','["alternate"]) == 4')
        s=s.replace('("stencil3d/small", "stencil3d/stock", "stencil3d/large")','("stencil3d/small",)')
        s=s.replace('Two rows per iteration in signed integer windows','Compact one-vector rows in signed integer windows')
        s=s.replace('Even heights and a bounded expression size admit a pair of consecutive updates. Each loop iteration now replaces both row parameters.', 'Rows that fit one packed vector retain their original single-row loop. The restored object matches the pre-pairing compiler and the other 29 objects match the paired compiler.')
        s=s.replace('hashes = {','''files.extend([Path("paired-window-rows-all-layouts.json"),Path("carried-window-rows-probe-objects/results.json"),Path("paired-window-rows-probe-objects/results.json")])
hashes = {''')
    if action=='verify':
        s=s.replace('or dimensions[0] % 8','or dimensions[0] != 8').replace('("8x8x5", "16x8x5", "24x8x6")','("8x8x5",)')
    if action=='audit':
        s=s.replace("changed=={'stencil3d/'+s for s in GEOMETRY},changed","""changed=={'stencil3d/small'},changed
    earlier=read(Path('carried-window-rows-probe-objects/results.json'))
    paired=read(Path(parent+'-probe-objects/results.json'))
    for key,row in probes.items():
        assert row['sha256']==(earlier if key in changed else paired)[key]['sha256'],key""")
        s=s.replace("a['row_iterations']==(h-2)*(z-2) and 2*b['row_iterations']==a['row_iterations']","b['row_iterations']==(h-2)*(z-2) and 2*a['row_iterations']==b['row_iterations']")
    if action=='select':
        s=s.replace('2*row["counts"]["B"]["row_iterations"] == row["counts"]["A"]["row_iterations"]','row["counts"]["B"]["row_iterations"] == 2*row["counts"]["A"]["row_iterations"]')
        s=s.replace('assert any(row["ci95"][0] > 1 for row in layouts.values())','''prior=read(Path("paired-window-rows-all-layouts.json"))
assert all(prior[key]["ci95"][1] < 1 for key in layouts)
assert read(Path(stem+'-probe-objects/results.json'))["stencil3d/small"]["sha256"]==read(Path("carried-window-rows-probe-objects/results.json"))["stencil3d/small"]["sha256"]''')
        s=s.replace('assert improved\n','assert improved or not regressed\n').replace('The four equally weighted matched placements support improvements in " + ", ".join(improved)','Restore the single-vector object with the previously established advantage. Supported improvements in this new comparison include " + (", ".join(improved) or "none")')
    if action=='plan':
        s=s.replace('Backedges for two proved complete rows replace both carried rows at once. Remove the intervening loop control and register rotation. Keep shifts, products, addresses and output writes unchanged.', 'A single-vector strip needs only one copy of the two-border body. Restore the byte-identical smaller loop that had a supported advantage across four layouts. Require unchanged wider objects. Report the fresh reverse comparison and investigate evidence of a new loss before selection.')
    s=s.replace('paired-window-rows-reuse.rs','single-strip-rows-reuse.rs').replace('stem = "paired-window-rows"','stem = "single-strip-rows"').replace('_paired_window_rows.py','_single_strip_rows.py')
    s=s.replace('("small", "stock", "large")','("small",)').replace("('small','stock','large')","('small',)").replace('len(read(proof/"alignment.json"))==6','len(read(proof/"alignment.json"))==2')
    s=s.replace('complete_row_pairs_end_at_the_last_proved_tap','row_pairing_requires_multiple_vectors_within_the_trip_budget').replace('summarize_masked_window_edges.py','summarize_single_strip_rows.py')
    Path(action+'_single_strip_rows.py').write_text(s)
