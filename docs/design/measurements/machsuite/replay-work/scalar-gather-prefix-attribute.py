"""Compare the scalar and vector schedules for the leading sparse terms in the exact objects used for qualification and timing."""
from collections import Counter
from pathlib import Path
import re
from math import isfinite
from struct import pack
import subprocess
import sys

from attribute_window import decode
from profile_radix_hot_paths import OBJDUMP
from recover_workers import digest, read, write

parent, stem = sys.argv[1:3]
timed = '--timed' in sys.argv
changes = read(Path(stem + '-probe-objects/results.json'))
assert len(changes) == 30
assert {k for k, v in changes.items() if v['changed']} == {
    'ellpack/' + size for size in ('small', 'stock', 'large')
}
if timed:
    schedule = read(Path(stem + '-matched/plan.json'))

def instruction_words(text):
    rows = re.findall(r'(?m)^[ \t]*([0-9a-f]+):[ \t]+([0-9a-f]{8})[ \t]+', text)
    return int(rows[0][0], 16), [word for _, word in rows]

def branch_to(operands):
    return int(operands.split('<', 1)[0].strip().rsplit(' ', 1)[-1], 16)

def trace_rows(case, asm, start, first, end, bounds):
    fixture = read(Path('cases', case, 'typed-inputs.json'))
    keys = fixture['columns']['values']
    weights = fixture['weights']['values']
    values = fixture['vector']['values']
    n = len(values)
    width = len(keys) // n
    assert len(keys) == len(weights) == n * width
    assert all(0 <= k < n for k in keys) and all(map(isfinite, weights + values))
    lead = (512 + width * 8 - 1) // (width * 8)
    loop = branch_to(asm[end][1]) - start
    hint = first - 4
    assert asm[hint][0] == 'b.hs' and branch_to(asm[hint][1]) - start == first + 8
    ordered, = [pc for pc in range(first, end, 4) if asm[pc][0] == 'b.vc']
    padding, = [pc for pc in range(first, ordered, 4) if asm[pc][0] in ('cbnz', 'b.ne')]
    latch = end if asm[end][0] == 'b.ne' else next(pc for pc in range(ordered, end, 4) if asm[pc][0] == 'b.eq')
    reached = Counter()
    gathers = 0
    fp_pair_reads = 0
    lane_extracts = 0
    padded_rows = 0
    for row in range(n):
        start_term = row * width + 4
        padded = all(keys[i] == 0 and pack('d', weights[i]) == bytes(8)
                     for i in range(start_term, (row + 1) * width))
        padded_rows += int(padded)
        if padded:
            carry = 0.
            for i in range(row * width, start_term):
                carry += weights[i] * values[keys[i]]
            assert isfinite(carry)
        pc = loop
        while True:
            op, args = asm[pc]
            reached[op] += 1
            gathers += int(op == 'ldr' and bool(re.search(r'\[x3, x\d+, lsl #3\]', args)))
            fp_pair_reads += int(op == 'ldp' and args.startswith('d'))
            lane_extracts += int(op == 'mov' and bool(re.match(r'd\d+, v\d+\[1\]', args)))
            if pc == end or (pc == latch and row + 1 == n):
                break
            if ((pc == hint and row >= n-lead) or
                (pc == padding and not padded) or
                (pc == ordered and padded)):
                pc = branch_to(args) - start
            else:
                assert not (op in ('b','cbnz','cbz') or op.startswith('b.')) or pc in {hint,padding,ordered,latch,*bounds}
                pc += 4
            assert loop <= pc <= end
    assert reached['prfm'] == 2*(n-lead)
    assert reached['str'] == n and reached['fmul'] + reached['fmul.2d']*2 == gathers == n*width - padded_rows*(width-4)
    assert reached['fadd'] == gathers + padded_rows
    return dict(rows=n, padded_rows=padded_rows, gathers=gathers, fp_pair_reads=fp_pair_reads, lane_extracts=lane_extracts,
                instructions=sum(reached.values()), branches=sum(reached[x] for x in reached if x in ('b','cbz','cbnz') or x.startswith('b.')),
                bounds_branches=reached['b.hs']-n, opcodes=dict(reached))

def inspect(case, folder, evidence, role):
    obj = folder / 'entry.o'
    meta = read(folder / 'entry.metadata.json')
    proof, = meta['ordered_gather_folds']
    symbols = subprocess.check_output([Path(OBJDUMP).with_name('llvm-nm'), '-n', obj], text=True)
    symbol, = re.findall(r'(?m)^[a-f0-9]+ [tT] _(\.Lfn\d+)$', symbols)
    disassemble = lambda name: subprocess.check_output(
        [OBJDUMP, '-d', '--disassemble-symbols=_' + symbol, name], text=True)
    text = disassemble(obj)
    asm = decode(text)
    start, words = instruction_words(text)
    (evidence / (role + '-object.asm')).write_text(text)
    bound = proof['gather_length']
    first = min(pc for pc, (op, _) in asm.items() if op == 'prfm')
    end = max(pc for pc, (op, args) in asm.items()
              if op in ('b', 'b.ne') and branch_to(args) - start < first < pc)
    bound_sites = []
    guard_sizes = []
    longest = 0
    guard_range = range(first, end + 4, 4)
    bound_constant = []
    for pc in guard_range:
        op, args = asm[pc]
        if op == 'ccmp':
            longest += 1
        elif op == 'b.hs' and branch_to(args) - start > end:
            assert longest > 0
            guard_sizes.append(longest + 1)
            bound_sites.append(pc)
            longest = 0
        if op == 'mov' and re.search(rf'#0x{bound:x}(?:\s|$)', args):
            bound_constant.append((pc, args))
    assert longest == 0
    expected_guards = [2, 2, 4, 2]
    expected_loads = 0
    assert guard_sizes == expected_guards, (case, role, guard_sizes)
    assert len(bound_constant) == expected_loads, (case, role, bound_constant)
    loop_head = branch_to(asm[end][1]) - start
    invariant_addresses = [pc for pc in range(loop_head, end, 4)
                           if asm[pc][0]=='add' and re.match(r'x[0-9]+, x0, ', asm[pc][1])
                           and not asm[pc][1].endswith(', #0x8')]
    assert not invariant_addresses, (case, role, invariant_addresses)
    assert not any('[sp' in asm[pc][1] for pc in guard_range)
    counts = Counter(asm[pc][0] for pc in guard_range)
    vector_padding = not case.endswith('/large')
    assert counts['prfm'] == 2 and counts['umaxp.4s'] == vector_padding
    ordered, = [pc for pc in guard_range if asm[pc][0] == 'b.vc']
    padding, = [pc for pc in range(first, ordered, 4) if asm[pc][0] in ('b.ne','cbnz')]
    ordinary = branch_to(asm[padding][1]) - start
    key_loads = [addr for addr in guard_range if asm[addr][0] == 'ldp' and '[x2' in asm[addr][1]
                 and asm[addr][1].startswith('x')]
    assert sum(addr >= ordinary for addr in key_loads) == (3 if vector_padding else 0)
    assert sum(addr < padding for addr in key_loads) == (2 if vector_padding else 5)
    transfers = [addr for addr in range(first, padding, 4)
                 if asm[addr][0] in ('mov.d','fmov') and asm[addr][1].startswith('x')]
    assert len(transfers) == vector_padding
    assert asm[padding][0] == 'cbnz'
    assert not any(op.startswith(('fmadd', 'fmla', 'fms')) for op in counts)
    early = [x for x in guard_range if asm[x][0]=='ldr'
             and re.search(r'\[x3, x\d+, lsl #3\]', asm[x][1]) and x < bound_sites[1]]
    assert len(early) == 2, (case, role, early)
    assert digest(obj) == meta['object_sha256']
    result = dict(sha=digest(obj), proof=proof, leaf_bytes=len(words)*4,
                  guard_sites=bound_sites, checked_keys_per_guard=guard_sizes,
                  first_pair_gathers=early, bound_constant_loads=bound_constant,
                  loop_first_hint=first, loop_end=end, counts=dict(counts),
                  repeated_output_limits=invariant_addresses,
                  padding_branch=padding, raw_key_load_pairs=key_loads, padding_lane_transfers=transfers,
                  frame_accesses_outside_loop=sum('[sp' in args for pc, (_, args) in asm.items()
                                                 if not loop_head <= pc <= end))
    result['rows'] = trace_rows(case, asm, start, first, end, bound_sites)
    if timed:
        result['addresses'] = {}
        for lane in ('entry', 'whole'):
            actor = schedule['actors'][lane][case][role]
            worker = Path(actor['path'], actor['binary'])
            assert digest(worker) == actor['binary_sha256'] and digest(worker.parent / 'entry.o') == result['sha']
            loc, actual = instruction_words(disassemble(worker))
            assert actual[:len(words)] == words
            result['addresses'][lane] = loc
    return result

results = {}
for case, change in changes.items():
    if not change['changed']:
        continue
    evidence = Path(stem + '-proof', case)
    evidence.mkdir(parents=True, exist_ok=True)
    before = inspect(case, Path(parent+'-qualified',case,'original'), evidence, 'A')
    after = inspect(case, Path(stem+'-probe-objects',case), evidence, 'B')
    assert before['proof'] == after['proof'] and after['sha'] == change['sha256']
    assert before['rows']['gathers'] == after['rows']['gathers']
    assert before['rows']['padded_rows'] == after['rows']['padded_rows']
    a,b=before['rows'],after['rows']
    assert b['fp_pair_reads']==a['fp_pair_reads']+2*a['rows']
    assert b['opcodes']['fmul']==4*a['rows'] and a['opcodes'].get('fmul',0)==0
    assert a['opcodes']['zip1.2d']-b['opcodes']['zip1.2d']==2*a['rows']
    assert a['lane_extracts']-b['lane_extracts']==2*a['rows']
    assert a['bounds_branches']==b['bounds_branches']
    assert a['branches']==b['branches']
    if timed:
        assert before['addresses'] == after['addresses']
    results[case] = dict(before=before, after=after)
    print(case, 'bytes', before['leaf_bytes'], after['leaf_bytes'], 'checks',
          before['checked_keys_per_guard'], after['checked_keys_per_guard'],
          'instructions',before['rows']['instructions'],after['rows']['instructions'],
          'branches',before['rows']['branches'],after['rows']['branches'], flush=True)
write(Path(stem+'-proof/results.json'), results)
