from collections import Counter
from pathlib import Path
import re

from profile_radix_hot_paths import OBJDUMP
from recover_workers import read, run, write


stem = 'clipped-range-schedule'
folder = Path(stem + '-md-profile')
plan = read(Path(stem + '-matched/plan.json'))
results = read(folder / 'results.json')
proof = read(Path(stem + '-proof/results.json'))
audit = {}
for size in ('small', 'stock', 'large'):
    case = 'md-grid/' + size
    expected = plan['actors']['entry'][case]['B']
    loop = proof[case]['after']
    pattern = r'(?m)^\s*[a-f0-9]+:\s+([a-f0-9]{8})\s+'
    diagnostic = (folder / size / 'mech-entry.asm').read_text()
    target = Path(expected['path'], expected['binary']).resolve()
    timed = run([OBJDUMP, '-d', '--disassemble-symbols=_mech_compact_closed_v2', target], folder / size, 'timed-disassembly')
    actual, reference = (re.findall(pattern, asm) for asm in (diagnostic, timed))
    assert len(actual) == len(reference)
    offsets = set(loop['offsets']) | set(loop['schedule']['checked_offsets'])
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
        r = loop['schedule']
        outer = range(r['reads'][0], r['schedule_backedge']+4, 4)
        builder = range(r['build_at'], r['reads'][0], 4)
        counts = dict(total=sum(counter.values()), pair=sum(counter[x] for x in loop['offsets']),
                      ranges=sum(counter[x] for x in outer), producer_and_entry=sum(
                          counter[x] for x in builder))
        audit[size][period] = counts
        print(size, period, counts, {k:round(100*v/counts['total'],1)
                                  for k,v in counts.items() if k != 'total'})
write(folder / 'audit.json', audit)
