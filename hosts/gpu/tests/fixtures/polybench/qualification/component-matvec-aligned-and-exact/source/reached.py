"""Locate and count the reached shared SIMD row loops in the linked objects."""
import re
import runpy
from common import *

counter = runpy.run_path(str(SCRATCH/'row-run-projection-suite/count-native.py'))['run_counts']
roles = {'A': SCRATCH/'matvec-aligned-results/qualified/entry','B': HERE/'qualified/entry'}
all_results = {}
for role, root in roles.items():
    all_results[role] = {}
    for name in ('bicg','mvt'):
        for form in ('original','decoded'):
            here = root/name/form
            obj = here/'entry.o'
            metadata = read(here/'entry.metadata.json')
            assert metadata['object_sha256']==sha(obj)
            asm = subprocess.check_output(['otool','-tvV','-p','_mech_compact_closed_v2',obj],
                                          text=True)
            code = {}
            for a,op,operands in re.findall(r'(?m)^([0-9a-f]{16})\s+([^\t\n]+)\t([^\n]*)',asm):
                offset = int(a,16)
                if offset < metadata['code_bytes']:
                    code[offset] = (op.strip(),operands)
            loops = []
            for end,(op,arg) in code.items():
                if not op.startswith(('cbnz','b.')):
                    continue
                addr = re.search(r'0x[0-9a-f]+',arg)
                if addr is None:
                    continue
                start = int(addr[0],16)
                if not 0 < end-start < 640 or start not in code:
                    continue
                body = [code[i] for i in range(start,end+1,4)]
                multiply = [start+4*i for i,(op,_) in enumerate(body) if op=='fmul.2d']
                shuffles = sum(op.startswith(('zip','trn','uzp')) for op,_ in body)
                if not shuffles or len(multiply) not in (16,20):
                    continue
                stack = [(op,args) for op,args in body if '[sp' in args or '[x29' in args]
                loops.append({
                    'first':start, 'backedge':end, 'probe':multiply[0],
                    'columns':len(multiply)//2, 'instructions_per_pair':len(body),
                    'stack_instructions_per_pair':len(stack), 'shuffles_per_pair':shuffles,
                })
            assert loops, (role,name,form)
            out=HERE/'probes'/role/name/form
            sites={loop['probe']:'tile-'+str(loop['columns']) for loop in loops}
            report=counter(here,out,'mech_compact_closed_v2',sites)
            for loop in loops:
                row,=[r for r in report['sites'] if r['object_offset']==loop['probe']]
                loop['pairs']=row['hits_per_call']
            total = {width: sum(x['pairs'] for x in loops if x['columns']==width) for width in (8,10)}
            stack = sum(x['pairs']*x['stack_instructions_per_pair'] for x in loops)
            all_results[role][name+'/'+form] = {
                'object_sha256':sha(obj), 'loops':loops, 'row_pairs_by_column_width':total,
                'stack_instructions_in_shared_loops':stack,
                'count_manifest_sha256':sha(out/'counts.json'),
                'entry_code_bytes':metadata['code_bytes'],
                'entry_stack_bytes':metadata.get('stack_bytes'),
            }
            print(role,name,form,total,stack,flush=True)
write(HERE/'reached.json',all_results)
