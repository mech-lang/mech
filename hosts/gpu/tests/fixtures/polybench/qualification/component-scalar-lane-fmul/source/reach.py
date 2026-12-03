"""Count reached packed multiplications, scalar-lane multiplications and broadcasts."""
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
import re
from common import *

source=SCRATCH/'row-run-projection-suite/count-native.py'
namespace={'__file__':str(source),'__name__':'lane_probes'}
exec(compile(source.read_text().replace('"fmul","fmul.2d"','"fmul","fmul.2d","dup.2d","ld1r.2d"'),str(source),'exec'),namespace)
base, candidate=read(BASE),read(HERE/'qualified/arm/arm.json')
names=read(HERE/'changed-training.json')

def census(args):
    name,form,role,arm=args
    rec=arm['inventory']['cases'][name][form]
    obj=valid(rec['object'])
    assembly=namespace['disassemble'](obj)
    sites={}
    for at,inst in assembly.items():
        op=inst['op']
        if op=='fmul.2d':
            sites[at]='scalar_lane' if re.search(r'\bv\d+\[[01]\]$',inst['args']) else 'vector_vector'
        elif op in ('dup.2d','ld1r.2d'):
            sites[at]=op
    assert sites,name
    probe=HERE/'probes'/name/form/role
    if (probe/'counts.json').exists():
        result=read(probe/'counts.json')
        assert result['object_sha256']==sha(obj),probe
        assert result['both_calls_match_uninstrumented_stdout'] and result['untouched_text_outside_sites'],probe
    else:
        result=namespace['run_counts'](obj.parent,probe,'mech_compact_closed_v2',sites)
    counts=Counter()
    for site in result['sites']:
        counts[site['group']]+=site['hits_per_call']
    return name,form,role,{'object':result['object_sha256'],'output':result['full_output_sha256'],
                           'instruction_counts':dict(counts),'counts_receipt':sha(HERE/'probes'/name/form/role/'counts.json')}

jobs=[(name,form,role,arm) for name in names for form in ('original','decoded') for role,arm in (('A',base),('B',candidate))]
results={}
with ThreadPoolExecutor(max_workers=2) as pool:
    for name,form,role,result in pool.map(census,jobs):
        results.setdefault(name,{}).setdefault(form,{})[role]=result
        print(name,form,role,result['instruction_counts'],flush=True)
for name,forms in results.items():
    for arms in forms.values():
        assert arms['A']['output']==arms['B']['output'],name
        def multiplies(r):
            return sum(r['instruction_counts'].get(key,0) for key in ('scalar_lane','vector_vector'))
        assert multiplies(arms['A'])==multiplies(arms['B']),name
        assert (arms['B']['instruction_counts'].get('scalar_lane',0)>0)==(name in ('atax','bicg','mvt')),name
    for role in ('A','B'):
        assert forms['original'][role]['instruction_counts']==forms['decoded'][role]['instruction_counts'],name
write(HERE/'lane-work.json',results)
