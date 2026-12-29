"""Untimed call census. Referenced code and measured executables stay unchanged.
Only a private link copy redirects helper-call relocations through a counting wrapper.
The wrapper forwards its exact arguments to the original generated fold.
"""
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor
from collections import Counter
from hashlib import sha256
from struct import pack,pack_into,unpack_from
import json,re,shutil,sys
from recover_workers import digest,read,write,run,outputs,expected

def instrument(obj, target):
    blob=bytearray(obj.read_bytes())
    def get(off):return unpack_from('<I',blob,off)[0]
    def put(off,v):pack_into('<I',blob,off,v)
    assert get(0)==0xfeedfacf and get(4)==0x100000c and get(12)==1
    commands={};pos=32
    for i in range(get(16)):
        commands[get(pos)]=pos
        pos+=get(pos+4)
    assert set(commands)=={0x19,2,11}
    seg,st,dyn=[commands[c] for c in [0x19,2,11]]
    assert get(seg+64)==1
    section=seg+72
    text,size,rels,nrel=[get(section+i) for i in (48,40,56,60)]
    off,n,strings,ss=[get(st+i) for i in (8,12,16,20)]
    il,nl,ig,ng,iu,nu=[get(dyn+i) for i in (8,12,16,20,24,28)]
    assert il==0 and nl==ig and nl+ng==iu and iu+nu==n and off+16*n==strings
    assert strings+ss==len(blob) and rels+nrel*8==off and text+size<=rels
    syms=[bytes(blob[off+16*i:off+16*i+16]) for i in range(n)]
    names=[bytes(blob[strings+get(off+16*i):]).split(b'\0',1)[0] for i in range(n)]
    fold=names.index(b'_mech_compact_ordered_square_fold')
    assert fold<nl and syms[fold][4]==0xe
    order=[i for i in range(nl) if i!=fold]+[fold]+list(range(nl,n))
    new=[bytearray(syms[i]) for i in order]
    new[nl-1][4]=0xf  # export the same helper body to the counting function
    new.append(pack('<IBBHQ',ss,1,0,0,0))
    extra=b'_observe_ordered_square\0'
    extra+=b'\0'*(-len(extra)%8)
    calls=[]
    for i in range(nrel):
        record=rels+8*i
        field=get(record+4)
        if not (field>>27)&1:continue
        index=field&0xffffff
        if index==fold:
            assert field>>28==2
            calls.append(get(record))
            new_index=n
        else:new_index=order.index(index)
        put(record+4,(field&0xff000000)|new_index)
    assert len(calls)==6
    put(st+12,n+1);put(st+16,strings+16);put(st+20,ss+len(extra))
    put(dyn+12,nl-1);put(dyn+16,nl-1);put(dyn+20,ng+1);put(dyn+28,nu+1)
    blob[off:strings]=b''.join(new)
    blob.extend(extra)
    assert blob[text:text+size]==obj.read_bytes()[text:text+size]
    target.write_bytes(blob)
    return dict(call_relocations=sorted(calls),text_sha256=sha256(blob[text:text+size]).hexdigest(),text_bytes=size)
adapt=r"""
unsafe extern "C" {
    fn mech_compact_ordered_square_fold(ptr:*const f64,n:u64,seed:f64)->f64;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn observe_ordered_square(ptr:*const f64,n:u64,seed:f64)->f64 {
    println!("reduce {n} {:016x}",seed.to_bits());
    unsafe{mech_compact_ordered_square_fold(ptr,n,seed)}
}
"""
before,after=sys.argv[1:3]
destination=Path(after+'-proof')
def trace(key):
    size,label=key
    case='backprop/'+size
    src=Path(label+'-qualified',case,'original')
    target=destination/size/label
    target.mkdir(parents=True)
    obj=src/'entry.o'
    initial=digest(obj)
    qual=read(Path(label+'-qualified/qualification.json'))[case]
    assert initial==qual['original']['object_sha256']==qual['decoded']['object_sha256']
    signals=instrument(obj,target/'observed.o')
    shutil.copytree(src/'compact_runtime',target/'compact_runtime')
    shutil.copyfile(src/'packets.rs',target/'packets.rs')
    (target/'entry.rs').write_text((src/'entry.rs').read_text()+adapt)
    args=[v.replace('link-arg=entry.o','link-arg=observed.o') for v in read(src/'entry-link.json')]
    run(args,target,'link')
    log=run(['./mech-entry'],target,'observe')
    (target/'trace.stdout').write_text(log)
    lines=log.splitlines()
    assert not any(l.startswith('sample ') for l in lines)
    words=outputs(lines,expected(case))
    assert words==qual['original']['qualified']['entry']['output_sha256']
    assert digest(obj)==initial
    emitted=[(int(l.split()[1]),int(l.split()[2],16)) for l in lines if l.startswith('reduce ')]
    half=len(emitted)//2
    assert half>0 and emitted[:half]==emitted[half:]
    assert all(seed==0 for _,seed in emitted)
    lengths=[v for v,_ in emitted[:half]]
    source=Path('cases',case,'main.mec').read_text()
    steps=int(re.search(r'\| step > (\d+)u64',source)[1])
    bounds=[int(x) for x in re.findall(r'\| i <= (\d+)u64 ->',source)]
    kinds=bounds[:-1]+bounds[-2:]
    assert kinds==[832,4096,192,64,64,3]
    meta=read(src/'entry.metadata.json')
    if meta.get("map_square_folds"):
        for h in meta['map_square_folds']:
            kinds[meta['ordered_square_folds'].index(h)]=None
        kinds=[v for v in kinds if v is not None]
    assert lengths==kinds*steps,(key,len(lengths),lengths[:12])
    result=dict(**signals,object_sha256=initial,words_sha256=words,examples=steps,counts=dict(Counter(lengths)),
                calls=len(lengths),ordered_inputs=sum(lengths),bytes_read=sum(lengths)*8)
    print(size,label,result['calls'],result['ordered_inputs'],result['counts'],flush=True)
    return key,result
jobs=[(size,label) for size in ['small','stock','large'] for label in [before,after]]
if '--first' in sys.argv:jobs=jobs[:1]
with ThreadPoolExecutor(max_workers=3) as pool:
    result=dict(pool.map(trace,jobs))
write(destination/'traces.json',{'/'.join(k):v for k,v in result.items()})
if '--first' not in sys.argv:
    delta={}
    for size in ['small','stock','large']:
        old,new=[result[size,label] for label in [before,after]]
        assert old['words_sha256']==new['words_sha256']
        delta[size]={k:old[k]-new[k] for k in ('calls','ordered_inputs','bytes_read')}
    print(delta)
    write(Path(after+'-work.json'),delta)
