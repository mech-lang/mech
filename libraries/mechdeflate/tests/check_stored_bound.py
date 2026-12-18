"""Check every admissible integer frequency for the stored-block inequality."""


def require(condition, detail):
    if not condition:
        raise AssertionError(detail)


def pressure(q, frequency):
    # Exact units of 1/128 bit even at the DEFLATE maximum width of 15.
    return min(128 * frequency * d + (q << (15 - d)) for d in range(1, 16))


def loss(q, f):
    return 4 * max(f - q, 0) + max(2 * q - 4 * f, 0) + max(q - 4 * f, 0)


def test_stored_bound():
    frequencies = matches = 0
    # The first four precode entries can encode only zeros and repeats.
    # Direct lengths cost at least a bit, and a repeat costs at least three.
    require(3 + 5 + 5 + 4 + 3 * 5 + 256 // 2 == 160, "dynamic header")
    require(all(2 * price >= n for n, price in [(1, 1), (3, 3), (4, 3),
                                                (5, 3), (6, 3)]), "repeats")
    for q in range(8, 7 * 65535 // 1280 + 1):
        values = [0] + [pressure(q, f) for f in range(1, 2 * q + 1)]
        # This also covers removing an entire symbol, where the price is zero.
        for f in range(1, 2 * q):
            require((f + 1) * values[f] >= f * values[f + 1], ("concavity", q, f))
        minimum = (3 * q + 15) // 16
        for f in range(minimum, 2 * q + 1):
            require(128 * (8 * f + q) - values[f] == 32 * loss(q, f), ("loss", q, f))
            require(3 * values[f] <= 34 * 128 * f, ("removal", q, f))
            frequencies += 1
        for t in range(q // 8 + 1):
            require(10 + 112 * minimum - 27 * t >= 40, ("fixed", q, t))
            require(256 + 1 + (t > 0) - 3 * t // minimum >= 256, ("alphabet", q, t))
            require(values[1] >= 12 * 128, ("end", q))
            require(values[t] >= 12 * 128 * t, ("length", q, t))
            # At the admission threshold, scaled in quarter bits.
            budget = 528 - 84 * t
            if budget >= 0:
                require(4 * (160 + 12 - 21 * t) - budget >= 4 * 40, ("stored", t))
            matches += 1
    require(frequencies > 0 and matches > 0, "empty coverage")
    print(f"Checked {frequencies} frequencies and {matches} match bounds")


if __name__ == "__main__":
    test_stored_bound()
