"""Count reached sparse dot instructions in the six sampled, qualified object pairs."""
from pathlib import Path
from attribute_score_row import instructions
from recover_workers import digest,read,write

root = Path('fold-coverage-sparse-profile')
profiles = read(root/'results.json')
report = {}
for case,receipt in profiles.items():
    folder = root/case
    name,size = case.split('/')
    obj=Path('fold-coverage-qualified',name,size,'original','entry.o')
    assert digest(obj)==receipt['object_sha256']==digest(folder/'entry.o')
    assert receipt['c_kernel_bytes_verified']
    origin,mech=instructions(folder/'mech-entry.asm')
    first,clang=instructions(folder/'c-profile.asm')
    if name=='ellpack':
        guard,take,body,ret=0x3b4,0x3bc,0x574,0x5d0
        begin,end=0xc,0xc8
        terms=10
    else:
        guard,take,body,ret=0x44c,0x450,0x60c,0x65c
        begin,end=0x44,0x5c
        terms=1
    for src,dst,op in ((take,body,'b.lo'),(ret,guard,'b')):
        assert mech[src][0]==op and int(mech[src][1].split()[0],16)-origin==dst
    assert clang[end][0]=='b.ne' and int(clang[end][1].split()[0],16)-first==begin
    reached=[*range(guard,take+4,4),*range(body,ret+4,4)]
    other=list(range(begin,end+4,4))
    def census(code,path,terms):
        ops=[code[pc][0] for pc in path]
        assert ops.count('fmul')==ops.count('fadd')==terms
        return dict(terms=terms,instructions=len(ops),stack_accesses=sum('[sp' in code[pc][1] for pc in path),
                    ordered_additions=ops.count('fadd'),multiplications=ops.count('fmul'),offsets=path)
    out=dict(object_hash=digest(obj),mech=census(mech,reached,1),clang=census(clang,other,terms))
    shares={}
    for period in (173,277):
        tally={}
        for line in (folder/f'samples-{period}.txt').read_text().splitlines():
            if line.startswith("1 "):
                _,hits,pc,_,_=line.split(" ",4)
                if int(pc) in mech:
                    tally[int(pc)]=tally.get(int(pc),0)+int(hits)
        mech_row=receipt['samples']['mech-'+str(period)]
        clang_row=receipt['samples']['clang-'+str(period)]
        assert clang_row['stack_samples']==0
        recorded=mech_row['symbols']['entry']
        after_zero_operands=sum(n for pc,n in tally.items() if pc-4 in mech and not mech[pc-4][1].strip())
        assert sum(tally.values())-recorded in (0,after_zero_operands)
        stack_samples=sum(n for pc,n in tally.items() if '[sp' in mech[pc][1])
        shares[period]=dict(entry_samples=sum(tally.values()),term_samples=sum(tally.get(pc,0) for pc in reached),
                            recovered_after_zero_operand=sum(tally.values())-recorded,
                            stack_samples=stack_samples,clang_entry_samples=clang_row['symbols']['entry'])
    out['samples']=shares
    report[case]=out
    print(case, out['mech']['instructions'],out['mech']['stack_accesses'],out['clang']['instructions'],
          'per',terms,'C terms, Mech guard/body %', [round(100*x['term_samples']/x['entry_samples'],1) for x in shares.values()])
write(Path('fold-coverage-sparse-summary.json'),report)
