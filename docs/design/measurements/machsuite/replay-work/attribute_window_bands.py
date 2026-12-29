"""Verify band geometry and the actual emitted input-packing and row loops."""
import re
from pathlib import Path
from subprocess import check_output
from sys import argv

from attribute_window import decode, loops
from profile_radix_hot_paths import OBJDUMP
from recover_workers import digest, read, write

parent, stem = argv[1:3]
timed = '--timed' in argv
result = Path(stem+'-probe-objects/results.json')
cases = read(result)
selected = {f'stencil2d/{size}' for size in ('stock','large')}
assert len(cases)==30 and selected == {case for case in cases if cases[case]['changed']}
plan = read(Path(stem+'-matched/plan.json')) if timed else None
counts = {}
for key in sorted(selected):
    layout = read(Path('cases',key,'typed-inputs.json'))['source-grid']['shape']
    source = Path('cases',key,'main.mec').read_text()
    first = int(re.search(r'row < (\d+)u64',source)[1])
    width = int(re.search(r'col := \(i - 1u64\) % (\d+)u64',source)[1])
    assert int(re.search(r'col < (\d+)u64',source)[1])==width-2
    assert layout==[1,(first+2)*width]
    band = (4096 - 2*width) // width // 3 * 3
    num, tail = divmod(first,band)
    tiles = [band]*num + ([tail] if tail else [])
    assert len(tiles)>1 and all(n%3==0 for n in tiles)
    counts[key] = dict(width=width, band_count=len(tiles), rows=tiles,
                       packed_before=layout[1], packed_after=(first+2*len(tiles))*width,
                       bytes_before=layout[1]*2, bytes_after=(band+2)*width*2)
    folder = Path(stem+'-proof',key)
    folder.mkdir(parents=True,exist_ok=True)
    for role, obj in (
        ('A',Path(parent+'-qualified',key,'original','entry.o')),
        ('B',Path(stem+'-probe-objects',key,'entry.o')),
    ):
        def dump(binary, at):
            asm = check_output([OBJDUMP,'-d','--disassemble-symbols=_.Lfn6',binary],text=True)
            (folder/f'{role}-{at}.asm').write_text(asm)
            return asm
        def words(text):
            tokens = re.findall(r'(?m)^[ \t]*([a-f0-9]+):[ \t]+([0-9a-f]{8})[ \t]+', text)
            start = int(tokens[0][0],16)
            end = max(pc for pc,(op,_) in decode(text).items() if op.startswith('ret'))
            return start,[bits for pc,bits in tokens if int(pc,16)-start<=end]
        asml = dump(obj,'object')
        asm = decode(asml)
        _, encoding = words(asml)
        inner = loops(asm)
        packers = [(begin,end,ops) for begin,end,ops in inner if ops['sqxtn.2s']==8 and ops['umax.8h']==4]
        [window] = [(begin,end,ops) for begin,end,ops in inner if ops['smlal.4s']==24
                     and ops['smlal2.4s']==24 and ops['b.lo']==1 and ops['str']==12]
        window_size = sum(window[2].values())
        assert len(packers)==(1 if role=='A' else 1+bool(tail)),(key,role,packers)
        assert all(sum(ops.values())==46 and ops['ldp']==8 and ops['stp']==2 for _,_,ops in packers)
        if role=='B':
            byte_pos=next(int(re.search(r'#0x([a-f0-9]+)',arg)[1],16)
                          for _,(op,arg) in list(asm.items())[:10] if op=='mov' and arg.startswith('x16, #0x'))
            assert byte_pos == (counts[key]['bytes_after']+15)//16*16
        assert sum('[sp' in asm[pc][1] for pc in range(window[0],window[1]+4,4))==0
        record = dict(object_sha256=digest(obj),pack_loops=[(begin,end) for begin,end,_ in packers],
                      reached_instructions_per_pack_group=46,main=[window[0],window[1]],
                      instructions_per_24_results=window_size, helper_bytes=len(encoding)*4,
                      stack_scratch=byte_pos if role=='B' else 0)
        if timed:
            record['placement']={}
            for boundary in ('whole','entry'):
                actor = plan['actors'][boundary][key][role]
                linked = Path(actor['path'],actor['binary'])
                assert digest(linked)==actor['binary_sha256']
                assert digest(linked.parent/'entry.o')==record['object_sha256']
                va, linked_bytes = words(dump(linked,boundary))
                assert linked_bytes==encoding
                record['placement'][boundary]=va
        counts[key][role] = record
    if timed:
        assert counts[key]['A']['placement']==counts[key]['B']['placement']
    print(key,counts[key]['bytes_before'],counts[key]['bytes_after'],
          counts[key]['packed_before'],counts[key]['packed_after'],
          counts[key]['A']['instructions_per_24_results'],counts[key]['B']['instructions_per_24_results'])
write(Path(stem+'-proof/results.json'),counts)
