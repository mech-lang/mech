"""Archive the split-check independent gather experiment, including all matched blocks."""
import tarfile
from argparse import ArgumentParser
from pathlib import Path

from recover_workers import digest, read
from report_matched_iteration import make_table, verified, speedup, geomean

parser=ArgumentParser(description=__doc__)
parser.add_argument('stem')
parser.add_argument('--parent',default='independent-gather-rows')
parser.add_argument('--reason',required=True)
parser.add_argument('--direct',default='pairs-oracle')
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
assert len(proof)==3 and all(
    v['before']['instructions']==76 and v['after']['instructions']==142 and v['after']['stack']==0
    for v in proof.values()
)
from attribute_window import decode
for size, record in proof.items():
    body=decode(Path(s+'-proof', size, 'B-object.asm').read_text())
    live=record['after']['live']
    branches=[pc for pc in live if body[pc][0].startswith('b.')]
    assert [sum(body[at][0]=='fadd.2d' for at in live if at<pc) for pc in branches]==[0,10,20]

assert '628 passed; 0 failed;' in Path(s+'-tests.log').read_text()
d=read(Path(s+'-'+args.direct,'results.json'))
r=read(Path(s+'-replay/results.json'))
assert len(d)==10 and sum(x['cases'] for x in d.values())==6900
assert len(r)==6 and sum(r.values())==336
report=Path.cwd().parent/(s+('-timings.md' if promotion else '-trial.md'))
if not promotion:
    lines=[
        '# MachSuite split-check independent gather experiment','',
        f"The matched comparison uses `{measure['baseline'][:10]}` and `{measure['candidate'][:10]}` against strict Clang 23.1.4 C on Apple M3.",'',
        args.reason,'',
        'The 30 optimization cases used all 48 scheduled matched blocks. '
        'The three MD KNN executables changed. All 628 release tests, 6,900 independent ordered-fold checks, '
        'and 336 linked checks passed. Holdout stayed frozen.','',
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
heading='## Reached gather loop'
if heading not in text:
    rows=[heading,'',
          'Each SIMD lane retains its ordered sum for an independent row. The wider loop checks two batches of four keys '
          'and feeds four terms per row in order. The previous loop processed two terms per row. Numeric and publication '
          'behavior stays exact, including replay from the first row of a pair on any missed key check.','',
          '| Size | Instructions per eight interactions | Stack accesses | Loop backedges |',
          '| --- | ---: | ---: | ---: |']
    for size in ('small','stock','large'):
        item=proof[size]
        a,b=item['before'],item['after']
        rows.append(f"| {size.title()} | {a['instructions']*2} → {b['instructions']} | {a['stack']*2} → {b['stack']} | 2 → 1 |")
    rows+=['','The emitted group retains the same ordered arithmetic, index validation, key reads, and output stores. '
             'The counts exclude row setup and the cold retry. Loop bytes were checked in both measured executables.']
    rows+=['','## Fixed placement diagnostics','','Each measurement uses the same 48 matched blocks at its chosen addresses. '
            'The two alternate placements identify sensitivity apart from the primary links.','',
            '| Size | Boundary | Primary speedup and 95% interval | 0x2e00 | 0x2e80 |',
            '| --- | --- | ---: | ---: | ---: |']
    diag=read(Path(s+'-diagnostic-audit.json'))
    assert len(diag)==6
    for size in ('small','stock','large'):
        for lane,name in [('whole','Complete call'),('entry','Compiled entry')]:
            cells=[f'{mid:+.1f}% ({lo:+.1f}% to {hi:+.1f}%)' for mid,lo,hi in diag[size+'/'+lane]]
            rows.append('| '+' | '.join([size.title(),name,*cells])+' |')
    report.write_text(text.rstrip()+'\n\n'+'\n'.join(rows)+'\n')

files={report.name:report}
for name in [
    'bundle_split_gather_groups.py','verify_wider_independent_rows.py','verify_broadcast_cycles.py',
    'verify_md_knn_recovery.py','verify_range_replay.py',
    'attribute_wider_independent_rows.py','attribute_window.py','profile_md_knn.py',
    'profile_radix_hot_paths.py','profile_backprop_regression.py','recover_workers.py','recover_compilers.py',
    'link_trial_compiler.py','time_recovered_matrix.py','time_recovered_holdout.py','qualify_selected_holdout.py',
    'check_sparse_placement.py','inspect_root_placement.py','audit_fixed_placements.py',
    'typed-driver.rs','fixtures.json','report_matched_iteration.py','report_intervals.py',
    'RESUME.md',
    s+'.patch',s+'-focused-tests.py',s+'-verify.py',s+'-preflight.py',
]:
    files[name]=Path(name)
for item in Path.cwd().glob(s+'-*'):
    if item.is_file() and item.suffix in ('.log','.json','.jsonl','.patch') and not item.name.endswith('-archive.log'):
        files[item.name]=item
for sub in ('compiler','qualified','probe-objects','matched','holdout-matched','holdout-qualified','proof',
            'placement-small','placement-stock','placement-large','knn-profile',args.direct,'replay'):
    folder=Path(s+'-'+sub)
    for item in folder.rglob('*'):
        if not item.is_file() or 'compact_runtime' in item.parts or item.name=='probe.stdout' or item.name=='execute.stdout':continue
        if sub in ('qualified','probe-objects','holdout-qualified') and 'md' not in item.parts and item.name not in ('qualification.json','results.json'):continue
        if item.name=='commit' or item.suffix in ('.json','.jsonl','.o','.asm','.mec','.rs','.c','.samples') or item.match('samples-*.txt'):
            files[str(item)]=item
for item in Path(p+'-knn-profile').rglob('*'):
    if item.is_file() and 'compact_runtime' not in item.parts and (
        item.suffix in ('.samples','.asm','.json','.rs','.c') or item.match('samples-*.txt')):
        files[str(item)]=item
for name in ('commit','driver-link.json','provenance.json'):
    item=Path(p+'-compiler',name)
    files[str(item)]=item
for size in ('small','stock','large'):
    for item in Path('cases','md',size).iterdir():
        if item.suffix in ('.mec','.data','.c','.h','.json'):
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
