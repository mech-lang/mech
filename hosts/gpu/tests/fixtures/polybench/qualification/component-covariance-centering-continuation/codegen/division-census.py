"""Count actual dynamic F64 division operations in the scored Object."""
import runpy
from collections import Counter
from common import *

api=runpy.run_path(str(HERE/'count-native.py'))
candidate=HERE/'qualified/arm/arm.json'
codegen={}
for role, manifest in (('A',BASE),('B',candidate)):
    arm=read(manifest)
    codegen[role]={}
    for form, item in arm['inventory']['cases']['covariance'].items():
        obj=valid(item['object'])
        metadata=read(valid(item['metadata']))
        symbol=metadata['symbol']
        start=api['MACH']['symbol'](obj.parent,str(obj),symbol)
        machine=api['disassemble'](obj)
        selected={key: op['op'] for key,op in machine.items()
                  if start<=key<start+metadata['code_bytes'] and op['op'] in ('fdiv','fdiv.2d')}
        out=HERE/'census'/role/form
        receipt=api['run_counts'](obj.parent,out,symbol,selected)
        reached=Counter()
        for site in receipt['sites']:
            reached[site['group']]+=site['hits_per_call']
        scalar_lanes=reached['fdiv']+2*reached['fdiv.2d']
        assert scalar_lanes==812,(role,form,reached)
        codegen[role][form]={'object_sha256':sha(obj),
            'operation_counts':reached,'divided_f64_cells':scalar_lanes,
            'count_receipt_sha256':sha(out/'counts.json')}
        print(role,form,dict(reached),scalar_lanes,flush=True)
paper=HERE/'covariance-centering-continuation-physical.json'
physical=read(paper)
physical['machine_code']=codegen
write(paper,physical)
