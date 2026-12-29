"""Count instructions along the validated continuing paths, including stack references."""
from pathlib import Path
from collections import Counter
import re, subprocess, json
from recover_workers import read, write, digest
from profile_radix_hot_paths import OBJDUMP

previous = 'segmented-gather'
current = 'indexed-float'
results = {}

def decode(raw):
    matches = re.findall(r'(?m)^[ \t]*([0-9a-f]+):[ \t]+([0-9a-f]{8})[ \t]+(\S+)[ \t]*(.*)$',raw)
    return {int(pc,16):(bits,op,args) for pc,bits,op,args in matches}

def target(args):
    return int(re.search(r'0x([0-9a-f]+) <',args)[1],16)

def loop(asm):
    # The smallest backedge enclosing a divide excludes the outer particle loop.
    choices=[]
    for end,(_,op,args) in asm.items():
        if op not in ('b','b.lo','b.ne') or ' <' not in args:
            continue
        start=target(args)
        if start in asm and start < end and any(asm[i][1]=='fdiv' for i in range(start,end+1,4)):
            choices.append((end-start,start,end))
    _,start,end=min(choices)
    return start,end

def census(asm, prior=False):
    first,end=loop(asm)
    live=list(range(first,end+1,4))
    if prior:
        # At nonnull live slots retain/release is balanced. The release
        # cannot reach the destructor. Drop all three zero-count blocks.
        releases=[pc for pc in live if asm[pc][1]=='cbnz' and pc < target(asm[pc][2]) <= end]
        assert len(releases)==3
        for pc in releases:
            skip=range(pc+4,target(asm[pc][2]),4)
            assert len(skip)==6 and sum(asm[at][1]=='blr' for at in skip)==1
            live=[at for at in live if at not in skip]
    ops=Counter(asm[i][1] for i in live)
    assert not (ops['bl'] or ops['blr']) and ops['fdiv']==1
    base=min(asm)
    return dict(first=hex(first-base),last=hex(end-base),continuing_instructions=len(live),
        stack_references=sum('[sp' in asm[i][2] for i in live),
        floating_loads=sum(asm[i][1]=='ldr' and asm[i][2].startswith('d') for i in live),
        ops=dict(ops))

def object_loop(stem,size):
    source=Path(stem+'-qualified/md',size,'original')
    receipt=read(source/'entry.metadata.json')
    assert digest(source/'entry.o')==receipt['object_sha256']
    raw=subprocess.check_output([OBJDUMP,'-d','--disassemble-symbols=_mech_compact_closed_v2',str(source/'entry.o')],text=True)
    folder=Path(current+'-census',size)
    folder.mkdir(parents=True,exist_ok=True)
    (folder/(stem+'.asm')).write_text(raw)
    asm=decode(raw)
    info=census(asm,stem==previous)
    info.update(root_bytes=receipt['code_bytes'],stack_frame=receipt['stack_bytes'],object_sha256=receipt['object_sha256'])
    if stem==current:
        [fold]=receipt['ordered_float_range_folds']
        assert fold['streams']==4 and fold['accumulators']==3
    # Match the loop instruction bytes, omitting the prior destructor blocks
    # which carry relocations and are unreachable on this path.
    first,end=loop(asm)
    def compare(other):
        a,b=loop(other)
        assert b-a==end-first
        for delta in range(0,end-first+1,4):
            bits,op,args=asm[first+delta]
            if op!='adrp' and not (op=='ldr' and any(asm.get(first+delta-n,('',''))[1]=='adrp' for n in (4,8))):
                assert bits==other[a+delta][0], (size,stem,delta,asm[first+delta],other[a+delta])
    for lane in ('entry','whole'):
        binary=read(source.parent/'qualification.json')['original']['qualified'][lane]['binary']
        raw=subprocess.check_output([OBJDUMP,'-d','--disassemble-symbols=_mech_compact_closed_v2',str(source/binary)],text=True)
        compare(decode(raw))
    prof=Path(stem+'-knn-profile',size)
    if prof.exists():
        compare(decode((prof/'mech-entry.asm').read_text()))
        rec=read(prof.parent/'results.json')[size]
        assert rec['object_sha256']==receipt['object_sha256']
        info['stack_sample_fraction']={k:r['stack_samples']/r['symbols']['entry'] for k,r in rec['samples'].items() if k.startswith('mech-')}
    return info

for size in ('small','stock','large'):
    a=object_loop(previous,size)
    b=object_loop(current,size)
    c=census(decode(Path(previous+'-knn-profile',size,'frozen-c.asm').read_text()))
    assert all(a['ops'][op]==b['ops'][op] for op in ('fadd','fsub','fmul','fdiv'))
    n=len(read(Path('cases/md',size,'typed-inputs.json'))['neighbors']['values'])
    rows=len(read(Path('cases/md',size,'typed-inputs.json'))['xs']['values'])
    results[size]=dict(before=a,after=b,clang=c,terms=n,rows=rows,
        avoided_invariant_loads=3*(n-rows),avoided_owner_retain_release_pairs=3*n)
    print(size,n,rows,[(d['continuing_instructions'],d['stack_references'],d['floating_loads']) for d in (a,b,c)],b.get('stack_sample_fraction'))
write(Path(current+'-work.json'),results)
