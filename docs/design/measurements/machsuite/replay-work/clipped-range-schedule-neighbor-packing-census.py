"""Count pair and tail work when adjacent fixed-input visits reuse one packed span."""
from itertools import product
from pathlib import Path

from recover_workers import read, write


def schedule(centers, neighbors, admit_pack):
    paired = scalar = packed_members = packs = reached_ranges = 0
    for current, points in centers.items():
        ranges = [tuple(r) for r in neighbors[current] if r]
        members = tuple(q for r in ranges for q in r)
        use = admit_pack(len(points), len(members))
        if use:
            packs += 1
            packed_members += len(members)
        for ordinal, point in enumerate(points):
            spans = [members] if use and ordinal > 0 else ranges
            reached_ranges += len(spans)
            for span in spans:
                pos = 0
                while pos < len(span):
                    if pos + 1 < len(span) and all(
                        position[point] != position[q] for q in span[pos:pos + 2]
                    ):
                        paired += 1
                        pos += 2
                    else:
                        scalar += 1
                        pos += 1
    return dict(pairs=paired, scalar=scalar, packed_members=packed_members, packs=packs,
                reached_ranges=reached_ranges, interactions=2 * paired + scalar)


output = {}
for size in ('small', 'stock', 'large'):
    inputs = read(Path('cases', 'md-grid', size, 'typed-fixture.json'))['inputs']
    counts = inputs['counts']['values']
    position = inputs['xs']['values']
    length = len(position)
    width = round(len(counts) ** (1 / 3))
    stride, rem = divmod(length, len(counts))
    assert width ** 3 == len(counts) and rem == 0
    centers = {
        center: range(i * stride, i * stride + counts[i])
        for i, center in enumerate(product(range(width), repeat=3))
    }
    neighbors = {
        center: [centers[q] for q in product(*(
            range(max(x - 1, 0), min(x + 2, width)) for x in center
        ))]
        for center in centers
    }
    baseline = schedule(centers, neighbors, lambda points, members: False)
    trials = {
        str(n): schedule(centers, neighbors,
                         lambda points, members: points >= n and 0 < members <= 27 * stride)
        for n in (2, 3, 4)
    }
    assert all(t['interactions'] == baseline['interactions'] for t in trials.values())
    output[size] = dict(baseline=baseline, when_at_least=trials)
write(Path('clipped-range-schedule-neighbor-packing-census.json'), output)
