from itertools import product
from pathlib import Path
from recover_workers import read,write
import sys

result={}
for size in ('small','stock','large'):
    counts=read(Path('cases','md-grid',size,'typed-fixture.json'))['inputs']['counts']['values']
    width=round(len(counts)**(1/3))
    grid=dict(zip(product(range(width),repeat=3),counts,strict=True))
    active=[(center,points) for center,points in grid.items() if points]
    rows=[]
    for center,points in active:
        neighbors=[grid[key] for key in product(*(range(max(0,c-1),min(width,c+2)) for c in center))]
        rows.append((points,sum(bool(n) for n in neighbors),sum(neighbors)))
    result[size]=dict(
        points=sum(n for n,_,_ in rows), occupied_cells=len(rows),
        nonempty_range_visits=sum(n*m for n,m,_ in rows),
        nonempty_ranges_per_cell=sum(m for _,m,_ in rows),
        nonempty_ranges_per_point_pair=sum(((n+1)//2)*m for n,m,_ in rows),
        candidate_neighbor_visits=sum(n*m for n,_,m in rows),
        candidate_neighbor_loads_per_point_pair=sum(((n+1)//2)*m for n,_,m in rows),
    )
    print(size,result[size],flush=True)
write(Path(sys.argv[1]),result)
