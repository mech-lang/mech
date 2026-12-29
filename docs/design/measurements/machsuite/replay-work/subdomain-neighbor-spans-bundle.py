"""Archive the qualified words, all observations, and matched native disassembly."""
from argparse import ArgumentParser
from pathlib import Path
import tarfile

from recover_workers import digest, read
from report_matched_iteration import geomean, make_table, speedup, verified

parser=ArgumentParser()
parser.add_argument('--reason',required=True)
args=parser.parse_args()
s='subdomain-neighbor-spans'
p='clipped-range-schedule'
official=Path(s+'-matched')
proposal=Path(s+'-selection.json')
promoted=proposal.is_file()
assert promoted==Path(s+'-holdout-matched/results.json').is_file()
primary=verified(official,proposal) if promoted else read(official/'results.json')
assert primary['plan_sha256']==digest(official/'plan.json')
assert primary['observation_sha256']==digest(official/'observations.jsonl')

verification=Path(s+'-verify.py')
program=verification.read_text()
if not promoted:
    program=program.replace("[('matched',30),('holdout-matched',9)]", "[('matched',30)]")
    program=program.replace("result=verified(folder,Path(stem+'-selection.json'),not opt)", "result=read(folder/'results.json')")
exec(compile(program,str(verification),'exec'),{})
assert '628 passed; 0 failed;' in Path(s+'-tests.log').read_text()
direct=read(Path(s+'-direct/results.json'))
assert len(direct)==6 and sum(row['after']['cases'] for row in direct.values())==192000
assert all(row['after']['checked']==row['before']['checked'] for row in direct.values())
rep=read(Path(s+'-replay/results.json'))
assert sum(rep.values())==222
proof=read(Path(s+'-proof/results.json'))
sizes=('stock','large')
assert set(proof)=={'md-grid/'+size for size in sizes}
for item in proof.values():
    assert len(item['before']['match'])==len(item['after']['match'])==6
    assert all(item['before']['match'][k]['entry']==item['after']['match'][k]['entry'] for k in item['before']['match'])
diags=read(Path(s+'-diagnostic-audit.json'))
assert set(diags)==set(sizes)
report=Path.cwd().parent/(s+('-timings.md' if promoted else '-trial.md'))

if not promoted:
    text=[
        '# MD Grid packed neighbor spans experiment','',
        f"Previous compiler {primary['baseline'][:10]} and trial {primary['candidate'][:10]} against strict Clang 23.1.4 C on Apple M3.",'',
        args.reason,'',
        'All 30 optimization cases ran in 48 balanced matched blocks at both boundaries. '
        'All 628 focused tests, 192,000 direct input comparisons, 222 linked recovery comparisons, '
        'and original and decoded outputs for all 30 cases qualified. The small MD Grid object was restored exactly. The stock and large packing objects are identical to the preceding trial. '
        'The frozen holdout was left closed.','',
        '| Timing boundary | Previous Mech/C | Trial Mech/C | Speedup | Strict wins |',
        '| --- | ---: | ---: | ---: | ---: |',
    ]
    for lane,title in [('whole','Complete call'),('entry','Compiled entry')]:
        rows=primary[lane]['cases'].values()
        a,b,g=[geomean(row[key]['ratio'] for row in rows) for key in ('baseline','candidate','speedup')]
        n=sum(row['candidate']['ci95'][1]<1 for row in rows)
        text.append(f'| {title} | {a:.3f}× | {b:.3f}× | {speedup(g)} | {n}/30 |')
    text+=['','## Optimization cases','',*make_table(primary),'']
    report.write_text('\n'.join(text))

evidence=[
    '## Packed MD Grid neighbor spans','',
    'A repeat visit to the same read-only schedule packs its initialized cursor streams into one contiguous range. '
    'The original schedule remains available on the first visit, in owned calls and when scratch capacity would '
    'be exceeded. Inputs copied through scratch retain bit patterns, and the active terms enter each sum in order.','',
    '| Size | Range visits before → packed | Scalar members before → packed | Interactions | Stack frame bytes |',
    '| --- | ---: | ---: | ---: | ---: |',
]
for size in sizes:
    item=proof['md-grid/'+size]
    a,b=(item[role] for role in ('before','after'))
    model=item["model"]
    base,candidate=model['baseline'],model['when_at_least']['2']
    evidence.append(f"| {size.title()} | {base['reached_ranges']:,} → {candidate['reached_ranges']:,} | "
                    f"{base['scalar']:,} → {candidate['scalar']:,} | "
                    f"{candidate['interactions']:,} | "
                    f"{a['stack_bytes']} → {b['stack_bytes']} |")
evidence += ['', 'The visit counts are derived from the fixture and the reached paths. '
              'The raw timings and sampling reports remain separate.']
evidence += ['', 'All four changed primary placements and the two alternate entry positions per changed size and boundary '
              'were audited against the corresponding emitted loop bytes. Alternate results use separate observations.',
              '',
              '| Size | Boundary | Primary speedup and 95% interval | Offset 0x2e00 | Offset 0x2e80 |',
              '| --- | --- | ---: | ---: | ---: |']

def interval(row):
    v=row['speedup']
    return f"{speedup(v['ratio'])} ({speedup(v['ci95'][0])} to {speedup(v['ci95'][1])})"

for size in sizes:
    for lane,title in [('whole','Complete call'),('entry','Compiled entry')]:
        rows=[primary[lane]['cases']['md-grid/'+size]]+[diags[size][lane][key] for key in ('2e00','2e80')]
        evidence.append('| '+' | '.join([size.title(),title,*map(interval,rows)])+' |')
prior=report.read_text()
if evidence[0] not in prior:
    report.write_text(prior.rstrip()+'\n\n'+'\n'.join(evidence)+'\n')

files={report.name:report}
names=[
    s+'-bundle.py',s+'-verify.py',s+'-verify-placement.py',s+'-direct.py',s+'-gate.py',
    'attribute_subdomain_neighbor_spans.py','attribute_packed_neighbor_spans.py','attribute_clipped_range_schedule.py','clipped-range-schedule-neighbor-packing-census.py','clipped-range-schedule-neighbor-packing-census.json','attribute_window.py',
    'verify_md_grid_recovery.py','verify_range_replay.py','verify_nested_fold.py','verify_scaled_edges.py',
    'link_trial_compiler.py','recover_workers.py','time_recovered_matrix.py','qualify_selected_holdout.py',
    'time_recovered_holdout.py','check_sparse_placement.py','profile_md_grid.py','profile_backprop_regression.py',
    'profile_radix_hot_paths.py','report_matched_iteration.py','report_intervals.py','typed-driver.rs','fixtures.json','RESUME.md',
]
files.update((name,Path(name)) for name in names)
for item in Path.cwd().glob(s+'*'):
    if item.is_file() and item.suffix in ('.log','.json','.jsonl','.py','.patch','.rs') and not item.name.endswith('-archive.log'):
        files[item.name]=item
for label in ('matched','proof','probe-objects','qualified','replay','direct','compiler',
              'placement-small','placement-stock','placement-large','holdout-matched','holdout-qualified','md-profile'):
    for item in Path(s+'-'+label).rglob('*'):
        if not item.is_file() or 'compact_runtime' in item.parts:
            continue
        if label in ('probe-objects','qualified','holdout-qualified') and 'md-grid' not in item.parts and item.name not in ('qualification.json','results.json'):
            continue
        if item.name=='commit' or item.suffix in ('.json','.jsonl','.asm','.mec','.rs','.stdout','.samples') or item.match('samples-*.txt'):
            files[str(item)]=item
for name in ('commit','driver-link.json','provenance.json'):
    item=Path(p+'-compiler',name)
    files[str(item)]=item
item=Path('clipped-range-schedule-md-profile/results.json')
files[str(item)]=item
for size in sizes:
    for item in Path('cases','md-grid',size).iterdir():
        if item.suffix in ('.mec','.json'):
            files[str(item)]=item
if promoted:
    intervals=report.with_name(s+'-intervals.md')
    files[intervals.name]=intervals
archive=report.with_name(s+('-evidence.tar.gz' if promoted else '-diagnostic.tar.gz'))
with tarfile.open(archive,'w:gz',compresslevel=4) as output:
    for name,item in sorted(files.items()):
        assert item.is_file() and '..' not in Path(name).parts, name
        output.add(item,arcname=name,recursive=False)
with tarfile.open(archive) as source:
    assert len(source.getmembers())==len(files)
    for item in source.getmembers():
        assert item.isfile() and source.extractfile(item).read()==files[item.name].read_bytes()
print(archive.name,len(files),'verified members',digest(archive))
