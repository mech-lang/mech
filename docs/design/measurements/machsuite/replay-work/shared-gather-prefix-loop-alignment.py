"""Compare the stock ELLPACK objects with the first hot block at the same address."""
from collections import Counter, defaultdict
from itertools import permutations
from pathlib import Path
from random import Random
import json
import re
import subprocess
import sys

from align_macho_text import relink_source
from check_sparse_placement import PAGE, worker
from profile_radix_hot_paths import OBJDUMP
from recover_workers import digest, expected, read, write
from time_recovered_matrix import measures, sample


trial = sys.argv[1]
case = 'ellpack/stock'
measured = Path(trial + '-matched')
primary = read(measured / 'plan.json')
proof = read(Path(trial + '-proof/results.json'))[case]
out = Path(trial + '-loop-placement')
out.mkdir()
fixture = expected(case)
source = Path(trial + '-qualified', case, 'original')
assert digest(source / 'entry.o') == proof['after']['sha']
relaxed, patched_sha = relink_source(source, out / 'diagnostic-object')


def words(binary):
    out = subprocess.check_output([OBJDUMP, '-d', '--disassemble-symbols=_.Lfn6', binary], text=True)
    rows = re.findall(r'(?m)^[ \t]*([a-f0-9]+):[ \t]+([a-f0-9]{8})[ \t]+', out)
    return int(rows[0][0], 16), [value for _, value in rows]


def code(actor, origin, lane):
    binary = Path(actor['path'], actor['binary'])
    assert digest(binary) == actor['binary_sha256']
    expected_proof = proof[origin]
    base, actual = words(binary)
    body = Path(trial + '-proof', case, ('A' if origin == 'before' else 'B') + '-object.asm')
    raw = re.findall(r'(?m)^[ \t]*[a-f0-9]+:[ \t]+([a-f0-9]{8})[ \t]+', body.read_text())
    assert actual[:len(raw)] == raw
    return base, base + expected_proof['loop_head']


actors = {}
details = {}
for lane in ('whole', 'entry'):
    original = primary['actors'][lane][case]
    unchanged = original['A']
    control = original['C']
    a_leaf, a_hot = code(unchanged, 'before', lane)
    b_leaf, b_hot = code(original['B'], 'after', lane)
    assert a_leaf == b_leaf == proof['before']['timed_addresses'][lane+'/primary']
    # Calculate the new position from the existing qualified link. The only
    # object byte changed by relink_source is the Mach-O section alignment.
    delta = a_hot - b_hot
    assert delta == -36
    old = original['B']['entry_address'] % PAGE
    pad = old + delta
    attempts = []
    for attempt in range(4):
        moved = worker(relaxed, 'B', lane, pad, out / 'workers' / str(attempt),
                       fixture, patched_sha)
        assert original['B']['output_sha256'] == moved['output_sha256']
        after_leaf, after_hot = code(moved, 'after', lane)
        attempts.append((pad, after_hot))
        correction = a_hot - after_hot
        if correction == 0:
            break
        pad += correction
        assert 0 < pad < PAGE and pad % 4 == 0
    else:
        raise AssertionError((lane, hex(a_hot), attempts))
    actors[lane] = dict(A=unchanged, B=moved, C=control)
    details[lane] = dict(original_a=a_leaf, original_b=b_leaf,
                         moved_b=after_leaf, shared_hot=a_hot, moved_offset=pad-old, attempts=attempts)
    print(lane, details[lane], flush=True)

seed = Random(2026121122)
orders = {
    lane: [''.join(order) for order in permutations('ABC')] * 8
    for lane in actors
}
for slots in orders.values():
    seed.shuffle(slots)
schedule = []
for i in range(48):
    lanes = list(actors)
    seed.shuffle(lanes)
    schedule.append([(lane, orders[lane][i]) for lane in lanes])
assert all(set(Counter(v).values()) == {8} for v in orders.values())
plan = dict(actors=actors, addresses=details, schedule=schedule,
            primary_measurement_sha256=digest(measured / 'results.json'),
            original_object_sha256=proof['after']['sha'], diagnostic_object_sha256=patched_sha)
write(out / 'plan.json', plan)
samples = defaultdict(list)
with (out / 'observations.jsonl').open('x') as log:
    for block, slots in enumerate(schedule):
        for lane, order in slots:
            obs = {role: sample(role, actors[lane][role], lane, fixture) for role in order}
            samples[lane].append(obs)
            print(json.dumps(dict(block=block, boundary=lane, order=order, time_ns=obs)), file=log, flush=True)
rng = Random(2026121123)
draws = [rng.choices(range(48), k=48) for _ in range(10000)]
results = {lane: measures(rows, draws) for lane, rows in samples.items()}
write(out / 'results.json', dict(cases=results, plan_sha256=digest(out / 'plan.json'),
                                 observations_sha256=digest(out / 'observations.jsonl')))
for lane, point in results.items():
    print(lane,point,flush=True)
