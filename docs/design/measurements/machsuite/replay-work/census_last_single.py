"""Model pack-on-reuse for a complete consecutive run after adjacent origin grouping."""
from itertools import product
from collections import Counter
from pathlib import Path
from recover_workers import read,write,digest
import sys
s=sys.argv[1]
out={}
for size in ('small','stock','large'):
    k='md-grid/'+size
    base=Path(s+'-qualified',k,'original')
    meta=read(base/'entry.metadata.json')
    [plan]=[t for t in meta['ordered_float_range_folds'] if t['clipped_rank']==3]
    amount=plan['packed_neighbor_span_bytes'] or 0
    fixture=Path("cases",k,"typed-inputs.json")
    prior=read(Path('consecutive-origins-overlap-census.json'))[k]
    d=read(fixture)
    assert digest(fixture)==prior['fixture']
    xs=d["xs"]["values"];counts=d["counts"]["values"]
    n=round(len(counts)**(1/3));width=len(xs)//len(counts)
    assert len(counts)==n**3 and 0<min(counts)<=max(counts)<=width and width>=4
    grid=dict(zip(product(range(n),repeat=3),counts,strict=True))
    c=Counter()
    for key,length in grid.items():
        near=[grid[p] for p in product(*(range(max(0,x-1),min(n,x+2)) for x in key))]
        assert 1<len(near)<=plan["ordered_range_schedule_capacity"]
        # One remainder only after at least one complete 4-origin traversal.
        # A remainder of three uses overlapping pairs, so it never packs.
        if length>1 and length%4==1:
            c['lone_tails']+=1
            c['source_records']+=len(near)
            c['logical_tail_members']+=sum(near)
            if amount:
                c['copied_cells']+=plan['streams']*sum(near)
                c['packed_read_and_write_bytes']+=2*8*plan['streams']*sum(near)
                c['extra_ranges_without_packing']+=len(near)-1
    assert c['lone_tails']==prior['after']['reused_singles']
    assert c['logical_tail_members']==prior['after']['single_members_after_group']
    assert amount==(0 if size=='small' else 6496)
    out[k]=dict(c,scratch=amount,fixture=digest(fixture),obj=digest(base/'entry.o'),meta=digest(base/'entry.metadata.json'))
    print(k,amount,c['lone_tails'],c['packed_read_and_write_bytes'],c['extra_ranges_without_packing'])
write(Path(s+'-single-tail-costs.json'),out)
