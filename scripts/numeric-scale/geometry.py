"""Independent reference sweeps across former storage and proof discontinuities."""
from pathlib import Path
import argparse, runpy
from inventory import inspect, root, h, check, write
gen=runpy.run_path(str(root/'scripts/numeric-transfer/generality.py'))
matrix,size,samples,bits=(gen[k] for k in ('matrix','size','samples','bits'))


def periodic(x,y,z,radius=1,deny=False,wrong_stride=False,literal=False):
    rows=x*y
    a,b=samples(rows*z),samples(rows*z,8)
    pitch=y-1 if wrong_stride else y
    inputs=dict(signal=matrix(a[:],z),memory=matrix(b[:],z),width=size(z),stride=size(pitch),cycles=size(2))
    t=f"[f64]:{rows},{z}"
    step=f"{y}u64" if literal else "h"
    bound=f"r <= {step} || r > {x-1}u64 * {step} || r % {step} == 0u64 || r % {step} == 1u64"
    cols=f"c <= {radius}u64 || c > {z-radius}u64" if radius>1 else "c == 1u64 || c == w"
    # Use the same FSM grammar as the earlier pitch test, with independent
    # physical dimensions, wide neighborhoods and a separate reference.
    src=gen['lattice'](5,False,True)[1]
    old=src.split("  [[((",1)[1].split(")?",1)[0]
    src=src.replace(old,f"{bound} || {cols}").replace("[f64]:20,7",t).replace("..=20u64","..="+str(rows)+"u64").replace("..=7u64","..="+str(z)+"u64")
    src=src.replace("r + h","r + "+step).replace("r - h","r - "+step)
    src=src.replace("a[r,c - 1u64]",f"{'old' if deny else 'a'}[r,c - {radius}u64]")
    for _ in range(2):
        for bank,out in [(a,b),(b,a)]:
            old=out[:]
            for i in range(pitch,(x-1)*pitch):
                if i%pitch in (0,pitch-1):
                    continue
                for j in range(radius,z-radius):
                    k=i*z+j
                    out[k]=0.5*bank[k]+0.125*(bank[k+pitch*z]-bank[k-pitch*z])+0.25*(old if deny else bank)[k-radius]
    return "windows",src,inputs,a,[[rows,z]]


def line(n):
    a,b=samples(n),samples(n,8)
    src=(root/h['FIXTURE']/'jacobi-1d.mec').read_text().replace(':30,1',f':{n},1').replace('..=30u64',f'..={n}u64')
    inputs=dict(A=matrix(a[:],1), B=matrix(b[:],1), n=size(n), tsteps=size(3))
    for _ in range(3):
        for src_bank,dst in [(a,b),(b,a)]:
            for i in range(1,n-1):
                dst[i]=0.33333*(src_bank[i-1]+src_bank[i]+src_bank[i+1])
    return 'stencil|fixed-windows',src,inputs,a,[[n,1]]


def examples():
    for n in (*range(29,37),63,64,65):
        yield f'line-{n}',True,line(n)
    for n in (63,64,65,90,91,120,127,128,129):
        yield f"contrast-{n}",True,gen['row_folds'](n,False)
    yield "cross-column",False,gen['row_folds'](65,True)
    for n in range(15,22):
        yield f"grid-{n}",True,periodic(n,n,n)
    yield "rectangular",True,periodic(23,19,24)
    yield "wide-literal",True,periodic(19,24,21,radius=2,literal=True)
    yield "cross-cell",False,periodic(8,7,11,deny=True)
    yield "pitch-guard",True,periodic(23,19,24,wrong_stride=True)


def run(args):
    validator=h['module'](root/'scripts/qualify-polybench-compact-call.py')
    results={}
    for label,admit,(marker,text,inputs,expected,shapes) in examples():
        if args.names and label not in args.names:
            continue
        dest=args.out/label
        dest.mkdir(parents=True,exist_ok=True)
        src=dest/'source.mec'
        src.write_text(text)
        case=dict(name=label,inputs=inputs,expected=expected)
        rec=results[label]=dict(marker=marker,admit=admit,expected=bits(expected))
        try:
            data=inspect(args.driver,dest,src,case)
            rec.update(data)
            placements=[m['placement'] for p in data['selected'] for m in p.get('direct_private_maps',[])]
            rec['selected_marker']=any(k in m for m in placements for k in marker.split('|'))
            m=h['read'](dest/'entry.metadata.json')
            packet=validator.packets(case,m,shapes)
            decoded=h['emit'](root,args.driver,dest/'decoded',src,case,'decoded')
            check(decoded['object_sha256']==data['object'] and validator.packets(case,decoded,shapes)==packet,'decoded mismatch')
            actual=h['qualify'](root,dest,case,shapes,packet,['entry','whole'])
            rec['actual']=actual
            out=h['run']([dest/'entry','check'],dest)
            rec['storage']=[list(map(int,l.split()[1:])) for l in out.splitlines() if l.startswith('storage ')]
            check(all(a['liveout_sha256']==rec['expected'] for a in actual.values()),'output disagreed')
            check(rec['selected_marker']==admit,'wrong proof decision')
            print(label,'OK',placements,flush=True)
        except Exception as e:
            rec['error']=str(e).replace(str(args.out),'OUT').replace(str(args.driver),'DRIVER').replace(str(root),'ROOT')[-900:]
            print(label,'FAIL',rec['error'][-240:],flush=True)
        write(args.out/'geometry.json',results)
    check(all('error' not in r for r in results.values()),'geometry failure')


if __name__=='__main__':
    ap=argparse.ArgumentParser()
    for k in ('driver','out'):
        ap.add_argument('--'+k,type=Path,required=True)
    ap.add_argument('names',nargs='*')
    run(ap.parse_args())
