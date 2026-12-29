"""Trace the fixed-row leaves for the archived finite ELLPACK fixtures."""
from collections import Counter
from math import isfinite
from pathlib import Path
from struct import pack
import re
import subprocess
import sys

from attribute_window import decode, loops
from profile_radix_hot_paths import OBJDUMP
from recover_workers import digest, read, write


parent, stem = sys.argv[1:3]
timed = '--timed' in sys.argv
changes = read(Path(stem + '-probe-objects/results.json'))
assert len(changes) == 30
assert {name for name, row in changes.items() if row['changed']} == {'ellpack/small', 'ellpack/stock'}
if timed:
    plan = read(Path(stem + '-matched/plan.json'))
    placements = {
        name: read(Path(stem + '-placement-' + name.split('/')[-1], 'plan.json'))
        for name, row in changes.items() if row['changed']
    }


def addresses(text):
    raw = re.findall(r'(?m)^[ \t]*([a-f0-9]+):[ \t]+([a-f0-9]{8})[ \t]+', text)
    return int(raw[0][0], 16), [v for _, v in raw]


def unique(asm, first, last, opcode):
    [site] = [pc for pc in range(first, last + 4, 4) if asm[pc][0] == opcode]
    return site


def conditional(op):
    return op in ('cbnz', 'cbz', 'tbnz', 'tbz') or op.startswith('b.')


def walk(asm, first, last, base, decisions):
    reached = []
    pc = first
    while first <= pc <= last:
        assert pc not in reached
        reached.append(pc)
        op, args = asm[pc]
        if pc == last and op == 'b':
            assert op == 'b' and int(args.split('<')[0].strip(), 16) - base == first
            break
        if conditional(op):
            if op != 'b.hs':
                assert pc in decisions, (hex(pc), op)
            take = decisions.get(pc, False)
        else:
            take = op == 'b'
        pc = int(args.split('<')[0].strip().rsplit(' ', 1)[-1], 16) - base if take else pc + 4
    return reached, pc


def summary(asm, reached):
    ops = Counter(asm[pc][0] for pc in reached)
    stores = [asm[pc][1] for pc in reached if asm[pc][0] == 'str']
    value_loads = sum(asm[pc][0] == 'ldr' and bool(re.search(r'\[x3, x\d+, lsl #3\]', asm[pc][1]))
                      for pc in reached)
    assert not any(op.startswith(('fmadd', 'fmla', 'fms')) for op in ops)
    assert all(s.startswith(('d', 'q')) for s in stores)
    return dict(instructions=len(reached), value_loads=value_loads,
                reductions=ops['umaxp.4s'], vector_to_integer=ops['mov.d'],
                branches=sum(n for op, n in ops.items() if conditional(op) or op == 'b'),
                prefetches=ops['prfm'], writes=len(stores),
                output_cells=sum(1 + s.startswith('q') for s in stores),
                stack_operands=sum('[sp' in asm[pc][1] for pc in reached),
                ordered_additions=ops['fadd'] + 2 * ops['fadd.2d'],
                multiplication_lanes=2 * ops['fmul.2d'], opcodes=dict(ops))


def fixture(case):
    inputs = read(Path('cases', case, 'typed-inputs.json'))
    keys, weights, values = [inputs[name]['values'] for name in ('columns', 'weights', 'vector')]
    n = len(values)
    width = len(weights) // n
    assert width == 10 and len(keys) == len(weights) == n * width
    assert all(0 <= k < n for k in keys) and all(map(isfinite, weights + values))
    active = []
    short = []
    has_middle_key = []
    for row in range(n):
        start = row * width
        suffix = list(range(start + 4, start + width))
        padded = all(keys[i] == 0 and pack('d', weights[i]) == bytes(8) for i in suffix)
        active.append(4 if padded else width)
        has_middle_key.append(any(keys[start+2:start+4]))
        short.append(all(keys[i] == 0 and pack('d', weights[i]) == bytes(8)
                         for i in range(start + 2, start + width)))
        carry = 0.
        for i in range(start, start + active[-1]):
            carry += weights[i] * values[keys[i]]
        assert isfinite(carry)
    return active, short, has_middle_key, (512 + width * 8 - 1) // (width * 8)


def inspect(case, folder, evidence, role):
    obj = folder / 'entry.o'
    meta = read(folder / 'entry.metadata.json')
    proof, = meta['ordered_gather_folds']
    symbols = subprocess.check_output([Path(OBJDUMP).with_name('llvm-nm'), '-n', obj], text=True)
    [symbol] = re.findall(r'(?m)^[a-f0-9]+ [tT] _(\.Lfn\d+)$', symbols)

    def disassemble(binary):
        return subprocess.check_output([OBJDUMP, '-d', '--disassemble-symbols=_' + symbol, binary], text=True)

    listing = disassemble(obj)
    (evidence / (role + '-object.asm')).write_text(listing)
    asm, (base, words) = decode(listing), addresses(listing)
    active, short, has_middle_key, lead = fixture(case)
    n = len(active)
    padded = [terms == 4 for terms in active]
    hinted = n - lead
    first_hint = min(pc for pc, (op, _) in asm.items() if op == 'prfm')
    [(head, back)] = [(head, back) for head, back, _ in loops(asm) if head < first_hint < back]
    hint_gate = first_hint - 4
    assert asm[hint_gate][0] == 'b.hs'
    reached = []
    common = []
    mixed = []

    def scalar(lo, hi, row, last, **options):
        padding = unique(asm, lo, hi, 'cbnz')
        ordered = unique(asm, lo, hi, 'b.vc')
        latch = max(pc for pc in range(lo, hi + 4, 4) if asm[pc][0] == 'b.eq')
        decisions = {padding: not padded[row], ordered: True, latch: last}
        decisions.update(options.get('extra', {}))
        rows, end = walk(asm, lo, hi, base, decisions)
        assert (end == hi) == (not last)
        return rows

    finite = min(pc for pc in range(head, back, 4) if asm[pc][0] == 'b.vc')
    classify = int(asm[finite][1].split('<')[0].strip(), 16) - base
    pair_guard, first_guard, second_guard = [
        pc for pc in range(classify, back, 4) if asm[pc][0] == 'cbnz'
    ]
    if role == 'B':
        key_branch, early_branch = [pc for pc in range(head, finite, 4) if asm[pc][0] == 'cbnz']
        assert asm[key_branch][1].split(', ')[-1] == asm[early_branch][1].split(', ')[-1]
        early_order = unique(asm, early_branch, finite, 'b.vs')
    latch = max(pc for pc in range(head, back, 4) if asm[pc][0] == 'b.eq')
    cutoff = hinted & ~1
    skipped = 0
    for pair in range(0, n - 1, 2):
        both = all(padded[pair:pair+2])
        last = pair + 2 == n - (n % 2)
        decisions = {
            hint_gate: pair >= cutoff,
            finite: True,
            pair_guard: not both,
            first_guard: not padded[pair],
            second_guard: not padded[pair + 1],
            latch: last,
        }
        short_pair = all(short[pair:pair+2])
        did_skip = short_pair and role == 'B'
        if role == 'B':
            decisions[key_branch] = any(has_middle_key[pair:pair+2])
            decisions[early_branch] = not short_pair
            decisions[early_order] = False
        pair_ops, _ = walk(asm, head, back, base, decisions)
        assert sum(asm[pc][0] == 'str' and asm[pc][1].startswith('q') for pc in pair_ops) == 1
        gathers = [pc for pc in pair_ops if asm[pc][0] == 'ldr'
                   and re.search(r"\[x3, x\d+, lsl #3\]", asm[pc][1])]
        assert len(gathers) == active[pair] + active[pair + 1] - 4 * did_skip
        if did_skip:
            skipped += 1
            assert len(gathers) == 4 and all(head <= pc < key_branch for pc in gathers)
        reached.extend(pair_ops)
        if pair < cutoff and not last:
            (common if short_pair else mixed).extend(pair_ops)
    if n % 2:
        [(lo, hi)] = [(lo, hi) for lo, hi, _ in loops(asm) if lo > back]
        reached.extend(scalar(lo, hi, n - 1, True))

    first_read = min(pc for pc in range(head, back, 4)
                     if asm[pc][0] == 'ldr' and re.search(r"\[x3, x\d+, lsl #3\]", asm[pc][1]))
    result = dict(loop_head=head, first_gather=first_read,
                  first_gather_index=(first_read-head)//4, sha=digest(obj), proof=proof, bytes=len(words)*4, rows=n, skipped_pairs=skipped,
                  padded_rows=sum(padded), padded_pairs=sum(all(padded[i:i+2]) for i in range(0, n - 1, 2)),
                  full=summary(asm, reached), warm_padded=summary(asm, common), warm_ordinary=summary(asm, mixed))
    assert result['full']['output_cells'] == n
    assert result['full']['value_loads'] == result['full']['multiplication_lanes'] == sum(active) - 4 * skipped
    assert result['full']['ordered_additions'] == sum(active) - 4 * skipped + sum(padded)
    assert meta['object_sha256'] == result['sha']
    if timed:
        actors = [(lane + '/primary', plan['actors'][lane][case][role]) for lane in ('entry', 'whole')]
        actors.extend((name, actors[role]) for name, actors in placements[case]['actors'].items())
        result['timed_addresses'] = {}
        for lane, actor in actors:
            binary = Path(actor['path'], actor['binary'])
            assert digest(binary) == actor['binary_sha256']
            assert digest(binary.parent / 'entry.o') == result['sha']
            loc, linked = addresses(disassemble(binary))
            assert linked[:len(words)] == words
            result['timed_addresses'][lane] = loc
    return result


out = {}
for case, change in changes.items():
    if not change['changed']:
        continue
    evidence = Path(stem + '-proof', case)
    evidence.mkdir(parents=True, exist_ok=True)
    before = inspect(case, Path(parent + '-qualified', case, 'original'), evidence, 'A')
    after = inspect(case, Path(stem + '-probe-objects', case), evidence, 'B')
    assert before['proof'] == after['proof'] and after['sha'] == change['sha256']
    a,b=before['full'],after['full']
    assert a['output_cells']==b['output_cells'] and a['writes']==b['writes']
    assert before['skipped_pairs']==0 and after['skipped_pairs']>0
    assert a['value_loads']-b['value_loads']==4*after['skipped_pairs']
    if timed:
        assert before['timed_addresses'] == after['timed_addresses']
    print(case, 'rows', after['rows'], 'skipped pairs', after['skipped_pairs'],
          'full instructions', a['instructions'], b['instructions'],
          'indirect reads', a['value_loads'], b['value_loads'],
          'stack operands', a['stack_operands'], b['stack_operands'],
          'first gather', before['first_gather_index'], after['first_gather_index'],
          'warm short prefix instructions', before['warm_padded']['instructions'],
          after['warm_padded']['instructions'],
          'warm other instructions', before['warm_ordinary']['instructions'],
          after['warm_ordinary']['instructions'], flush=True)
    out[case] = dict(before=before, after=after)

write(Path(stem + '-proof/results.json'), out)
