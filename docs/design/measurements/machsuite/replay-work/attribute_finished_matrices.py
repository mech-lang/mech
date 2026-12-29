"""Verify final matrix publication and the reached heap counts independently of the timer."""
from pathlib import Path
from recover_workers import read, write, digest
import sys
prev,stem=sys.argv[1:]
probe=read(Path(stem+'-probe-objects/results.json'))
assert len(probe)==30 and all(key.startswith('backprop/')==r['changed'] for key,r in probe.items())
seen={}
for size in ['small','stock','large']:
    key='backprop/'+size
    inputs=read(Path('cases')/key/'typed-inputs.json')
    examples=inputs['examples']['shape'][0]
    sizes=[len(inputs[s]['values']) for s in ['first-weights','second-weights','output-weights']]
    def inspect(label,form):
        path=Path(label+'-qualified')/key/form
        m=read(path/'entry.metadata.json')
        assert m['object_sha256']==digest(path/'entry.o')
        return dict(size=m['code_bytes'],frame=m['stack_bytes'], object=m['object_sha256'],eligible=[v['site'] for v in m['pointwise_division_reuse']])
    for form in ['original','decoded']:
        a,b=[inspect(label,form) for label in [prev,stem]]
        assert b['object']==probe[key]['sha256'] and a['object']!=b['object']
        diff=set(b['eligible'])-set(a['eligible'])
        assert len(diff)==len(sizes) and set(a['eligible'])<set(b['eligible'])
        folder=Path(stem+'-replay')/size/form
        stock=[]
        for mode in ['bounded','probe']:
            before,after=[(folder/role/(mode+'.stdout')).read_text().splitlines() for role in 'AB']
            if mode=='bounded':assert before==after
            assert [w for w in before if w.startswith('word ')]==[w for w in after if w.startswith('word ')]
            assert len([w for w in after if w.startswith('word ')])==5251
            if mode=='probe':
                stock=[[int(v) for v in rows[0].split()[1:]] for rows in (before,after)]
        left,right=stock
        delta=[x-y for x,y in zip(left,right)]
        assert delta==[0,0,examples*len(sizes),examples*len(sizes),examples*8*sum(sizes),0,0,0],(key,delta)
        seen[size+'/'+form]=dict(before=a,after=b,scales=sorted(diff),steps=examples,cells=sizes,stock=stock,saved_requests=delta[3],saved_payload=delta[4])
    assert seen[size+'/original']==seen[size+'/decoded']
    print(size,examples,'steps',delta[3],'fewer allocations',delta[4],'fewer bytes requested',a['size'],b['size'],a['frame'],b['frame'])
edges=read(Path(stem+'-edge-check/results.json'))
for k,result in edges.items():
    assert result['cases']==224
    before,after=result['requests']
    if k.split('/')[0] in ['scalar','reverse','last']:
        assert [before,after]==['2 272','1 136']
    else:
        assert before==after
write(Path(stem+'-work.json'),seen)
