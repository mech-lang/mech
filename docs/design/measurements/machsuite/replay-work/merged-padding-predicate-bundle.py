"""Archive the qualified words, all observations, and matched native disassembly."""
from argparse import ArgumentParser
from pathlib import Path
import tarfile

from recover_workers import digest, read
from report_matched_iteration import geomean, make_table, speedup, verified

parser=ArgumentParser()
parser.add_argument('--reason',required=True)
args=parser.parse_args()
s='merged-padding-predicate'
p='costed-square-leaves'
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
assert len(direct)==70 and sum(row['cases'] for row in direct.values())==186648
rep=read(Path(s+'-replay/results.json'))
prefix=read(Path(s+'-prefix-replay/results.json'))
assert sum(row['cases'] for row in rep.values())==654
assert sum(row['cases'] for row in prefix.values())==1356
proof=read(Path(s+'-proof/results.json'))
sizes=('small','stock')
assert set(proof)=={'ellpack/'+size for size in sizes}
for item in proof.values():
    assert len(item['before']['timed_addresses'])==len(item['after']['timed_addresses'])==6
    assert item['before']['timed_addresses']==item['after']['timed_addresses']
diags=read(Path(s+'-diagnostic-audit.json'))
assert set(diags)==set(sizes)
report=Path.cwd().parent/(s+('-timings.md' if promoted else '-trial.md'))

if not promoted:
    text=[
        '# Paired sparse-row padding predicate experiment','',
        f"Previous compiler {primary['baseline'][:10]} and trial {primary['candidate'][:10]} against strict Clang 23.1.4 C on Apple M3.",'',
        args.reason,'',
        'All 30 optimization cases ran in 48 balanced matched blocks at both boundaries. '
        'All 628 focused tests, 186,648 direct input comparisons, both linked recovery suites, '
        'and original and decoded outputs for all 30 cases qualified. Only small and stock ELLPACK executables changed. '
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
    '## Paired sparse-row padding predicate','',
    'The prefix ordering and raw suffix tests share one vector-to-scalar decision. '
    'A padded pair avoids both scalar extracts and the separate ordered branch. Its arithmetic and output words are identical. '
    'Rows with nonzero suffixes retain both prefix sums, and unordered carries use checked replay.','',
    '| Size | Reached row instructions | Dynamic branches | Indirect reads | Leaf bytes |',
    '| --- | ---: | ---: | ---: | ---: |',
]
for size in sizes:
    item=proof['ellpack/'+size]
    a,b=(item[role] for role in ('before','after'))
    evidence.append(f"| {size.title()} | {a['full']['instructions']:,} → {b['full']['instructions']:,} | "
                    f"{a['full']['branches']:,} → {b['full']['branches']:,} | {b['full']['value_loads']:,} | "
                    f"{a['bytes']} → {b['bytes']} |")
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
        rows=[primary[lane]['cases']['ellpack/'+size]]+[diags[size][lane][key] for key in ('2e00','2e80')]
        evidence.append('| '+' | '.join([size.title(),title,*map(interval,rows)])+' |')
attribution=read(Path(s+'-attribution.json'))
evidence += ['', '## Stock sparse leaf diagnostics', '',
    'The complete sampled function words matched the timed workers. At the two periods '
    'the padding predicate’s SIMD-to-integer transfer took 13.0% and 13.5% of prior samples '
    'and 14.1% and 17.2% of trial samples. Those shares do not isolate a latency.',
    '', '| Chronological quarter at entry offset 0x2e80 | Previous Mech/C | Trial Mech/C | Speedup |',
    '| ---: | ---: | ---: | ---: |']
for i,row in enumerate(attribution['stock_entry_2e80_quarters'],1):
    evidence.append(f"| {i} | {row['before']:.3f}× | {row['after']:.3f}× | {speedup(row['speedup'])} |")
evidence += ['', 'The entry loss persists in each quarter at that address. The separate compiled-entry '
    'placement had a smaller, inconclusive loss. The timing diagnostics show address sensitivity. '
    'They do not determine one cause for the large loss.']
prior=report.read_text()
if evidence[0] not in prior:
    report.write_text(prior.rstrip()+'\n\n'+'\n'.join(evidence)+'\n')

files={report.name:report}
names=[
    s+'-bundle.py',s+'-verify.py',s+'-verify-placement.py',s+'-direct.py',s+'-gate.py',
    'attribute_merged_padding_predicate.py','profile_merged_padding_predicate.py','attribute_window.py','verify_gather_recovery.py','verify_gather_prefix.py',
    'link_trial_compiler.py','recover_workers.py','time_recovered_matrix.py','qualify_selected_holdout.py',
    'time_recovered_holdout.py','check_sparse_placement.py','profile_current_ellpack.py','profile_sparse_rows.py','profile_backprop_regression.py',
    'profile_radix_hot_paths.py','report_matched_iteration.py','report_intervals.py','typed-driver.rs','fixtures.json','RESUME.md',
]
files.update((name,Path(name)) for name in names)
for item in Path.cwd().glob(s+'*'):
    if item.is_file() and item.suffix in ('.log','.json','.jsonl','.py','.patch','.rs') and not item.name.endswith('-archive.log'):
        files[item.name]=item
for label in ('matched','proof','probe-objects','qualified','replay','prefix-replay','direct','compiler',
              'placement-small','placement-stock','holdout-matched','holdout-qualified','ellpack-hot-profile-A','ellpack-hot-profile-B'):
    for item in Path(s+'-'+label).rglob('*'):
        if not item.is_file() or 'compact_runtime' in item.parts:
            continue
        if label in ('probe-objects','qualified','holdout-qualified') and 'ellpack' not in item.parts and item.name not in ('qualification.json','results.json'):
            continue
        if item.name=='commit' or item.suffix in ('.json','.jsonl','.asm','.mec','.rs','.stdout','.samples') or item.match('samples-*.txt'):
            files[str(item)]=item
for name in ('commit','driver-link.json','provenance.json'):
    item=Path(p+'-compiler',name)
    files[str(item)]=item
for size in sizes:
    for item in Path('cases','ellpack',size).iterdir():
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
