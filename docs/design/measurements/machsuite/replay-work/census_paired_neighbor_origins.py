"""Count shared neighbor visits across independent origins in one checked domain."""
from itertools import product
from pathlib import Path
from recover_workers import digest, read, write

stem = "short-sparse-key-gate"
report = {}
for size in ("small", "stock", "large"):
    case = "md-grid/" + size
    fixture = Path("cases", case, "typed-fixture.json")
    data = read(fixture)["inputs"]
    counts = data["counts"]["values"]
    coordinate = data["xs"]["values"]
    rank = 3
    extent = round(len(counts) ** (1 / rank))
    stride = len(coordinate) // len(counts)
    assert extent**rank == len(counts) and len(coordinate) == len(counts) * stride
    assert max(counts) <= stride
    cells = {
        axis: range(index * stride, index * stride + count)
        for index, (axis, count) in enumerate(zip(product(range(extent), repeat=rank), counts, strict=True))
    }
    active_points = paired_points = old_visits = paired_range_visits = 0
    shared_neighbors = pair_guard_misses = 0
    for cell, points in cells.items():
        axes = [range(max(0, i - 1), min(i + 2, extent)) for i in cell]
        neighbors = [cells[neighbor] for neighbor in product(*axes) if cells[neighbor]]
        member_count = sum(map(len, neighbors))
        n = len(points)
        active_points += n
        paired_points += 2 * (n // 2)
        old_visits += member_count * n
        paired_range_visits += len(neighbors) * (n // 2)
        for a, b in zip(points[::2], points[1::2]):
            for span in neighbors:
                for neighbor in span:
                    if coordinate[a] != coordinate[neighbor] and coordinate[b] != coordinate[neighbor]:
                        shared_neighbors += 1
                    else:
                        pair_guard_misses += 1
    report[size] = dict(fixture_sha256=digest(fixture),
                        object_sha256=digest(Path(stem + "-qualified", case, "original/entry.o")),
                        active_points=active_points, paired_points=paired_points,
                        old_member_visits=old_visits,
                        paired_range_visits=paired_range_visits,
                        paired_guard_pass=shared_neighbors,
                        paired_guard_miss=pair_guard_misses,
                        modeled_member_visits_after=old_visits-shared_neighbors,
                        modeled_shared_coordinate_words=3*shared_neighbors)
    print(size, report[size])
write(Path(stem + "-paired-origin-census.json"), report)
