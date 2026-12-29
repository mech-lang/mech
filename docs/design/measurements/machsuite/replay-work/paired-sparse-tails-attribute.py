"""Count executed sparse-row paths from linked objects and their actual offsets."""
from collections import Counter
from math import isfinite
from pathlib import Path
import re
import subprocess
import sys

from attribute_window import decode
from profile_radix_hot_paths import OBJDUMP
from recover_workers import digest, read, write

parent, stem = sys.argv[1:3]
timed = '--timed' in sys.argv
cases = read(Path(stem + '-probe-objects/results.json'))
assert len(cases) == 30
assert {k for k, v in cases.items() if v['changed']} == {
    'spmv/' + size for size in ('small', 'stock', 'large')
}
if timed:
    schedule = read(Path(stem+'-matched/plan.json'))

def target_address(operands):
    return int(operands.split('<', 1)[0].strip().rsplit(' ', 1)[-1], 16)

def span(first, last):
    return list(range(first, last+4, 4))

def trace_paths(widths, after):
    row = 0
    n = len(widths)
    while row < n:
        width = widths[row]
        pair_rows = row + 1 < n and min(width, widths[row+1]) >= 2
        if not after:
            path = span(0x1c,0x44 if row+1<n else 0x24)
            if pair_rows:
                other = widths[row+1]
                path += span(0x104,0x174)
                path += span(0x178,0x17c) if width==2 else [0x180]+span(0x184,0x1a8)*(width-2)
                path += span(0x1ac,0x1b8)+span(0x1bc,0x1e0)*(other-2)
                row += 2
                path += span(0x1e4,0x1f8 if row==n else 0x200)
            else:
                path += span(0x48,0x58)
                if width == 1:
                    path += span(0x5c,0x60)+span(0x6c,0x78)+span(0xc4,0xe8)
                else:
                    path += span(0x7c,0xc0)+span(0xc4,0xe8)*(width-2)
                row += 1
                path += span(0xec,0xf4 if row==n else 0x100)
            yield path
            continue

        path = span(0x24,0x4c if row+1<n else 0x2c)
        if pair_rows:
            first, second = width-2,widths[row+1]-2
            path += span(0x12c,0x198)
            if first == 0:
                path += span(0x19c,0x1a0)
            else:
                pairs, last = divmod(first, 2)
                path += span(0x1a4,0x1ac)
                if pairs:
                    path += span(0x1b0,0x1b4)+span(0x1c0,0x1fc)*pairs+span(0x200,0x204)
                else:
                    path += span(0x1b8,0x1bc)
                if last:
                    path += span(0x208,0x220)
            path += span(0x224,0x230)
            if second:
                pairs, last = divmod(second, 2)
                path += span(0x234,0x240)
                if pairs:
                    path += span(0x244,0x280)*pairs+span(0x284,0x288)
                if last:
                    path += span(0x28c,0x2a4)
            row += 2
            path += span(0x2a8,0x2bc if row==n else 0x2c4)
        else:
            path += span(0x50,0x60)
            if width == 1:
                path += span(0x64,0x68)+span(0x74,0xa8)
            else:
                pairs, last = divmod(width, 2)
                path += [0xac]+span(0xb0,0xec)*pairs+span(0xf0,0xf4)
                if last:
                    path += span(0xf8,0x110)
            row += 1
            path += span(0x114,0x11c if row==n else 0x128)
        yield path

def census(asm, widths, after):
    controls = (
        [(0x2c,'b.hs',0x50),(0x4c,'b.ls',0x12c),(0x60,'b.ls',0xac),(0x68,'b.lo',0x74),
         (0x70,'b',0x114),(0x78,'b.hi',0x2d8),(0x88,'b.hs',0x2d8),(0xa4,'b.lo',0x80),
         (0xa8,'b',0x114),(0xc0,'b.hs',0x2d8),(0xec,'b.ls',0xb0),(0xf4,'b.hs',0x114),
         (0x100,'b.hs',0x2d8),(0x11c,'b.hs',0x2c8),(0x128,'b',0x24),(0x154,'b.hs',0x2d8),
         (0x198,'b.lo',0x1a4),(0x1a0,'b',0x224),(0x1ac,'b.hs',0x1b8),(0x1b4,'b',0x1c0),
         (0x1bc,'b',0x208),(0x1d0,'b.hs',0x2d8),(0x1fc,'b.ls',0x1c0),(0x204,'b.hs',0x224),
         (0x210,'b.hs',0x2d8),(0x230,'b.hs',0x2a8),(0x240,'b.hs',0x28c),(0x254,'b.hs',0x2d8),
         (0x280,'b.ls',0x244),(0x288,'b.hs',0x2a8),(0x294,'b.hs',0x2d8),(0x2bc,'b.hs',0x2c8),
         (0x2c4,'b',0x24)] if after else
        [(0x24,'b.hs',0x48),(0x44,'b.ls',0x104),(0x58,'b.ls',0x7c),(0x60,'b.lo',0x6c),
         (0x78,'b',0xc4),(0xc0,'b.eq',0xec),(0xe8,'b.lo',0xc4),(0xf4,'b.hs',0x204),
         (0x100,'b',0x1c),(0x174,'b.lo',0x180),(0x17c,'b',0x1ac),(0x1a8,'b.lo',0x184),
         (0x1b8,'b.hs',0x1e4),(0x1e0,'b.lo',0x1bc),(0x1f8,'b.hs',0x204),(0x200,'b',0x1c)]
    )
    for pos, op, dst in controls:
        assert pos in asm and (asm[pos][0], target_address(asm[pos][1])) == (op,dst), (
            pos,op,dst,asm.get(pos)
        )
    visits = [addr for path in trace_paths(widths, after) for addr in path]
    ops = Counter(asm[addr][0] for addr in visits)
    pairs = sum(asm[addr][0]=='ldp' and asm[addr][1].startswith('d') for addr in visits)
    gathers = sum(asm[addr][0]=='ldr' and re.search(r'\[x3, x\d+, lsl #3\]',asm[addr][1]) is not None
                  for addr in visits)
    assert ops['str']==len(widths)
    assert ops['fmul']+2*ops['fmul.2d']==ops['fadd']+2*ops['fadd.2d']==gathers==sum(widths)
    assert not any('[sp' in asm[addr][1] for addr in visits)
    assert not any(op.startswith(('fmadd','fmla','fms')) for op in ops)
    # Count pair loads only when the instructions read a weight pair.
    if after:
        assert ops['fmul']==gathers-2*ops['fmul.2d'] and pairs>0
    else:
        assert pairs==0
    return dict(instructions=len(visits), branches=sum(n for op,n in ops.items()
        if op=='b' or op.startswith('b.')), pair_loads=pairs, gathers=gathers, opcodes=dict(ops))

def instructions(text):
    items = re.findall(r'(?m)^[ \t]*([0-9a-f]+):[ \t]+([0-9a-f]{8})[ \t]+',text)
    return int(items[0][0],16), [word for _,word in items]

def inspect(folder, area, role, key, widths):
    obj=folder/'entry.o'
    meta=read(folder/'entry.metadata.json')
    proof,=meta['ordered_gather_folds']
    assert proof['fixed_width'] is None and proof['rows']==len(widths)
    sha=digest(obj)
    assert sha==meta['object_sha256']
    symbols=subprocess.check_output([Path(OBJDUMP).with_name('llvm-nm'),'-n',obj],text=True)
    sym,=re.findall(r'(?m)^[a-f0-9]+ [tT] _(\.Lfn\d+)$', symbols)

    def disassemble(binary, label):
        text=subprocess.check_output([OBJDUMP,'-d','--disassemble-symbols=_'+sym,binary],text=True)
        (area/(role+'-'+label+'.asm')).write_text(text)
        return text

    raw=disassemble(obj,'object')
    _,code=instructions(raw)
    result=dict(sha=sha, leaf_bytes=4*len(code), proof=proof,
                rows=census(decode(raw), widths, role=='B'))
    if timed:
        offsets={}
        for lane in ('entry','whole'):
            actor=schedule['actors'][lane][key][role]
            binary=Path(actor['path'],actor['binary'])
            assert digest(binary)==actor['binary_sha256'] and digest(binary.parent/'entry.o')==sha
            addr,live=instructions(disassemble(binary,lane))
            assert live[:len(code)]==code
            offsets[lane]=addr
        result['addresses']=offsets
    return result

reports={}
for key,case in cases.items():
    if not case['changed']:
        continue
    data=read(Path('cases',key,'typed-inputs.json'))
    offsets=data['offsets']['values']
    widths=[j-i for i,j in zip(offsets,offsets[1:])]
    assert min(widths)>0 and offsets[0]==0 and offsets[-1]==len(data['columns']['values'])==len(data['weights']['values'])
    assert all(0<=k<len(data['vector']['values']) for k in data['columns']['values'])
    assert all(isfinite(x) for stream in ('weights','vector') for x in data[stream]['values'])
    area=Path(stem+'-proof',key)
    area.mkdir(exist_ok=True,parents=True)
    before=inspect(Path(parent+'-qualified',key,'original'),area,'A',key,widths)
    after=inspect(Path(stem+'-probe-objects',key),area,'B',key,widths)
    a,b=before['rows'],after['rows']
    assert before['proof']==after['proof'] and after['sha']==case['sha256']
    assert a['gathers']==b['gathers']
    if timed:
        assert before['addresses']==after['addresses']
    reports[key]=dict(before=before,after=after)
    print(key,'leaf bytes',before['leaf_bytes'],after['leaf_bytes'],'instructions',a['instructions'],b['instructions'],
          'branches',a['branches'],b['branches'],'paired weights',b['pair_loads'],flush=True)
write(Path(stem+'-proof/results.json'),reports)
