"""Check the emitted paired loads and shifted slices in the three Stencil 2D cases."""
from pathlib import Path
from collections import Counter
import re
import subprocess
import sys

from attribute_window import decode, loops
from profile_radix_hot_paths import OBJDUMP
from recover_workers import digest, read, write

parent, stem = sys.argv[1:3]
timed = '--timed' in sys.argv
short = '--short' in sys.argv
sampled = '--profile' in sys.argv
keys = {f'stencil2d/{size}' for size in ('small','stock','large')}
change = read(Path(stem+'-probe-objects/results.json'))
assert len(change)==30 and {k for k,v in change.items() if v['changed']}==keys
original = read(Path('stencil2d-horizontal-load-opportunity.json'))
if timed:
    schedule = read(Path(stem+'-matched/plan.json'))
if sampled:
    samples = read(Path(stem+'-window-profile/results.json'))

def words(text):
    pattern = r'(?m)^[ \t]*([0-9a-f]+):[ \t]+([0-9a-f]{8})[ \t]+'
    tokens = re.findall(pattern,text)
    base = int(tokens[0][0],16)
    end = max(pc for pc, (op,_) in decode(text).items() if op.startswith('ret'))
    return base,[bits for a,bits in tokens if int(a,16)-base<=end]

def inspect(case, folder, role):
    proof = original[case]
    path = Path(stem+'-proof',case)
    path.mkdir(parents=True,exist_ok=True)
    obj = folder/'entry.o'
    metadata = read(folder/'entry.metadata.json')
    sha = digest(obj)
    assert sha==metadata['object_sha256']==(proof['object_sha256'] if role=='A' else change[case]['sha256'])
    def dump(obj,label):
        text = subprocess.check_output([OBJDUMP,'-d','--disassemble-symbols=_.Lfn6',obj],text=True)
        (path/(role+'-'+label+'.asm')).write_text(text)
        return text
    text=dump(obj,'object')
    asm=decode(text)
    _,machine = words(text)
    scan = next((lo,hi) for lo,hi,ops in loops(asm) if ops['sqxtn.2s']>=4)
    main, = [(lo,hi,ops) for lo,hi,ops in loops(asm) if ops['smlal.4s']==24 and ops['smlal2.4s']==24
             and ops['b.lo']==1 and (ops['ext.16b']>0)==(role=='B')]
    lo,hi,ops=main
    bdw=0
    spills=0
    for pc in range(lo,hi+4,4):
        op,args=asm[pc]
        spills += '[sp' in args
        if op in ('ldr','ldur','ldp'):
            lane = args[0]
            if lane in ('q','d','s'):
                bdw += {'q':16,'d':8,'s':4}[lane] * (2 if op=='ldp' else 1)
    expected = proof['present_issued_vector_load_bytes'] if role=='A' else (
        5*20 if short else proof['paired_load_operand_bytes_if_emitted'])
    assert spills==0 and ops['str']==12 and ops['smull.4s']==ops['smull2.4s']==3 and bdw==expected
    assert (ops['ldp'],ops['ext.16b'])==((0,0) if role=='A' else (0,10) if short else (5,10))
    if role=='A':
        assert proof['body_range']==[lo,hi] and proof['body_instructions']==sum(ops.values())
    record=dict(sha=sha,body=[lo,hi],scan=scan,body_instructions=sum(ops.values()),
                bytes_per_group=bdw,leaf_bytes=4*len(machine),ops=dict(ops),spills=spills)
    if timed:
        record['addresses']={}
        for lane in ('whole','entry'):
            actor=schedule['actors'][lane][case][role]
            exe=Path(actor['path'],actor['binary'])
            assert digest(exe)==actor['binary_sha256']
            assert digest(exe.parent/'entry.o')==sha
            addr,linked=words(dump(exe,lane))
            assert linked==machine
            record['addresses'][lane]=addr
    if sampled and role=='B':
        captured=Path(stem+'-window-profile',case,'Lfn6-profile.asm').read_text()
        assert words(captured)[1]==machine and samples[case]['meta']['sha']==sha
        hits=[]
        for k,row in samples[case]['results'].items():
            if not k.startswith('mech-'):continue
            counts=Counter({int(pc):n for pc,n in row['leaf_samples'].items()})
            hits.append(dict(total=sum(row['symbols'].values()),
                scan=sum(counts[i] for i in range(scan[0],scan[1]+4,4)),
                body=sum(counts[i] for i in range(lo,hi+4,4))))
        assert len(hits)==2 and all(x['body']>0 for x in hits)
        record['samples']=hits
    return record

data={}
for key in sorted(keys):
    baseline = inspect(key,Path(parent+'-qualified',key,'original'),'A')
    candidate = inspect(key,Path(stem+'-probe-objects',key),'B')
    data[key]=dict(before=baseline,after=candidate,geometry=original[key])
    print(key,baseline['body_instructions'],candidate['body_instructions'],
          baseline['bytes_per_group'],candidate['bytes_per_group'],
          baseline['leaf_bytes'],candidate['leaf_bytes'],candidate.get('samples'),flush=True)
write(Path(stem+'-proof/results.json'),data)
