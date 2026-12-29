"""Compute how many pair admissions a bounded coordinate schedule can share."""
from itertools import product
from pathlib import Path

from recover_workers import read, write


def checked_pairs(span, coordinate, point):
    pos = tested = tails = 0
    while pos + 1 < len(span):
        tested += 1
        if all(coordinate[q] != coordinate[point] for q in span[pos:pos + 2]):
            pos += 2
        else:
            tails += 1
            pos += 1
    return tested, tails + len(span) - pos


result = {}
for size in ('small', 'stock', 'large'):
    inputs = read(Path('cases', 'md-grid', size, 'typed-fixture.json'))['inputs']
    counts, coordinate = (inputs[name]['values'] for name in ('counts', 'xs'))
    width = round(len(counts) ** (1/3))
    stride = len(coordinate) // len(counts)
    assert width ** 3 == len(counts) and width ** 3 * stride == len(coordinate)
    cells = {
        center: range(i * stride, i * stride + counts[i])
        for i, center in enumerate(product(range(width), repeat=3))
    }
    work = dict(single_pair_guards=0, batched_guards=0, fallback_pair_guards=0,
                approved_groups=0, failed_groups=0)
    for center, points in cells.items():
        choices = product(*(range(max(x-1,0),min(x+2,width)) for x in center))
        raw = [tuple(cells[q]) for q in choices if cells[q]]
        packed = tuple(q for members in raw for q in members)
        for step,point in enumerate(points):
            spans = [packed] if size != 'small' and step else raw
            for span in spans:
                work['single_pair_guards'] += checked_pairs(span, coordinate, point)[0]
                ends = len(span) // 8 * 8
                for first in range(0,ends,8):
                    group = span[first:first+8]
                    work['batched_guards'] += 1
                    if all(coordinate[q] != coordinate[point] for q in group):
                        work['approved_groups'] += 1
                    else:
                        work['failed_groups'] += 1
                        work['fallback_pair_guards'] += checked_pairs(group, coordinate, point)[0]
                work['fallback_pair_guards'] += checked_pairs(span[ends:], coordinate, point)[0]
    result[size] = work
    print(size,work)
write(Path('subdomain-neighbor-spans-batch-census.json'),result)
