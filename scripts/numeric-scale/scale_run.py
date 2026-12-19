"""Serial, resumable, balanced Mech vs strict C measurements on the frozen build."""
import argparse
import fcntl
import hashlib
import json
import math
import os
from pathlib import Path
import platform
import random
import subprocess
import tempfile
import time

from scale_build import DATASETS, HERE, check, h, mini, read
from paired import SEED

REVISION = 'd0c20f72e79212a74fe60eca3baed7c38b971f12'
LANES = ('entry', 'whole')
ACTORS = ('C', 'Mech')
BLOCKS = 24
TIMEOUT = 900
CACHE = 32770 * 1024


def sha(path, offset=0, length=None):
    with path.open('rb') as f:
        f.seek(offset)
        if length is None:
            return hashlib.file_digest(f, 'sha256').hexdigest()
        result = hashlib.sha256()
        while length:
            block = f.read(min(length, 1024*1024))
            check(block, 'short read')
            result.update(block)
            length -= len(block)
        return result.hexdigest()


def plan_for(args):
    index = read(args.build/'index.json')
    keys = [(r['size'], r['name']) for r in index['cases']]
    check(keys == [(s,n) for s in DATASETS for n in mini], 'incomplete build manifest')
    return dict(revision=REVISION, machine=platform.machine(), system=platform.mac_ver()[0],
                seed=SEED, blocks=BLOCKS, draws=5000, timeout=TIMEOUT, cache=CACHE, build=index,
                verifier=sha(args.verifier), scripts={n:sha(HERE/n) for n in
                ('scale_build.py','scale_run.py','stream_preflight.py','check_stream.rs')})


def schedule(plan):
    """One observation of each lane first. Reverse order completes each paired block."""
    rng = random.Random(plan['seed'])
    cohorts = {}
    for r in plan['build']['cases']:
        if 'failure' not in r:
            cohorts.setdefault(r['size'], []).append(r)
    # Establish coverage before collecting the remaining matched repetitions.
    def passes():
        for size in cohorts:
            yield size, 0, 0
        for size in cohorts:
            for visit in range(1, 2 * plan['blocks']):
                yield size, visit // 2, visit % 2

    for size, block, rotation in passes():
        cases = cohorts[size]
        rows = list(cases)
        rng.shuffle(rows)
        if block == rotation == 0:
            # Small live-outs first on the coverage pass. Never use measured timing.
            rows.sort(key=lambda r: r['cells'])
        for r in rows:
            lanes = list(LANES)
            rng.shuffle(lanes)
            for lane in lanes:
                order = list(ACTORS)
                random.Random(f"{plan['seed']}/{size}/{r['name']}/{lane}/{block}").shuffle(order)
                yield block, rotation, r, lane, order[::-1] if rotation else order


def log_event(path, event):
    with path.open('a') as f:
        f.write(json.dumps(event, allow_nan=False, sort_keys=True) + '\n')
        f.flush()
        os.fsync(f.fileno())


def launch(cmd, folder, path):
    with path.open('wb') as output:
        cp = subprocess.run(cmd, cwd=folder, env=h['ENV'], stdout=output, stderr=subprocess.PIPE,
                            timeout=TIMEOUT, text=True)
    check(cp.returncode==0, f'exit {cp.returncode} {cp.stderr[-350:]}')
    return cp.stderr


def sample(folder, scratch, r, lane, order, row):
    cells = r['cells']
    for actor in order:
        print(row['id'], actor, flush=True)
        if actor == 'C':
            cmd = [folder/lane, '1' if lane=='entry' else 'whole']
            pin = r[lane]
        else:
            cmd = [folder/'app', scratch/'input', lane, str(CACHE)]
            pin = r['app']
        check(sha(cmd[0])==pin, 'binary changed')
        path = scratch/actor
        row['running'] = actor
        stderr = launch(cmd, folder, path)
        tag, sec = stderr.strip().split()
        check(tag == ('sample' if actor=='C' else lane) and 0 < float(sec) < math.inf, stderr[-400:])
        row['seconds'][actor] = float(sec)
        if actor == 'C':
            length = cells*8
            check(path.stat().st_size==length*(2 if lane=='whole' else 1), 'C output length')
            if lane == 'whole':
                check(sha(path,0,length)==sha(path,length), 'C warm result mismatch')
                # Warm and timed bytes are identical.
                with path.open('r+b') as f:
                    f.truncate(length)
        row['outputs'][actor] = sha(path)
        del row['running']
        check(sha(cmd[0])==pin, 'binary changed during execution')


def validate(verifier, scratch, r, row, known):
    keys = (row['input'], row['outputs'])
    if known:
        check(keys == (known['input'], known['outputs']), 'changed input or live-out')
        return known['validation']
    cmd = [verifier, scratch/'C', scratch/'Mech', *(f'{a}x{b}' for a,b in r['shapes'])]
    cp = subprocess.run(cmd, env=h['ENV'], capture_output=True, text=True, timeout=TIMEOUT)
    check(cp.returncode==0, cp.stderr[-450:])
    count, different, worst = cp.stdout.split()
    check(int(count)==r['cells'], 'validation length')
    return dict(cells=int(count), unequal_bits=int(different), max_error=float(worst))


def run(args, plan):
    journal = args.out/'events.jsonl'
    done, failed, known, pending = set(), set(), {}, set()
    if journal.exists():
        for line in journal.read_text().splitlines():
            item = json.loads(line)
            key = item['id']
            if item['status']=='start':
                pending.add(key)
            elif item['status']=='interrupted':
                pending.remove(key)
            else:
                pending.remove(key)
                done.add(key)
                if item['status']=='failed':
                    failed.add((item['size'],item['name'],item['lane']))
                else:
                    known[item['size'],item['name']] = item
    for key in sorted(pending):
        log_event(journal, dict(id=key, status='interrupted'))
    with tempfile.TemporaryDirectory(dir=args.out) as scratchdir:
        scratch = Path(scratchdir)
        active = None
        for block, rotation, r, lane, order in schedule(plan):
            size, name = r['size'], r['name']
            key = f'{block}/{rotation}/{size}/{name}/{lane}'
            if key in done or (size,name,lane) in failed:
                continue
            folder = args.build/size/name
            row = dict(id=key, size=size, name=name, lane=lane, block=block, rotation=rotation,
                       order=order, seconds={}, outputs={}, started=time.time())
            log_event(journal, dict(id=key,status='start',started=row['started']))
            try:
                if active != (size, name):
                    check(sha(folder/'entry')==r['entry'], 'input generator changed')
                    print(key, 'inputs', flush=True)
                    launch([folder/'entry', 'inputs'], folder, scratch/'input')
                    active = (size, name)
                row['input'] = sha(scratch/'input')
                sample(folder, scratch, r, lane, order, row)
                row['validation'] = validate(args.verifier, scratch, r, row, known.get(active))
                known[active] = row
                row['status'] = 'ok'
                print(key, '%.3fx' % (row['seconds']['Mech']/row['seconds']['C']), flush=True)
            except (ValueError, OSError, subprocess.TimeoutExpired) as e:
                row['status'] = 'failed'
                row['error'] = str(e).replace(str(folder),'CASE').replace(str(scratch),'SCRATCH')[-600:]
                failed.add((size,name,lane))
                print(key, 'failed', row['error'], flush=True)
            row['finished'] = time.time()
            log_event(journal, row)
            for actor in ACTORS:
                (scratch/actor).unlink(missing_ok=True)
    print('All scheduled measurements finished', flush=True)


def main():
    ap = argparse.ArgumentParser()
    for k in ['build', 'out', 'verifier']:
        ap.add_argument('--'+k, type=Path, required=True)
    args = ap.parse_args()
    args.out.mkdir(exist_ok=True, parents=True)
    with (args.out/'lock').open('a') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        plan = plan_for(args)
        manifest = args.out/'plan.json'
        if manifest.exists():
            check(plan == read(manifest), 'frozen inputs or script hashes changed')
        else:
            check(not (args.out/'events.jsonl').exists(), 'missing plan')
            h['write'](manifest, plan)
        run(args, plan)


if __name__ == '__main__':
    main()
