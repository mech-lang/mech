"""Exercise zero/short/even/odd reductions, exceptional F64 data and bounded replay."""
import argparse
import os
import shutil
import struct
from common import *

def bits(value):
    return struct.unpack(">Q", struct.pack(">d",value))[0]

shapes = [
    ('one-forwarded-group',2,5,8,2,2),
    ('forwarded-two-cell-fringe',4,5,10,16,4),
    ('forwarded-four-cell-fringe',4,5,12,22,4),
    ('forwarded-six-cell-fringe',4,5,14,24,4),
    ('forwarded-widest-admitted',4,9,32,32,8),
    ('forwarded-width-fallback',4,9,32,34,8),
    ('forwarded-zero-depth',4,0,8,10,4),
    ('two-distinct-quiet-nans',4,3,8,8,2), ('two-distinct-signaling-nans',4,3,10,8,2),
    ('nan-in-odd-tail',8,5,3,5,3), ('indeterminate-first-pair',4,4,4,4,4),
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
    ('short-first-31',4,31,16,18,7), ('short-first-32',4,32,16,18,7),
    ('ordinary-first-33',4,33,16,18,7), ('short-second-31',4,16,31,18,7),
    ('short-second-32',4,16,32,18,7), ('ordinary-second-33',4,16,33,18,7),
    ('short-last-finite',4,17,29,23,7), ('short-last-nan',4,17,29,23,7),
    ('two-distinct-quiet-nans-packed',8,7,14,18,7),
    ('two-distinct-signaling-nans-packed',4,9,18,24,5),
    ('indeterminate-first-pair-packed',4,2,16,14,16),
    ('packed-intermediate-scratch-limit',32,22,32,12,22),
    ('packed-intermediate-scratch-overflow',36,22,32,12,22),
    ('producer-too-short',8,5,10,14,7),
    ('consumer-too-short',4,7,14,10,7),
    ('register-prefix-exact-16',4,16,16,16,5),
    ('register-prefix-tail-1',5,17,18,22,6),
    ('register-prefix-odd-width',5,17,18,23,6),
    ('register-prefix-signed-zero',8,17,18,24,7),
    ('register-prefix-rounding',8,22,20,24,7),
    ('two-distinct-quiet-nans-register-prefix',7,17,18,20,7),
    ('two-distinct-signaling-nans-register-prefix',6,31,24,22,7),
    ('indeterminate-first-pair-register-prefix',4,32,18,16,7),
    ('packed-maximum-terms',4,32,32,12,7), ('packed-too-many-terms',4,33,32,12,7),
    ('packed-width-fringe',8,11,18,24,7), ('packed-final-four-wide',4,13,18,40,7),
    ('packed-fringe-odd-width',8,11,18,25,7), ('packed-row-tail',9,11,18,24,7),
    ('packed-zero-scale',8,11,14,18,7), ('packed-nan-scale',4,5,14,12,7),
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
                    scalar = {"packed-zero-scale": {"alpha": bits(-0.), "beta": bits(0.)},
                              "packed-nan-scale": {"alpha": extreme[0], "beta": extreme[1]}}
                    word = scalar.get(label, {}).get(port, bits(1.5 if port=='alpha' else -1.25))
                    packet.append(f"{word:x}")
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
                    'register-prefix-signed-zero':[bits(-0.)],
                    'register-prefix-rounding':rounded,
                    'packed-rounding':rounded,
                    'packed-exceptional':extreme,
                }.get(label,[bits(v*0.25) for v in (-3,0,-2,1,0,5,2,-5,3)])
                words = [values[(ordinal+i)%len(values)] for i in range(r*c)]
                if words:
                    if label.startswith('two-distinct-quiet-nans') and port in {'A','B','C','D'}:
                        words[0] = {'A': extreme[0], 'B': extreme[1], 'C': 0x7ff80000000000cc, 'D': 0xfff80000000000dd}[port]
                    if label.startswith('two-distinct-signaling-nans') and port in {'A','B','C','D'}:
                        words[0] = {'A': 0x7ff00000000000a1, 'B': 0xfff00000000000b2,
                                    'C': 0x7ff80000000000cc, 'D': 0xfff80000000000dd}[port]
                    if label == 'short-last-nan':
                        words[-1] = extreme[ordinal % 2]
                    if label == 'nan-in-odd-tail' and port == 'A':
                        words[c-1] = extreme[0]
                    if label.startswith('indeterminate-first-pair') and port in {'A','B'}:
                        words[0] = bits(-0.0) if port == 'A' else bits(float('inf'))
                packet += [str(r), str(c), *(f"{x:x}" for x in words)]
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
