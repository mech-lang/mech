from common import BASE_DRIVER, FIXTURE, HERE, read, sha, write
from qualify_reflections import qualify

original=(FIXTURE/'durbin.mec').read_text()
original_product='r[k - i] * y[i]'
assert original.count(original_product)==1 and '40' in original
folder=HERE/'transfer'
folder.mkdir()
cases={}
for name,length,product,reverse_first in (
    ('short',7,original_product,True),
    ('swapped',11,'y[i] * r[k - i]',False),
    ('shifted',13,'r[(k + 1u64) - i] * y[i]',None),
):
    case=folder/name
    case.mkdir()
    source=case/'program.mec'
    source.write_text(original.replace('#Durbin','#Reflect').replace('40',str(length))
                      .replace(original_product, product))
    inputs={'n':{'u64':length},
            'r':{'shape':[length,1], 'values':[(i%5-2)/16 for i in range(length)]},
            'y':{'shape':[length,1], 'values':[(i%3-1)/32 for i in range(length)]}}
    qualify(BASE_DRIVER,case/'previous',None,source,inputs)
    qualify(HERE/'compiler',case/'candidate',case/'previous',source,inputs)
    receipts={}
    for role in ('previous','candidate'):
        receipt=case/role/'receipt.json'
        forms=read(receipt)
        for form, record in forms.items():
            prefixes=[phase['reflected_prefix_dot'] for phase in record['phase_plans']
                      if 'reflected_prefix_dot' in phase]
            if role=='candidate' and reverse_first is not None:
                [prefix]=prefixes
                assert prefix['maximum']==length
                assert prefix['capture_first']==reverse_first
            else:
                assert not prefixes
                assert any(phase.get('opposing_vector_folds') for phase in record['phase_plans'])
        receipts[role]=sha(receipt)
    cases[name]={'length':length, 'capture_first':reverse_first,
                 'source_sha256':sha(source),'receipt_sha256':receipts,
                 'calls_per_actor':(length+6)*2*3}
write(folder/'checks.json',cases)
