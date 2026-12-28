"""Link existing strict-control cases to unobserved, re-decoded compact objects."""
from pathlib import Path
import argparse, concurrent.futures, json, runpy
from inventory import inspect, root, h, check, write, read, digest, fixtures
validator = h["module"](root/"scripts/qualify-polybench-compact-call.py")
mini = {c["name"]:c for c in read(fixtures/"cases.json")["cases"]}
shapes = read(fixtures/"training-experiments/r233-compact-polybench-qualification.json")["cases"]


def source(data,name):
    if data is None:
        src=fixtures/(name+'.mec')
        check(digest(src)==mini[name]["mech_sha256"],name)
        return src,mini[name],shapes[name]["output_shapes"]
    src=data/name/'input.mec'
    case=data/name/'case.json'
    index=read(data/'c.json')[name]
    check(digest(src)==index['source'] and digest(case)==index['payload'],name)
    return src,read(case),index["shapes"]


def build(args,name):
    folder=args.out/name
    rec={}
    try:
        src,case,dims=source(args.data,name)
        detail=inspect(args.driver,folder,src,case)
        rec.update(detail)
        meta=read(folder/"entry.metadata.json")
        packet=validator.packets(case,meta,dims)
        decoded=h['emit'](root,args.driver,folder/'decoded',src,case,'decoded')
        check(decoded['object_sha256']==rec['object'] and validator.packets(case,decoded,dims)==packet,'decoded mismatch')
        rec['calls']=h["qualify"](root,folder,case,dims,packet,["entry","whole"])
        rec['packet']=digest(folder/'packets.rs')
        out=h['run']([folder/'entry','check'],folder)
        rec['storage']=[list(map(int,l.split()[1:])) for l in out.splitlines() if l.startswith('storage ')]
        print(name,'pass',rec['storage'][-1:], [p.get('direct_private_maps') for p in rec['selected']],flush=True)
    except Exception as e:
        rec['failure']=str(e).replace(str(args.driver),'DRIVER').replace(str(args.out),'OUT').replace(str(root),'ROOT').replace(str(args.data) if args.data else 'UNUSED','DATA')[-900:]
        print(name,'FAIL',rec['failure'][-400:],flush=True)
    write(folder/'receipt.json',rec)
    return name,rec


if __name__=='__main__':
    ap=argparse.ArgumentParser()
    ap.add_argument('--driver',type=Path,required=True)
    ap.add_argument('--out',type=Path,required=True)
    ap.add_argument('--data',type=Path)
    ap.add_argument('--jobs',type=int,default=2)
    ap.add_argument('names',nargs='*')
    args=ap.parse_args()
    args.out.mkdir(parents=True,exist_ok=True)
    names=args.names or list(mini)
    for n in names:
        (args.out/n).mkdir(exist_ok=True)
    with concurrent.futures.ThreadPoolExecutor(args.jobs) as pool:
        results=dict(pool.map(lambda n:build(args,n),names))
    write(args.out/'qualified.json',results)
    check(all('failure' not in r for r in results.values()),"qualification failure")
