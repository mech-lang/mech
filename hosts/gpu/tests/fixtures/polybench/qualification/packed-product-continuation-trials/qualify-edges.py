"""Exercise zero/short/even/odd reductions, exceptional F64 data and bounded replay."""
import argparse
import os
import shutil
import struct
from common import *

def bits(value):
    return struct.unpack(">Q", struct.pack(">d",value))[0]

shapes = [
    ('zero-first',4,0,4,4,4), ('zero-second',8,4,0,6,3), ('zero-width',4,3,4,0,4),
    ('singleton-inner',4,1,1,4,1), ('odd-inner',8,5,3,5,5), ('two-terms',4,2,4,2,2),
    ('four-terms',8,4,6,6,6), ('row-fringe',7,9,5,9,7),
    ('negative-zero',4,3,4,4,5), ('exceptional',8,4,5,8,6),
    ('rounding',8,8,7,10,8), ('wrong-first',4,3,6,4,5),
    ('wrong-second',4,4,3,6,4), ('owned-output',6,13,5,12,7),
    ('packed-even',8,8,16,16,8), ('packed-odd',7,7,13,15,9),
    ('packed-bound',5,32,12,13,32), ('packed-fallback',5,33,12,13,33),
    ('packed-no-terms',4,0,12,12,0), ('packed-one-term',4,1,12,12,1),
    ('packed-signed-zero',8,5,14,14,7), ('packed-rounding',8,5,14,14,7),
    ('packed-exceptional',8,5,14,14,7),
    ('exact-scratch-tail',24,10,16,32,12), ('small-scratch-tail',28,10,16,32,12), ('full-scratch',32,10,16,32,12),
]
roles={
    '2mm':{
        'A':lambda r,k,m,w,q:(r,k), 'B':lambda r,k,m,w,q:(k,m),
        'C':lambda r,k,m,w,q:(m,w), 'D':lambda r,k,m,w,q:(r,w),
    },
    '3mm':{
        'A':lambda r,k,m,w,q:(r,k), 'B':lambda r,k,m,w,q:(k,m),
        'C':lambda r,k,m,w,q:(m,q), 'D':lambda r,k,m,w,q:(q,w),
    },
}
environment={k:v for k,v in os.environ.items() if not k.startswith(('MECH_','DYLD_','LD_'))}
parser=argparse.ArgumentParser(description=__doc__)
parser.add_argument('driver',type=Path)
parser.add_argument('out',type=Path)
parser.add_argument('--previous',type=Path)
args=parser.parse_args()
out=args.out.resolve()
out.mkdir()
driver=args.driver.resolve()
base=args.previous.resolve() if args.previous else None
fixtures={n['name']:n for n in read(FIXTURE/'cases.json')['cases']}
extreme=[0x7ff80000000000a1,0xfff80000000000b2,bits(float('inf')),bits(-float('inf')),bits(2),bits(-0.)]
rounded=list(map(bits,(1e16,1,-1e16,0.,-0.,0.25,2.,-1.)))
report={}
for name in ('2mm','3mm'):
    report[name]={}
    for form in ('original','decoded'):
        folder=out/name/form
        folder.mkdir(parents=True)
        write(folder/'inputs.json',fixtures[name]['inputs'])
        mode='emit-compact' if form=='original' else 'emit-compact-decoded'
        with (folder/'emit.log').open('wb') as f:
            subprocess.run([driver,FIXTURE/(name+'.mec'),folder/'inputs.json','0',mode+'='+str(folder/'entry.o')],
                           cwd=REPO,env=environment,stdout=f,stderr=f,check=True)
        meta=read(folder/'entry.metadata.json')
        assert meta['automatic_matrix_storage']['selected']
        assert meta['output_words']==6
        ports=[]
        for p in meta['inputs']:
            port=p['name']
            if port.startswith('mech-source-input-'):
                port=bytes.fromhex(port.removeprefix('mech-source-input-')).decode()
            ports.append((port,p['input_offset'],port in roles[name]))
        assert set(n for n,_,_ in ports)==set(roles[name])|({'alpha','beta'} if name=='2mm' else set())
        entries=", ".join(f"({at}, {str(array).lower()})" for _,at,array in ports)
        (folder/'layout.rs').write_text(f"const INPUT_WORDS: usize = {meta['input_words']};\nconst INPUTS: [(usize, bool); {len(ports)}] = [{entries}];\n")
        shutil.copy2(HERE/'edge-host.rs',folder/'main.rs')
        shutil.copytree(RUNTIME,folder/'compact_runtime')
        link=['rustc','--edition=2024','-C','opt-level=2','-C','panic=abort','-C','link-arg=entry.o','main.rs','-o','worker']
        with (folder/'link.log').open('wb') as f:
            subprocess.run(link,cwd=folder,env=environment,stdout=f,stderr=f,check=True)
        input_rows=[]
        for label,*dims in shapes:
            packet=[label]
            for ordinal,(port,_,array) in enumerate(ports):
                if not array:
                    packet.append(f"{bits(1.5 if port=='alpha' else -1.25):x}")
                    continue
                r,c=roles[name][port](*dims)
                if label=='wrong-first' and port=='B':
                    r+=1
                if label=='wrong-second' and port=='C':
                    r+=1
                values={
                    'negative-zero':[bits(-0.)],
                    'exceptional':extreme,
                    'rounding':rounded,
                    'packed-signed-zero':[bits(-0.)],
                    'packed-rounding':rounded,
                    'packed-exceptional':extreme,
                }.get(label,[bits(v*0.25) for v in (-3,0,-2,1,0,5,2,-5,3)])
                packet += [str(r),str(c),*(f"{values[(ordinal+i)%len(values)]:x}" for i in range(r*c))]
            input_rows.append(" ".join(packet))
        stdin=("\n".join(input_rows)+"\n").encode()
        (folder/'call.stdin').write_bytes(stdin)
        tests={}
        for kind,limits in {'system':[],'bounded':['32768','12'],'deny':['64','1']}.items():
            result=subprocess.run([folder/'worker',*limits],input=stdin,env=environment,cwd=folder,
                                  capture_output=True,check=True)
            path=folder/(kind+'.stdout')
            path.write_bytes(result.stdout)
            lines=[line.split() for line in result.stdout.decode().splitlines()]
            captured={fields[1]:int(fields[2]) for fields in lines if fields[0]=='status'}
            assert set(captured)=={row[0] for row in shapes}
            if not limits:
                assert all(captured[n]==0 for n in ('zero-first','two-terms','four-terms','row-fringe','negative-zero','rounding','packed-even','packed-odd','packed-bound','packed-fallback','packed-no-terms','packed-one-term','packed-signed-zero','packed-rounding'))
            if base:
                assert (base/name/form/path.name).read_bytes()==result.stdout, (name,form,kind)
            tests[kind]={'stdout_sha256':sha(path),'calls':len(captured),'valid':sum(v==0 for v in captured.values())}
        report[name][form]={'object_sha256':sha(folder/'entry.o'),'checks':tests}
        print(name,form,tests,flush=True)
write(out/'qualification.json',report)
