"""Rebuild work counts from the unchanged corpus and hash each profiled object."""
from pathlib import Path
from itertools import product
from collections import Counter
from recover_workers import read, write, digest
from attribute_float_range import summarize
from attribute_score_row import instructions

stem='nested-fold'
baseline='indexed-float'
profile=Path(stem+'-md-profile')
prior_profile=Path('float-empty-md-profile')
plan=read(Path(stem+'-matched/plan.json'))
summarize(Path(stem+'-qualified'),profile,Path(stem+'-md-work.json'))
before=read(Path('float-empty-md-work.json'))
after=read(Path(stem+'-md-work.json'))
facts={}
for size in ('small','stock','large'):
    case='md-grid/'+size
    fixture=read(Path('cases')/case/'typed-fixture.json')
    counts=fixture['inputs']['counts']['values']
    side=round(len(counts)**(1/3))
    assert side**3==len(counts)
    roll=Counter()
    for point,(x,y,z) in zip(counts,product(range(side),repeat=3),strict=True):
        for dx,dy,dz in product((-1,0,1),repeat=3):
            ix,iy,iz=x+dx,y+dy,z+dz
            active=all(0<=k<side for k in (ix,iy,iz))
            reach=counts[ix*side**2+iy*side+iz] if active else 0
            roll[reach]+=point
    points=sum(counts)
    spans=sum(roll.values())
    live=spans-roll[0]
    members=sum(k*v for k,v in roll.items())
    expected=read(Path('float-range-md-census.json'))[size]
    assert [points,spans,roll[0],members]==[expected[k] for k in ('active_points','ranges','empty','members')]
    record={'points':points,'ranges':spans,'nonempty':live,'members':members,
            'coordinate_descriptor_groups':[live,points],
            'conditional_range_tests':spans,'nonempty_span_tests':live}
    for role,compiler,folder,work in [('A',baseline,prior_profile,before[size]),('B',stem,profile,after[size])]:
        q=Path(compiler+'-qualified')/case/'original'
        obj=q/'entry.o'
        meta=read(q/'entry.metadata.json')
        measured=plan['actors']['entry'][case][role]
        assert digest(obj)==work['object_sha256']==digest(folder/size/'entry.o')==meta['object_sha256']
        assert digest(Path(measured['path'])/'entry.o')==digest(obj)
        run,=meta['ordered_float_range_folds']
        assert run['streams']==3 and run['accumulators']==3 and run['entry']==work['run']['entry']
        assert run.get('outer_trip_limit')==(None if role=='A' else spans//points)
        start,end=work['steady_range']
        origin,asm=instructions(folder/size/'mech-entry.asm')
        body=[asm[i][0] for i in range(start,end+4,4)]
        assert len(body)==41 and body.count('fdiv')==1
        samples=sum(s['execution'] for s in work['samples'].values())
        stack=sum(s['entry_stack'] for s in work['samples'].values())
        inside=sum(s['fold'] for s in work['samples'].values())
        details=read(folder/'results.json')[size]['samples']
        clang_samples=sum(sum(details['clang-'+period]['symbols'].values()) for period in ('173','277'))
        clang_stack=sum(details['clang-'+period]['stack_samples'] for period in ('173','277'))
        record[role]=dict(code_bytes=meta['code_bytes'],frame=meta['stack_bytes'],body=body,
                          object_sha256=digest(obj),samples=samples,stack_fraction=stack/samples,
                          fold_fraction=inside/samples,clang_stack_fraction=clang_stack/clang_samples)
    print(size,points,live,members,[(round(record[r]['stack_fraction']*100,1),
        round(record[r]['fold_fraction']*100,1),round(record[r]['clang_stack_fraction']*100,1)) for r in ['A','B']])
    facts[size]=record
write(Path(stem+'-work.json'),facts)
