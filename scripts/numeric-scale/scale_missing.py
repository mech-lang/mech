"""Fill previously unmeasured boundaries once, on the exact published executables."""
import argparse
import fcntl
from pathlib import Path

import scale_run as runner
from scale_progress import applications, baseline, capture, render, unpack
from scale_run import CACHE, LANES, SEED, check, h, read, sha


def missing(args):
    previous, values = baseline()
    for folder in args.previous:
        previous, _ = render(unpack(folder/'observations.json.gz'), previous, values)
    check(applications(capture([args.build])) == previous, 'changed compiled application')
    index = read(args.build/'index.json')
    pending = sorted((s, n, lane) for (s, n), lanes in values.items()
                     for lane in LANES if lane not in lanes)
    check(pending, 'nothing missing')
    plan = dict(revision=args.revision, seed=SEED, blocks=0, timeout=None, cache=CACHE,
                build=index, missing=[list(key) for key in pending],
                verifier=sha(args.verifier), runner=sha(Path(runner.__file__)),
                controller=sha(Path(__file__)))
    path = args.out/'plan.json'
    if path.exists():
        check(read(path) == plan, 'changed inputs or recipe')
    else:
        check(not (args.out/'events.jsonl').exists(), 'missing original plan')
        h['write'](path, plan)
    print('Missing boundaries', pending, flush=True)
    original = runner.schedule

    def schedule(plan):
        for job in original(plan):
            _, _, item, lane, _ = job
            if (item['size'], item['name'], lane) in pending:
                yield job

    runner.TIMEOUT = None
    runner.schedule = schedule
    try:
        runner.run(args, plan)
    finally:
        runner.schedule = original


if __name__ == '__main__':
    p = argparse.ArgumentParser()
    for key in ('build', 'out', 'verifier'):
        p.add_argument('--'+key, type=Path, required=True)
    p.add_argument('--revision', required=True)
    p.add_argument('--previous', action='append', type=Path, required=True)
    args = p.parse_args()
    args.out.mkdir(exist_ok=True, parents=True)
    with (args.out/'lock').open('a') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        missing(args)
