"""Relink measured narrow and wide objects at matched instruction offsets.

This diagnostic is supplementary to the unchanged official worker measurements.
It compares widths at two fixed placements without modifying an instruction of
either numerical input object. Padding sections are never executed.
"""
import argparse, gzip, json, math, random, shutil
from pathlib import Path
from statistics import median
from paired import archive, check, digest, h, read, write, campaign, LANES
from qualify import validator, mini
from launch import linked_symbols

ROLES=('before','after')
OFFSETS=(0x44400,0x44c00)
BLOCKS=12


def pad(folder,label,count):
    check(count>0 and count%4==0,count)
    name='_placement_'+label
    (folder/(label+'.s')).write_text(f'.text\n.globl {name}\n.no_dead_strip {name}\n{name}:\n.space {count},0\n')
    h['run'](['clang','-c',label+'.s','-o',label+'.o'],folder)


def locate(folder,lane):
    sym=linked_symbols(folder/lane)
    [entry]=[r for k,r in sym.items() if '_selected_' in k]
    return entry


def build(a):
    records=read(a.work/'timing-product-width/samples.json')
    a.out.mkdir(parents=True,exist_ok=False)
    plan={}
    for name,lanes in records.items():
        paths=dict(before=a.previous/'base'/name/'enabled/original',after=a.work/'rev-mini'/name)
        for host in ['packets.rs','main.rs','automatic.rs']:
            check(len({digest(p/host) for p in paths.values()})==1,host)
        for lane,record in lanes.items():
            cfg=['--cfg','automatic_storage'] if lane=='whole' else []
            positions={}
            plan.setdefault(name,{})[lane]=positions
            for role,src in paths.items():
                check(digest(src/lane)==record['hashes'][role],(name,lane,role))
                check(digest(src/'entry.o')==record['objects'][role],name)
                for target in OFFSETS:
                    label=f'{role}-{target:04x}'
                    path=a.out/name/lane/label
                    path.mkdir(parents=True)
                    for f in ['packets.rs','main.rs','automatic.rs','entry.o']: shutil.copyfile(src/f,path/f)
                    (path/'compact_runtime').symlink_to(validator.RUNTIME,target_is_directory=True)
                    trace=[]
                    pre=4096
                    for attempt in range(4):
                        pad(path,'before',pre)
                        pad(path,'after',65536-pre)
                        cmd=['rustc','--edition=2024','-C','opt-level=3','-C','panic=abort','-C','link-arg=before.o',
                            '-C','link-arg=entry.o','-C','link-arg=after.o',*cfg,'main.rs','-o',lane]
                        h['run'](validator.compact_runtime_link(cmd,path/'entry.o'),path)
                        row=locate(path,lane)
                        trace.append([pre,row[0]])
                        if row[0]==target: break
                        pre+=target-row[0]
                    check(row[0]==target,(name,lane,label,trace))
                    args=['whole','check'] if lane=='whole' else ['check']
                    actual=validator.validation(h['run']([path/lane,*args],path),len(mini[name]['expected']),False)['actual']
                    check(actual['liveout_sha256']==record['expected'],name)
                    positions[label]=dict(exe=digest(path/lane),packet=digest(path/'packets.rs'),object=digest(path/'entry.o'),
                        relink=trace,original=locate(src,lane),linked=row,expected=record['expected'],validation=actual)
                    print(name,lane,label,trace,flush=True)
                    write(a.out/'plan.json',plan)
            for target in OFFSETS:
                v=[positions[f'{role}-{target:04x}']['linked'][0] for role in ROLES]
                check(v[0]==v[1],(name,lane,'different image offsets',v))


def analyze(data):
    rng=random.Random(313371)
    draws=[rng.choices(range(BLOCKS),k=BLOCKS) for _ in range(5000)]
    table={}
    for n,lanes in data.items():
        for lane,blocks in lanes.items():
            check(len(blocks)==BLOCKS,lane)
            for b in blocks:
                k=sorted(b['samples'])
                check(len(k)==len(b['orders'])==4,n)
                for order in b['orders']+list(zip(*b['orders'],strict=True)):check(sorted(order)==k,n)
                for samples in b['samples'].values():check(len(samples)==4 and all(0<t<math.inf for t in samples),lane)
            report=table.setdefault(n,{}).setdefault(lane,{})
            for off in OFFSETS:
                def effect(idx):
                    before,after=[median(t for j in idx for t in blocks[j]['samples'][f'{arm}-{off:04x}']) for arm in ROLES]
                    return 100*(before/after-1)
                dist=sorted(effect(ii) for ii in draws)
                report[str(off)]=[effect(range(BLOCKS)),dist[124],dist[4875]]
    return table


def measure(a):
    plan=read(a.out/'plan.json')
    data={n:{l:[] for l in LANES} for n in plan}
    jobs=[]
    for n,lanes in plan.items():
        for l,r in lanes.items():
            check(len(r)==4 and all(r[f'{role}-{off:04x}']['linked'][0]==off for role in ROLES for off in OFFSETS),n)
            for off in OFFSETS:
                check(len({r[f'{role}-{off:04x}']['linked'][0] for role in ROLES})==1,'unmatched')
            for k,m in r.items(): check(digest(a.out/n/l/k/l)==m['exe'],n)
            jobs.append((n,l))
    check(not (a.out/'samples.json').exists(),'already measured')
    rng=random.Random(313370)
    for i in range(BLOCKS):
        rng.shuffle(jobs)
        for n,l in jobs:
            r=plan[n][l]
            order=list(r)
            rng.shuffle(order)
            rotations=[order[j:]+order[:j] for j in range(4)]
            rng.shuffle(rotations)
            samples={k:[] for k in r}
            for rotation in rotations:
                for k in rotation:
                    call=r[k]['validation']
                    pin=campaign['actor'](a.out/n/l/k,dict(call,worker_sha256=r[k]['exe']),l)
                    t=campaign['bench']['sample'](k,l,pin,mini[n]['expected'])
                    samples[k].append(t)
            data[n][l].append(dict(samples=samples,orders=rotations))
        write(a.out/'samples.json',data)
        print(i+1,flush=True)
    archive(a.archive,dict(plan=plan,observations=data,statistics=analyze(data),seed=313370,blocks=BLOCKS))


if __name__=='__main__':
    ap=argparse.ArgumentParser()
    ap.add_argument('action',choices=('build','measure','verify'))
    for field in ('work','previous','out','archive'):ap.add_argument('--'+field,type=Path)
    args=ap.parse_args()
    if args.action=='build': build(args)
    elif args.action=='measure': measure(args)
    else:
        d=json.loads(gzip.decompress(args.archive.read_bytes()))
        check(d['statistics']==analyze(d['observations']),'summary differs')
