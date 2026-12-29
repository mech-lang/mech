"""Verify the executed contiguous update and sum in the compiled Backprop objects."""
from collections import Counter
from hashlib import sha256
from pathlib import Path
import re
import subprocess
import sys

from attribute_window import decode, loops
from profile_radix_hot_paths import OBJDUMP
from recover_workers import CLANG, digest, read, write

parent, trial = sys.argv[1:3]
timed = '--timed' in sys.argv
sampled = '--profile' in sys.argv
root_name = '_mech_compact_closed_v2'
cases = {'backprop/'+size for size in ('small','stock','large')}
changes = read(Path(trial+'-probe-objects/results.json'))
assert len(changes)==30 and {k for k,v in changes.items() if v['changed']}==cases

def symbols(binary):
    result = subprocess.check_output([Path(CLANG).with_name('llvm-nm'), '-n', binary], text=True)
    return {name:int(address,16) for address,name in re.findall(r'(?m)^([0-9a-f]+) [tT] (_\S+)$',result)}

def instructions(path, name, save=None):
    raw=subprocess.check_output([OBJDUMP,'-d','--disassemble-symbols='+name,path],text=True)
    if save:
        save.write_text(raw)
    words=re.findall(r'(?m)^[ \t]*([a-f0-9]+):[ \t]+([a-f0-9]{8})[ \t]+',raw)
    if not words:
        return None
    return int(words[0][0],16),{int(pc,16)-int(words[0][0],16):bits for pc,bits in words},decode(raw)

def packed_group(code, masks):
    return [(lo,hi,ops) for lo,hi,ops in loops(code)
        if hi-lo<200 and ops['fsub.2d']==2 and ops['fmul.2d']==6 and ops['fadd']==4 and
        ops['umax.4s']==masks and ops['ldp']==2 and ops['stp']==1 and
        (ops['b.lo']==1 if masks==0 else ops['b.hs']==1 and ops['b']==1)]

def outlined_groups(obj):
    result=[]
    for name in symbols(obj):
        if name.startswith('_.Lfn'):
            _,words,code=instructions(obj,name)
            for lo,hi,ops in packed_group(code,0):
                body=[words[pc] for pc in range(lo,hi+4,4)]
                result.append((name,lo,hi,ops,body))
    return result

def inspect(key, directory, role, out):
    obj=directory/'entry.o'
    packet=read(directory/'entry.metadata.json')
    data=read(Path('cases',key,'typed-inputs.json'))
    [rows,columns]=data['first-weights']['shape']
    assert rows*columns==832 and rows%4==0
    previous=Path(parent+'-qualified',key,'original','entry.o')
    [(prior_symbol,prior_lo,prior_hi,_,prior_body)]=outlined_groups(previous)
    if role=='A':
        name=root_name
        _,_,code=instructions(obj,name)
        [(lo,hi,ops)]=packed_group(code,1)
        preserved=[prior_symbol,prior_lo,prior_hi]
    else:
        groups=outlined_groups(obj)
        assert len(groups)==2
        [(symbol,a,z,_,_)]=[g for g in groups if g[4]==prior_body]
        preserved=[symbol,a,z]
        [(name,lo,hi,ops,_)]=[g for g in groups if g[4]!=prior_body]
    address,words,code=instructions(obj,name,out/(role+'-object.asm'))
    verified_words={pc:words[pc] for pc in range(lo,hi+4,4)}
    check=None
    if role=='B':
        [at]=[pc for pc,(op,args) in code.items() if op=='and' and '#0x7ff0000000000000' in args]
        assert code[at+8][0]=='cmp' and code[at+12][0]=='b.eq'
        check=at
        # The branch target is also inside this function, so relocation
        # cannot change the finite check and its continuation.
        verified_words.update((pc,words[pc]) for pc in range(at-4,at+16,4))
    stack=sum('[sp' in code[pc][1] for pc in range(lo,hi+4,4))
    assert stack==(3 if role=='A' else 0),(key,role,stack)
    assert not any(code[pc][0].startswith(('fmla','fmadd','frec')) for pc in range(lo,hi+4,4))
    groups=rows*columns//4
    size=sum(ops.values())
    proof=dict(symbol=name,loop=[lo,hi],groups=groups,opcode_counts=dict(ops),
               stack_operands_per_group=stack,loop_instructions_per_example=groups*size,
               object_sha256=digest(obj),root_bytes=packet['code_bytes'],root_frame=packet['stack_bytes'],
               matched={},completed_sum_check=check,preserved_large=preserved)
    _,root_words,_=instructions(obj,root_name,out/(role+'-root-object.asm'))
    proof['root_text_sha256']=sha256(bytes.fromhex(''.join(root_words.values()))).hexdigest()
    proof['leaf_bytes']=len(words)*4
    assert proof['object_sha256']==packet['object_sha256']
    if timed:
        stock=read(Path(trial+'-matched/plan.json'))['actors']
        extras=read(Path(trial+'-placement-'+key.split('/')[1],'plan.json'))['actors']
        actors=[(lane+'/primary',stock[lane][key][role]) for lane in ('entry','whole')]
        actors.extend((label,record[role]) for label,record in extras.items())
        for label,actor in actors:
            binary=Path(actor['path'],actor['binary'])
            assert digest(binary)==actor['binary_sha256']
            assert digest(binary.parent/'entry.o')==proof['object_sha256']
            location,linked,_=instructions(binary,name,out/(role+'-'+label.replace('/','-')+'.asm'))
            assert all(linked[pc]==bits for pc,bits in verified_words.items())
            preserved_name,a,z=preserved
            _,retained,_=instructions(binary,preserved_name)
            assert [retained[pc] for pc in range(a,z+4,4)]==prior_body
            proof['matched'][label]=dict(root=actor['entry_address'],function=location,loop=location+lo)
    if sampled and key=='backprop/stock':
        where=Path(trial+'-profile',role)
        binary=where/'mech-entry'
        location,linked,_=instructions(binary,name,out/(role+'-profile.asm'))
        assert digest(binary.parent/'entry.o')==proof['object_sha256']
        assert all(linked[pc]==bits for pc,bits in verified_words.items())
        assert location==proof['matched']['entry/primary']['function']
        pc=location-proof['matched']['entry/primary']['root']
        proof['samples']={}
        for period in (173,277):
            raw=(where/f'samples-{period}.txt').read_text()
            counts=Counter()
            for line in raw.splitlines():
                if line.startswith('1 '):
                    _,n,off,_=line.split(maxsplit=3)
                    counts[int(off)]+=int(n)
            hot_count=sum(counts[pc+i] for i in range(lo,hi+4,4))
            assert hot_count>0
            proof['samples'][period]=dict(total=sum(counts.values()),update=hot_count,
                sum_stack=sum(counts[pc+i] for i in range(lo,hi+4,4) if '[sp' in code[i][1]))
    return proof

result={}
for key in sorted(cases):
    path=Path(trial+'-proof',key)
    path.mkdir(exist_ok=True,parents=True)
    a=inspect(key,Path(parent+'-qualified',key,'original'),'A',path)
    b=inspect(key,Path(trial+'-probe-objects',key),'B',path)
    assert a['groups']==b['groups']==208
    assert b['loop_instructions_per_example']<a['loop_instructions_per_example']
    assert all(a['matched'][sample]['root']==b['matched'][sample]['root'] for sample in a['matched'])
    result[key]={'before':a,'after':b}
    print(key,b['symbol'],a['loop_instructions_per_example'],b['loop_instructions_per_example'],
          a['stack_operands_per_group'],b['stack_operands_per_group'],b.get('samples',''),flush=True)
write(Path(trial+'-proof/results.json'),result)
