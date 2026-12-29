"""Diagnostic only. Control the hot loop address separately from the entry.
Both layouts are scheduled up front, with all 48 blocks retained."""
from collections import defaultdict
from itertools import permutations
from pathlib import Path
from random import Random
import json
import sys
from check_sparse_placement import PAGE, worker
from align_macho_text import relink_source
from recover_workers import expected, read, write, digest
from time_recovered_matrix import measures, sample

parent,trial=sys.argv[1:3]
dir=Path(trial+'-loop-placement')
dir.mkdir()
timing=Path(trial+'-matched')
old=read(timing/'plan.json')['actors']
body=read(Path(trial+'-proof/results.json'))
hot_offsets={}
options=[]
actors={}
for k,lane in [(f'backprop/{size}', lane) for size in ('small','stock','large') for lane in ('whole','entry')]:
    expected_case=expected(k)
    probe=old[lane][k]
    base=0x2e00
    offsets=[body[k][v]['pc'][0] for v in ['before','after']]
    hot_offsets[k]=offsets
    [before, after]=offsets
    assert 0<base+before-after<PAGE and (before-after)%4==0
    for mode,delta in [('loop',before-after)]:
        key=f'{k}/{lane}/{mode}'
        paths={}
        for role,label in [('A',parent),('B',trial)]:
            folder=Path(label+'-qualified',k,'original')
            identity=probe[role]['object_sha256']
            assert digest(folder/'entry.o')==identity
            if role=='B':
                aligned=Path(trial+'-loop-inputs',k,'original')
                if aligned.exists():
                    folder,identity=aligned,digest(aligned/'entry.o')
                else:
                    folder,identity=relink_source(folder,aligned)
            paths[role]=worker(folder,role,lane,base+(0 if role=='A' else delta),
                               dir/k/lane/mode,expected_case,identity)
        for role,actor in paths.items():
            assert actor['output_sha256']==probe[role]['output_sha256']
        paths['C']=probe['C']
        assert paths['B']['entry_address']-paths['A']['entry_address']==delta
        if mode=='loop':
            assert paths['A']['entry_address']+offsets[0]==paths['B']['entry_address']+offsets[1]
        actors[key]=paths
        options.append(key)

rng=Random(20262040)
orders={s:["".join(order) for order in permutations('ABC')]*8 for s in options}
for values in orders.values():rng.shuffle(values)
blocks=[]
for i in range(48):
    subset=options.copy()
    rng.shuffle(subset)
    blocks.append([(s,orders[s][i]) for s in subset])
assert len(blocks)==48
plan=dict(candidate=read(timing/'results.json')['candidate'],baseline=read(timing/'results.json')['baseline'],
          original_sha256=digest(timing/'results.json'),actors=actors,schedule=blocks,hot_body_offsets=hot_offsets)
write(dir/'plan.json',plan)
samples=defaultdict(list)
fixtures={s:expected('/'.join(s.split('/')[:2])) for s in options}
with (dir/'observations.jsonl').open('x') as log:
    for i,row in enumerate(blocks):
        for key,order in row:
            lane=key.split('/')[-2]
            vals={r:sample(r,actors[key][r],lane,fixtures[key]) for r in order}
            samples[key].append(vals)
            print(json.dumps(dict(block=i,key=key,order=order,time_ns=vals)),file=log,flush=True)
rng=Random(20262041)
draws=[rng.choices(range(48),k=48) for _ in range(10000)]
result={k:measures(rs,draws) for k,rs in samples.items()}
for k,r in result.items():print(k,r,flush=True)
write(dir/'results.json',dict(plan_sha256=digest(dir/'plan.json'),observations_sha256=digest(dir/'observations.jsonl'),cases=result))
