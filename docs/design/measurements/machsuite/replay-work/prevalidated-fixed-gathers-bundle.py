"""Archive the qualified words, all observations, and matched native disassembly."""
from argparse import ArgumentParser
from pathlib import Path
import tarfile

from recover_workers import digest, read
from report_matched_iteration import geomean, make_table, speedup, verified

parser=ArgumentParser()
parser.add_argument('--reason',required=True)
args=parser.parse_args()
s='prevalidated-fixed-gathers'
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
assert len(direct)==70 and sum(row['cases'] for row in direct.values())==186648
rep=read(Path(s+'-replay/results.json'))
prefix=read(Path(s+'-prefix-replay/results.json'))
assert sum(row['cases'] for row in rep.values())==654
assert sum(row['cases'] for row in prefix.values())==1356
proof=read(Path(s+'-proof/results.json'))
sizes=('small','stock','large')
assert set(proof)=={'ellpack/'+size for size in sizes}
for item in proof.values():
    assert len(item['before']['match'])==len(item['after']['match'])==6
    assert all(item['before']['match'][k]['entry']==item['after']['match'][k]['entry'] for k in item['before']['match'])
diags=read(Path(s+'-diagnostic-audit.json'))
assert set(diags)==set(sizes)
report=Path.cwd().parent/(s+('-timings.md' if promoted else '-trial.md'))

if not promoted:
    text=[
        '# Fixed sparse gather admission experiment','',
        f"Previous compiler {primary['baseline'][:10]} and trial {primary['candidate'][:10]} against strict Clang 23.1.4 C on Apple M3.",'',
        args.reason,'',
        'All 30 optimization cases ran in 48 balanced matched blocks at both boundaries. '
        'All 628 focused tests, 186,648 direct input comparisons, both linked recovery suites, '
        'and original and decoded outputs for all 30 cases qualified. Only the three ELLPACK executables changed. '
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
    '## Fixed sparse gather admission','',
    'One SIMD pass validates the initialized key span before the numerical leaf starts. '
    'A rejected span resumes normal source recovery. The admitted computation uses the same keys, weights, '
    'output bank and ordered arithmetic.','',
    '| Size | Key bounds branches in row code | Keys admitted | Scan groups | Leaf bytes |',
    '| --- | ---: | ---: | ---: | ---: |',
]
for size in sizes:
    item=proof['ellpack/'+size]
    a,b=(item[role] for role in ('before','after'))
    evidence.append(f"| {size.title()} | {a['row_bounds_branches']} → {b['row_bounds_branches']} | "
                    f"{b['contract']['term_capacity']:,} | {b['scan']['iterations']:,} | "
                    f"{a['full_leaf_bytes']} → {b['full_leaf_bytes']} |")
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
        rows=[primary[lane]['cases']['ellpack/'+size]]+[diags[size][lane][key] for key in ('2e00','2e80')]
        evidence.append('| '+' | '.join([size.title(),title,*map(interval,rows)])+' |')
prior=report.read_text()
if evidence[0] not in prior:
    report.write_text(prior.rstrip()+'\n\n'+'\n'.join(evidence)+'\n')

files={report.name:report}
names=[
    s+'-bundle.py',s+'-verify.py',s+'-verify-placement.py',s+'-direct.py',s+'-gate.py',
    'attribute_prevalidated_fixed_gathers.py','attribute_window.py','verify_gather_recovery.py','verify_gather_prefix.py',
    'link_trial_compiler.py','recover_workers.py','time_recovered_matrix.py','qualify_selected_holdout.py',
    'time_recovered_holdout.py','check_sparse_placement.py','profile_current_ellpack.py','profile_sparse_rows.py','profile_backprop_regression.py',
    'profile_radix_hot_paths.py','report_matched_iteration.py','report_intervals.py','typed-driver.rs','fixtures.json','RESUME.md',
]
files.update((name,Path(name)) for name in names)
for item in Path.cwd().glob(s+'*'):
    if item.is_file() and item.suffix in ('.log','.json','.jsonl','.py','.patch','.rs') and not item.name.endswith('-archive.log'):
        files[item.name]=item
for label in ('matched','proof','probe-objects','qualified','replay','prefix-replay','direct','compiler',
              'placement-small','placement-stock','placement-large','holdout-matched','holdout-qualified','ellpack-hot-profile'):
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
