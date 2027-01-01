"""Small matched comparisons and uncapped scale checks with the public binaries."""
import argparse
from pathlib import Path
import tempfile
import time

import scale_run as run
from scale_run import CACHE, LANES, check, launch, log_event, read, sample, sha, validate


def compare(args):
    run.TIMEOUT = None
    args.out.mkdir(parents=True, exist_ok=False)
    indices = {'after': args.after}
    if args.before:
        indices['before'] = args.before
    manifests = {actor: read(d/'index.json') for actor,d in indices.items()}
    plan = dict(revisions={'after':args.revision,'before':run.REVISION if args.before else None},
                builds=manifests, verifier=sha(args.verifier), cache=CACHE, repeats=args.repeats,
                sizes=args.size, lanes=LANES, name=args.name)
    run.h['write'](args.out/'plan.json',plan)
    for size in args.size:
        rows = {actor:next(r for r in build['cases'] if (r['size'],r['name'])==(size,args.name))
                for actor,build in manifests.items()}
        dirs = {actor:path/size/args.name for actor,path in indices.items()}
        current = rows['after']
        for row in rows.values():
            for key in ('entry','whole','host','binding','source','config','flags','shapes','cells'):
                check(row[key]==current[key], ('changed control',key,size))
        with tempfile.TemporaryDirectory(dir=args.out) as tmp:
            scratch = Path(tmp)
            check(sha(dirs['after']/'entry')==current['entry'],'input generator changed')
            launch([dirs['after']/'entry','inputs'],dirs['after'],scratch/'input')
            known = None
            for index in range(args.repeats):
                for lane in LANES if index%2==0 else reversed(LANES):
                    order = ['before','C','after'] if args.before else ['C','after']
                    if (index + LANES.index(lane)) % 2:
                        order.reverse()
                    event = dict(id=f'{size}/{index}/{lane}',size=size,iteration=index,lane=lane,
                                 order=order,input=sha(scratch/'input'),seconds={},outputs={},started=time.time())
                    journal = args.out/'events.jsonl'
                    log_event(journal,dict(id=event['id'],status='start',order=order))
                    try:
                        for actor in order:
                            key = 'after' if actor=='C' else actor
                            kind = 'C' if actor=='C' else 'Mech'
                            single = dict(id=event['id']+'/'+actor,seconds={},outputs={})
                            sample(dirs[key],scratch,rows[key],lane,[kind],single)
                            event['seconds'][actor] = single['seconds'][kind]
                            event['outputs'][actor] = single['outputs'][kind]
                        check(not args.before or event['outputs']['before']==event['outputs']['after'],
                              'Mech outputs differ')
                        pair = dict(input=event['input'],outputs={'C':event['outputs']['C'],
                                    'Mech':event['outputs']['after']})
                        event['validation'] = validate(args.verifier,scratch,current,pair,known)
                        if known is None:
                            known = dict(**pair,validation=event['validation'])
                        event['status'] = 'ok'
                    except Exception as error:
                        event.update(status='failed',error=str(error))
                        raise
                    finally:
                        log_event(journal,dict(**event,finished=time.time()))
                    times = event['seconds']
                    print(event['id'],{a:round(t/times['C'],4) for a,t in times.items()},
                          event['validation'],flush=True)


if __name__=='__main__':
    parser = argparse.ArgumentParser()
    for arg in ('before','after','verifier','out'):
        parser.add_argument('--'+arg,type=Path,required=arg!='before')
    parser.add_argument('--revision',required=True)
    parser.add_argument('--name',required=True)
    parser.add_argument('--size',action='append',required=True)
    parser.add_argument('--repeats',type=int,default=1)
    compare(parser.parse_args())
