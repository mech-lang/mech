"""Check fixed-price lower bounds against the implementation table and an independent DP."""
import itertools
from pathlib import Path
import random
import re


def require(condition, detail):
    if not condition:
        raise AssertionError(detail)


def prices(source):
    line, = (s for s in source.splitlines() if s.startswith('deflate-fixed-packed-price :='))
    values = list(map(int, re.findall(r'(\d+)u32', line)))
    require(len(values) == 547 and all(v % 16 == 0 for v in values), 'fixed price table')
    return [v // 16 for v in values]


def path(cost, data, groups):
    # Reverse shortest path. All available lengths for each offset,
    # including truncated candidates and overlaps from different positions.
    d = [0] * len(data) + [7]
    for i in reversed(range(len(data))):
        best = cost[259 + data[i]] + d[i + 1]
        for maximum, slot in groups[i]:
            for length in range(3, min(maximum, len(data) - i) + 1):
                best = min(best, cost[length] + cost[515 + slot] + d[i + length])
        d[i] = best
    return d[0]


def bound(n, extra, threes, fours):
    unknown = extra - threes - fours
    if unknown < 0:
        return 0
    return max(0, 8*n + 7 - 12*threes - 20*fours - 2052*unknown)


def test_fixed_floor(file=Path(__file__).parents[1]/'mechdeflate.mec'):
    cost = prices(file.read_text())
    require(min(cost[259:515]) == 8, 'literal lower bound')
    for m in range(3, 259):
        for slot in range(32):
            price = min(cost[3:m + 1]) + cost[515 + slot]
            require(price >= 12, (m, slot, price))
    checked = 0
    def check(data, groups):
        nonlocal checked
        # Use every observed maximum of 3 or 4, even overlaps. Any subset
        # may instead be unobserved. That increases the savings allowance.
        threes = fours = extra = 0
        for records in groups:
            extra += len(records)
            maximum = max((length for length, _ in records), default=0)
            threes += maximum == 3
            fours += maximum == 4
        lower = bound(len(data), extra, threes, fours)
        require(bound(len(data), extra, 0, 0) <= lower, 'unsampled')
        require(bound(len(data), extra, extra + 1, 0) == 0, 'inconsistent')
        actual = path(cost, data, groups)
        require(lower <= actual, (data, groups, actual, lower))
        for candidate in (lower - 1, lower, lower + 1):
            if 0 <= candidate < lower:
                require(candidate < actual, (candidate, lower, actual))
        checked += 1
    choices = [(), ((3, 0),), ((4, 29),), ((3, 5), (5, 0))]
    for n in range(8):
        for gs in itertools.product(choices, repeat=n):
            check([0, 144] * (n // 2) + [0] * (n % 2), gs)
    rng = random.Random(0x1951)
    for _ in range(500):
        n = rng.randint(3, 536)
        gs = [[] for _ in range(n)]
        for _ in range(rng.randrange(n // 5 + 1)):
            gs[rng.randrange(n)].append((rng.randint(3, 258), rng.randrange(30)))
        check(rng.randbytes(n), gs)
    # Ensure the lower bound is active on realistic sparse inputs.
    for n in (513, 4097, 9999, 10000):
        groups = [()] * n
        groups[0] = ((3, 0),)
        groups[4] = ((4, 2),)
        groups[10] = ((258, 29),)
        require(0 < bound(n, 3, 1, 1) < 8*n, 'sparse')
        check(bytes(n), groups)
    print('8192 price checks and', checked, 'cache comparisons passed')


if __name__ == '__main__':
    import sys
    test_fixed_floor(*(Path(a) for a in sys.argv[1:]))
