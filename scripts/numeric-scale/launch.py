"""A diagnostic crossover of linked public executables and invocation paths.

Pass the executable explicitly to execve. The argument vector, working
directory and input file come from either qualified installation. Verify both
other cells of the crossing before measuring. Never substitute these observations
for the frozen comparisons.
"""
from pathlib import Path
from statistics import median
import argparse, gzip, json, math, random, re, struct, subprocess
from paired import check,digest,source,public,read,write,archive,LANES,h

LABELS=('old.old','new.old','old.new','new.new')
ROLES=('old','new')
BLOCKS=12


def linked_symbols(app):
    raw=app.read_bytes()
    check(raw[:4]==bytes.fromhex('cffaedfe'),'thin arm64 Mach-O required')
    off=32
    for _ in range(struct.unpack_from('<I',raw,16)[0]):
        tag,size=struct.unpack_from('<II',raw,off)
        if tag==0x19 and raw[off+8:off+24].rstrip(b'\0')==b'__TEXT':
            base,_,file_offset=struct.unpack_from('<QQQ',raw,off+24)
            break
        off+=size
    else: raise ValueError('missing text segment')
    table=h['run'](['nm','-n',app],app.parent)
    items=[(int(pc,16),sym) for pc,sym in re.findall(r'^([0-9a-f]+) [Tt] (\S+)$',table,re.M)]
    result={}
    for (pc,sym),(end,_) in zip(items,items[1:]):
        if not (sym.startswith('_mech_compact_') or sym.endswith(('mech_compact_app6invoke','mech_compact_app4main'))):
            continue
        if end<=pc: continue
        code=raw[file_offset+pc-base:file_offset+end-base]
        check(len(code)==end-pc,sym)
        import hashlib
        result[sym]=[pc-base,len(code),hashlib.sha256(code).hexdigest()]
    return result


def analyze(observations):
    rng=random.Random(70702)
    draws=[rng.choices(range(BLOCKS),k=BLOCKS) for i in range(5000)]
    result={}
    for name,lanes in observations.items():
        for lane,blocks in lanes.items():
            check(len(blocks)==BLOCKS,name)
            for b in blocks:
                check(len(b['orders'])==len(LABELS),name)
                for order in b['orders']+list(zip(*b['orders'],strict=True)):
                    check(sorted(order)==sorted(LABELS),name)
                for label in LABELS:
                    v=b['values'][label]
                    check(len(v)==4 and all(0<x<math.inf for x in v),name)
            def point(ii):
                a,b,c,d=[median(v for i in ii for v in blocks[i]['values'][label]) for label in LABELS]
                return (b/a,d/c,c/a,d/b,d/a)
            p=point(range(BLOCKS))
            metrics=('binary_on_old_path','binary_on_new_path','path_on_old_binary','path_on_new_binary','original_pair')
            row=result.setdefault(name,{}).setdefault(lane,{})
            for key,x,dist in zip(metrics,p,zip(*(point(ii) for ii in draws))):
                values=sorted(dist)
                row[key]=[x,values[124],values[4875]]
    return result


def run(a):
    args=a.work
    plan={}
    jobs=[]
    setups={}
    class Launcher:
        def run(self,argv,**kwargs):
            return subprocess.run(argv,executable=self.path,**kwargs)
    pinned=Launcher()
    # Limit the override to the diagnostic invocation of the public parser.
    public['execute'].__globals__['subprocess']=pinned
    for size in ('mini','small'):
        arms=dict(old=a.previous/'revised-cli' if size=='mini' else args/'old-public-small',new=args/('public-'+size))
        stats=read(args/f'timing-cli-{size}/stats.json')['cases']
        for n,lanes in stats.items():
            if not any(l['gain_pct'][2]<0 for l in lanes.values()) and not (size=='mini' and n=='syrk'): continue
            rec={k:read(d/'public.json')[n] for k,d in arms.items()}
            check(rec['old']['input']==rec['new']['input'],n)
            case_id=f'{size}/{n}'
            case,dims=source(a.previous/'small2' if size=='small' else None,n)[1:]
            record=plan[case_id]={}
            paths={k:d/n for k,d in arms.items()}
            for label,path in paths.items():
                item=rec[label]
                check(digest(path/'app')==item['executable'] and digest(path/'values.txt')==item['input'],n)
                record[label]=dict(exe=item['executable'],object=item['object'],input=item['input'],
                    executable_path_length=len(bytes(path/'app')),input_path_length=len(bytes(path/'values.txt')),
                    symbols=linked_symbols(path/'app'))
            for lane in LANES:
                check(rec['old'][lane]==rec['new'][lane],n)
                record['expected']=rec['old'][lane]
                jobs.append((case_id,lane))
                setups[case_id,lane]=(paths,case,dims,rec['old'][lane])
    def invoke(key,label):
        exe,path=label.split('.')
        paths,case,dims,expected=setups[key]
        pinned.path=paths[exe]/'app'
        actual,t=public['execute'](paths[path],key[1],case,dims)
        check(actual==expected,key)
        return t
    a.out.mkdir(parents=True,exist_ok=False)
    write(a.out/'plan.json',plan)
    for key in jobs:
        for label in LABELS: invoke(key,label)
    rng=random.Random(70701)
    data={n:{lane:[] for lane in LANES} for n in plan}
    for i in range(BLOCKS):
        rng.shuffle(jobs)
        for key in jobs:
            order=list(LABELS)
            rng.shuffle(order)
            rotations=[order[j:]+order[:j] for j in range(len(order))]
            rng.shuffle(rotations)
            samples={k:[] for k in order}
            for row in rotations:
                for label in row: samples[label].append(invoke(key,label))
            data[key[0]][key[1]].append(dict(orders=rotations,values=samples))
        write(a.out/'samples.json',data)
        print(i+1,flush=True)
    archive(a.archive,dict(plan=plan,seed=70701,blocks=BLOCKS,observations=data,statistics=analyze(data)))


if __name__=='__main__':
    ap=argparse.ArgumentParser()
    ap.add_argument('action',choices=['measure','verify'])
    for k in ('archive','work','previous','out'): ap.add_argument('--'+k,type=Path)
    args=ap.parse_args()
    if args.action=='measure': run(args)
    else:
        data=json.loads(gzip.decompress(args.archive.read_bytes()))
        check(data['statistics']==analyze(data['observations']),'inconsistent results')
