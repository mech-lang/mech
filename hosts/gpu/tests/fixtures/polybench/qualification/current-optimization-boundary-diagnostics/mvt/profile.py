"""Resolve MVT packet construction, heap setup, result release and teardown."""
from itertools import permutations
from pathlib import Path
from random import Random
from statistics import median
import hashlib
import json
import os
import shutil
import subprocess

here = Path(__file__).resolve().parent
plan = here.parent / 'projection-normalization-suite/assembled/plan.json'
actors = json.loads(plan.read_bytes())['actors']['whole']['mvt']


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def write(path, item):
    path.write_text(json.dumps(item, indent=2, allow_nan=False) + '\n')


def exact(role):
    actor = actors[role]
    path = Path(actor['argv'][0])
    assert sha(path) == actor['sha256']
    return path


accepted = exact('B')
control = exact('C')
qualification = json.loads((accepted.parent / 'qualification.json').read_text())
assert sha(accepted.parent/'entry.o') == qualification['object_sha256']
assert qualification['worker_sha256'] == sha(accepted)


def compile_worker(name, marked):
    folder = here / name
    if (folder / 'relinked').is_file():
        assert sha(folder / 'entry.o') == qualification['object_sha256']
        return folder / 'relinked'
    shutil.copytree(accepted.parent, folder)
    source = folder / 'automatic.rs'
    if marked:
        text = source.read_text()

        def replace(old, new):
            nonlocal text
            assert text.count(old) == 1, old
            text = text.replace(old, new)

        replace('''    let (input, mut output, mut storage) = allocations.track(|| {
        (
            current_packet(bindings),
            [u64::MAX; OUTPUT_WORDS],
            OwnerStorage::default(),
        )
    });
    let mut heap = allocations.track(|| Heap::with_owner_storage(&mut storage));''', '''    let (input, mut output, mut storage, binding, setup_started) = allocations.track(|| {
        let input = current_packet(bindings);
        let binding = seconds(start);
        let setup_started = timed.then(Instant::now);
        (input, [u64::MAX; OUTPUT_WORDS], OwnerStorage::default(), binding, setup_started)
    });
    let mut heap = allocations.track(|| Heap::with_owner_storage(&mut storage));
    let setup = seconds(setup_started);''')
        replace('''    let cleanup_start = timed.then(Instant::now);
    allocations.track(|| {
        for leaf in OUTPUTS {''', '''    let cleanup_start = timed.then(Instant::now);
    let (retirement, teardown_started) = allocations.track(|| {
        for leaf in OUTPUTS {''')
        replace('''        heap.discard_private();
        drop(heap);
    });
    drop(storage);
    let cleanup = seconds(cleanup_start);''', '''        let retirement = seconds(cleanup_start);
        let teardown_started = timed.then(Instant::now);
        heap.discard_private();
        drop(heap);
        (retirement, teardown_started)
    });
    drop(storage);
    let teardown = seconds(teardown_started);
    let cleanup = seconds(cleanup_start);''')
        replace('''        println!("sample {:.17e}", (compute + cleanup).as_secs_f64());''', '''        println!("sample {:.17e}", (compute + cleanup).as_secs_f64());
        println!("phase {} {} {} {}", binding.as_nanos(), setup.as_nanos(),
            retirement.as_nanos(), teardown.as_nanos());''')
        source.write_text(text)
    link = qualification['link']
    assert link[-2:] == ['-o', 'worker']
    dst = folder / 'relinked'
    subprocess.run([*link[:-1],dst.name],cwd=folder,check=True)
    return dst


workers = {'A': accepted, 'U': compile_worker('unmarked', False),
           'M': compile_worker('marked', True), 'C': control}
write(here/'actors.json', {kind: {'path': str(path), 'sha256': sha(path)} for kind,path in workers.items()})
env = {k:v for k,v in os.environ.items() if not k.startswith(('MECH_','DYLD_','LD_'))}


def execute(role, tune):
    path = workers[role]
    args = (actors['C']['argv'][1:] if tune else ['check']) if role == 'C' else ['whole', 'sample' if tune else 'check']
    result = subprocess.check_output([path,*args], env=env, text=True)
    live = [line for line in result.splitlines() if not line.startswith(('sample ', 'phase '))]
    assert 'call warm 0 0' in live and 'call actual 0 0' in live
    assert len([line for line in live if line.startswith('word ')]) == 160
    if not tune:
        return live
    assert live == expected[role]
    seconds, = [float(line.split()[1]) for line in result.splitlines() if line.startswith('sample ')]
    assert seconds > 0
    row = {'complete': seconds}
    if role == 'M':
        values, = [list(map(int, line.split()[1:])) for line in result.splitlines() if line.startswith('phase ')]
        row.update(zip(('binding','heap_setup','retirement','teardown'), (x * 1e-9 for x in values), strict=True))
    return row


expected = {role: execute(role, False) for role in workers}
assert expected['A'] == expected['U'] == expected['M']
rng = Random('published-mvt-typed-binding-retirement')
sequence = []
for _ in range(3):
    group = list(permutations(workers))
    rng.shuffle(group)
    sequence.extend(group)
write(here/'schedule.json', sequence)
rows = []
with (here/'observations.jsonl').open('x') as log:
    for block, order in enumerate(sequence):
        record = {role: execute(role, True) for role in order}
        rows.append(record)
        print(json.dumps({'block': block, 'order': order, 'measurements': record}), file=log, flush=True)


def ratios(samples):
    c = median(row['C']['complete'] for row in samples)
    values = {role: median(row[role]['complete'] for row in samples) / c for role in ('A','U','M')}
    values.update({key: median(row['M'][key] for row in samples) / c
                   for key in ('binding','heap_setup','retirement','teardown')})
    return values


point = ratios(rows)
replicates = [ratios([rows[i] for start in (0,24,48) for i in rng.choices(range(start,start+24), k=24)])
              for _ in range(4000)]
report = {key: {'over_C_complete': value,
                'paired95_over_C': [sorted(r[key] for r in replicates)[i] for i in (99,3899)]}
          for key, value in point.items()}
write(here/'attribution.json', report)
print(json.dumps(report, indent=2))
