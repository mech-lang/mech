"""A clipped grid alone does not authorize the scaled-index shortcut."""
from pathlib import Path
from verify_scaled_edges import source,form_inputs,stem,parent
from recover_workers import digest,run,write,read
from itertools import product
import json
base='(slot - 1u64) * 2u64 + 1u64'
cases={'shifted_origin':source.replace(base,'(slot - 1u64) * 2u64 + 2u64'),
       'mixed_scale':source.replace('low := '+base,'low := (slot - 1u64) * 2u64 + (active? | true => row | false => 1u64)'),
       'shape_alias':source.replace('lengths[slot]','lengths[1u64]'),
       'inverse_count':source.replace('low + lengths[slot]','low + (1u64 - lengths[slot])'),
       'cross':source.replace('(row - 1u64) * 2u64 + col','row * col'),
       'other_read':source.replace('low + lengths[slot]','low + lengths[slot] + lengths[1u64]')}
out=Path(stem+'-declines')
records={}
for key,code in cases.items():
 assert source!=code
 outputs=[]
 for who,form in product(('before','after'),('original','decoded')):
    folder=out/key/who/form
    folder.mkdir(parents=True,exist_ok=True)
    driver=Path.cwd()/(parent+'-compiler' if who=='before' else stem+'-probe-compiler')/'candidate-driver'
    (folder/'main.mec').write_text(code)
    write(folder/'inputs.json',form_inputs())
    sel='emit-compact' if form=='original' else 'emit-compact-decoded'
    result=json.loads(run([driver,'main.mec','inputs.json','0',sel+'=entry.o'],folder,'compile'))
    assert result['status']=='ok',(key,who,form,result)
    meta=read(folder/'entry.metadata.json')
    assert digest(folder/'entry.o')==meta['object_sha256']
    outputs.append(meta['object_sha256'])
 assert len(set(outputs))==1,(key,outputs)
 records[key]=outputs
 print(key,'unchanged in both forms')
write(out/'results.json',records)
