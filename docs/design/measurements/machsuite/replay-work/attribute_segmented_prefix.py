"""Check admitted prefixes, code identity, reached instruction paths and source-derived traffic."""
from pathlib import Path
from attribute_score_row import instructions
from recover_workers import read, write, digest


def observations(profile, size, period, asm):
    source = profile / size / f"mech-{period}.samples"
    entry = {}
    for line in source.read_text().splitlines():
        phase, count, pc, _, _ = line.split(" ", 4)
        if phase == "1" and int(pc) in asm:
            entry[int(pc)] = entry.get(int(pc), 0) + int(count)
    measured = read(profile / 'results.json')[size][f"mech-{period}"]
    assert sum(entry.values()) == measured['symbols']['entry']
    return entry


def measure(size):
    old = Path('scatter-run-radix-profile')
    new = Path('segmented-prefix-radix-profile')
    meta = []
    for root, cases in ((old, 'float-empty-qualified'), (new, 'segmented-prefix-qualified')):
        folder = Path(cases, 'radix', size, 'original')
        row = read(folder / 'entry.metadata.json')
        assert digest(folder / 'entry.o') == digest(root / size / 'entry.o') == row['object_sha256']
        meta.append(row)
    _, before = instructions(old / size / 'mech-entry.asm')
    origin, after = instructions(new / size / 'mech-entry.asm')
    triples = [pc for pc in range(0x60c, 0x7c0, 4)
               if before[pc][0] == 'ldr' and 'lsl #3]' in before[pc][1]]
    assert triples == [0x684, 0x6a4, 0x6c8]
    assert 'segmented_prefix_runs' not in meta[0]
    run, = meta[1]['segmented_prefix_runs']
    length = run['last']
    width = run['segment_width']
    assert width == 16 and length % width == 0
    seeds = length // width
    additions = length - seeds
    # Inputs start at the second cell and complete 16 two-bit passes.
    source = Path('cases', 'radix', size, 'main.mec').read_text()
    assert 'shift >= 32u64' in source and 'shift + 2u64' in source
    assert 'counts, shift, 2u64)' in source
    assert '(i - 1u64) % 16u64 == 0u64' in source
    loops = []
    for pc, (op, operands) in after.items():
        if op != 'b.lo':
            continue
        target = int(operands.split()[0], 16) - origin
        if 0 < pc - target <= 84 and after[target][0] == 'ldr':
            loops.append((target, pc))
    (start, end), = loops
    # The successful addition branches over the three overflow-only instructions.
    ops = [after[pc][0] for pc in range(start, end + 4, 4)]
    assert ops == ['ldr','adds','cset','uxtb','cbz','mov','mov','b','str','add','cmp','b.lo']
    assert int(after[start+16][1].split(', ')[1].split()[0], 16) - origin == start + 32
    success = [*range(start, start+20, 4), *range(start+32, end+4, 4)]
    assert all('[sp' not in after[pc][1] for pc in success)
    assert after[start-4][0] == 'ldr'
    assert after[0x4cc][0] == 'b' and int(after[0x4cc][1].split()[0],16) - origin == 0x36c
    samples = {}
    for period in (173,277):
        baseline = observations(old,size,period,before)
        current = observations(new,size,period,after)
        prefix = sum(current.get(pc,0) for pc in success)
        assert prefix > 0
        samples[period] = dict(
            previous_entry=sum(baseline.values()),
            previous_scan_region=sum(count for pc,count in baseline.items() if 0x60c <= pc < 0x7c0),
            current_entry=sum(current.values()),
            current_prefix_body=prefix,
            current_histogram=sum(count for pc,count in current.items() if 0x36c <= pc <= 0x4cc),
        )
    return dict(
        accepted_object=meta[0]['object_sha256'], candidate_object=meta[1]['object_sha256'],
        admitted=run, successful_offsets=success, body_instructions=len(success),
        per_pass=dict(seeds=seeds, additions=additions, previous_array_loads=3*additions,
                      current_array_loads=additions+seeds, current_array_stores=additions),
        code_bytes=[m['code_bytes'] for m in meta], stack_bytes=[m['stack_bytes'] for m in meta],
        samples=samples)


if __name__ == '__main__':
    result = {size: measure(size) for size in ('small','stock','large')}
    write(Path('segmented-prefix-work.json'), result)
    for size, row in result.items():
        print(size, row['per_pass'], [round(100*r['current_histogram']/r['current_entry'],1)
                                    for r in row['samples'].values()])
