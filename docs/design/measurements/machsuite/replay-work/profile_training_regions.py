"""Capture warm PC samples on the current stock training object and strict C.
This is a diagnostic and deliberately has no speed or parity estimator."""
from pathlib import Path
from statistics import median
from collections import Counter
import json,re,subprocess,sys
from recover_workers import CLANG,ROOT,digest,read,run,write
from profile_radix_hot_paths import OBJDUMP
from profile_backprop_regression import link,profile

stem=sys.argv[1]
where=Path('training-regions-v2')
out=where/'stock'
case='backprop/stock'
c=ROOT/'cases'/case
observed=read(Path(stem+'-matched/plan.json'))['actors']['entry'][case]
actor=read(Path('published-matrices-matched/plan.json'))['actors']['entry'][case]['B']
assert actor['object_sha256']==digest(Path(observed['B']['path'])/'entry.o')
assert actor['object_sha256']==digest(Path(observed['A']['path'])/'entry.o')
assert digest(c/'c-worker')==observed['C']['binary_sha256']
assert actor['output_sha256']==observed['B']['output_sha256']
root,fold=link(actor,out)
def symbols(binary):
    raw=subprocess.check_output([Path(CLANG).with_name('llvm-nm'),'-n',binary],text=True)
    return {name:int(pc,16) for pc,name in re.findall(r'(?m)^([0-9a-f]+) [tT] _(\w+)$',raw)}
def dump(binary,symbol,label):
    raw=subprocess.check_output([OBJDUMP,'-d','--disassemble-symbols=_'+symbol,binary],text=True)
    (out/(label+'-'+symbol+'.asm')).write_text(raw)
    parsed=re.findall(r'(?m)^[ \t]*([a-f0-9]+):[ \t]+([a-f0-9]{8})[ \t]+(\S+)[ \t]*(.*)$',raw)
    assert parsed
    return {int(addr,16):(word,op,args) for addr,word,op,args in parsed}
adapter=r"""
void profile_start(void *,size_t,unsigned);
void profile_stage(int);
void profile_end(void);
extern char first_function __asm__("_soft_max");
int main(int argc,char **argv){
    if(argc!=5)abort();
    struct bench_args_t in={0},v={0};
    load(4,argv[1],&in);
    size_t run=strtoull(argv[2],NULL,10);
    profile_start((void*)&first_function,strtoull(argv[3],NULL,10),strtoul(argv[4],NULL,10));
    for(size_t t=0;t<run;t++){
        memcpy(&v,&in,sizeof(v));
        profile_stage(1);
        backprop(v.weights1,v.weights2,v.weights3,v.biases1,v.biases2,v.biases3,v.training_data,v.training_targets);
        profile_stage(2);
        if(t==0)dump_outputs(&v,0);
        profile_stage(0);
    }
    profile_end();
}
"""
(out/'diagnostic.c').write_text('#define main original_main\n#include "'+str(c/'adapter.c')+'"\n#undef main\n'+adapter)
replace={'backprop.c':str(c/'backprop.c'),'adapter.c':'diagnostic.c','local_support.c':str(c/'local_support.c'),'c-worker':'strict-c'}
cmd=[replace.get(x,x) for x in read(c/'c-worker-command.json')]+['sampler.o']
run(cmd,out,'build-strict')
write(out/'build-strict.json',cmd)
def coverage(binary,side,orig,label):
    sy=symbols(binary)
    if side=='C':
        start=sy['soft_max']
        names=[k for k,v in sy.items() if start<=v<sy['run_benchmark']]
    else:
        start=sy['mech_compact_closed_v2']
        names=['mech_compact_closed_v2','mech_compact_ordered_square_fold','mech_compact_divide_by_scalar']
    mapping={}
    diffs=Counter()
    for name in names:
        a=dump(binary,name,label)
        b=dump(orig,name,label+'-measured')
        assert len(a)==len(b),(name,len(a),len(b))
        for (pc,(w,op,args)),(before,other,_) in zip(a.items(),b.values()):
            assert op==other,(op,other,pc)
            if w!=before:
                diffs[op]+=1
                assert op in ('adrp','adr','add','ldr','bl','b','sub','ldp','str'),(name,hex(pc),op)
            mapping[pc-start]=(name,op,args,pc)
    print(side,'checked',len(mapping),'instructions, relocated',diffs,flush=True)
    assert min(mapping)==0
    return start,mapping,dict(diffs)
offset,mc,mdiff=coverage(out/'mech-entry','M',Path(observed['B']['path'])/'mech-entry','mech')
orig,cc,cdiff=coverage(out/'strict-c','C',c/'c-worker','clang')
write(where/'maps.json',dict(mech=mc,clang=cc))
def classify(text,mapping):
    total=0
    pc=Counter(); names=Counter(); op=Counter()
    for line in text.splitlines():
        if line.startswith('1 '):
            _,n,at,_,other=line.split(' ',4)
            total+=int(n)
            point=int(at)
            if point not in mapping:
                names[other]+=int(n)
            else:
                tag,opcode,args,_=mapping[point]
                names[tag]+=int(n)
                pc[point]+=int(n)
                op[opcode]+=int(n)
    assert total>250
    return dict(samples=total,symbols=names,opcodes=op,pcs=pc)
summary=dict(commit=read(Path(stem+'-matched/results.json'))['candidate'],object=actor['object_sha256'],relocations=dict(mech=mdiff,clang=cdiff),periods={})
for period in (173,277):
    result=profile(actor,out,(root,{k:(v[1],v[2]) for k,v in mc.items() if k not in root}),600,period)
    data=(out/f'samples-{period}.txt').read_text()
    m=classify(data,mc)
    data=run(['./strict-c',str(c/'input.data'),'850',str(max(cc)+4),str(period)],out,'clang-'+str(period))
    (out/f'clang-{period}.txt').write_text(data)
    [values]=[json.loads(x)['values'] for x in data.splitlines() if x.startswith('{"elapsed_ns"')]
    assert values==read(c/'typed-fixture.json')['expected']
    z=classify(data,cc)
    summary['periods'][period]=dict(mech=m,clang=z)
    for label,record in [('Mech',m),('Clang',z)]:
        print(period,label,record['samples'],[(k[:39],round(v*100/record['samples'],1)) for k,v in record['symbols'].most_common(6)],flush=True)
    write(where/'summary.json',summary)
