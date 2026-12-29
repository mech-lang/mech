"""Preserve the unsuccessful candidate and every scheduled observation."""
import json
import tarfile
from pathlib import Path
from report_matched_iteration import read, speedup
from recover_workers import digest

s = 'finite-square-sum'
folder = Path(s + '-matched')
result = read(folder / 'results.json')
assert result['baseline'] == Path('packed-squares-compiler/commit').read_text().strip()
assert result['candidate'] == Path(s + '-compiler/commit').read_text().strip()
assert result['observation_sha256'] == digest(folder / 'observations.jsonl')
assert result['plan_sha256'] == digest(folder / 'plan.json')
assert not Path(s + '-selection.json').exists()
verify = Path(s + '-verify.py')
code = verify.read_text().replace("[('matched',30),('holdout-matched',9)]", "[('matched',30)]")
code = code.replace("result=verified(folder,Path(stem+'-selection.json'),not opt)", "result=read(folder/'results.json')")
exec(compile(code, str(verify), 'exec'), {})

work = read(Path(s + '-work.json'))
assert len(work) == 3 and all('samples' in record['after'] for record in work.values())
lines = [
    '# Backprop completed-square validation experiment', '',
    f"Previous compiler `{result['baseline'][:10]}` and trial `{result['candidate'][:10]}` against strict Clang 23.1.4 C on Apple M3.", '',
    'The trial validates the completed sum of squares before publication. A finite sum with positive-zero initialization proves that every squared term was finite. Overflow from finite data uses checked replay. The proof preserves ordering, signed zero, errors, and private publication.', '',
    'Each case and boundary used all 48 interleaved matched blocks. All 30 optimization cases produced the expected outputs. Only the three Backprop cases emitted new executables. All 628 focused tests and 16,920 direct comparisons passed. The linked recovery tests also passed under automatic and bounded storage.', '',
    'The verified four-cell loop took 28 instructions instead of 33, saving 5,120 continuing instructions per example. It retained the running sum stack load and store and added one branch per loop iteration. Independent warm profiles reached those exact loop bytes on all three sizes. The extra branch and different register allocation can affect scheduling. These diagnostics do not isolate the cause of the entire slowdown.', '',
    'All six Backprop point estimates were slower. The compiler remains at the previously pushed revision. Selection stopped before any holdout checks or timing for this trial.', '',
    '| Case | Boundary | Previous Mech/C | Trial Mech/C | Speedup | Speedup 95% interval |',
    '| --- | --- | ---: | ---: | ---: | ---: |'
]
for size in ('small', 'stock', 'large'):
    for boundary, label in (('whole', 'Complete call'), ('entry', 'Compiled entry')):
        row = result[boundary]['cases']['backprop/' + size]
        before, after = [row[which]['ratio'] for which in ['baseline', 'candidate']]
        change = row['speedup']
        lo, hi = map(speedup, change['ci95'])
        lines.append(f'| {size.title()} | {label} | {before:.3f}× | {after:.3f}× | {speedup(change["ratio"])} | {lo} to {hi} |')
report = Path.cwd().parent / (s + '-diagnostic.md')
report.write_text('\n'.join(lines) + '\n')
records = {
    report.name: report,
    'archive_finite_square_loss.py': Path('archive_finite_square_loss.py'),
    'attribute_finite_square_sum.py': Path('attribute_finite_square_sum.py'),
    'profile_affine_tiles.py': Path('profile_affine_tiles.py'),
}
for p in Path.cwd().glob(s + '-*'):
    if p.is_file() and p.suffix in ('.log', '.json', '.py', '.patch') and not p.name.endswith('-trial-archive.log'):
        records[p.name] = p
records[s + '.patch'] = Path(s + '.patch')
for group in ('matched', 'qualified', 'probe-objects', 'compiler', 'direct', 'replay', 'proof', 'profile'):
    for p in Path(s + '-' + group).rglob('*'):
        if not p.is_file() or 'compact_runtime' in p.parts:
            continue
        if p.name == 'commit' or p.match('samples-*.txt') or p.suffix in ('.json', '.jsonl', '.stdout', '.asm', '.o'):
            records[str(p)] = p
output = report.with_suffix('.tar.gz')
with tarfile.open(output, 'w:gz', compresslevel=4) as arc:
    for name, p in sorted(records.items()):
        arc.add(p, arcname=name, recursive=False)
with tarfile.open(output) as arc:
    assert len(arc.getmembers()) == len(records)
    for item in arc.getmembers():
        assert item.isfile() and arc.extractfile(item).read() == records[item.name].read_bytes()
    raw = arc.extractfile(s + '-matched/observations.jsonl').read()
    assert len(raw.splitlines()) == 2880
print(output.name, len(records), 'verified files', digest(output))
