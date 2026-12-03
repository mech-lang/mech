"""Check engagement of the changed 2mm/GEMM fallback with the timed worker's argument."""
from collections import Counter
import re
from common import *

source=SCRATCH/'row-run-projection-suite/count-native.py'
namespace={'__file__':str(source),'__name__':'cold_probes'}
exec(compile(source.read_text(),str(source),'exec'),namespace)
base,candidate=read(BASE),read(HERE/'qualified/arm/arm.json')
result={}
for case in ('2mm','gemm'):
    result[case]={}
    for role,arm in [('A',base),('B',candidate)]:
        row=arm['inventory']['cases'][case]['original']
        obj=valid(row['object'])
        assert namespace['disassemble'](obj)[4]['args']=='x29, x30, [sp, #-16]!'
        root=HERE/'cold-entry'/case/role
        target='mech_compact_closed_dynamic'
        receipt=namespace['run_counts'](obj.parent,root,target,{4:target})
        trace=subprocess.run([root/'counted','sample'],check=True,capture_output=True)
        standard=(obj.parent/'call.stdout').read_bytes().splitlines()
        assert [line for line in trace.stdout.splitlines() if not line.startswith(b'sample ')]==standard
        matches=re.findall(rb'^site 0 (\d+)$',trace.stderr,re.M)
        hits=int(matches[0])
        assert hits==0,(case,role,hits)
        result[case][role]={'timed_mode_fallback_calls':hits,'object':receipt['object_sha256'],
            'same_output':True,'original_closed_dynamic_count':receipt['sites'][0]['hits_two_calls']}
        print(case,role,hits,flush=True)
write(HERE/'cold-entry.json',result)
