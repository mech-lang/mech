from collections import Counter
from pathlib import Path
import re

from profile_radix_hot_paths import OBJDUMP
from recover_workers import read, run, write


stem = 'batched-range-predicates'
folder = Path(stem + '-md-profile')
plan = read(Path(stem + '-matched/plan.json'))
results = read(folder / 'results.json')
proof = read(Path(stem + '-proof/results.json'))
audit = {}
for size in ('stock', 'large'):
    case = 'md-grid/' + size
    expected = plan['actors']['entry'][case]['B']
    loop = proof[case]['after']
    pattern = r'(?m)^\s*[a-f0-9]+:\s+([a-f0-9]{8})\s+'
    diagnostic = (folder / size / 'mech-entry.asm').read_text()
    target = Path(expected['path'], expected['binary']).resolve()
    timed = run([OBJDUMP, '-d', '--disassemble-symbols=_mech_compact_closed_v2', target], folder / size, 'timed-disassembly')
    actual, reference = (re.findall(pattern, asm) for asm in (diagnostic, timed))
    assert len(actual) == len(reference)
    offsets = set(loop['offsets']) | set(loop['batch']['offsets'])
    assert all(actual[i // 4] == reference[i // 4] for i in offsets)
    audit[size] = {}
    for period in (173, 277):
        result = results[size]['samples'][f'mech-{period}']
        counter = Counter()
        for line in (folder / size / f'samples-{period}.txt').read_text().splitlines():
            fields = line.split()
            if fields[0] == '1' and 0 <= int(fields[2]) < len(actual)*4:
                counter[int(fields[2])] += int(fields[1])
        assert sum(counter.values()) == result['symbols']['entry']
        group = loop['batch']['offsets']
        counts = dict(total=sum(counter.values()), checked_pair=sum(counter[x] for x in loop['offsets']),
                      accepted_batch=sum(counter[x] for x in group),
                      batch_admission=sum(counter[x] for x in group if x <= loop['batch']['gate']))
        assert counts['accepted_batch'] > 0 and counts['checked_pair'] > 0
        audit[size][period] = counts
        print(size, period, counts, {k:round(100*v/counts['total'],1)
                                  for k,v in counts.items() if k != 'total'})
write(folder / 'audit.json', audit)
