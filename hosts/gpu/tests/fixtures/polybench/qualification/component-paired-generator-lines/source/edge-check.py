"""Strict differential tests for a closed row generator with arbitrary F64 samples."""
from pathlib import Path
import argparse
import hashlib
import json
import os
import shutil
import struct
import subprocess

HERE = Path(__file__).resolve().parent
def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def hexword(v):
    return struct.pack('>d', v).hex()

def generate(source,h,w,variant):
    body = source[source.index('#Causal'):source.index('coefficient :=')]
    body = body.replace('64,1',f'{w},1').replace('64,64',f'{h},{w}').replace('64u64',f'{w}u64')
    body = body.replace(f'| i <- 1u64..={w}u64]\'.',f'| i <- 1u64..={h}u64]\'.')
    if variant=='strided':
        assert h==w
        body=body.replace('#Anticausal([image[i,j]', '#Anticausal([image[j,i]')
    if variant=='subtract':
        body=body.replace(')) + (#Anticausal', ')) - (#Anticausal')
    invocation=f'filter-rows(frame<[f64]:{h},{w}>, p1<f64>, p2<f64>, p3<f64>, p4<f64>, q1<f64>, q2<f64>)'
    if variant == "divergent":
        body=body.replace("value := a1 * source[i] + a2 * xm1 + b1 * ym1 + b2 * ym2",
                          "raw := a1 * source[i] + a2 * xm1 + b1 * ym1 + b2 * ym2\n        value := (source[i] >= 0.0? | true => raw | false => 0.0 - raw)")
        assert "source[i] >= 0.0?" in body
    if variant == "prefix":
        body = body.replace(f":Sample([0.0 | i <- 1u64..={w}u64]', 1u64,", f":Sample([1.25 | i <- 1u64..={w}u64]', 2u64,")
    if variant == "read":
        body = body.replace(f"[0.0 | i <- 1u64..={w}u64]'", f"[1.25 | i <- 1u64..={w}u64]'")
        body = body.replace('b2 * ym2\n','b2 * ym2 + values[i]\n')
        body = body.replace('b2 * yp2\n','b2 * yp2 + values[i]\n')
    if variant == "same":
        # A successful scan keeps its first seed cell and reads the
        # still-initialized seed at each visited position.
        body = body.replace(
            f':Sample([0.0 | i <- 1u64..={w}u64]\x27, 1u64,',
            f':Sample([1.25 | i <- 1u64..={w}u64]\x27, 2u64,')
        body = body.replace(
            f':Sample([0.0 | i <- 1u64..={w}u64]\x27, {w}u64,',
            f':Sample([-0.75 | i <- 1u64..={w}u64]\x27, {w}u64,')
        body = body.replace('| i > 0u64 ->', '| i > 1u64 ->')
        body = body.replace('b2 * ym2\n','b2 * ym2 + values[i]\n')
        body = body.replace('b2 * yp2\n','b2 * yp2 + values[i]\n')
        assert body.count(' + values[i]') == 2
    if variant == "subtract":
        # Both children receive the same array. Their outputs must remain
        # independent even after the first recurrence has completed.
        args='a1<f64>, a2<f64>, a3<f64>, a4<f64>, b1<f64>, b2<f64>'
        body=body.replace(f'source<[f64]:{w},1>,',f'source<[f64]:{w},1>, seed<[f64]:{w},1>,')
        body=body.replace('#Causal(source, ', '#Causal(source, seed, ').replace('#Anticausal(source, ', '#Anticausal(source, seed, ')
        body=body.replace(f"[0.0 | i <- 1u64..={w}u64]'",'seed')
        before=body.index('filter-rows(')
        body=body[:before]+f"""pair(forward<[f64]:{w},1>, backward<[f64]:{w},1>, seed<[f64]:{w},1>, {args}) => <[f64]:{w},1> :=
  (#Causal(forward, seed, a1, a2, b1, b2)) - (#Anticausal(backward, seed, a3, a4, b1, b2)).
filter-rows(image<[f64]:{h},{w}>, {args}) => <[f64]:{h},{w}> :=
  [pair([image[i,j] | j <- 1u64..={w}u64]\x27, [image[i,j] | j <- 1u64..={w}u64]\x27,
         [0.75 | j <- 1u64..={w}u64]\x27, a1, a2, a3, a4, b1, b2) | i <- 1u64..={h}u64]\x27.
"""
    return body.replace('#Causal', '#ForwardTrace').replace('#Anticausal','#BackTrace').replace('filter-rows','apply-lines')+invocation.replace('filter-rows','apply-lines')+'\n'

def oracle(matrix,h,w,c,variant):
    p1,p2,p3,p4,q1,q2=c
    output=[]
    for row in range(h):
        forward=[1.25] if variant in ("same","prefix") else []; x1,y1,y2=0.,0.,0.
        for j in range(1 if variant in ("same","prefix") else 0,w):
            x=matrix[row*w+j]
            y=((p1*x+p2*x1)+q1*y1)+q2*y2
            if variant in ("same","read"): y+=1.25
            if variant=="divergent" and x<0.0: y=0.0-y
            forward.append(y);x1,y1,y2=x,y,y1
        backward=[-0.75]*w;x1,x2,y1,y2=0.,0.,0.,0.
        for j in reversed(range(1 if variant=="same" else 0,w)):
            x=matrix[j*w+row] if variant=='strided' else matrix[row*w+j]
            y=((p3*x1+p4*x2)+q1*y1)+q2*y2
            if variant=="same": y+=-0.75
            if variant=="read": y+=1.25
            backward[j]=y;x1,x2,y1,y2=x,x1,y,y1
        output.extend((a-b if variant=='subtract' else a+b) for a,b in zip(forward,backward))
    return list(map(hexword,output))

def test_inputs(h,w):
    coeff=[0.17,-0.32,0.37,-0.11,0.15,-0.04]
    a=[((i*17 + i//w*11)%29-14)*(0.15+(i%5)*0.0125) for i in range(h*w)]
    b=[(-1 if i%2 else 1)*(1. + 0.11*i) for i in range(h*w)]
    c2=[-0.33,0.59,0.0125,0.41,-0.17,0.125]
    one=[float(i==h*w-1) for i in range(h*w)]
    nan=b.copy(); nan[-2]=struct.unpack('>d',bytes.fromhex('7ff8000000000042'))[0]
    inf=b.copy(); inf[-2]=float('inf')
    zero=[0.0, -0.0]*(h*w//2) + [-0.0]*(h*w%2)
    return [('normal',a,coeff,True),('changed',b,c2,True),('impulse',one,c2,True),('signed-zero',zero,[-0.0,+0.0,-1.0,+0.0,-0.0,1.0],True),('late-nan',nan,coeff,False),('late-inf',inf,coeff,False),('bad-shape',a,coeff,False),('retry',a,coeff,True)]

def execute(argv,cwd,stem,data=None):
    result=subprocess.run(argv,cwd=cwd,
        env={k:v for k,v in os.environ.items() if not k.startswith(('MECH_','DYLD_','LD_'))},input=data,capture_output=True)
    stem.with_suffix('.stdout').write_bytes(result.stdout);stem.with_suffix('.stderr').write_bytes(result.stderr)
    if result.returncode:
        raise RuntimeError(f'{argv} returned {result.returncode}: {result.stderr.decode()[-2000:]}')
    return result.stdout.decode()

def parse(text):
    rows={}
    for line in text.splitlines():
        event,label,*fields=line.split()
        row=rows.setdefault(label,{'words':[],'shape':[],'sites':{}})
        if event=='out':
            row['shape'].append(list(map(int,fields[:2])));row['words'].extend(fields[2:])
        elif event=='site':
            row['sites'][fields[0]]=list(map(int,fields[1:]))
        else:
            row[event]=list(map(int,fields))
    return rows

def check(args):
    repo=args.repo.resolve();driver=args.driver.resolve();out=args.out.resolve();out.mkdir(parents=True)
    previous=json.loads(args.baseline.read_bytes()) if args.baseline else None
    mech=(repo/'hosts/gpu/tests/fixtures/polybench/deriche.mec').read_text()
    report={'timing_observations':0,'compiler_sha256':digest(driver),'host_sha256':digest(HERE/'host.rs'),'cases':{}}
    for h,w,variant in [(3,5,'full'),(4,3,'full'),(3,5,'divergent'),(3,5,'prefix'),(3,5,'read'),(3,5,'same'),(5,4,'subtract'),(5,5,'strided')]:
        case=f'{h}x{w}-{variant}'
        folder=out/case;folder.mkdir()
        src=folder/'row.mec';src.write_text(generate(mech,h,w,variant))
        scenarios=test_inputs(h,w)
        _,img,c,_=scenarios[0]
        scalars=('p1','p2','p3','p4','q1','q2')
        inp={'frame':{'shape':[h,w],'values':img},**dict(zip(scalars,c))}
        ip=folder/'inputs.json';ip.write_text(json.dumps(inp))
        for form in ('original','decoded'):
            d=folder/form;d.mkdir()
            mode='emit-compact'+('-work' if args.diagnostic else '')+('-decoded' if form=='decoded' else '')
            emitted = execute([driver,src,ip,'0',mode+'='+str(d/'entry.o')],repo,d/'emit')
            assert json.loads(emitted)['status']=='ok',emitted
            meta=json.loads((d/'entry.metadata.json').read_bytes())
            roots=meta.get('closed_row_generators',[])
            if previous:
                assert len(roots)==(0 if variant=='strided' else 1),(case,form,roots)
                for root in roots:
                    paired=root.get('paired_rows')
                    assert (paired is not None) == (variant=='full'),(case,form,root)
                    if paired:
                        assert paired['source_rows']==h and paired['paired_groups']==h//2 and paired['one_row_tail']==h%2
                        assert all(v==w*8 for v in paired['proof']['row_read_strides'].values())
                    maps=root['borrowed_row_maps']
                    assert len(maps)==2 and len({r['matrix_value'] for r in maps})==1
                    assert {r['cells_per_row'] for r in maps}=={w} and len({r['map_output_value'] for r in maps})==2
            offsets={bytes.fromhex(p['name'].removeprefix('mech-source-input-')).decode():p['input_offset'] for p in meta['inputs']}
            entries=[(at,h,w) if k=='frame' else (at,0,0) for k,at in offsets.items()]
            layout=f"const INPUT_WORDS:usize={meta['input_words']};\nconst OUTPUT_WORDS:usize={meta['output_words']};\n"
            layout+='const INPUTS:&[(usize,usize,usize)]=&['+','.join(str(t) for t in entries)+'];\n'
            # The fixture publishes a single matrix. Locate its final typed output.
            size=sum(t['words'] for t in meta['output_types'][:-1])
            layout+=f'const OUTPUTS:&[(usize,usize,usize)]=&[({size},{h},{w})];\n'
            (d/'layout.rs').write_text(layout)
            shutil.copyfile(HERE/'host.rs',d/'main.rs')
            shutil.copytree(repo/'hosts/gpu/src/native_artifact/compact_runtime',d/'compact_runtime')
            cmd=['rustc','--edition=2024','-C','opt-level=1','-C','panic=abort','-C','link-arg=entry.o']
            if args.diagnostic:cmd+=['--cfg','work_observer']
            execute([*cmd,'main.rs','-o','worker'],d,d/'link')
            lines=[]
            for label,image,coeff,_ in scenarios:
                fields=[label];values=dict(zip(scalars,coeff))
                for name in offsets:
                    if name=='frame':fields.extend(['-1',*map(hexword,image)])
                    else:fields.append(hexword(values[name]))
                lines.append(' '.join(fields))
            stdin=('\n'.join(lines)+'\n').encode();(d/'scenarios.input').write_bytes(stdin)
            results=parse(execute([d/'worker'],d,d/'execute',stdin))
            for label,image,coeff,strict in scenarios:
                row=results[label]
                if strict:
                    assert row['status']==[0,0] and row['shape']==[[h,w]],(case,form,label,row)
                    assert row['words']==oracle(image,h,w,coeff,variant),(case,form,label)
            denied=parse(execute([d/'worker','0','0'],d,d/'zero-capacity',(('\n'.join([lines[0],lines[-1]]))+'\n').encode()))
            assert all(r['status'][0]!=0 and r['words']==[] for r in denied.values())
            partial = parse(execute([d/'worker',str(8*h*w),'1'],d,d/'partial-capacity',(('\n'.join([lines[0],lines[-1]]))+'\n').encode()))
            assert all(r['status'][0]!=0 and r['words']==[] for r in partial.values())
            roomy = parse(execute([d/'worker','16384','1024'],d,d/'roomy-capacity',(('\n'.join([lines[0],lines[-1]]))+'\n').encode()))
            assert all(r['status']==[0,0] and r['words']==results['normal']['words'] for r in roomy.values())
            assert all(r['storage'][0] >= 2 for r in roomy.values())
            if previous and args.diagnostic and roots:
                at=str(roots[0]['header'])
                for name in ('normal','changed','impulse','retry'):
                    assert results[name]['sites'][at][6]==1 and results[name]['sites'][at][5]==h*w,(case,form,name,results[name])
                    assert results[name]['storage'][0]==2,(case,form,name,results[name]['storage'])
            key=case+'/'+form
            oracle_record={k:{'status':v['status'],'words':v['words'],'shape':v['shape']} for k,v in results.items()}
            denied_status={k:v['status'] for k,v in denied.items()}
            partial_status={k:v['status'] for k,v in partial.items()}
            if previous:
                base=previous['cases'][key]
                assert base['source_sha256']==digest(src) and base['outcomes']==oracle_record
                assert base['zero_capacity_status']==denied_status,(key,base['zero_capacity_status'],denied_status)
                assert base['partial_capacity_status']==partial_status,(key,base['partial_capacity_status'],partial_status)
                assert base['roomy_capacity_storage']==roomy['normal']['storage']
                assert all(r['sites'].get(str(root['header']),[0]*9)[6]==0 for root in roots for r in roomy.values())
            report['cases'][key]={'source_sha256':digest(src),'object_sha256':digest(d/'entry.o'),'worker_sha256':digest(d/'worker'),'outcomes':oracle_record,'zero_capacity_status':denied_status,'partial_capacity_status':partial_status,'roomy_capacity_storage':roomy['normal']['storage'],'completed_generators':roots,'storage':results['normal']['storage']}
            print(key,len(roots),results['normal']['storage'],flush=True)
    (out/'evidence.json').write_text(json.dumps(report,indent=2,allow_nan=False)+'\n')
if __name__=='__main__':
    p=argparse.ArgumentParser(description=__doc__)
    for k in ('repo','driver','out','baseline'):p.add_argument('--'+k,type=Path,required=k!='baseline')
    p.add_argument('--diagnostic',action='store_true')
    check(p.parse_args())
