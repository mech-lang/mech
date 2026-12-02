"""Check both emitted strict C kernel bodies including their external-call destinations."""
import argparse
import hashlib
import json
from pathlib import Path
import re
import struct
import subprocess

def disassembly(path):
    llvm=subprocess.check_output(["xcrun","llvm-objdump","-d",str(path)],text=True)
    symbolic=subprocess.check_output(["otool","-tvV",str(path)],text=True)
    stubs=dict(re.findall(r'(?m)^([0-9a-f]+)\s+bl\s+0x[0-9a-f]+ ; symbol stub for: (\S+)',symbolic))
    instructions=re.findall(r'(?m)^\s*([0-9a-f]+):\s+([0-9a-f]{8})\s+(\S+)',
                            llvm.split('<_kernel_deriche>:',1)[1].split('\n\n',1)[0])
    return [(int(addr,16),int(word,16),op,stubs.get(addr.zfill(16))) for addr,word,op in instructions],symbolic

p=argparse.ArgumentParser()
p.add_argument('pinned',type=Path);p.add_argument('control',type=Path);p.add_argument('out',type=Path)
a=p.parse_args()
base,_=disassembly(a.pinned);current,syms=disassembly(a.control)
assert len(base)==len(current)
differences=[]
for index,((_,left,ins_a,stub_a),(_,right,ins_b,stub_b)) in enumerate(zip(base,current,strict=True)):
    assert ins_a==ins_b
    if left!=right:
        assert ins_a=='bl' and stub_a and stub_a==stub_b
        differences.append({'instruction':index,'external_function':stub_a})
assert [x['external_function'] for x in differences]==['_exp','_exp','_exp','_exp2']
body=syms.split('_complete:\n',1)[1].split('\n_',1)[0]
calls=[row.split('symbol stub for: ')[-1].split('\tbl\t')[-1] for row in body.splitlines() if '\tbl\t' in row]
# The compute segment is contiguous; cleanup has a single three-free block after inspection.
first, second, third, fourth=(i for i,fun in enumerate(calls) if fun=='_clock_gettime')
assert calls[first+1:second]==['_posix_memalign']*3+['_kernel_deriche']
assert calls[fourth-3:fourth]==['_free']*3 and third<fourth-3
assert '_printf' in calls[second+1:third]
def summary(rows):
    code=b''.join(struct.pack('<I',v) for _,v,_,_ in rows)
    return {'raw_sha256':hashlib.sha256(code).hexdigest(),'bytes':len(code)}
result={'pinned_binary_sha256':hashlib.sha256(a.pinned.read_bytes()).hexdigest(),
        'control_binary_sha256':hashlib.sha256(a.control.read_bytes()).hexdigest(),
        'pinned_kernel':summary(base),'whole_kernel':summary(current),'instruction_count':len(base),
        'identical_instruction_words':len(base)-len(differences),'relocated_calls':differences,
        'compute_segment':calls[first+1:second],'cleanup_free_count':3,
        'inspection_outside_timer':True,'publisher_kernel_arithmetic_and_order_identical':True}
a.out.write_text(json.dumps(result,indent=2)+'\n')
print(a.out)
