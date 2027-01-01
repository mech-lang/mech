"""Uncapped entry-only survey. Keep completed pairs and defer interrupted work."""
import argparse
import fcntl
import json
from pathlib import Path
import tempfile
import time

import scale_run as runner
from scale_once import coverage
from scale_run import check, h, launch, log_event, plan_for, read, sample, schedule, sha, validate


def jobs(plan, screen):
    entries = [job for job in schedule(coverage(plan)) if job[3]=='entry']
    deferred = screen.get('deferred')
    return sorted(entries,key=lambda job: [job[2]['size'],job[2]['name']]==deferred)


def resume(args, plan):
    journal = args.out/'events.jsonl'
    events = [json.loads(row) for row in journal.read_text().splitlines()] if journal.exists() else []
    done = {e['id'] for e in events if e['status'] in ('failed','ok')}
    policy = args.out/'screen.json'
    if not policy.exists():
        deferred = None
        if events and events[-1]['status']=='start':
            key = events[-1]['id']
            deferred = key.split('/')[2:4]
            log_event(journal,dict(id=key,status='interrupted'))
            events.append(dict(id=key,status='interrupted'))
        h['write'](policy,dict(controller=sha(Path(__file__)),lane='entry',timeout=None,
                               prior_events=len(events),deferred=deferred))
    elif events and events[-1]['status']=='start':
        log_event(journal,dict(id=events[-1]['id'],status='interrupted'))
    scope = read(policy)
    check(scope['controller']==sha(Path(__file__)) and scope['timeout'] is None, 'policy changed')
    runner.TIMEOUT = None
    for b, i, r, lane, order in jobs(plan,scope):
        size, name = r['size'],r['name']
        key = f'{b}/{i}/{size}/{name}/{lane}'
        if key in done:
            continue
        folder = args.build/size/name
        row = dict(id=key,size=size,name=name,lane=lane,block=b,rotation=i,
                   order=order,seconds={},outputs={},started=time.time())
        log_event(journal,dict(id=key,status='start',started=row['started']))
        with tempfile.TemporaryDirectory(dir=args.out) as d:
            scratch = Path(d)
            try:
                check(sha(folder/'entry')==r['entry'],'input generator changed')
                print(key,'inputs',flush=True)
                launch([folder/'entry','inputs'],folder,scratch/'input')
                row['input'] = sha(scratch/'input')
                sample(folder,scratch,r,lane,order,row)
                row['validation'] = validate(args.verifier,scratch,r,row,None)
                row['status'] = 'ok'
                print(key,'%.3fx' % (row['seconds']['Mech']/row['seconds']['C']),flush=True)
            except (ValueError,OSError) as e:
                row.update(status='failed',error=str(e).replace(str(folder),'CASE').replace(d,'SCRATCH')[-600:])
                print(key,'failed',row['error'],flush=True)
            row['finished'] = time.time()
            log_event(journal,row)
    print('All scheduled measurements finished',flush=True)


if __name__=='__main__':
    ap = argparse.ArgumentParser()
    for key in ('build','out','verifier'):
        ap.add_argument('--'+key,type=Path,required=True)
    args = ap.parse_args()
    args.out.mkdir(exist_ok=True,parents=True)
    with (args.out/'lock').open('a') as lock:
        fcntl.flock(lock,fcntl.LOCK_EX|fcntl.LOCK_NB)
        manifest = args.out/'plan.json'
        plan = plan_for(args)
        if manifest.exists():
            check(read(manifest)==plan,'frozen inputs changed')
        else:
            check(not (args.out/'events.jsonl').exists(),'missing plan')
            h['write'](manifest,plan)
        resume(args,plan)
