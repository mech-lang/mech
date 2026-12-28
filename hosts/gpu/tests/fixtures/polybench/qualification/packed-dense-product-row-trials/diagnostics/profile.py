"""Sample the retained product chains and the byte-verified strict C routines."""
from collections import Counter
import hashlib
import json
from pathlib import Path
import re
import shutil
import struct
import subprocess

here=Path(__file__).resolve().parent
scratch=here.parent
repo=Path("/Users/cim310/.codex/worktrees/polybench-pr1000/mech")
fixtures=repo/"hosts/gpu/tests/fixtures/polybench"
cases={c['name']:c for c in json.loads((fixtures/'cases.json').read_bytes())['cases']}
published=scratch/'shared-matvec-six-row-groups/full-qualified/entry'
index=json.loads((scratch/'full-ordinary-controls/qualified/index.json').read_bytes())['cases']
support=scratch/'shared-matvec-current-cost'

def checksum(path):
    with Path(path).open('rb') as f:
        return hashlib.file_digest(f,'sha256').hexdigest()

def read_assembly(binary, symbol):
    asm=subprocess.check_output(['xcrun','llvm-objdump','-d',
        '--disassemble-symbols='+symbol,binary],text=True)
    code={}
    for match in re.finditer(r'(?m)^\s*([0-9a-f]+):\s+([0-9a-f]{8})\s+(\S+)(.*)$',asm):
        code[int(match[1],16)] = (int(match[2],16),match[3],match[4].strip())
    assert code,(binary,symbol)
    return asm,code

def bytes_at(binary, start, length):
    image=Path(binary).read_bytes()
    assert image[:4]==bytes.fromhex('cffaedfe')
    load=32
    for _ in range(struct.unpack_from('<I',image,16)[0]):
        kind,size=struct.unpack_from('<II',image,load)
        if kind==0x19:
            vm,_,offset,stored=struct.unpack_from('<QQQQ',image,load+24)
            if vm<=start and start+length<=vm+stored:
                pos=offset+start-vm
                return image[pos:pos+length]
        load+=size
    raise ValueError((binary,start,length))

def extract_c(folder, case):
    lanes={}
    payload=None
    for boundary,key in [('entry','strict_kernel'),('whole','control')]:
        ref=index[case][key]
        binary=Path(ref['path'])
        assert checksum(binary)==ref['sha256']
        asm,code=read_assembly(binary,'_kernel_'+case)
        assert all(op not in ('adr','adrp','blr','bl') for _,op,_ in code.values())
        origin=min(code)
        length=max(code)+4-origin
        source=bytes_at(binary,origin,length)
        assert source==b''.join(struct.pack('<I',inst[0]) for _,inst in sorted(code.items()))
        if payload is None:
            payload=source
        else:
            assert payload==source,(case,boundary)
        (folder/f'strict-{boundary}.asm').write_text(asm)
        lanes[boundary]={'original_executable_sha256':ref['sha256'],'offset':origin,'bytes':length}
    (folder/'strict-kernel.bin').write_bytes(payload)
    (folder/'strict-kernel.S').write_text(
        '.text\n.p2align 4\n.globl _strict_products\n_strict_products:\n'+
        ''.join(f'.long 0x{word:08x}\n' for word, in struct.iter_unpack('<I',payload)))
    return payload,lanes

def strict_driver(folder, case):
    sample=cases[case]
    src=['#include <assert.h>','#include <inttypes.h>','#include <stdio.h>',
        '#include <stdlib.h>','#include <string.h>','#include <math.h>',
        'void profile_start(void *, size_t, unsigned);','void profile_stage(int);','void profile_end(void);']
    order=['tmp','A','B','C','D'] if case=='2mm' else ['E','A','B','F','C','D','G']
    argv=', '.join(f'arg_{f}' for f in order)
    declaration=', '.join('double *' for f in order)
    if case=='2mm':
        declaration='double, double, '+declaration
        argv=f'{sample["inputs"]["alpha"].hex()}, {sample["inputs"]["beta"].hex()}, '+argv
    src.append(f'extern void strict_products({declaration});')
    for field in order:
        initial=sample['inputs'][field]['values']
        init=', '.join(float(v).hex() for v in initial)
        src.append(f'_Alignas(4096) static double arg_{field}[{len(initial)}];')
        src.append(f'static const double seed_{field}[] = {{{init}}};')
    expected=sample['expected']
    count=len(expected)
    src.append('static const double expected[] = {'+', '.join(float(x).hex() for x in expected)+'};')
    visible=order[-1]
    src.extend([
        'int main(int argc, char **argv) {',
        '    if (argc != 4) return 2;',
        '    unsigned count = strtoul(argv[1], 0, 10);',
        '    for (unsigned i=0; i<=count; ++i) {',
    ])
    for field in order:
        src.append(f'        if (i == 0) memcpy(arg_{field}, seed_{field}, sizeof(arg_{field}));')
    if case=='2mm':
        src.append('        if (i > 0) memcpy(arg_D, seed_D, sizeof(arg_D));')
    src.extend([
        '        if (i == 1) profile_start((void *)strict_products, strtoul(argv[2],0,10), strtoul(argv[3],0,10));',
        '        profile_stage(1);',
        f'        strict_products({argv});',
        '        profile_stage(2);',
        f'        if (i == 0) for (int at=0; at<{count}; ++at) assert(arg_{visible}[at] == expected[at]);',
        '        profile_stage(0);',
        '    }',
        '    if (count) profile_end();',
        '    return 0;',
        '}',
    ])
    (folder/'strict-driver.c').write_text('\n'.join(src)+'\n')

def build(folder, case):
    source=published/case/'original'
    folder.mkdir(exist_ok=True)
    for f in ('entry.o','entry.metadata.json','packets.rs'):
        shutil.copyfile(source/f,folder/f)
    shutil.copytree(source/'compact_runtime',folder/'compact_runtime',dirs_exist_ok=True)
    shutil.copyfile(support/'sampler.c',folder/'sampler.c')
    worker=(support/'profile-worker.rs').read_text()
    worker=worker.replace('let [calls, code_size, period]','let [calls, code_size, period, entry_offset]')
    worker=worker.replace('mech_compact_closed_v2 as *const c_void, code_size',
        '(mech_compact_closed_v2 as *const c_void).cast::<u8>().wrapping_sub(entry_offset).cast(), code_size')
    (folder/'main.rs').write_text(worker)
    c_kernel,c_sources=extract_c(folder,case)
    strict_driver(folder,case)
    with (folder/'build.log').open('wb') as log:
        for cmd in (
            ['clang','-O2','-c','sampler.c','-o','sampler.o'],
            ['clang','-O2','strict-driver.c','strict-kernel.S','sampler.o','-o','strict-profile'],
            ['rustc','--edition=2024','-C','opt-level=3','-C','panic=abort','-C','link-arg=sampler.o',
             '-C','link-arg=entry.o','main.rs','-o','mech-profile'],
        ):
            subprocess.run(cmd,cwd=folder,stdout=log,stderr=log,check=True)
    meta=json.loads((folder/'entry.metadata.json').read_bytes())
    names=meta['automatic_matrix_storage']
    object_hash=checksum(folder/'entry.o')
    assert object_hash==meta['object_sha256']
    details={}
    for role,binary,entries in (
        ('mech','mech-profile',{kind:names[kind]['symbol'] for kind in ('arithmetic','ordinary_entry','dynamic_fallback')}),
        ('strict','strict-profile',{'arithmetic':'strict_products'}),
    ):
        sites={}
        for kind,symbol in entries.items():
            asm,code=read_assembly(folder/binary,'_'+symbol)
            (folder/(role+'-'+kind+'.asm')).write_text(asm)
            sites[kind]=code
            if role=='strict':
                assert bytes_at(folder/binary,min(code),len(c_kernel))==c_kernel
        prefix=min(min(code) for code in sites.values())
        extent=max(max(code) for code in sites.values())+4-prefix
        entry=prefix if role=='strict' else min(sites['ordinary_entry'])
        details[role]={'binary':binary,'prefix':prefix,'extent':extent,'entry_offset':entry-prefix,'sites':sites}
    return details,{'mech_object':object_hash,'strict_sources':c_sources,
        'strict_kernel_sha256':checksum(folder/'strict-kernel.bin'),
        'diagnostic_workers':{role:checksum(folder/d['binary']) for role,d in details.items()}}

def measure(folder,details,role,us):
    d=details[role]
    binary=folder/d['binary']
    args=[binary,'100000',str(d['extent']),str(us)]
    if role=='mech':
        args.append(str(d['entry_offset']))
    raw=subprocess.check_output(args,cwd=folder,text=True)
    (folder/f'{role}-{us}.txt').write_text(raw)
    by_region=Counter()
    hot=Counter()
    sites=d['sites']
    for line in raw.splitlines():
        if line.startswith('logical '):
            continue
        stage,count,pc,lr,symbol=line.split(' ',4)
        if int(stage)!=1:
            continue
        count=int(count)
        at=d['prefix']+int(pc)
        region,insn=next(((region,code[at]) for region,code in sites.items() if at in code),
                         (symbol,None))
        by_region[region]+=count
        if insn:
            hot[(region,at-min(sites[region]),insn[1],insn[2])]+=count
    return {'samples':sum(by_region.values()),'regions':dict(by_region),'hot':hot.most_common(30)}

actors={
    'published':scratch/'inline-pair-stable-links/full-qualified/entry',
    'packed-four':scratch/'dense-left-row-packing/qualified/entry',
    'packed-fringe':here/'qualified/entry',
}
ledger={}
verified_c=None
for name,published in actors.items():
    folder=here/name
    details,refs=build(folder,'3mm')
    if verified_c is None:
        verified_c=refs["strict_kernel_sha256"]
    assert refs["strict_kernel_sha256"]==verified_c
    record={'binding':refs}
    for role,period in (('mech',127),('mech',223)):
        item=measure(folder,details,role,period)
        record[f'{role}-{period}']=item
        print(name,role,period,item['samples'],item['regions'],flush=True)
    if name=='published':
        for period in (127,223):
            item=measure(folder,details,'strict',period)
            record[f'strict-{period}']=item
            print(name,'strict',period,item['samples'],item['regions'],flush=True)
    ledger[name]=record
(here/'summary.json').write_text(json.dumps(ledger,indent=2)+chr(10))
