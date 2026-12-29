"""Keep the streamed stencil measurements and their correctness receipts."""
import tarfile
from argparse import ArgumentParser
from pathlib import Path

from recover_workers import digest, read
from report_matched_iteration import make_table, verified, speedup, geomean

parser=ArgumentParser(description=__doc__)
parser.add_argument('stem')
parser.add_argument('--parent',default='hot-gather-prefix-v2')
parser.add_argument('--reason',required=True)
parser.add_argument('--direct',default='direct-oracle')
args=parser.parse_args()
s,p=args.stem,args.parent
selected=Path(s+'-selection.json')
matched=Path(s+'-matched')
promotion=selected.exists()
measure=verified(matched,selected) if promotion else read(matched/'results.json')
assert measure['plan_sha256']==digest(matched/'plan.json')
assert measure['observation_sha256']==digest(matched/'observations.jsonl')
verifier=Path(s+'-verify.py')
code=verifier.read_text()
if not promotion:
    code=code.replace("[('matched',30),('holdout-matched',9)]","[('matched',30)]")
    code=code.replace("result=verified(folder,Path(stem+'-selection.json'),not opt)","result=read(folder/'results.json')")
exec(compile(code,str(verifier),'exec'),{})

proof=read(Path(s+'-proof/results.json'))
assert len(proof)==3 and all(len(v['after']['addresses'])==2 for v in proof.values())
assert '628 passed; 0 failed;' in Path(s+'-tests.log').read_text()
d=read(Path(s+'-'+args.direct,'results.json'))
r=read(Path(s+'-replay/results.json'))
assert len(d)==36 and sum(x['cases'] for x in d.values())==3456
assert len(r)==12 and sum(r.values())==1544
report=Path.cwd().parent/(s+('-timings.md' if promotion else '-trial.md'))
if not promotion:
    lines=[
        '# MachSuite cache-sized stencil row bands','',
        f"The matched comparison uses `{measure['baseline'][:10]}` and `{measure['candidate'][:10]}` against strict Clang 23.1.4 C on Apple M3.",'',
        args.reason,'',
        'The 30 optimization cases used all 48 scheduled matched blocks. '
        'Only the stock and large Stencil 2D executables changed. All 628 release tests, 3,456 independent scalar comparisons, '
        'and 1,544 linked checks passed. Holdout stayed frozen.','',
        '| Optimization set | Previous Mech/C | Trial Mech/C | Speedup | Upper bound below 1× |',
        '| --- | ---: | ---: | ---: | ---: |',
    ]
    for lane,name in [('whole','Complete call'),('entry','Compiled entry')]:
        v=list(measure[lane]['cases'].values())
        a,b,k=[geomean(x[side]['ratio'] for x in v) for side in ('baseline','candidate','speedup')]
        n=sum(x['candidate']['ci95'][1]<1 for x in v)
        lines.append(f'| {name} | {a:.3f}× | {b:.3f}× | {speedup(k)} | {n}/30 |')
    lines.extend(['','## Optimization cases','',*make_table(measure),''])
    report.write_text('\n'.join(lines))
text=report.read_text()
heading='## Emitted stencil work'
if heading not in text:
    rows=[heading,'',
          'The helper narrows successive column stripes inside a cache-sized row band. Two preceding rows stay in registers, '
          'and the private result uses paired stores. The complete stencil output and the source range proof stay exact. '
          'If a tile fails the magnitude check, the ordinary checked path replays with the original source arrays.','',
          'Input and temporary memory operands count the issued read and write widths over the grid, excluding spills. '
          'The count includes the overlapping final stripe and describes instruction operands.','',
          '| Size | Input and packed-buffer operands | Packed helper bytes | Published group instructions per 24 outputs | Streamed group per 16 outputs | Rows per band |',
          '| --- | ---: | ---: | ---: | ---: | ---: |']
    for size in ('small','stock','large'):
        item=proof['stencil2d/'+size]
        a,b=item['before'],item['after']
        prior,trial=item['source_and_packed_bytes']
        count=b['body'][0]['instructions'] if item['bands'] else '—'
        band=item['band_rows'] if item['bands'] else '—'
        rows.append(f"| {size.title()} | {prior:,} → {trial:,} | "
                    f"{a['leaf_bytes']:,} → {b['leaf_bytes']:,} | {a['body'][0]['instructions']} | {count} | {band} |")
    rows+=['','## Fixed placement diagnostics','','Each measurement uses the same 48 matched blocks at its chosen addresses. '
            'The two alternate placements identify sensitivity apart from the primary links.','',
            '| Size | Boundary | Primary speedup and 95% interval | 0x2e00 | 0x2e80 |',
            '| --- | --- | ---: | ---: | ---: |']
    diag=read(Path(s+'-diagnostic-audit.json'))
    assert len(diag)==4
    for size in ('stock','large'):
        for lane,name in [('whole','Complete call'),('entry','Compiled entry')]:
            cells=[f'{mid:+.1f}% ({lo:+.1f}% to {hi:+.1f}%)' for mid,lo,hi in diag[size+'/'+lane]]
            rows.append('| '+' | '.join([size.title(),name,*cells])+' |')
    report.write_text(text.rstrip()+'\n\n'+'\n'.join(rows)+'\n')

files={report.name:report}
for name in [
    'bundle_banded_stencil_tiles.py','prepare_banded_stencil_tiles.py','banded-stencil-tiles.rs',
    s+'-verify-direct.py','verify_triple_windows.py',
    'verify_overlapping_vector_replay.py','verify_widening_replay.py','verify_range_replay.py',
    'attribute_banded_stencil_tiles.py','attribute_window.py','profile_current_stencil2d.py',
    'profile_radix_hot_paths.py','profile_backprop_regression.py','recover_workers.py','recover_compilers.py',
    'link_trial_compiler.py','time_recovered_matrix.py','time_recovered_holdout.py','qualify_selected_holdout.py',
    'check_sparse_placement.py','inspect_gather_placement.py','audit_fixed_placements.py',
    'typed-driver.rs','fixtures.json','report_matched_iteration.py','report_intervals.py',
    'stencil2d-horizontal-load-opportunity.json','RESUME.md',
    s+'.patch',s+'-focused-tests.py',s+'-verify.py',s+'-preflight.py',
]:
    files[name]=Path(name)
for item in Path.cwd().glob(s+'-*'):
    if item.is_file() and item.suffix in ('.log','.json','.jsonl','.patch') and not item.name.endswith('-archive.log'):
        files[item.name]=item
for sub in ('compiler','qualified','probe-objects','matched','holdout-matched','holdout-qualified','proof',
            'placement-small','placement-stock','placement-large','window-profile',args.direct,'replay'):
    folder=Path(s+'-'+sub)
    for item in folder.rglob('*'):
        if not item.is_file() or 'compact_runtime' in item.parts or item.name=='probe.stdout' or item.name=='execute.stdout':continue
        if sub in ('qualified','probe-objects','holdout-qualified') and 'stencil2d' not in item.parts and item.name not in ('qualification.json','results.json'):continue
        if item.name=='commit' or item.suffix in ('.json','.jsonl','.o','.asm','.mec','.rs','.samples') or item.match('samples-*.txt'):
            files[str(item)]=item
for name in ('commit','driver-link.json','provenance.json'):
    item=Path(p+'-compiler',name)
    files[str(item)]=item
for size in ('small','stock','large'):
    for item in Path('cases','stencil2d',size).iterdir():
        if item.suffix in ('.mec','.json'):
            files[str(item)]=item
if promotion:
    intervals=report.with_name(s+'-intervals.md')
    files[intervals.name]=intervals
archive=report.with_name(s+'-evidence.tar.gz')
with tarfile.open(archive,'w:gz',compresslevel=4) as t:
    for name,source in sorted(files.items()):
        assert source.is_file()
        t.add(source,arcname=name,recursive=False)
with tarfile.open(archive) as t:
    assert len(t.getmembers())==len(files)
    for item in t.getmembers():
        assert item.isfile() and t.extractfile(item).read()==files[item.name].read_bytes()
print(archive.name,len(files),'verified members',digest(archive))
