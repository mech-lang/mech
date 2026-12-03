"""Count reached destination traffic and unchanged ordered products in streamed ATAX."""
from collections import Counter
import re
import runpy
from common import *

api=runpy.run_path(str(SCRATCH/'row-run-projection-suite/count-native.py'))
subject='mech_compact_f64_streamed_product_column'
loaded={'A':{0x1694,0x16b0,0x16c4,0x16d8,0x16ec},
        'B':{0x1688,0x16a4,0x16b8,0x16cc,0x16e0,0x186c,0x1894,0x18b4,0x18d4,0x18f4}}
result={}
for role, path in [('A',BASE),('B',HERE/'qualified/arm/arm.json')]:
    result[role]={}
    for form in ('original','decoded'):
        row=read(path)['inventory']['cases']['atax'][form]
        obj=valid(row['object'])
        meta=read(valid(row['metadata']))['automatic_matrix_storage']['streamed_column_product']['arithmetic']
        assert meta['symbol']==subject
        begin=api['MACH']['symbol'](HERE,obj,subject)
        end=begin+meta['code_bytes']
        sites={}
        for at,inst in api['disassemble'](obj).items():
            if not begin<=at<end:
                continue
            if inst['op']=='str' and inst['args'].startswith('q') and not '[sp' in inst['args']:
                sites[at]='result_stores'
            elif at in loaded[role]:
                assert inst['op']=='ldr' and inst['args'].startswith('q'),inst
                sites[at]='result_loads'
            elif inst['op']=='fmul.2d':
                sites[at]='consumer_products' if re.search(r'\bv\d+\[[01]\]$',inst['args']) else 'producer_products'
        assert loaded[role]<set(sites)
        trace=api['run_counts'](obj.parent,HERE/'probes'/role/form,subject,sites)
        histogram=Counter()
        for site in trace['sites']:
            histogram[site['group']]+=site['hits_per_call']
        wants={'A':(777,798), 'B':(399,420)}[role]
        assert histogram==dict(result_loads=wants[0],result_stores=wants[1],producer_products=798,consumer_products=798),histogram
        result[role][form]={'counts':dict(histogram),'native_body':meta,'sha256':trace['object_sha256'],
            'work_receipt_sha256':sha(HERE/'probes'/role/form/'counts.json'),'output':trace['full_output_sha256']}
        print(role,form,dict(histogram),flush=True)
assert result['A']['original']['output']==result['B']['original']['output']
write(HERE/'output-work.json',result)
