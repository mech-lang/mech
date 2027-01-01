"""Count the exact right-input reads and paired producer bodies in both Object forms."""
from collections import Counter
import re
import runpy
from common import *

api=runpy.run_path(str(SCRATCH/'row-run-projection-suite/count-native.py'))
symbol='mech_compact_f64_streamed_product_column'
loaded={'A':(0x1524,0x15ec,0x1734,0x17b4),'B':(0x1524,0x15ec,0x1738)}
result={}
for role, root in [('A',BASE.parent.parent/'entry'),('B',HERE/'qualified/entry')]:
    by_form={}
    for form in ('original','decoded'):
        directory=root/'atax'/form
        obj=directory/'entry.o'
        meta=read(directory/'entry.metadata.json')['automatic_matrix_storage']['streamed_column_product']['arithmetic']
        start=api['MACH']['symbol'](HERE,obj,symbol)
        end=start+meta['code_bytes']
        dis=api['disassemble'](obj)
        sites={at:'right_loads' for at in loaded[role]}
        for at in sites:
            assert (dis[at]['op']=='ldr' and dis[at]['args'].startswith('q')),dis[at]
        for addr, inst in dis.items():
            if start<=addr<end and inst['op']=='fmul.2d':
                sites[addr]='output_products' if re.search(r'\bv\d+\[[01]\]$',inst['args']) else 'dot_products'
        traced=api['run_counts'](directory,HERE/'probes'/role/form,symbol,sites)
        reached=Counter()
        for site in traced['sites']:
            reached[site['group']]+=site['hits_per_call']
        assert reached=={'right_loads':798 if role=='A' else 420,'output_products':798,'dot_products':798},reached
        if role=='A':
            lengths=[]
            for pc in (0x1730,0x17b0):
                op=[dis[pc+at*4]['op'] for at in range(13)]
                assert op==['ldr','ldr','add','add','sub','fmul.2d','fadd','mov','fadd','cmp','b.eq','mov','b'],op
                lengths.append(len(op))
            # 18 row pairs, each old dot takes 20 continuing iterations and one final iteration.
            grouped_instrs=18*2*(20*13+11)
        else:
            packed=[dis[0x1738+at*4]['op'] for at in range(16)]
            assert packed==['ldr','ldr','ldr','sub','add','add','add','fmul.2d','fadd','mov','fadd','fmul.2d','fadd','mov','fadd','cbnz'],packed
            grouped_instrs=18*21*len(packed)
        by_form[form]={'reached':dict(reached),'grouped_dot_body_instructions':grouped_instrs,
            'code':meta,'object_sha256':traced['object_sha256'],'liveout_sha256':traced['full_output_sha256']}
        print(role,form,dict(reached),grouped_instrs,flush=True)
    assert by_form['original']==by_form['decoded']
    result[role]=by_form
assert result['A']['original']['liveout_sha256']==result['B']['original']['liveout_sha256']
write(HERE/'producer-work.json',result)
