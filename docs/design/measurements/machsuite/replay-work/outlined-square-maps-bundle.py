"""Archive the qualified words, all observations, and matched native disassembly."""
from argparse import ArgumentParser
from pathlib import Path
import tarfile

from recover_workers import digest, read
from report_matched_iteration import geomean, make_table, speedup, verified

parser=ArgumentParser()
parser.add_argument('--reason',required=True)
args=parser.parse_args()
s='outlined-square-maps'
p='subdomain-neighbor-spans'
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
direct=read(Path(s+'-direct/map-results.json'))
assert len(direct)==16 and sum(row['changed'] for row in direct.values())==10 and sum(row['comparisons'] for row in direct.values())==6768
replay=read(Path(s+'-replay/results.json'))
publication=read(Path(s+'-publication/results.json'))
assert sum(map(len,replay.values()))==114
assert sum(len(v['automatic_after']) for v in publication.values())==114
proof=read(Path(s+'-proof/results.json'))
sizes=('small','stock','large')
assert set(proof)=={'backprop/'+size for size in sizes}
for item in proof.values():
    assert len(item['before']['matched'])==len(item['after']['matched'])==6
    assert all(item['before']['matched'][k]['root']==item['after']['matched'][k]['root'] for k in item['before']['matched'])
diags=read(Path(s+'-diagnostic-audit.json'))
assert set(diags)==set(sizes)
report=Path.cwd().parent/(s+('-timings.md' if promoted else '-trial.md'))

if not promoted:
    text=[
        '# Separate ordered square maps','',
        f"Previous compiler {primary['baseline'][:10]} and trial {primary['candidate'][:10]} against strict Clang 23.1.4 C on Apple M3.",'',
        args.reason,'',
        'All 30 optimization cases ran in 48 balanced matched blocks at both boundaries. '
        'All 628 focused tests, 6,768 direct input comparisons, 114 linked replay and 114 publication checks, '
        'and original and decoded outputs for all 30 cases qualified. Only the three Backprop executables changed. '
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
    '## Separate ordered square map','',
    'A long rectangular producer with a proved full ordered square consumer reuses the checked compact map leaf. '
    'The parent still owns the bindings and unchanged private allocation. Returned validity and square sum publish only '
    'after successful leaf execution. The original checked behavior covers misses and nonfinite cells.','',
    '| Size | Four-cell loop instructions per example | Stack accesses per example | Root code bytes |',
    '| --- | ---: | ---: | ---: |',
]
for size in sizes:
    item=proof['backprop/'+size]
    a,b=(item[role] for role in ('before','after'))
    evidence.append(f"| {size.title()} | {a['loop_instructions_per_example']:,} → {b['loop_instructions_per_example']:,} | "
        f"{a['groups']*a['stack_operands_per_group']:,} → {b['groups']*b['stack_operands_per_group']:,} | "
        f"{a['root_bytes']:,} → {b['root_bytes']:,} |")
evidence += ['', 'All six changed primary placements and the two alternate entry positions per changed size and boundary '
              'were audited against the corresponding emitted loop bytes. Alternate results use separate observations.',
              '',
              '| Size | Boundary | Primary speedup and 95% interval | Offset 0x2e00 | Offset 0x2e80 |',
              '| --- | --- | ---: | ---: | ---: |']

def interval(row):
    v=row['speedup']
    return f"{speedup(v['ratio'])} ({speedup(v['ci95'][0])} to {speedup(v['ci95'][1])})"

for size in sizes:
    for lane,title in [('whole','Complete call'),('entry','Compiled entry')]:
        rows=[primary[lane]['cases']['backprop/'+size]]+[diags[size][lane][key] for key in ('2e00','2e80')]
        evidence.append('| '+' | '.join([size.title(),title,*map(interval,rows)])+' |')
profiles=proof['backprop/stock']
evidence += [
    '', 'Warm stock profiles matched the timed update loop words at both periods. Sample shares are provided for each process.',
    '',
    '| Period | Previous update | New update | Previous sum stack operands | New sum stack operands |',
    '| ---: | ---: | ---: | ---: | ---: |',
]
for period in ('173','277'):
    a,b=(profiles[role]['samples'][period] for role in ('before','after'))
    evidence.append(f"| {period} | {a['update']/a['total']:.1%} | {b['update']/b['total']:.1%} | "
                    f"{a['sum_stack']/a['total']:.1%} | {b['sum_stack']/b['total']:.1%} |")
evidence += ['', 'The root frame decreases from 5,328 to 4,832 bytes. The new numerical function has its own frame.']
prior=report.read_text()
if evidence[0] not in prior:
    report.write_text(prior.rstrip()+'\n\n'+'\n'.join(evidence)+'\n')

files={report.name:report}
names=[
    s+'-bundle.py',s+'-verify.py',s+'-verify-placement.py',s+'-direct.py',s+'-gate.py',
     'attribute_outlined_square_maps.py','profile_outlined_square_maps.py','verify_packed_map.py','verify_ordered_square_fold.py','attribute_window.py','verify_backprop_square_recovery.py','verify_backprop_publication.py','verify_range_replay.py' ,
    'link_trial_compiler.py','recover_workers.py','time_recovered_matrix.py','qualify_selected_holdout.py',
    'time_recovered_holdout.py','check_sparse_placement.py','profile_division_groups.py','profile_backprop_regression.py',
    'profile_radix_hot_paths.py','report_matched_iteration.py','report_intervals.py','typed-driver.rs','fixtures.json','RESUME.md',
]
files.update((name,Path(name)) for name in names)
for item in Path.cwd().glob(s+'*'):
    if item.is_file() and item.suffix in ('.log','.json','.jsonl','.py','.patch','.rs') and not item.name.endswith('-archive.log'):
        files[item.name]=item
for label in ('matched','proof','probe-objects','qualified','replay','publication','direct','compiler',
              'placement-small','placement-stock','placement-large','holdout-matched','holdout-qualified','profile'):
    for item in Path(s+'-'+label).rglob('*'):
        if not item.is_file() or 'compact_runtime' in item.parts:
            continue
        if label in ('probe-objects','qualified','holdout-qualified') and 'backprop' not in item.parts and item.name not in ('qualification.json','results.json'):
            continue
        if item.name=='commit' or item.suffix in ('.json','.jsonl','.asm','.mec','.rs','.stdout','.samples') or item.match('samples-*.txt') or item.match('clang-*.txt'):
            files[str(item)]=item
for name in ('commit','driver-link.json','provenance.json'):
    item=Path(p+'-compiler',name)
    files[str(item)]=item
for size in sizes:
    for item in Path('cases','backprop',size).iterdir():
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
