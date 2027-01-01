"""Count the executed dispatches, arithmetic and stack accesses in the same artifacts."""
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
import re
from runpy import run_path
from common import *

native = run_path(str(HERE/'count-native.py'))
roots = {'A': BASE.parent.parent/'entry', 'B': HERE/'candidate/entry'}


def measure(key):
    role, form = key
    folder=roots[role]/'2mm'/form
    obj=folder/'entry.o'
    arithmetic=read(folder/'entry.metadata.json')['automatic_matrix_storage']['arithmetic']
    root=arithmetic['symbol']
    listing=subprocess.check_output(['nm','-nm', obj],text=True)
    all_symbols=sorted((int(pc,16),name.removeprefix('_')) for pc,name in re.findall(
        r'(?m)^([0-9a-f]{16}) \(__TEXT,__text\) (?:non-external|external) (\S+)$',listing))
    ops=native['disassemble'](obj)
    windows={}
    sites={}
    for i,(start,symbol) in enumerate(all_symbols):
        if symbol==root:
            end=start+arithmetic['code_bytes']
        elif symbol.startswith('mech_compact_f64_row_pair_'):
            end=all_symbols[i+1][0]
            # The first body prologue stack save is unconditional and safe to replay.
            pc=next(pc for pc in sorted(ops) if start<=pc<end and ops[pc]['op']=='stp')
            sites[pc]=(symbol,'outlined tile entry and stack save')
        else:
            continue
        windows[symbol]=(start,end)
        for pc,inst in ops.items():
            if not start<=pc<end or pc in sites:
                continue
            op,args=inst['op'],inst['args']
            if op=='ldrsw' and ops.get(pc-4,{}).get('op')=='adr' and ops.get(pc+8,{}).get('op')=='br':
                group='width table load'
            elif op in ('ldr','str','ldur','stur','ldp','stp'):
                is_stack='[sp' in args or '[x29' in args
                if not is_stack and not re.match(r'[dq]\d+,',args):
                    continue
                group=('stack' if is_stack else 'numerical')+' '+('read' if op.startswith('l') else 'write')
            elif op in ('fmul.2d','fadd.2d','ld1r.2d','dup.2d','add','cmp','mul','madd'):
                group=op
            else:
                continue
            sites[pc]=(symbol,group)
    assert len([x for x in sites.values() if x[1]=='width table load'])>=2
    assert len(windows)==(1 if role=='A' else 15)
    out=HERE/'census'/role/form
    trace=native['run_counts'](folder,out,sites)
    counts=Counter()
    tiles=Counter()
    for site in trace['sites']:
        group=site['group']
        hits=site['hits_per_call']
        if group.startswith('outlined'):
            tiles[site['symbol']]=hits
            counts['stack write']+=hits
        else:
            counts[group]+=hits
    assert sum(tiles.values()) == (0 if role=='A' else 16)
    assert counts['width table load'] == (16 if role=='A' else 2)
    return {'object':sha(obj),'transcript':trace['full_output_sha256'],
            'body':arithmetic,'tile_addresses':windows,'counts':dict(counts),'called_tiles':dict(tiles),
            'evidence_sha256':sha(out/'counts.json')}


jobs=[(role,form) for form in ('original','decoded') for role in roots]
with ThreadPoolExecutor(max_workers=2) as pool:
    reports=dict(zip(jobs,pool.map(measure,jobs),strict=True))
for form in ('original','decoded'):
    old,new=(reports[role,form] for role in ('A','B'))
    assert old['transcript']==new['transcript']
    for inst in ('fmul.2d','fadd.2d','ld1r.2d'):
        assert old['counts'][inst] == new['counts'][inst], (form,inst)
    print(form,old['counts'],new['counts'],flush=True)
write(HERE/'physical-work.json',{r:{f:reports[r,f] for f in ('original','decoded')} for r in roots})
