"""Count the exact state dispatches, ordered terms, and private stores."""
import runpy
from common import *

api=runpy.run_path(str(SCRATCH/'row-run-projection-suite/count-native.py'))
arms={'A':BASE,'B':HERE/'qualified/arm/arm.json'}
sites={
    'A': {0x4c:'state_visit',0xd4:'ordinary_vector',0x1fc:'ordinary_vector',
          0x108:'ordinary_scalar',0x230:'ordinary_scalar'},
    'B': {0x50:'state_visit',0xe0:'ordinary_vector',0x3e0:'ordinary_vector',
          0x114:'ordinary_scalar',0x414:'ordinary_scalar',0x230:'shared_vector',
          0x284:'shared_scalar',0x2e8:'dependent_term',
          0x340:'first_paired_store',0x348:'second_paired_store'},
}
report={}
for role,arm in arms.items():
    records=read(arm)['inventory']['cases']['cholesky']
    report[role]={}
    for form,data in records.items():
        obj=valid(data['object'])
        phase=read(valid(data['metadata']))['numeric_phases'][0]
        drain=HERE/'probes'/role/form
        counts=api['run_counts'](obj.parent,drain,phase['symbol'],sites[role])
        totals={name:0 for name in set(sites[role].values())}
        for entry in counts['sites']:
            totals[entry['group']]+=entry['hits_per_call']
        terms=2*totals['ordinary_vector']+totals['ordinary_scalar']
        loads=2*(totals['ordinary_vector']+totals['ordinary_scalar'])
        if role=='B':
            assert totals['shared_vector']==2280 and totals['shared_scalar']==0
            assert totals['first_paired_store']==totals['second_paired_store']==totals['dependent_term']==342
            terms+=4*totals['shared_vector']+2*totals['shared_scalar']+totals['dependent_term']
            loads+=3*(totals['shared_vector']+totals['shared_scalar'])+2*totals['dependent_term']
        assert terms==10659,(role,form,totals)
        report[role][form]={'events':totals,'ordered_product_terms':terms,'prefix_matrix_loads':loads,
                            'phase_code_bytes':phase['code_bytes'],'phase_stack_bytes':phase['stack_bytes'],
                            'object_sha256':sha(obj),'probe_sha256':sha(drain/'counts.json')}
for form in ('original','decoded'):
    a,b=[report[role][form] for role in 'AB']
    assert a['events']['state_visit']-b['events']['state_visit']==648
    assert a['prefix_matrix_loads']-b['prefix_matrix_loads']==2280
write(HERE/'physical.json',report)
print(json.dumps(report,indent=2))
