"""One frozen matched comparison, with shared launches for unchanged objects and bindings."""
from pathlib import Path
import argparse, gzip, json, platform, random, runpy, subprocess
from qualify import h, root, source, check, digest, read, write
campaign=runpy.run_path(str(root/'scripts/numeric-transfer/campaign.py'))
LANES=campaign['LANES']
public=campaign['public']
SEED=687311
BEFORE='aa64cf88d49ad98f6de77fc01eb8eb4acd4fb6bc'


def prior(args, name):
    if args.reference:
        return args.reference/name,read(args.reference/name/'receipt.json')
    if args.data:
        r=read(args.data/'small.json')[name]
        return args.data/name/'original',dict(object=r['original'],calls=r['workers'])
    r=read(args.mini/name/'receipt.json')['enabled']['original']
    return args.mini/r['worker'],r


def jobs(args):
    index=read((args.data/'c.json') if args.data else (args.controls/'index.json'))
    qualified=read(args.candidate/'qualified.json')
    for name,now in qualified.items():
        if args.names and name not in args.names: continue
        if 'failure' in now: continue
        path,case,shapes=source(args.data,name)
        old,prev=prior(args,name)
        if 'failure' in prev: continue
        for lane in LANES:
            if args.data:
                item=index[name]
                control=([args.data/name/lane,'1' if lane=='entry' else 'whole'],item[lane],item['calls'])
            else:
                control=campaign['c_worker'](lane,index['cases'][name])
            actors={'C':control}
            refs,objs,bindings={}, {},{}
            for label,base,rec,cli in [('before',old,prev,args.old_public),('after',args.candidate/name,now,args.new_public)]:
                receipt=rec['calls'][lane]
                check(receipt['liveout_sha256']==prev['calls'][lane]['liveout_sha256'],(name,'liveout changed'))
                check(receipt['shapes']==shapes,(name,'shape changed'))
                objs[label]=rec['object']
                check(digest(base/'entry.o')==objs[label],name)
                if cli:
                    folder=cli/name
                    meta=read(cli/'public.json')[name]
                    check(meta['object']==objs[label] and digest(folder/'values.txt')==meta['input'] and
                          meta[lane]==receipt['liveout_sha256'],name)
                    bindings[label]=[meta['input'],meta['executable']]
                    worker=([folder/'app'],meta['executable'],receipt)
                else:
                    bindings[label]=digest(base/'packets.rs')
                    worker=campaign['actor'](base,receipt,lane)
                if label=='after' and objs[label]==objs['before'] and bindings[label]==bindings['before']:
                    refs[label]='before'
                else:
                    if label=='after' and actors['before'][1]==worker[1]:
                        refs[label]='before'
                    else:
                        refs[label]=label
                        actors[label]=worker
            yield (name,lane),case,actors,dict(objects=objs,source=digest(path),bindings=bindings,refs=refs,
                expected=receipt['liveout_sha256'],hashes={k:v[1] for k,v in actors.items()},orders=[],observations=[])


def archive(path,payload):
    path.write_bytes(gzip.compress(json.dumps(payload,sort_keys=True,allow_nan=False,separators=(',',':')).encode(),mtime=0))


def measure(args):
    args.out.mkdir(parents=True,exist_ok=False)
    check(bool(args.old_public)==bool(args.new_public),'public comparison requires both arms')
    check(len(args.revision)==40 and args.revision.isalnum(),'use frozen SHA')
    actual={}; keys=[]; runs={}
    for key,case,actors,r in jobs(args):
        name,lane=key
        for cmd,sha,_ in actors.values(): check(digest(cmd[0])==sha,(name,'hash changed'))
        actual.setdefault(name,{})[lane]=r
        keys.append(key)
        runs[key]=(case,actors,r)
    check(keys and (not args.names or set(actual)==set(args.names)),'incomplete measurement')
    plan=dict(seed=SEED,blocks=24,draws=5000,before=args.previous,revision=args.revision,
        label=args.label,host='cli' if args.old_public else 'qualification',
        system=platform.mac_ver()[0],machine=platform.machine(),
        clang=subprocess.check_output(['clang','--version'],text=True).splitlines()[0])
    rng=random.Random(SEED)
    write(args.out/'plan.json',plan)
    for i in range(plan['blocks']):
        rng.shuffle(keys)
        for key in keys:
            case,actors,rec=runs[key]
            role=list(actors)
            rng.shuffle(role)
            orders=[role[k:]+role[:k] for k in range(len(role))]
            rng.shuffle(orders)
            samples={k:[] for k in actors}
            for rotation in orders:
                for label in rotation:
                    pin=actors[label]
                    if args.old_public and label!='C':
                        actual_bits,secs=public['execute'](pin[0][0].parent,key[1],case,pin[2]['shapes'])
                        check(actual_bits==rec['expected'],key)
                    else:
                        secs=campaign['bench']['sample'](label,key[1],pin,case['expected'])
                    samples[label].append(secs)
            rec['orders'].append(orders)
            rec['observations'].append(samples)
        write(args.out/'samples.json',actual)
        print(args.label,i+1,flush=True)
    for _,actors,_ in runs.values():
        for cmd,sha,_ in actors.values(): check(digest(cmd[0])==sha,'executable changed')
    data=dict(plan=plan,observations={args.label:actual})
    data['statistics']=campaign['analyze'](data['observations'])
    archive(args.out/'run.json.gz',data)
    write(args.out/'stats.json',data['statistics'][args.label])


def verify(path):
    data=json.loads(gzip.decompress(path.read_bytes()))
    p=data['plan']
    check([p['seed'],p['blocks'],p['draws']]==[SEED,24,5000],'wrong protocol')
    check(campaign['analyze'](data['observations'])==data['statistics'],'different results')
    return data


if __name__=='__main__':
    ap=argparse.ArgumentParser()
    for key in ('data','controls','mini','candidate','reference','old-public','new-public','out','verify'):
        ap.add_argument('--'+key,type=Path)
    ap.add_argument('--revision')
    ap.add_argument('--previous',default=BEFORE)
    ap.add_argument('--label')
    ap.add_argument('names',nargs='*')
    args=ap.parse_args()
    if args.verify: verify(args.verify)
    else: measure(args)
