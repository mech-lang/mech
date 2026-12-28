"""Paired execution of independent application sources through ordinary compact compilation."""
import argparse, math, random, runpy, subprocess
from pathlib import Path
from qualify import h,root,validator,read,write,digest,check,inspect
from geometry import bits
from paired import archive,campaign,LANES,SEED,BEFORE
tools=runpy.run_path(str(root/'scripts/numeric-transfer/compare.py'))
development=runpy.run_path(str(root/'scripts/numeric-transfer/applications.py'))


def cases(args):
    if args.external:
        return runpy.run_path(str(Path(__file__).with_name('external.py')))['cases'](args.external)
    return (case for case in development['cases']() if case['family']=='reduction')


def build(args):
    out=args.out
    out.mkdir(parents=True,exist_ok=False)
    records={}
    for case in cases(args):
        name=case['name']
        dest=out/name
        dest.mkdir()
        text=dest/'source.mec'
        text.write_text(case['mech'])
        record=records[name]=dict(source=digest(text),reference=case.get('reference'),shapes=case['shapes'],cells=len(case['expected']))
        try:
            record['C']=tools['control'](case,dest/'c')
            record['C_source']=digest(dest/'c/kernel.c')
        except Exception as e:
            record['control_failure']=str(e).replace(str(out),'OUT')[-500:]
            continue
        for role,driver in [('before',args.base),('after',args.driver)]:
            folder=dest/role
            try:
                item=record[role]=inspect(driver,folder,text,case)
                meta=read(folder/'entry.metadata.json')
                packet=validator.packets(case,meta,case['shapes'])
                dec=h['emit'](root,driver,folder/'decoded',text,case,'decoded')
                check(meta['object_sha256']==dec['object_sha256'] and validator.packets(case,dec,case['shapes'])==packet,'decode mismatch')
                item['calls']=h['qualify'](root,folder,case,case['shapes'],packet,LANES)
                item['packet']=digest(folder/'packets.rs')
                item['exact']=all(v['liveout_sha256']==bits(case['expected']) for v in item['calls'].values())
                check(item['exact'],'not bitwise identical to independent oracle')
                asm=subprocess.check_output(['otool','-tvV',folder/'entry.o'],text=True)
                item['packed_multiply']=asm.count('fmul.2d')
                print(name,role,item['object'][:10],item['packed_multiply'],flush=True)
            except Exception as e:
                record[role]=dict(failure=str(e).replace(str(out),'OUT').replace(str(driver),'DRIVER').replace(str(root),'ROOT')[-650:])
                print(name,role,record[role],flush=True)
        write(out/'plan.json',records)
    write(out/'plan.json',records)


def measure(args):
    out=args.out
    records=read(out/'plan.json')
    all_jobs={}
    actual={}
    for name,case in records.items():
        if 'control_failure' in case or any('failure' in case[r] for r in ['before','after']):
            continue
        for lane in LANES:
            commands={'C':([out/name/'c/worker',lane],case['C'])}
            row=actual.setdefault(name,{})[lane]=dict(refs={},orders=[],observations=[])
            for role in ['before','after']:
                arm=case[role]
                folder=out/name/role
                check(digest(folder/'entry.o')==arm['object'] and digest(folder/'packets.rs')==arm['packet'],role)
                if role=='after' and all(arm[k]==case['before'][k] for k in ('object','packet')):
                    row['refs'][role]='before'
                else:
                    commands[role]=campaign['actor'](folder,arm['calls'][lane],lane)[:2]
                    row['refs'][role]=role
            row['hashes']={k:v[1] for k,v in commands.items()}
            for cmd,sha in commands.values(): check(digest(cmd[0])==sha,'worker changed')
            all_jobs[name,lane]=(commands,row)
    keys=list(all_jobs)
    check(keys and not (out/'samples.json').exists(),'no cases or already measured')
    rng=random.Random(SEED)
    for i in range(24):
        rng.shuffle(keys)
        for name,lane in keys:
            case=records[name]
            commands,row=all_jobs[name,lane]
            roles=list(commands)
            rng.shuffle(roles)
            orders=[roles[k:]+roles[:k] for k in range(len(roles))]
            rng.shuffle(orders)
            samples={k:[] for k in roles}
            for order in orders:
                for role in order:
                    cmd=commands[role][0]
                    stdout=h['run'](cmd,cmd[0].parent)
                    if role=='C':
                        secs=int(stdout.strip())*1e-9
                    else:
                        result=validator.validation(stdout,case['cells'],True)['actual']
                        check(result['liveout_sha256']==case[role]['calls'][lane]['liveout_sha256'] and result['shapes']==case['shapes'],name)
                        secs=result['seconds']
                    check(0<secs<math.inf,'invalid duration')
                    samples[role].append(secs)
            row['orders'].append(orders)
            row['observations'].append(samples)
        write(out/'samples.json',actual)
        print(i+1,flush=True)
    data=dict(plan=dict(seed=SEED,blocks=24,draws=5000,revision=args.revision,before=BEFORE,
           flags=tools['FLAGS'],cases=records),observations={args.label:actual})
    data['statistics']=campaign['analyze'](data['observations'])
    write(out/'stats.json',data['statistics'][args.label])
    archive(out/'run.json.gz',data)


if __name__=='__main__':
    ap=argparse.ArgumentParser()
    ap.add_argument('action',choices=('build','measure'))
    for key in ('base','driver','external','out'):
        ap.add_argument('--'+key,type=Path)
    ap.add_argument('--revision')
    ap.add_argument('--label',default='interference')
    args=ap.parse_args()
    (build if args.action=='build' else measure)(args)
