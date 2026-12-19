"""Run only the initial coverage pass of the frozen full-size schedule."""
import argparse
import fcntl
from itertools import takewhile
from pathlib import Path

from scale_run import check, h, plan_for, read, run, schedule, sha


def coverage(plan):
    # schedule() always emits one coverage pass, followed by the requested
    # balanced blocks. With zero follow-up blocks the prefix is the entire job.
    once = dict(plan, blocks=0)
    prefix = takewhile(lambda x: x[:2]==(0,0), schedule(plan))
    check(list(schedule(once))==list(prefix), 'coverage no longer matches the original schedule')
    return once


def main():
    ap = argparse.ArgumentParser()
    for key in ('build','out','verifier'):
        ap.add_argument('--'+key, type=Path, required=True)
    args = ap.parse_args()
    args.out.mkdir(exist_ok=True, parents=True)
    with (args.out/'lock').open('a') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        plan = plan_for(args)
        manifest = args.out/'plan.json'
        if manifest.exists():
            check(read(manifest)==plan, 'frozen inputs changed')
        else:
            check(not (args.out/'events.jsonl').exists(), 'missing plan')
            h['write'](manifest,plan)
        scope = dict(mode='coverage',pairs_per_boundary=1,follow_up_blocks=0,
                     controller=sha(Path(__file__)))
        path = args.out/'scope.json'
        if path.exists():
            check(read(path)==scope,'coverage controller changed')
        else:
            h['write'](path,scope)
        run(args,coverage(plan))


if __name__=='__main__':
    main()
