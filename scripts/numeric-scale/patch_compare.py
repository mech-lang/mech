"""Compare three successive public compiler builds, with shorter rosters at scale."""
import argparse
import json
from pathlib import Path
import tempfile
import time

import scale_run as run
from row_report import AFTER as ROWS
from scale_run import CACHE, LANES, REVISION, check, h, launch, log_event, read, sample, sha, validate


def roster(size):
    if size=='extralarge':
        return ['C','patches'],1
    if size=='large':
        return ['rows','C','patches'],1
    return ['original','rows','C','patches'],4


def schedule(size):
    actors,repeats = roster(size)
    for i in range(repeats):
        rotated = actors[i:]+actors[:i]
        for lane in LANES if i%2==0 else reversed(LANES):
            yield f'{size}/{i}/{lane}',lane,rotated if lane=='entry' else rotated[::-1]


def compare(args):
    run.TIMEOUT = None
    args.out.mkdir(parents=True,exist_ok=False)
    folders = {key:getattr(args,key) for key in ('original','rows','patches')}
    builds = {a:read(f/'index.json') for a,f in folders.items()}
    h['write'](args.out/'plan.json',dict(revisions=dict(original=REVISION,rows=ROWS,patches=args.revision),
              builds=builds,verifier=sha(args.verifier),cache=CACHE,sizes=args.size,name=args.name))
    journal = args.out/'events.jsonl'
    for size in args.size:
        records = {key:next(r for r in builds[key]['cases'] if (r['name'],r['size'])==(args.name,size))
                   for key in roster(size)[0] if key!='C'}
        dirs = {key:folders[key]/size/args.name for key in records}
        current = records['patches']
        for row in records.values():
            for key in ('entry','whole','host','binding','source','config','flags','shapes','cells'):
                check(row[key]==current[key],('changed control',key))
        with tempfile.TemporaryDirectory(dir=args.out) as d:
            tmp = Path(d)
            check(sha(dirs['patches']/'entry')==current['entry'],'changed input generator')
            launch([dirs['patches']/'entry','inputs'],dirs['patches'],tmp/'input')
            known = None
            for ident,lane,order in schedule(size):
                event = dict(id=ident,lane=lane,order=order,started=time.time(),size=size,
                             seconds={},outputs={},input=sha(tmp/'input'))
                log_event(journal,dict(id=ident,order=order,status='start'))
                try:
                    for actor in order:
                        key = 'patches' if actor=='C' else actor
                        kind = 'C' if actor=='C' else 'Mech'
                        row = dict(id=ident+'/'+actor,seconds={},outputs={})
                        sample(dirs[key],tmp,records[key],lane,[kind],row)
                        event['seconds'][actor] = row['seconds'][kind]
                        event['outputs'][actor] = row['outputs'][kind]
                    outputs = event['outputs']
                    check(all(outputs[k]==outputs['patches'] for k in records),'changed live-out')
                    pair = dict(input=event['input'],outputs={'C':outputs['C'],'Mech':outputs['patches']})
                    event['validation'] = validate(args.verifier,tmp,current,pair,known)
                    check(not event['validation']['unequal_bits'],'not bit exact')
                    known = dict(**pair,validation=event['validation'])
                    event['status']='ok'
                except Exception as exc:
                    event.update(status='failed',error=str(exc))
                    raise
                finally:
                    log_event(journal,dict(**event,finished=time.time()))
                t = event['seconds']
                print(ident,{a:round(t[a]/t['C'],4) for a in t},flush=True)


if __name__=='__main__':
    p=argparse.ArgumentParser()
    for k in ('original','rows','patches','verifier','out'):
        p.add_argument('--'+k,type=Path,required=True)
    p.add_argument('--name',required=True)
    p.add_argument('--revision',required=True)
    p.add_argument('--size',action='append',required=True)
    compare(p.parse_args())
