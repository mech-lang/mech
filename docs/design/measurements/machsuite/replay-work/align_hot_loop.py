"""Diagnostic only. Control the hot loop address separately from the entry.
Both layouts are scheduled up front, with all 48 blocks retained."""
from collections import defaultdict
from itertools import permutations
from pathlib import Path
from random import Random
import json
import sys
import shutil
from struct import pack_into,unpack_from
from check_sparse_placement import PAGE, worker
from recover_workers import expected, read, write, digest
from time_recovered_matrix import measures, sample

parent,trial=sys.argv[1:3]
dir=Path(trial+'-aligned-placement')
dir.mkdir()
timing=Path(trial+'-matched')
old=read(timing/'plan.json')['actors']
body=read(Path(trial+'-work.json'))
options=[]
actors={}
for k,lane in [('backprop/stock','whole'),('backprop/large','entry')]:
    expected_case=expected(k)
    probe=old[lane][k]
    base=probe['A']['entry_address'] % PAGE
    offsets=[body[k][v]['body'][0] for v in ['before','after']]
    assert offsets[0]-offsets[1]==32
    # Link a private copy at a 32-byte boundary. The original object and
    # all instructions are retained. Only the section alignment field moves.
    qualified=Path(trial+'-qualified',k,'original')
    private=dir/k/'alignment-copy'
    shutil.copytree(qualified,private,ignore=shutil.ignore_patterns('mech-*'))
    obj=private/'entry.o'
    orig=obj.read_bytes()
    revised=bytearray(orig)
    assert revised[104:110]==b'__text' and unpack_from('<I',revised,156)[0]==7
    assert digest(obj)==probe['B']['object_sha256']
    pack_into('<I',revised,156,5)
    assert revised[:156]==orig[:156] and revised[160:]==orig[160:]
    obj.write_bytes(revised)
    for mode,delta in [('entry',0),('loop',32)]:
        key=f'{k}/{lane}/{mode}'
        links={r:(private if r=='B' and delta else Path(label+'-qualified',k,'original'))
            for r,label in [('A',parent),('B',trial)]}
        paths={role:worker(src,role,lane,base+(0 if role=='A' else delta),
                           dir/k/lane/mode,expected_case,digest(src/'entry.o'))
               for role,src in links.items()}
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
          original_sha256=digest(timing/'results.json'),actors=actors,schedule=blocks,hot_body_offsets=offsets)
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
