"""Time binding, native execution and cleanup inside each linked complete call."""
from collections import Counter, defaultdict
from pathlib import Path
from random import Random
from statistics import median
import json
import re
import shutil
import subprocess
import sys

from align_macho_text import relink_source
from check_sparse_placement import PAGE, worker
from profile_radix_hot_paths import OBJDUMP
from recover_workers import digest, expected, outputs, read, write


parent, trial, size = sys.argv[1:]
assert size in ('stock', 'large')
case = 'spmv/' + size
out = Path(trial + '-complete-stages-' + size)
out.mkdir(exist_ok=True)
fixture = expected(case)
plan = read(Path(trial + '-matched/plan.json'))
primary = plan['actors']['whole'][case]
layout = read(Path(trial + '-proof/emitted.json'))[case]
heads = {role: layout['arithmetic'][role]['first'] for role in 'AB'}
fixed = read(Path(trial + '-placement-spmv-' + size + '/plan.json'))['actors']
names = ('binding', 'entry_in_complete', 'reclamation', 'sum')


def mark(role, stem):
    source = Path(stem + '-qualified', case, 'original')
    folder = out / ('source-' + role)
    folder.mkdir()
    for name in ('entry.o', 'entry.rs', 'packets.rs', 'entry-link.json', 'whole-link.json'):
        shutil.copyfile(source / name, folder / name)
    shutil.copytree(source / 'compact_runtime', folder / 'compact_runtime')
    code = (source / 'whole.rs').read_text()
    begin = '    let status = unsafe {\n        active_entry(\n            (&mut heap as *mut Heap'
    assert code.count(begin) == 1
    code = code.replace(begin, '    let binding = start.map(|clock| clock.elapsed()).unwrap_or_default();\n' + begin)
    end = '        println!("sample {:.17e}", (compute + clock.elapsed()).as_secs_f64());'
    assert code.count(end) == 1
    code = code.replace(end, '''        let cleanup = clock.elapsed();
        println!("sample {:.17e}", (compute + cleanup).as_secs_f64());
        println!("stages {} {} {}", binding.as_nanos(), (compute - binding).as_nanos(), cleanup.as_nanos());''')
    (folder / 'whole.rs').write_text(code)
    return folder


def addresses(actor, role):
    binary = Path(actor['path']) / actor['binary']
    assert digest(binary) == actor['binary_sha256']
    listing = subprocess.check_output(
        [OBJDUMP, '-d', '--disassemble-symbols=_.Lfn6', binary], text=True)
    raw = re.findall(r'(?m)^[ \t]*([a-f0-9]+):[ \t]+([a-f0-9]{8})[ \t]+', listing)
    proof_file = Path(trial + '-proof', f'spmv-{size}-{role}.asm')
    original = re.findall(r'(?m)^[ \t]*[a-f0-9]+:[ \t]+([a-f0-9]{8})[ \t]+', proof_file.read_text())
    assert [word for _, word in raw[:len(original)]] == original
    start = int(raw[0][0], 16)
    return start, start + heads[role]


if (out/'plan.json').exists():
    retained = read(out/'plan.json')
    actors, schedule = retained['actors'], retained['schedule']
    for mode, pair in actors.items():
        for role, actor in pair.items():
            assert list(addresses(actor, role)) == retained['addresses'][mode][role]
else:
    folders = {'A': mark('A', parent), 'B': mark('B', trial)}
    for role, folder in folders.items():
        assert digest(folder/'entry.o') == primary[role]['object_sha256']
    actors = {
        mode: {role: worker(folder, role, 'whole', int(mode,16), out/mode, fixture,
                            primary[role]['object_sha256'])
               for role, folder in folders.items()}
        for mode in ('2e00','2e80')
    }
    original = {}
    for mode, roles in actors.items():
        original[mode] = {}
        for role, actor in roles.items():
            assert actor['output_sha256'] == primary[role]['output_sha256']
            source = fixed['whole/' + mode][role]
            original[mode][role] = addresses(source, role)
            assert actor['entry_address'] % PAGE == source['entry_address'] % PAGE
        assert addresses(roles['A'], 'A')[0] == addresses(roles['B'], 'B')[0]

    rng = Random(2026121126)
    orders = {mode: ['AB', 'BA']*24 for mode in actors}
    for order in orders.values():
        rng.shuffle(order)
    schedule = []
    for i in range(48):
        modes = list(actors)
        rng.shuffle(modes)
        schedule.append([(mode, orders[mode][i]) for mode in modes])
    assert all(Counter(v) == {'AB':24,'BA':24} for v in orders.values())
    write(out/'plan.json', dict(
        schedule=schedule, actors=actors,
        addresses={mode:{role:addresses(actor,role) for role,actor in pair.items()} for mode,pair in actors.items()},
        uninstrumented_addresses=original, matched_primary_sha256=digest(Path(trial+'-matched/results.json')),
    ))

def components(actor):
    process = subprocess.run(['./'+actor['binary'], 'sample'], cwd=actor['path'],
                             capture_output=True, text=True, check=True, timeout=180)
    lines = process.stdout.splitlines()
    [diagnostic] = [line for line in lines if line.startswith('stages ')]
    key, elapsed = outputs([line for line in lines if line != diagnostic], fixture, timed=True)
    assert key == actor['output_sha256']
    parts = tuple(map(int, diagnostic.split()[1:]))
    assert len(parts)==3 and abs(sum(parts)-elapsed) < 1e-4 and min(parts)>=0 and parts[1]>0
    return dict(zip(names, (*parts,sum(parts)),strict=True))


data = defaultdict(list)
record = out/'observations.jsonl'
finished = [json.loads(row) for row in record.read_text().splitlines()] if record.exists() else []
sequence = [(block, mode, order) for block, slots in enumerate(schedule) for mode, order in slots]
assert len(finished) <= len(sequence) == 96
for (block, mode, order), observation in zip(sequence, finished):
    assert (block, mode, order) == (observation['block'], observation['mode'], observation['order'])
    data[mode].append(observation['observations'])
with record.open('a') as file:
    for block, mode, order in sequence[len(finished):]:
        results = {role: components(actors[mode][role]) for role in order}
        data[mode].append(results)
        print(json.dumps(dict(block=block, mode=mode, order=order, observations=results)),
              file=file, flush=True)

bootstrap = Random(2026121127)
draws = [bootstrap.choices(range(48), k=48) for _ in range(10_000)]
summary = {}
for mode, rows in data.items():
    summary[mode] = {}
    totals = [row["A"]["sum"] for row in rows]
    for name in names:
        a, b = ([point[role][name] for point in rows] for role in "AB")
        # Subphase measurements can round to zero at the timer's resolution.
        # Normalize their paired absolute changes to the baseline complete call.
        def change(batch):
            return ((median(b[j] for j in batch) - median(a[j] for j in batch))
                    / median(totals[j] for j in batch))
        values = sorted(change(batch) for batch in draws)
        paired_speedups = [(median(a[j] for j in batch),median(b[j] for j in batch)) for batch in draws]
        if all(before and after for before,after in paired_speedups):
            ratios=sorted(before/after for before,after in paired_speedups)
            speedup, interval=median(a)/median(b), [ratios[250],ratios[9750]]
        else:
            speedup, interval=None, None
        summary[mode][name] = dict(speedup=speedup, ci95=interval,
            contribution=(median(b)-median(a))/median(totals),
            contribution_ci95=[values[250],values[9750]],
            shares=[median(r)/median([row[role]["sum"] for row in rows])
                    for role,r in zip("AB",(a,b),strict=True)])
    print(mode, {key:[round(100*r,2) for r in (point["contribution"], *point["contribution_ci95"])]
                 for key,point in summary[mode].items()}, flush=True)
write(out/'results.json', dict(cases=summary, plan_sha256=digest(out/'plan.json'),
                              observation_sha256=digest(out/'observations.jsonl')))
