"""Exercise zero/short/even/odd reductions, exceptional F64 data and bounded replay."""
import argparse
import os
import shutil
import struct
from runpy import run_path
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
    ('packed-maximum-terms',4,32,32,12,7), ('packed-too-many-terms',4,33,32,12,7),
    ('lane-packed-quiet-nans',8,5,18,14,24), ('lane-packed-signaling-nans',8,5,18,14,24),
    ('lane-packed-min-widths',4,2,12,12,5), ('lane-packed-max-widths',4,32,32,32,7),
    ('packed-width-fringe',8,11,18,24,7), ('packed-final-four-wide',4,13,18,40,7),
    ('packed-fringe-odd-width',8,11,18,25,7), ('packed-row-tail',9,11,18,24,7),
    ('packed-zero-scale',8,11,14,18,7), ('packed-nan-scale',4,5,14,12,7),
    ('right-packed-even',8,11,16,22,24), ('right-packed-tail-two',8,13,18,22,24),
    ('right-packed-tail-one',8,13,13,16,24), ('right-packed-tail-three',8,13,15,16,24),
    ('right-packed-max-terms',4,13,18,22,32), ('right-inner-fallback',4,13,18,22,33),
    ('right-packed-signed-zero',8,13,18,22,24), ('right-packed-exceptional',8,13,18,22,24),
    ('paired-right-two-terms',8,11,12,12,2), ('paired-right-one-term',8,11,12,12,1),
    ('paired-right-no-terms',8,13,18,22,0), ('paired-right-large-inner',4,11,18,24,44),
    ('paired-right-distinct-quiet-nans',8,5,18,14,24), ('paired-right-distinct-signaling-nans',8,5,18,14,24),
    ('paired-right-fringe-short',4,5,14,14,2), ('paired-right-fringe-long',4,5,18,26,24),
    ('register-four-shared',4,7,4,8,7), ('register-two-shared',4,7,2,16,7),
    ('register-eight-empty-dot',4,0,8,24,7), ('register-eight-shared',2,3,8,24,7),
    ('register-ten-shared',4,1,10,16,7),
    ('register-eight',4,5,6,8,7), ('register-sixteen',4,5,6,16,7),
    ('register-twenty-four',4,5,6,24,7), ('register-width-tail',4,7,6,25,5),
    ('register-odd-rows',3,5,6,24,7), ('register-odd-shared',4,7,5,24,5),
    ('register-wide',4,5,6,32,7), ('register-empty-first',4,0,6,24,7),
    ('register-empty-shared',4,5,0,24,7), ('register-one-term',4,1,2,24,7),
    ('paired-right-distinct-register-quiet-nans',4,5,6,24,7),
    ('paired-right-distinct-register-signaling-nans',4,5,6,24,7),
    ('eight-row-exact-band',8,31,26,30,9), ('eight-row-two-bands',16,20,22,18,13),
    ('eight-row-four-fallback',12,17,20,18,16), ('eight-row-partial-fallback',17,18,18,16,17),
    ('eight-row-boundary-capacity',16,31,32,32,24), ('eight-row-signed-zero',16,21,18,28,15),
    ('eight-row-distinct-quiet-nans',8,15,22,20,14), ('eight-row-distinct-signaling-nans',8,15,22,20,14),
]
shapes.extend((f"suffix-terms-{k}", 4, k, 12 if k % 2 else 18, 18 if k % 3 else 24, 12)
              for k in range(1,33))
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
parser.add_argument('--selected',action='store_true')
parser.add_argument('--case', choices=('2mm','3mm'), action='append')
args=parser.parse_args()
link_runtime=run_path(str(TOOLS/"qualify-polybench-compact-call.py"))["compact_runtime_link"]
out=args.out.resolve()
out.mkdir()
driver=args.driver.resolve()
base=args.previous.resolve() if args.previous else None
fixtures={n['name']:n for n in read(FIXTURE/'cases.json')['cases']}
extreme=[0x7ff80000000000a1,0xfff80000000000b2,bits(float('inf')),bits(-float('inf')),bits(2),bits(-0.)]
rounded=list(map(bits,(1e16,1,-1e16,0.,-0.,0.25,2.,-1.)))
shapes.extend([
    ('rolling-single-band',4,9,12,14,11),
    ('rolling-four-bands',16,9,12,14,11),
    ('rolling-right-empty-reduction',8,9,14,18,0),
    ('rolling-left-width-boundary',8,9,32,14,11),
    ('rolling-right-bad-shape',8,9,16,22,17),
])
shapes.extend((f"whole-row-width-{w}", 8, 7, 14, w, 8) for w in range(6,37))
shapes.extend((f"whole-row-empty-width-{w}", 8, 7, 14, w, 0) for w in (12,22,32))
shapes.extend((f"full-pair-width-{width}", 8, 17, width, 36-width, 9)
              for width in range(12, 25, 2))
shapes.extend([
    ("pair-width-regular-fallback", 8, 17, 24, 26, 9),
    ("paired-right-distinct-full-pair-quiet-nans", 8, 19, 24, 24, 9),
    ("paired-right-distinct-full-pair-signaling-nans", 8, 19, 24, 24, 9),
    ("pair-reduction-order", 16, 21, 18, 24, 9),
])
shapes.extend((f'preselected-widths-{left}-{right}',8,15,left,right,9)
              for left in range(12,25,2) for right in range(12,25,2))
shapes.extend([('inline-result-capacity',8,9,14,64,7),('over-inline-result-capacity',8,9,14,65,7)])
selected = read(BASE)["inventory"]["cases"]
report={}
for name in (args.case or ['2mm','3mm']):
    report[name]={}
    for form in ('original','decoded'):
        folder=out/name/form
        folder.mkdir(parents=True)
        write(folder/'inputs.json',fixtures[name]['inputs'])
        mode='emit-compact' if form=='original' else 'emit-compact-decoded'
        if args.selected:
            ref=selected[name][form]
            for kind, name_on_disk in (('object','entry.o'),('metadata','entry.metadata.json')):
                shutil.copyfile(valid(ref[kind]),folder/name_on_disk)
        else:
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
            subprocess.run(link_runtime(link,folder/'entry.o'),cwd=folder,env=environment,stdout=f,stderr=f,check=True)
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
                if label=='rolling-right-bad-shape' and name=='3mm' and port=='D':
                    r+=1
                values={
                    'negative-zero':[bits(-0.)],
                    'exceptional':extreme,
                    'rounding':rounded, 'pair-reduction-order':rounded,
                    'packed-signed-zero':[bits(-0.)],
                    'packed-rounding':rounded,
                    'packed-exceptional':extreme,
                    'right-packed-exceptional':extreme, 'right-packed-signed-zero':[bits(-0.)],
                    'eight-row-signed-zero':[bits(-0.)],
                    'register-one-term':[bits(-0.), bits(0.), bits(2)],
                }.get(label,[bits(v*0.25) for v in (-3,0,-2,1,0,5,2,-5,3)])
                words=[values[(ordinal+i)%len(values)] for i in range(r*c)]
                if label.startswith(('paired-right-distinct-', 'eight-row-distinct-')) and label.endswith('nans') and words:
                    # The middle and final products can consume two distinct NaN operands.
                    quiet = 0x8000000000000 if 'quiet' in label else 0
                    word = ((0x7ff0000000000000 | quiet | (1+ordinal)) ^ ((ordinal & 1) << 63))
                    words[0] = word
                    if c < len(words):
                        words[c] = word ^ 0x4a
                packet += [str(r),str(c),*(f"{value:x}" for value in words)]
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
                previous=base/name/form
                assert (previous/'layout.rs').read_bytes()==(folder/'layout.rs').read_bytes(), (name,form)
                expected=subprocess.run([previous/'worker',*limits],input=stdin,env=environment,cwd=previous,
                                        capture_output=True,check=True)
                assert expected.stdout==result.stdout, (name,form,kind)
            tests[kind]={'stdout_sha256':sha(path),'calls':len(captured),'valid':sum(v==0 for v in captured.values())}
        report[name][form]={'object_sha256':sha(folder/'entry.o'),'checks':tests}
        print(name,form,tests,flush=True)
write(out/'qualification.json',report)
