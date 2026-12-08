"""Compare the reached seed checks and numerical loops for a fixed stencil."""
from collections import Counter
import json
import os
from pathlib import Path
import re

trial = Path(__file__).resolve().parent
page_size = os.sysconf('SC_PAGESIZE')


def instructions(path):
    rows = re.findall(r'(?m)^\s*([0-9a-f]+):\s+[0-9a-f]{8}\s+(\S+)([^\n]*)$', path.read_text())
    return [(int(pc, 16), op, args) for pc, op, args in rows]


def loop(rows):
    addresses = {pc for pc, _, _ in rows}
    for pc, op, args in rows:
        if op not in ('b', 'b.ne', 'b.eq', 'cbnz', 'cbz'):
            continue
        address = re.search(r'0x([0-9a-f]+)\b', args)
        if not address or int(address[1], 16) >= pc or int(address[1], 16) not in addresses:
            continue
        start = int(address[1], 16)
        reached = Counter(mnemonic for at, mnemonic, _ in rows if start <= at <= pc)
        if reached['fmul.2d'] == 28 and reached['fadd.2d'] == 56:
            return {'start': hex(start), 'end': hex(pc), 'fits_executable_page': start // page_size == pc // page_size,
                    'instructions': sum(reached.values()), 'op_counts': dict(reached), 'backedge': op,
                    'header': [op for pc,op,_ in rows if start <= pc < start + 8]}
    raise ValueError('No reached stencil loop')


def seed(rows, packed):
    if packed:
        start = next(i for i, (_, op, _) in enumerate(rows) if op == 'uzp2.4s')
        guard = next(i for i in range(start, len(rows)) if rows[i][1] == 'cbnz')
        end = guard + 1
        assert rows[end][1] == 'b', rows[end]
        target = int(re.search(r'0x([0-9a-f]+)\b', rows[end][2])[1], 16)
        skipped = Counter(op for pc, op, _ in rows if rows[end][0] < pc < target)
        assert skipped['cmhi.2d'] == 16, skipped
    else:
        first = next(i for i, (_, op, _) in enumerate(rows) if op == 'cmhi.2d')
        start = next(i for i in reversed(range(first)) if rows[i][1] == 'movi.16b')
        last = max(i for i, (_, op, _) in enumerate(rows) if op == 'cmhi.2d')
        end = next(i for i in range(last, len(rows)) if rows[i][1].startswith('b.'))
    counts = Counter(op for _, op, _ in rows[start:end+1])
    assert counts['cmhi.2d' if not packed else 'uzp2.4s'] == (16 if not packed else 8)
    return {'start': hex(rows[start][0]), 'end': hex(rows[end][0]),
            'instructions': sum(counts.values()), 'op_counts': dict(counts)}



def before_seed(rows):
    # The destination and loans are admitted before the first seed read.
    end = next(at for at, (_, op, args) in enumerate(rows)
               if op in ("ldr", "ldur", "ldp") and args.lstrip().startswith(("d", "q")))
    body = rows[:end]
    return {"instructions": len(body), "op_counts": dict(Counter(op for _, op, _ in body))}

report = {}
for boundary in ('entry', 'whole'):
    report[boundary] = {}
    for label in ('baseline', 'candidate'):
        rows = instructions(trial / f'{label}-{boundary}.s')
        report[boundary][label] = {
            'seed_check': seed(rows, label == 'candidate'),
            'before_seed': before_seed(rows),
            'loop': loop(rows),
        }
    previous, current = report[boundary]['baseline'], report[boundary]['candidate']
    for name in ('fadd.2d', 'fmul.2d'):
        assert previous['loop']['op_counts'][name] == current['loop']['op_counts'][name]
    # The address range between header and latch includes the terminal
    # publication block. Read the continuing calculation separately.
    for label in ('baseline','candidate'):
        cycle = report[boundary][label]['loop']
        rows = instructions(trial / f'{label}-{boundary}.s')
        start, end = int(cycle['start'], 16), int(cycle['end'], 16)
        first = next(i for i,(pc,op,_) in enumerate(rows) if start <= pc <= end and op == 'fadd.2d')
        body = Counter(op for pc,op,_ in rows[first:] if pc <= end)
        cycle['calculation'] = dict(body)
    assert previous['loop']['backedge'] == 'b', previous['loop']
    assert current['loop']['backedge'] in ('cbnz', 'b.ne'), current['loop']
    current['paired_seed_loads'] = sum(op == 'ldp' and args.lstrip().startswith('q') for _, op, args in instructions(trial/f'candidate-{boundary}.s'))
    current['paired_result_stores'] = sum(op == 'stp' and args.lstrip().startswith('q') for _, op, args in instructions(trial/f'candidate-{boundary}.s'))
    assert previous['loop']['fits_executable_page'] and current['loop']['fits_executable_page']
    report[boundary]['seed_instructions_removed'] = previous['seed_check']['instructions'] - current['seed_check']['instructions']
    assert report[boundary]['seed_instructions_removed'] > 0

    old = previous['before_seed']['instructions']
    new = current['before_seed']['instructions']
    report[boundary]['instructions_removed_before_seed'] = old - new
    if boundary == 'whole':
        assert old > new, (old, new)
(trial/'reached-work.json').write_text(json.dumps(report, indent=2)+'\n')
for boundary, boundary_work in report.items():
    print(boundary, boundary_work['baseline']['seed_check']['instructions'],
          boundary_work['candidate']['seed_check']['instructions'], boundary_work['candidate']['loop']['instructions'])
