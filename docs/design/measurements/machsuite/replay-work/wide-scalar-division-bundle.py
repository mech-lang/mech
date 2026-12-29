"""Archive the qualified words, all observations, and matched native disassembly."""
from argparse import ArgumentParser
from pathlib import Path
import tarfile

from recover_workers import digest, read
from report_matched_iteration import geomean, make_table, speedup, verified

parser=ArgumentParser()
parser.add_argument('--reason',required=True)
args=parser.parse_args()
s='wide-scalar-division'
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
direct=read(Path(s+'-direct/results.json'))
assert len(direct)==68 and sum(row['comparisons'] for row in direct.values())==41140
replay=read(Path(s+'-replay/results.json'))
publication=read(Path(s+'-publication/results.json'))
assert sum(map(len,replay.values()))==114
assert sum(len(v['automatic_after']) for v in publication.values())==114
proof=read(Path(s+'-proof/results.json'))
sizes=('small','stock','large')
assert set(proof)=={'backprop/'+size for size in sizes}
for item in proof.values():
    assert len(item['before']['match'])==len(item['after']['match'])==6
    assert all(item['before']['match'][k]['entry']==item['after']['match'][k]['entry'] for k in item['before']['match'])
diags=read(Path(s+'-diagnostic-audit.json'))
assert set(diags)==set(sizes)
report=Path.cwd().parent/(s+('-timings.md' if promoted else '-trial.md'))

if not promoted:
    text=[
        '# Wide exact scalar division experiment','',
        f"Previous compiler {primary['baseline'][:10]} and trial {primary['candidate'][:10]} against strict Clang 23.1.4 C on Apple M3.",'',
        args.reason,'',
        'All 30 optimization cases ran in 48 balanced matched blocks at both boundaries. '
        'All 628 focused tests, 41,140 direct input comparisons, 114 linked replay and 114 publication checks, '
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
    '## Wide scalar division groups','',
    'Full contiguous spans use 32 independent F64 SIMD divisions per backedge. '
    'Each four-division tile limits register pressure. The smaller group and flat tail retain '
    'the original division instruction, argument order and in-place semantics.','',
    '| Size | Complete-group instructions per example | Group iterations per example | Helper bytes |',
    '| --- | ---: | ---: | ---: |',
]
for size in sizes:
    item=proof['backprop/'+size]
    a,b=(item[role] for role in ('before','after'))
    evidence.append(f"| {size.title()} | {a['complete_group_instructions']:,} → {b['complete_group_instructions']:,} | "
                    f"{a['short_groups']} → {b['wide_groups']} | {a['helper_bytes']} → {b['helper_bytes']} |")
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
regions=read(Path(s+'-baseline-regions/summary.json'))
maps=read(Path(s+'-baseline-regions/maps.json'))
assert regions['commit']==primary['baseline']
assert not regions['relocations']['mech']
assert maps['mech']['25708'][1:3]==['str','q7, [sp, x16, sxtx]']
assert maps['mech']['25672'][1:3]==['ldr','q7, [sp, x16, sxtx]']
evidence += [
    '', '## Warm stock Backprop stage comparison', '',
    'The sampled Mech root and two named helpers match all 18,322 instructions in the timed build. '
    'The sampled strict C routines match 6,091 instructions with 20 relocation differences.',
    '',
    '| Period | Mech four-cell update | Mech sum spill and reload | Mech division | Clang eight-cell update |',
    '| ---: | ---: | ---: | ---: | ---: |',
]
def share(record, count):
    return f"{count / record['samples']:.1%}"
def span(record, low, high):
    return sum(n for pc,n in record['pcs'].items() if low<=int(pc)<=high)
for period,profile in regions['periods'].items():
    m,c=(profile[side] for side in ('mech','clang'))
    fields=(share(m,span(m,0x640c,0x6480)),
            share(m,span(m,0x6448,0x6448)+span(m,0x646c,0x646c)),
            share(m,m['symbols']['mech_compact_divide_by_scalar']),share(c,span(c,0x447c,0x44f8)))
    evidence.append('| '+' | '.join([period,*fields])+' |')
evidence += [
    '',
    'The two instructions that spill and reload the same ordered sum account for 19–21% of Mech entry samples. '
    'The C loop keeps its ordered sum in a register. Earlier inlined carry and wider update trials lost at controlled placements. '
    'A separate dense update leaf can reduce live state at the code-generation boundary. Its generated work and net latency remain to be measured.',
]
prior=report.read_text()
if evidence[0] not in prior:
    report.write_text(prior.rstrip()+'\n\n'+'\n'.join(evidence)+'\n')

files={report.name:report}
names=[
    s+'-bundle.py',s+'-verify.py',s+'-verify-placement.py',s+'-direct.py',s+'-gate.py',
     'attribute_wide_scalar_division.py','attribute_window.py','verify_backprop_square_recovery.py','verify_backprop_publication.py','verify_range_replay.py' ,
    'link_trial_compiler.py','recover_workers.py','time_recovered_matrix.py','qualify_selected_holdout.py',
    'time_recovered_holdout.py','check_sparse_placement.py','profile_division_groups.py','profile_backprop_regression.py',
    'profile_radix_hot_paths.py','report_matched_iteration.py','report_intervals.py','typed-driver.rs','fixtures.json','RESUME.md',
]
files.update((name,Path(name)) for name in names)
for item in Path.cwd().glob(s+'*'):
    if item.is_file() and item.suffix in ('.log','.json','.jsonl','.py','.patch','.rs') and not item.name.endswith('-archive.log'):
        files[item.name]=item
for label in ('matched','proof','probe-objects','qualified','replay','publication','direct','compiler',
              'placement-small','placement-stock','placement-large','holdout-matched','holdout-qualified','profile','baseline-regions'):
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
