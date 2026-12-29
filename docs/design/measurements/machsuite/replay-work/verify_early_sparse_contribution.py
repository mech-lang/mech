"""Verify the first ordered contribution precedes the second pair guard."""
from pathlib import Path
import sys

from recover_workers import read, write


def branch_to_add(prefix):
    return (prefix["add"][0] - prefix["guards"][0]["branch"]) // 4


[stem, previous_split] = sys.argv[1:]
proof = Path(stem + "-proof")
candidate = read(proof / "emitted.json")
earlier = read(Path(previous_split + "-proof/emitted.json"))
records = {}
for case, row in sorted(candidate.items()):
    accepted, split = (row["prefix"][role] for role in ("A", "B"))
    old = earlier[case]["prefix"]["B"]
    first_guard, second_guard = (guard["branch"] for guard in split["guards"])
    g0, g1, g2, g3 = split["gathers"]
    m0, m1 = split["multiply"]
    a0, a1 = split["add"]
    assert first_guard < g0 < g1 < m0 < a0 < second_guard < g2 < g3 < m1 < a1, (case, split)
    assert old["guards"][1]["branch"] < old["multiply"][0]
    assert accepted["reaches"] == split["reaches"] == old["reaches"]
    assert a0 < accepted["add"][0]
    gap = {"accepted": branch_to_add(accepted), "previous_split": branch_to_add(old),
           "candidate": branch_to_add(split)}
    records[case] = dict(
        reaches=split["reaches"], candidate_prefix=split, accepted_prefix=accepted,
        previous_split_prefix=old, branch_to_first_add_instructions=gap,
        leaf_words=row["leaf_words"], counted_work=row["counts"],
    )
    print(case, split["reaches"], gap)
write(proof / "first-contribution.json", records)
