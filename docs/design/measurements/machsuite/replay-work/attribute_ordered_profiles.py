"""Validate machine counts and sampled PCs of the exact linked single-stream square helpers."""
from pathlib import Path
from recover_workers import read,write
from attribute_score_row import instructions

stem='grouped-squares'
profiles=Path(stem+'-profile')
timing=read(Path(stem+'-matched/plan.json'))
work=read(Path(stem+'-work.json'))
results=read(profiles/'results.json')
for size in ('stock','large'):
    addresses=[]
    for i,role in enumerate("AB"):
        folder=profiles/size/role
        entry,_=instructions(folder/'root.asm')
        expected=timing['actors']['entry']['backprop/'+size][role]
        assert expected['entry_address']==entry
        begin,code=instructions(folder/'fold.asm')
        assert len(code)*4==work[size]['worker'][i]['helper_bytes']
        addresses.append(begin)
        row=work[size]['worker'][i]
        row['helper_address']=begin
        row['entry_address']=entry
        row['sampled']={}
        for period in (173,277):
            data=results[f'{size}/{role}/{period}']
            helper=data['symbols']['ordered fold']
            total=sum(data['symbols'].values())
            row['sampled'][period]=dict(helper=helper,total=total)
            print(size,role,period,round(100*helper/total,2))
    print(size,'linked helper addresses:',[hex(x) for x in addresses])
write(Path(stem+'-linked.json'),work)
