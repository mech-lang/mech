"""Verify the linked workers and reproduce the attribution from observations."""
from collections import Counter
from hashlib import sha256
from itertools import permutations
import json
from pathlib import Path
import random
from statistics import median
import tarfile

HERE = Path(__file__).resolve().parent
identity = json.loads((HERE / "actors.json").read_text())
with tarfile.open(HERE / "actors.tar.gz", "r:gz") as archive:
    fingerprints = {**identity["binaries"], "entry.o": identity["object_sha256"]}
    assert set(archive.getnames()) == set(fingerprints)
    for name, fingerprint in fingerprints.items():
        assert sha256(archive.extractfile(name).read()).hexdigest() == fingerprint

records = [json.loads(line) for line in (HERE / "observations.jsonl").read_text().splitlines()]
assert [row["block"] for row in records] == list(range(48))
schedule = list(permutations(identity["binaries"])) * 2
rng = random.Random("mvt-ordinary-projection-baseline-attribution")
rng.shuffle(schedule)
assert schedule == [tuple(row["sequence"]) for row in records]
assert Counter(schedule).values() and set(Counter(schedule).values()) == {2}

def estimate(blocks):
    def med(role, phase):
        return median(row["phases_ns"][role][phase] for row in blocks)
    c = med("c", "total")
    ordinary = med("normal", "total")
    counts = {phase + "_over_C": med("marked", phase) / c for phase in (
        "binding", "admission", "allocation", "numerical", "publication", "cleanup")}
    return {"normal_over_C": ordinary / c,
            "linked_probe_off_over_normal": med("uncounted", "total") / ordinary,
            "marked_over_normal": med("marked", "total") / ordinary, **counts}

observed = estimate(records)
resampled = [estimate([rng.choice(records) for row in records]) for _ in range(6000)]
report = {label: {"ratio": value,
                  "interval95": [sorted(trial[label] for trial in resampled)[i] for i in (149, 5849)]}
          for label, value in observed.items()}
assert report == json.loads((HERE / "attribution.json").read_text())
print("Verified four actor hashes, the selected Object and all nine estimates from 48 balanced blocks.")
