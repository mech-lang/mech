"""Check which conditional edges disappeared and count their reached MD Grid executions."""
from pathlib import Path
from itertools import product
from collections import Counter
from recover_workers import read,write,digest
import subprocess,os,re
from attribute_score_row import instructions
from attribute_float_range import loop
from concurrent.futures import ThreadPoolExecutor

old='fold-branches'
new='implied-bounds'
base=Path.cwd()
out=base/(new+'-proof')
prior=read(base/(old+'-qualified')/'qualification.json')
current=read(base/(new+'-qualified')/'qualification.json')

def variant(label,key,receipt):
    folder=out/key/label
    folder.mkdir(parents=True)
    source=base/'cases'/key
    with (folder/'emit.stderr').open('x') as log:
        subprocess.run([base/(label+'-compiler')/'candidate-driver',source/'main.mec',source/'typed-inputs.json','0','emit-compact=entry.o'],
            check=True,stderr=log,stdout=subprocess.DEVNULL,env={**os.environ,'MECH_COMPACT_ROUTE_DUMP':str(folder)},cwd=folder)
    assert digest(folder/'entry.o')==receipt['original']['object_sha256']==receipt['decoded']['object_sha256']
    with (folder/'entry.asm').open('x') as log:
        subprocess.run(['/opt/homebrew/opt/llvm/bin/llvm-objdump','--disassemble-symbols=_mech_compact_closed_v2',folder/'entry.o'],check=True,stdout=log)
    guards=re.search(r'proved unsigned guards: (\d+)',(folder/'emit.stderr').read_text())
    record=dict(code_bytes=receipt['original']['code_bytes'],frame=receipt['original']['stack_bytes'],
         sha256=digest(folder/'entry.o'),guards=int(guards[1]) if guards else 0)
    if key.startswith('md-grid/'):
        origin,asm=instructions(folder/'entry.asm')
        first,last,body=loop(origin,asm)
        back=[(addr,int(arg.split()[0],16)-origin) for addr,(op,arg) in asm.items() if op.startswith('b') and op in ('b','b.lo','b.ne') and arg.startswith('0x') and addr>last and int(arg.split()[0],16)-origin<first]
        right,left=min((addr,ad) for addr,ad in back if first-1000<ad and addr-last<120)
        producer=[asm[pc][0] for pc in range(left,first,4)]
        record.update(producer=[left,first],high_multiplies=producer.count('umulh'),inner=[first,last],inner_arithmetic=[op for op,_ in body if op in ('fadd','fsub','fmul','fdiv')])
    return folder,record

def compare(key):
    first,a=variant(old,key,prior[key])
    last,b=variant(new,key,current[key])
    assert digest(first/'before-cleanup.clif')==digest(last/'before-cleanup.clif')
    rows=[(root/'after-cleanup.clif').read_text().splitlines() for root in (first,last)]
    import difflib
    patch=list(difflib.unified_diff(*rows,n=0,lineterm=''))
    (last/'cleanup.diff').write_text('\n'.join(patch)+'\n')
    old_branches=[line[1:].strip() for line in patch if line.startswith('- ') and line[1:].strip().startswith('brif ')]
    new_jumps=[line[1:].strip() for line in patch if line.startswith('+ ') and line[1:].strip().startswith('jump ')]
    changes=list(zip(old_branches,new_jumps,strict=True))
    assert all(y.split()[1] in x for x,y in changes)
    assert b['guards']-a['guards']==len(changes)>0,(key,b['guards'],a['guards'],len(changes))
    record=dict(before=a,after=b,removed=changes)
    if key.startswith('md-grid/'):
        name,size=key.split('/')
        counts=read(Path('cases',key,'typed-fixture.json'))['inputs']['counts']['values']
        width=round(len(counts)**(1/3))
        valid=0
        for (x,y,z),n in zip(product(range(width),repeat=3),counts,strict=True):
            valid+=n*sum(all(0<=j<width for j in (x+dx,y+dy,z+dz))
                         for dx,dy,dz in product((-1,0,1),repeat=3))
        assert len(changes)==7 and a['high_multiplies']-b['high_multiplies']==3
        assert a['inner_arithmetic']==b['inner_arithmetic']
        record['valid_neighbor_blocks']=valid
        record['removed_overflow_tests']=len(changes)*valid
        record['removed_high_multiplies']=3*valid
    print(key,len(changes),a['code_bytes'],b['code_bytes'],record.get('removed_overflow_tests',''),flush=True)
    return key,record

changed=[key for key in prior if prior[key]['original']['object_sha256']!=current[key]['original']['object_sha256']]
assert len(changed)==21
with ThreadPoolExecutor(max_workers=3) as pool:
    results=dict(pool.map(compare,changed))
write(out/'results.json',results)
