"""Retain non-identical C and Mech values for independent numerical verification."""
import argparse
import base64
import hashlib
import math
from pathlib import Path
import struct
import tempfile

import scale_run as run
from scale_run import check, h, launch, read, sample, sha


def verify(record, shapes, outputs):
    """Replay check_stream.rs on the exact live-outs, including all dimensions."""
    raw = {k: base64.b64decode(record['bytes'][k], validate=True) for k in ('C', 'Mech')}
    for actor, buf in raw.items():
        expected = outputs['C' if actor == 'C' else 'after']
        check(hashlib.sha256(buf).hexdigest() == expected, 'live-out digest')
    words = iter(raw['Mech'].split())
    control = iter(struct.iter_unpack('<d', raw['C']))
    count, different, worst = 0, 0, 0.0
    for rows, cols in shapes:
        check([int(next(words)), int(next(words))] == [rows, cols], 'live-out dimensions')
        for _ in range(rows*cols):
            (expected,) = next(control)
            actual = float(next(words))
            error = abs(actual-expected)
            check(math.isfinite(expected) and math.isfinite(actual) and
                  error <= max(1e-9, 1e-10 * max(abs(expected), abs(actual))), ('cell', count))
            different += struct.pack('<d', actual) != struct.pack('<d', expected)
            worst = max(worst, error)
            count += 1
    check(count and next(words, None) is None and next(control, None) is None, 'live-out length')
    return dict(cells=count, unequal_bits=different, max_error=worst)


def capture(build, groups):
    # Separate correctness-only invocations. Preserve their clock records
    # outside the timing plan and never use them in performance statistics.
    results = {}
    run.TIMEOUT = None
    for group in groups:
        plan = read(group/'plan.json')
        for case in plan['builds']['after']['cases']:
            key = case['app']
            if key in results:
                continue
            folder = build/case['size']/case['name']
            rec = dict(id=case['size']+'/'+case['name'], seconds={}, outputs={})
            with tempfile.TemporaryDirectory() as tmp:
                scratch = Path(tmp)
                check(sha(folder/'entry') == case['entry'], 'changed reference')
                launch([folder/'entry', 'inputs'], folder, scratch/'input')
                rec['input'] = sha(scratch/'input')
                sample(folder, scratch, case, 'entry', ['C', 'Mech'], rec)
                rec['bytes'] = {k: base64.b64encode((scratch/k).read_bytes()).decode('ascii')
                                for k in ('C', 'Mech')}
                rec['validation'] = verify(rec, case['shapes'], dict(C=rec['outputs']['C'],
                                                                    after=rec['outputs']['Mech']))
                results[key] = rec
    return results


if __name__ == '__main__':
    p = argparse.ArgumentParser()
    p.add_argument('build', type=Path)
    p.add_argument('out', type=Path)
    p.add_argument('groups', type=Path, nargs='+')
    args = p.parse_args()
    h['write'](args.out, capture(args.build, args.groups))
